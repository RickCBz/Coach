// Funciones puras del script de estadísticas: de una partida de Match-V5 a lo que compró cada jugador.
import type { BuildOption, Builds, DdItem, Matchups, RoleBuild, Together } from "./items.ts";
import { isCompleted, isTier2Boots } from "./items.ts";

export interface Picks {
  champ: string;
  role: string;
  win: boolean;
  start: number[];
  first: number | null;
  boots: number | null;
  items: number[];
  /** Rival de línea: mismo rol en el otro equipo. */
  vs: string | null;
}

/** El inicio son las compras hasta el segundo 90. */
const START_MS = 90_000;

export function picksFromMatch(match: any, timeline: any, items: Record<string, DdItem>): Picks[] {
  const bought = new Map<number, { id: number; t: number }[]>();
  for (const frame of timeline.info.frames)
    for (const e of frame.events ?? []) {
      const list = bought.get(e.participantId) ?? [];
      bought.set(e.participantId, list);
      if (e.type === "ITEM_PURCHASED") list.push({ id: e.itemId, t: e.timestamp });
      // Deshacer una compra quita la última de ese ítem.
      else if (e.type === "ITEM_UNDO" && e.beforeId) {
        const i = list.map((b) => b.id).lastIndexOf(e.beforeId);
        if (i >= 0) list.splice(i, 1);
      }
    }
  const rival = (p: any) =>
    p.teamPosition ? (match.info.participants.find((o: any) => o.teamPosition === p.teamPosition && o.teamId !== p.teamId)?.championName ?? null) : null;
  return match.info.participants.map((p: any) => {
    const list = bought.get(p.participantId) ?? [];
    const done = list.filter((b) => isCompleted(String(b.id), items[String(b.id)])).map((b) => b.id);
    return {
      champ: p.championName,
      role: p.teamPosition || "",
      win: !!p.win,
      start: list
        .filter((b) => b.t <= START_MS && !items[String(b.id)]?.tags.includes("Trinket"))
        .map((b) => b.id)
        .sort((a, b) => a - b),
      first: done[0] ?? null,
      boots: list.find((b) => isTier2Boots(items[String(b.id)]))?.id ?? null,
      items: [...new Set(done)],
      vs: rival(p),
    };
  });
}

function top(picks: Picks[], key: (p: Picks) => number[][], n: number): BuildOption[] {
  const count = new Map<string, BuildOption>();
  for (const p of picks)
    for (const items of key(p)) {
      const k = items.join(",");
      const o = count.get(k) ?? { items, games: 0, wins: 0 };
      o.games++;
      if (p.win) o.wins++;
      count.set(k, o);
    }
  return [...count.values()].sort((a, b) => b.games - a.games).slice(0, n);
}

function role(picks: Picks[], n: number): RoleBuild {
  return {
    games: picks.length,
    start: top(picks, (p) => (p.start.length ? [p.start] : []), n),
    first: top(picks, (p) => (p.first ? [[p.first]] : []), n),
    boots: top(picks, (p) => (p.boots ? [[p.boots]] : []), n),
    items: top(picks, (p) => p.items.map((i) => [i]), 30),
  };
}

export function aggregate(picks: Picks[], patch: string, minGames = 20, n = 3): Builds {
  const champs: Builds["champs"] = {};
  const groups = new Map<string, Picks[]>();
  for (const p of picks)
    for (const k of [`${p.champ}|ALL`, ...(p.role ? [`${p.champ}|${p.role}`] : [])]) groups.set(k, [...(groups.get(k) ?? []), p]);
  for (const [k, list] of groups) {
    if (list.length < minGames) continue;
    const [champ, r] = k.split("|");
    (champs[champ] ??= {})[r] = role(list, n);
  }
  return { patch, champs };
}

/**
 * Qué ítems van juntos, por clase (la primera etiqueta de Data Dragon): un luchador con Cicloespada Voltaica casi
 * nunca arma la Fuerza de la Trinidad. Compara los que tienen los dos con los que habría por azar, de dos maneras: en
 * toda la clase y dentro de cada campeón (si dos ítems son de campeones distintos, no quiere decir que choquen). Va la
 * media geométrica: es la que mejor adivina el siguiente ítem de quien se sale de lo típico. `classes`: campeón en
 * minúsculas → clase.
 */
export function together(picks: Picks[], classes: Record<string, string>): Record<string, Together> {
  const add = (o: Record<string, number>, k: string, n: number) => (o[k] = (o[k] ?? 0) + n);
  const count = (list: Picks[]) => {
    const items: Record<string, number> = {};
    for (const p of list) for (const i of p.items) add(items, String(i), 1);
    return items;
  };
  /** Cada par de ítems, el de id menor primero. */
  const pairs = (ids: number[], each: (a: number, b: number) => void) => {
    const s = [...ids].sort((a, b) => a - b);
    s.forEach((a, i) => s.slice(i + 1).forEach((b) => each(a, b)));
  };
  // Con pocas partidas se queda cerca de 1; más de 6 no dice nada nuevo.
  const ratio = (both: number, chance: number) => Math.min(6, (both + 2) / (chance + 2));
  const by = <T>(list: T[], key: (x: T) => string | undefined) => {
    const m = new Map<string, T[]>();
    for (const x of list) {
      const k = key(x);
      if (k) m.set(k, [...(m.get(k) ?? []), x]);
    }
    return m;
  };
  const out: Record<string, Together> = {};
  for (const [c, list] of by(picks, (p) => classes[p.champ.toLowerCase()])) {
    const items = count(list);
    const both: Record<string, number> = {};
    for (const p of list) pairs(p.items, (a, b) => add(both, `${a}-${b}`, 1));
    const chance: Record<string, number> = {};
    for (const own of by(list, (p) => p.champ).values()) {
      const n = count(own);
      pairs(Object.keys(n).map(Number), (a, b) => add(chance, `${a}-${b}`, (n[a] * n[b]) / own.length));
    }
    const lift: Record<string, number> = {};
    pairs(Object.keys(items).map(Number), (a, b) => {
      const k = `${a}-${b}`;
      const n = both[k] ?? 0;
      const x = Math.sqrt(ratio(n, (items[a] * items[b]) / list.length) * ratio(n, chance[k] ?? 0));
      if (Math.abs(x - 1) >= 0.05) lift[k] = Math.round(x * 100) / 100;
    });
    out[c] = { games: list.length, items, lift };
  }
  return out;
}

export function matchups(picks: Picks[]): Matchups {
  const m: Matchups = {};
  for (const p of picks) {
    if (!p.role || !p.vs) continue;
    const g = (((m[p.role] ??= {})[p.champ] ??= {})[p.vs] ??= [0, 0]);
    g[0]++;
    if (p.win) g[1]++;
  }
  return m;
}

/** Los enfrentamientos cambian poco entre parches: se juntan los últimos `keep` para tener más partidas. */
export function keepPatches(file: { patches: Record<string, Matchups> }, patch: string, m: Matchups, keep = 3) {
  const num = (v: string) => v.split(".").map(Number);
  const newer = (a: string, b: string) => num(b)[0] - num(a)[0] || num(b)[1] - num(a)[1];
  const all = { ...file.patches, [patch]: m };
  return { patches: Object.fromEntries(Object.keys(all).sort(newer).slice(0, keep).map((v) => [v, all[v]])) };
}
