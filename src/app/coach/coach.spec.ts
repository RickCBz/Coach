import { describe, expect, it } from "vitest";
import { advise, Catalog, LiveGame, LivePlayer } from "./coach";
import type { Builds, DdItem } from "./items";
import { CONQUEROR, GROUPS, RULES } from "./rules";
import champs from "./fixtures/champion.json";
import items from "./fixtures/item.json";
import belveth22 from "./fixtures/belveth-min22.json";
import yorick34 from "./fixtures/yorick-min34.json";

const cat = { version: "16.24.1", items: items.data, champs: champs.data } as unknown as Catalog;

interface Spec {
  champ: string;
  items?: number[];
  k?: number;
  d?: number;
  a?: number;
  keystone?: number;
}

/** Arma una respuesta de allgamedata con lo justo. Yo soy el primero del equipo ORDER. */
function game(me: Spec, allies: Spec[], enemies: Spec[], gold = 0): LiveGame {
  const player = (s: Spec, team: string, i: number): LivePlayer => ({
    riotId: `${team}${i}#T`,
    championName: s.champ,
    rawChampionName: `game_character_displayname_${s.champ}`,
    team,
    items: (s.items ?? []).map((itemID) => ({ itemID })),
    scores: { kills: s.k ?? 0, deaths: s.d ?? 0, assists: s.a ?? 0 },
    runes: s.keystone ? { keystone: { id: s.keystone } } : undefined,
  });
  return {
    activePlayer: { riotId: "ORDER0#T", currentGold: gold },
    allPlayers: [
      player(me, "ORDER", 0),
      ...allies.map((s, i) => player(s, "ORDER", i + 1)),
      ...enemies.map((s, i) => player(s, "CHAOS", i)),
    ],
    gameData: { mapNumber: 11 },
  };
}

const tipIds = (g: LiveGame) => advise(g, cat)?.tips.map((t) => t.id) ?? [];
const allies: Spec[] = [{ champ: "LeeSin" }, { champ: "Ahri" }, { champ: "Ezreal" }, { champ: "Thresh" }];
/** Enemigos parejos, sin nada especial. */
const quiet: Spec[] = [
  { champ: "Garen", items: [3047], k: 1, d: 2, a: 1 },
  { champ: "Viktor", items: [6655], k: 2, d: 2, a: 1 },
  { champ: "Vi", items: [3071], k: 1, d: 2, a: 2 },
  { champ: "Leona", items: [3068], k: 0, d: 3, a: 3 },
];

const healers: Spec[] = [
  { champ: "Aatrox", items: [6610], k: 5, d: 1, a: 1, keystone: CONQUEROR },
  { champ: "Vladimir", items: [3152], k: 3, d: 1, a: 2 },
  { champ: "Warwick", items: [3153], k: 2, d: 2, a: 3, keystone: CONQUEROR },
  { champ: "Soraka", items: [], k: 0, d: 2, a: 6 },
  { champ: "Jinx", items: [3031], k: 2, d: 2, a: 2 },
];
const ANTIHEAL = Object.keys(RULES).filter((id) => RULES[id].includes("antiHeal"));
const antiHealIn = (ids: string[]) => ids.filter((id) => ANTIHEAL.includes(id));
const aatrox: Spec = { champ: "Aatrox", items: [6610, 3047], k: 7, d: 1, a: 1, keystone: CONQUEROR };

describe("advise", () => {
  it("tanque contra un ADC de velocidad de ataque fedeado: Corazón de Hielo, Randuin o Punteras", () => {
    const jinx = { champ: "Jinx", items: [3031, 3006, 3094, 3046], k: 8, d: 1, a: 2 };
    const ids = tipIds(game({ champ: "Malphite", items: [1001, 3068] }, allies, [jinx, ...quiet]));
    expect(ids.some((id) => ["3110", "3143", "3047"].includes(id))).toBe(true);
    const heart = advise(game({ champ: "Malphite", items: [1001, 3068] }, allies, [jinx, ...quiet]), cat)!.tips.find((t) => t.id === "3110");
    // El motivo es lo que hace especial al ítem, no su armadura.
    expect(heart?.reason).toEqual({ threat: "attackSpeed", champ: "Jinx", fed: true });
  });

  it("partida real: yo 10/4 con Bel'Veth y nadie me supera, no pide Ángel Guardián", () => {
    expect(tipIds(belveth22 as unknown as LiveGame)).not.toContain("3026");
  });

  it("equipo casi todo físico y por detrás de mí: ningún ítem defensivo", () => {
    const me = { champ: "Jinx", items: [3031, 3006], k: 6, d: 1, a: 4 };
    const behind = [
      { champ: "Darius", items: [3071, 3047] },
      { champ: "Vi", items: [3071] },
      { champ: "Talon", items: [3142] },
      { champ: "Caitlyn", items: [3031] },
      { champ: "Leona", items: [3068] },
    ].map((s) => ({ ...s, k: 1, d: 3, a: 1 }));
    const ids = tipIds(game(me, allies, behind));
    expect(ids.filter((id) => ["3026", "3156", "3053", "3814", "3157", "3102", "6333", "3143", "3110"].includes(id))).toEqual([]);
  });

  it("enemigos muy por detrás de mí: ningún ítem defensivo", () => {
    const behind = quiet.map((s) => ({ ...s, k: 0, d: 6 }));
    const me = { champ: "Darius", items: [3071, 3053, 6333, 3047], k: 12, d: 1, a: 4 };
    const ids = tipIds(game(me, allies, [{ champ: "Zed", items: [3142], k: 1, d: 5, a: 0 }, ...behind]));
    expect(ids.filter((id) => ["3026", "3156", "3053", "3814", "3157", "3102"].includes(id))).toEqual([]);
  });

  it("campeón sin maná: nunca ítems con maná (Bel'Veth contra Varus de velocidad de ataque)", () => {
    const varus = { champ: "Varus", items: [3153, 3124, 3006], k: 7, d: 2, a: 3 };
    const tips = advise(game({ champ: "Belveth", items: [6672] }, allies, [varus, ...quiet]), cat)!.tips;
    expect(tips.length).toBeGreaterThan(0);
    for (const t of tips) expect(cat.items[t.id].stats["FlatMPPoolMod"] ?? 0, t.name).toBe(0);
    // Un tanque con maná sí lo puede usar.
    expect(tipIds(game({ champ: "Malphite", items: [1001, 3068] }, allies, [varus, ...quiet]))).toContain("3110");
  });

  it("todos los campeones sin maná (energía, furia, nada…): nunca ítems de maná", () => {
    const varus = { champ: "Varus", items: [3153, 3124, 3006], k: 7, d: 2, a: 3 };
    const sinMana = Object.values(cat.champs).filter((c) => !/^man[aá]$/i.test(c.partype));
    expect(sinMana.length).toBeGreaterThan(15);
    for (const c of sinMana)
      for (const t of advise(game({ champ: c.id }, allies, [varus, ...quiet]), cat)!.tips)
        expect(cat.items[t.id].stats["FlatMPPoolMod"] ?? 0, `${c.id}: ${t.name}`).toBe(0);
  });

  it("un solo curador y un aliado ya arma cortacuras: no lo sugiere", () => {
    const me = { champ: "Darius", items: [3071] };
    // Cota de Espinas puede seguir saliendo por su armadura contra Aatrox fedeado; lo que no debe es salir por la curación.
    const forHealing = (g: LiveGame) => advise(g, cat)!.tips.filter((t) => t.reason?.threat === "healing").map((t) => t.id);
    expect(antiHealIn(forHealing(game(me, allies, [aatrox, ...quiet])))).not.toEqual([]);
    // El Llamado del Verdugo es componente: ya cuenta como «se lo está armando».
    const conVerdugo = [{ champ: "LeeSin", items: [3123] }, ...allies.slice(1)];
    expect(forHealing(game(me, conVerdugo, [aatrox, ...quiet]))).toEqual([]);
  });

  it("varios curadores: lo sugiere aunque un aliado ya lo tenga", () => {
    const conRecordatorio = [...allies.slice(0, 2), { champ: "Ezreal", items: [3033] }, allies[3]];
    expect(antiHealIn(tipIds(game({ champ: "Darius", items: [3071] }, conRecordatorio, healers)))).not.toEqual([]);
  });

  it("ítems que el juego deja tener uno solo: no sugiere otro del mismo grupo", () => {
    // Con Lord Dominik, Recordatorio Mortal comparte Último Suspiro aunque el enemigo se cure.
    expect(tipIds(game({ champ: "Jinx", items: [3036, 3031, 3006] }, allies, healers))).not.toContain("3033");
    const burst = [
      { champ: "Syndra", items: [3089, 6655], k: 9, d: 1 },
      { champ: "Leblanc", items: [3089, 6655], k: 8, d: 1 },
      { champ: "Zed", items: [3142], k: 6, d: 1 },
      ...quiet.slice(0, 2),
    ];
    const ids = tipIds(game({ champ: "Darius", items: [3053, 3071, 3047], k: 3, d: 2 }, allies, burst));
    expect(ids.filter((id) => ["3156", "6673"].includes(id))).toEqual([]);
  });

  // Sin estadísticas del campeón, la clase de Data Dragon es lo único que hay.
  const fed: Spec[] = [
    { champ: "Jinx", items: [3031, 3006, 3094], k: 8, d: 1, a: 2 },
    { champ: "Zed", items: [6692, 3142], k: 6, d: 2, a: 3 },
    { champ: "Syndra", items: [6655, 3020], k: 5, d: 2, a: 4 },
    { champ: "Aatrox", items: [6692, 3047], k: 4, d: 2, a: 3 },
    { champ: "Malphite", items: [3068, 3047], k: 1, d: 2, a: 6 },
  ];
  const tagged = (ids: string[], tag: string) => ids.filter((id) => (items.data as Record<string, DdItem>)[id].tags.includes(tag));

  it("sin datos, el crítico es solo para tiradores (Darius, Zed y Bel'Veth no; Jinx sí)", () => {
    for (const champ of ["Darius", "Zed", "Belveth"]) expect(tagged(tipIds(game({ champ, k: 1, d: 3, a: 1 }, allies, fed)), "CriticalStrike")).toEqual([]);
    expect(tagged(tipIds(game({ champ: "Jinx", k: 1, d: 3, a: 1 }, allies, fed)), "CriticalStrike")).not.toEqual([]);
  });

  it("luchador con etiqueta de mago, sin datos: ítems de AP (Mordekaiser, Rumble)", () => {
    for (const champ of ["Mordekaiser", "Rumble"]) {
      const ids = tipIds(game({ champ, k: 1, d: 3, a: 1 }, allies, fed));
      expect(tagged(ids, "SpellDamage")).not.toEqual([]);
      expect(tagged(ids, "CriticalStrike")).toEqual([]);
    }
  });

  it("todos los ids de GROUPS existen en el catálogo", () => {
    for (const id of GROUPS.flat()) expect(cat.items[id], String(id)).toBeDefined();
  });

  it("asesino físico fedeado contra mí: protección física, no contra daño mágico", () => {
    const zed = { champ: "Zed", items: [3142, 6692, 3814], k: 9, d: 1, a: 1 };
    const ids = tipIds(game({ champ: "Jinx", items: [3031] }, allies, [zed, ...quiet]));
    expect(ids).toContain("3026");
    expect(ids).not.toContain("3156");
    expect(ids).not.toContain("3102");
  });

  it("mago en mid contra un carry fedeado y frágil: Rabadon", () => {
    const jinx = { champ: "Jinx", items: [3031, 3006, 3094], k: 8, d: 1, a: 2 };
    const ids = tipIds(game({ champ: "Lux", items: [6655] }, allies, [jinx, ...quiet]));
    expect(ids).toContain("3089");
  });

  it("enemigos que se curan: anticuración de mi clase", () => {
    expect(tipIds(game({ champ: "Darius", items: [3071] }, allies, healers))).toContain("6609");
    expect(tipIds(game({ champ: "Lux", items: [6655] }, allies, healers))).toContain("3165");
    expect(tipIds(game({ champ: "Jinx", items: [3031] }, allies, healers))).toContain("3033");
  });

  it("enemigos que acumulan armadura y yo ADC: Lord Dominik", () => {
    const tanks: Spec[] = [
      { champ: "Malphite", items: [3075, 3110, 3143], k: 3, d: 2, a: 5 },
      { champ: "Rammus", items: [3075, 3068], k: 2, d: 2, a: 6 },
      { champ: "Ornn", items: [3068, 3143], k: 1, d: 2, a: 4 },
      { champ: "Leona", items: [3110], k: 0, d: 3, a: 7 },
      { champ: "Ahri", items: [6655], k: 3, d: 3, a: 3 },
    ];
    expect(tipIds(game({ champ: "Jinx", items: [3031, 3006] }, allies, tanks))).toContain("3036");
  });

  it("nunca sugiere lo que ya tengo, unas segundas botas ni ítems de otro mapa", () => {
    const jinx = { champ: "Jinx", items: [3031, 3006, 3094], k: 8, d: 1, a: 2 };
    const mine = [3047, 3110, 3068];
    const g = game({ champ: "Malphite", items: mine }, allies, [jinx, ...quiet]);
    for (const id of tipIds(g)) {
      const it = cat.items[id];
      expect(mine.map(String)).not.toContain(id);
      expect(it.tags).not.toContain("Boots");
      expect(it.maps["11"]).toBe(true);
    }
  });

  it("con oro suficiente para un componente lo dice", () => {
    const jinx = { champ: "Jinx", items: [3031, 3006, 3094, 3046], k: 8, d: 1, a: 2 };
    const a = advise(game({ champ: "Malphite", items: [3047, 3068] }, allies, [jinx, ...quiet], 1100), cat)!;
    expect(a.gold).toMatchObject({ kind: "next", gold: 1100 });
  });

  it("sin jugador activo o fuera de la Grieta no aconseja", () => {
    const g = game({ champ: "Lux" }, allies, quiet);
    expect(advise({ ...g, activePlayer: undefined }, cat)).toBeNull();
    expect(advise({ ...g, gameData: { mapNumber: 12 } }, cat)).toBeNull();
  });

  it("todos los ítems de las reglas existen en el parche y se pueden comprar en la Grieta", () => {
    for (const id of Object.keys(RULES)) {
      const it = cat.items[id];
      expect(it, `ítem ${id}`).toBeDefined();
      expect(it.maps["11"] && it.gold.purchasable, `ítem ${id} (${it.name})`).toBe(true);
    }
  });
});

describe("fases con estadísticas", () => {
  const opt = (items: number[], games: number) => ({ items, games, wins: games / 2 });
  const builds = {
    patch: "16.24",
    champs: {
      Belveth: {
        JUNGLE: { games: 100, start: [opt([1101, 2003], 80)], first: [opt([6672], 45), opt([3153], 30)], boots: [opt([3047], 50)], items: [] },
        ALL: { games: 120, start: [opt([1101, 2003], 90)], first: [opt([6672], 50)], boots: [], items: [opt([6672], 60), opt([3153], 50)] },
      },
      Lux: { ALL: { games: 25, start: [opt([1056, 2003], 20)], first: [opt([6655], 15)], boots: [], items: [opt([6655], 20)] } },
      Darius: {
        ALL: { games: 100, start: [], first: [], boots: [], items: [3071, 3053, 6333, 3156, 3742, 3065, 6610].map((i) => opt([i], 40)) },
      },
    },
  } as unknown as Builds;
  const at = (g: LiveGame, t: number, pos = "JUNGLE"): LiveGame => ({
    ...g,
    gameData: { mapNumber: 11, gameTime: t },
    allPlayers: g.allPlayers.map((p, i) => (i === 0 ? { ...p, position: pos } : p)),
  });

  it("minuto 0: inicio de mi campeón en mi rol", () => {
    const a = advise(at(game({ champ: "Belveth" }, allies, quiet), 30), cat, builds)!;
    expect(a.title).toBe("start");
    expect(a.start[0].items.map((i) => i.id)).toEqual(["1101", "2003"]);
    expect(a.start[0].share).toBeCloseTo(0.8);
    expect(a.gold).toBeNull();
  });

  it("sin ítem completo: primer ítem por popularidad, con su %", () => {
    const a = advise(at(game({ champ: "Belveth", items: [1101] }, allies, quiet), 600), cat, builds)!;
    expect(a.title).toBe("first");
    expect(a.tips.map((t) => [t.id, t.share])).toEqual([["6672", 0.45], ["3153", 0.3]]);
  });

  it("con un ítem completo: consejos situacionales", () => {
    expect(advise(at(game({ champ: "Belveth", items: [6672] }, allies, quiet), 900), cat, builds)!.title).toBe("counter");
  });

  it("sin rol (personalizada): usa ALL", () => {
    const a = advise(at(game({ champ: "Lux" }, allies, quiet), 30, ""), cat, builds)!;
    expect(a.start[0].items[0].id).toBe("1056");
  });

  it("campeón sin datos: salta a situacional sin fallar", () => {
    expect(advise(at(game({ champ: "Malphite" }, allies, quiet), 30), cat, builds)!.title).toBe("counter");
  });

  it("con datos del campeón: las botas se siguen sugiriendo (las estadísticas solo cuentan ítems completos)", () => {
    const jinx = { champ: "Jinx", items: [3031, 3006, 3094, 3046], k: 8, d: 1, a: 2 };
    const g = at(game({ champ: "Darius", items: [3071, 1001], k: 1, d: 2 }, allies, [jinx, ...quiet]), 900, "TOP");
    expect(advise(g, cat, builds)!.tips.map((t) => t.id)).toContain("3047");
  });

  it("con datos del campeón: nunca sugiere ítems que no arma (Darius y el crítico)", () => {
    const burst = [
      { champ: "Syndra", items: [3089, 6655], k: 9, d: 1 },
      { champ: "Leblanc", items: [3089, 6655], k: 8, d: 1 },
      { champ: "Zed", items: [3142], k: 6, d: 1 },
      ...quiet.slice(0, 2),
    ];
    const g = at(game({ champ: "Darius", items: [3071, 3047], k: 3, d: 2 }, allies, burst), 900, "TOP");
    const ids = advise(g, cat, builds)!.tips.map((t) => t.id);
    expect(ids.length).toBeGreaterThan(0);
    expect(ids.every((id) => ["3071", "3053", "6333", "3156", "3742", "3065", "6610", "3047"].includes(id)), ids.join()).toBe(true);
  });
});

describe("motivos que se entienden", () => {
  // Del minuto 34 de una partida real: Lux 8/12/14 lleva más oro en ítems, pero el que va fedeado es Fizz 11/5/6.
  const lux: Spec = { champ: "Lux", items: [3871, 3157, 4646, 3020, 3118, 6655], k: 8, d: 12, a: 14 };
  const fizz: Spec = { champ: "Fizz", items: [3102, 6655, 4646, 3175, 1058], k: 11, d: 5, a: 6 };
  const tank: Spec = { champ: "Malphite", items: [3068, 3047], k: 2, d: 3, a: 4 };
  const magicTips = (g: LiveGame) =>
    advise(g, cat)!.tips.filter((t) => t.reason && ["magic", "magicBurst"].includes(t.reason.threat));

  it("nombra al que va fedeado, no al que más oro lleva en ítems", () => {
    const tips = magicTips(game(tank, allies, [lux, fizz, ...quiet.slice(0, 3)]));
    expect(tips.length).toBeGreaterThan(0);
    for (const t of tips) expect(t.reason).toMatchObject({ champ: "Fizz", fed: true });
  });

  it("al que no va adelante no lo llama fedeado", () => {
    const tips = magicTips(game({ ...tank, k: 0, d: 6 }, allies, [lux, ...quiet]));
    expect(tips.length).toBeGreaterThan(0);
    for (const t of tips) expect(t.reason).toMatchObject({ champ: "Lux", fed: false });
  });

  it("Jak'Sho contra daño mixto nombra a los de cada tipo (partida real)", () => {
    const jak = advise(yorick34 as unknown as LiveGame, cat)!.tips.find((t) => t.id === "6665");
    expect(jak?.reason?.mixed?.physical).toEqual(expect.arrayContaining(["Zed", "Vayne"]));
    expect(jak?.reason?.mixed?.magic).toContain("Fizz");
  });

  it("contra daño casi todo físico no sugiere armadura y RM juntas", () => {
    // El mismo minuto 34, pero Fizz y Lux con ítems de daño físico.
    const g = structuredClone(yorick34) as unknown as LiveGame;
    for (const p of g.allPlayers.filter((p) => ["Fizz", "Lux"].includes(p.championName))) {
      p.championName = "Draven";
      p.rawChampionName = "game_character_displayname_Draven";
      p.items = [3031, 3036, 3072].map((itemID) => ({ itemID }));
    }
    const hybrid = ["6665", "3050", "3190", "2524", "663193", "667109"];
    expect(tipIds(g).filter((id) => hybrid.includes(id))).toEqual([]);
  });
});
