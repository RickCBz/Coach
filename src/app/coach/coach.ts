import { Builds, DdItem, isBoots, isCompleted, isTier2Boots, RoleBuild } from "./items";
import { CONQUEROR, Effect, GROUPS, HEALERS, LETHAL_TEMPO, RULES } from "./rules";

export type { DdItem } from "./items";

// --- Datos de entrada: Data Dragon y la API del juego (solo los campos que se usan) ---

export interface DdChamp {
  id: string;
  /** Número del campeón: el mismo que usa el cliente de LoL. */
  key: string;
  name: string;
  image: { full: string };
  /** Recurso del campeón, traducido ("Maná", "Energía", "Ninguno"…; vacío en algunos como Bel'Veth). */
  partype: string;
  tags: string[];
  info: { attack: number; defense: number; magic: number };
}
export interface Catalog {
  version: string;
  items: Record<string, DdItem>;
  champs: Record<string, DdChamp>;
}

export interface LivePlayer {
  riotId?: string;
  summonerName?: string;
  championName: string;
  rawChampionName?: string;
  team: string;
  items: { itemID: number }[];
  scores: { kills: number; deaths: number; assists: number };
  runes?: { keystone?: { id: number } };
  /** TOP, JUNGLE, MIDDLE, BOTTOM, UTILITY; vacío en personalizadas. */
  position?: string;
}
export interface LiveGame {
  activePlayer?: { riotId?: string; summonerName?: string; currentGold: number };
  allPlayers: LivePlayer[];
  gameData?: { mapNumber: number; gameTime?: number };
}

/** El enemigo que más aporta a la amenaza que contrarresta el ítem. La vista arma la frase. */
export interface Reason {
  threat: Threat;
  champ: string;
  /** Lleva 3 asesinatos o más por encima de sus muertes. */
  fed: boolean;
  /** Ítems con armadura y RM a la vez (Jak'Sho): quién pega con cada tipo de daño. */
  mixed?: { physical: string[]; magic: string[] };
}
export interface ItemRef {
  id: string;
  name: string;
  icon: string;
}
export interface Tip extends ItemRef {
  reason?: Reason;
  /** En «primer ítem»: qué parte de las partidas lo compró primero (0 a 1). */
  share?: number;
}
export interface StartSet {
  items: ItemRef[];
  share: number;
}
/** Qué hacer con el oro de ahora para el primer consejo. */
export type Gold =
  | { kind: "ready"; item: string; gold: number }
  | { kind: "next"; part: string; item: string; gold: number }
  | { kind: "short"; item: string; gold: number; need: number };
export interface Advice {
  title: "start" | "first" | "counter";
  start: StartSet[];
  tips: Tip[];
  gold: Gold | null;
}

// --- Motor ---

const THREATS = [
  "physical",
  "magic",
  "attackSpeed",
  "crit",
  "healing",
  "armor",
  "mr",
  "health",
  "physicalBurst",
  "magicBurst",
  "squishy",
] as const;
export type Threat = (typeof THREATS)[number];
type Profile = Record<Threat, number>;
type Style = "ad" | "ap" | "tank" | "bruiser";

export const DDRAGON = "https://ddragon.leagueoflegends.com";
/** Puntaje mínimo para mostrar un ítem; por debajo, la partida no pide nada especial. */
const MIN_SCORE = 0.25;
const MAX_TIPS = 3;

const EFFECT_THREAT: Record<Exclude<Effect, "antiBurst">, Threat> = {
  antiAttackSpeed: "attackSpeed",
  antiCrit: "crit",
  antiHeal: "healing",
  armorPen: "armor",
  magicPen: "mr",
  maxHealth: "health",
  burst: "squishy",
};
/** Peso de cada efecto: el burst pesa más porque matar rápido al carry fedeado decide peleas. */
const EFFECT_VALUE: Partial<Record<Effect, number>> = { burst: 1.5 };


const clamp = (n: number) => Math.min(1, Math.max(0, n));
const zero = (): Profile => Object.fromEntries(THREATS.map((t) => [t, 0])) as Profile;

const ids = (p: LivePlayer) => p.items.map((i) => String(i.itemID));

function sumStats(itemIds: string[], cat: Catalog) {
  const s: Record<string, number> = {};
  for (const id of itemIds) {
    for (const [k, v] of Object.entries(cat.items[id]?.stats ?? {})) s[k] = (s[k] ?? 0) + v;
  }
  return (k: string) => s[k] ?? 0;
}

function countTag(itemIds: string[], cat: Catalog, tag: string) {
  return itemIds.filter((id) => cat.items[id]?.tags.includes(tag)).length;
}

/** El juego da el nombre interno en rawChampionName ("game_character_displayname_MissFortune"). */
function champIndex(cat: Catalog) {
  const byKey = new Map<string, DdChamp>();
  for (const c of Object.values(cat.champs)) {
    byKey.set(c.id.toLowerCase(), c);
    byKey.set(c.name.toLowerCase(), c);
  }
  return (p: LivePlayer) =>
    byKey.get((p.rawChampionName ?? "").replace("game_character_displayname_", "").toLowerCase()) ??
    byKey.get(p.championName.toLowerCase());
}

/** Poder visible en el marcador: oro en ítems y K/D/A. */
function power(p: LivePlayer, cat: Catalog) {
  const gold = ids(p).reduce((sum, id) => sum + (cat.items[id]?.gold.total ?? 0), 0);
  const { kills, deaths, assists } = p.scores;
  return Math.max(500, gold + 300 * kills + 150 * assists - 150 * deaths);
}

function profile(p: LivePlayer, champ: DdChamp | undefined, cat: Catalog): Profile {
  const items = ids(p);
  const s = sumStats(items, cat);
  const info = champ?.info ?? { attack: 5, defense: 5, magic: 5 };
  const tags = champ?.tags ?? [];
  const tank = tags.includes("Tank") ? 0.3 : 0;
  const keystone = p.runes?.keystone?.id;
  // Con pocos ítems manda el campeón; luego mandan los ítems.
  const ad = s("FlatPhysicalDamageMod") + info.attack * 15;
  const ap = s("FlatMagicDamageMod") + info.magic * 15;
  const physical = ad + ap > 0 ? ad / (ad + ap) : 0.5;
  const burst = clamp(
    (tags.includes("Assassin") ? 0.7 : 0) +
      countTag(items, cat, "ArmorPenetration") * 0.2 +
      countTag(items, cat, "MagicPenetration") * 0.2,
  );
  return {
    physical,
    magic: 1 - physical,
    attackSpeed: clamp(s("PercentAttackSpeedMod") / 0.8 + (keystone === LETHAL_TEMPO ? 0.5 : 0) + (tags.includes("Marksman") ? 0.3 : 0)),
    crit: clamp(s("FlatCritChanceMod") / 0.5),
    healing: clamp(
      s("PercentLifeStealMod") / 0.15 +
        countTag(items, cat, "SpellVamp") * 0.3 +
        (keystone === CONQUEROR ? 0.4 : 0) +
        (HEALERS.has(champ?.id.toLowerCase() ?? "") ? 0.6 : 0),
    ),
    armor: clamp(s("FlatArmorMod") / 150 + tank),
    mr: clamp(s("FlatSpellBlockMod") / 120 + tank),
    health: clamp(s("FlatHPPoolMod") / 1500 + tank),
    physicalBurst: burst * physical,
    magicBurst: burst * (1 - physical),
    squishy: clamp(
      1 - (s("FlatArmorMod") + s("FlatSpellBlockMod")) / 120 - tank * 2 - (tags.includes("Fighter") ? 0.3 : 0),
    ),
  };
}

function myStyle(me: LivePlayer, champ: DdChamp | undefined, cat: Catalog): Style {
  const tags = champ?.tags ?? [];
  const info = champ?.info ?? { attack: 5, defense: 5, magic: 5 };
  const base: Style =
    tags[0] === "Tank" || (tags[0] === "Support" && tags.includes("Tank"))
      ? "tank"
      : tags[0] === "Fighter" && !tags.includes("Mage")
        ? "bruiser"
        : tags[0] === "Mage" || info.magic > info.attack
          ? "ap"
          : "ad";
  if (base === "tank") return base;
  // Los ítems ya comprados dicen si va AP o AD (Kai'Sa AP, Ezreal, etc.).
  const s = sumStats(ids(me), cat);
  const ad = s("FlatPhysicalDamageMod");
  const ap = s("FlatMagicDamageMod");
  if (ap > 2 * ad && ap > 0) return "ap";
  if (ad > 2 * ap && base === "ap") return "ad";
  return base;
}

/** Qué tanto encaja un ítem con mi forma de jugar (0 = nada). */
function fit(item: DdItem, style: Style, usesMana: boolean, crit: boolean) {
  const st = (k: string) => item.stats[k] ?? 0;
  const has = (...t: string[]) => t.some((x) => item.tags.includes(x));
  if (!usesMana && (st("FlatMPPoolMod") > 0 || has("Mana", "ManaRegen"))) return 0;
  if (!crit && has("CriticalStrike")) return 0;
  if (has("Boots")) return 1;
  const ad = st("FlatPhysicalDamageMod") > 0 || has("Damage", "CriticalStrike", "AttackSpeed");
  const ap = st("FlatMagicDamageMod") > 0 || has("SpellDamage");
  const def = st("FlatArmorMod") > 0 || st("FlatSpellBlockMod") > 0 || st("FlatHPPoolMod") > 0 || has("Armor", "SpellBlock", "Health");
  const pureDef = def && !ad && !ap;
  switch (style) {
    case "ad":
      return ad && !ap ? 1 : pureDef ? 0.2 : 0;
    case "ap":
      return ap ? 1 : pureDef ? 0.2 : 0;
    case "tank":
      return pureDef ? 1 : def ? 0.4 : 0;
    case "bruiser":
      return ad && !ap ? (def ? 1 : 0.8) : pureDef ? 0.6 : 0;
  }
}

/** Contra qué amenazas sirve un ítem y cuánto: `stats` sale de la armadura y la RM, `special` de RULES. */
function counters(id: string, item: DdItem, covered: Set<Effect>) {
  const armor = item.stats["FlatArmorMod"] ?? 0;
  const mr = item.stats["FlatSpellBlockMod"] ?? 0;
  const stats: Partial<Profile> = { physical: armor / 60, magic: mr / 50 };
  const special: Partial<Profile> = {};
  const add = (t: Threat, n: number) => (special[t] = (special[t] ?? 0) + n);
  for (const e of RULES[id] ?? []) {
    if (covered.has(e)) continue; // ya tengo un ítem que hace eso
    if (e !== "antiBurst") add(EFFECT_THREAT[e], EFFECT_VALUE[e] ?? 1);
    // Contra burst: la RM protege del mágico, la armadura del físico; sin ninguna (Sterak, Filo de la Noche), de los dos.
    else {
      if (mr > 0 || !armor) add("magicBurst", 1);
      if (armor > 0 || !mr) add("physicalBurst", 1);
    }
  }
  return { stats, special };
}

function candidates(cat: Catalog, owned: Set<string>) {
  const hasBoots = [...owned].some((id) => isBoots(cat.items[id]) && id !== "1001");
  const blocked = new Set(GROUPS.filter((g) => g.some((id) => owned.has(String(id)))).flat().map(String));
  return Object.entries(cat.items).filter(([id, it]) => {
    if (owned.has(id) || blocked.has(id)) return false;
    // Botas: solo las de nivel 2 y si aún no tengo unas.
    if (isTier2Boots(it)) return !hasBoots && !!it.maps["11"] && it.gold.purchasable && Number(id) < 10000;
    return isCompleted(id, it);
  });
}

function goldLine(id: string, cat: Catalog, owned: Set<string>, gold: number): Gold {
  const item = cat.items[id];
  const parts = (item.from ?? []).filter((c) => !owned.has(c)).map((c) => ({ id: c, it: cat.items[c] }));
  const have = (item.from ?? []).filter((c) => owned.has(c)).reduce((sum, c) => sum + (cat.items[c]?.gold.total ?? 0), 0);
  const need = item.gold.total - have;
  const g = Math.floor(gold);
  if (g >= need) return { kind: "ready", item: item.name, gold: g };
  const next = parts.filter((p) => p.it && p.it.gold.total <= g).sort((a, b) => b.it.gold.total - a.it.gold.total)[0];
  return next ? { kind: "next", part: next.it.name, item: item.name, gold: g } : { kind: "short", item: item.name, gold: g, need };
}

const MIN_GAMES = 20;
/** El inicio se muestra hasta el segundo 90. */
const START_S = 90;
/** Por debajo de esto, el campeón no arma ese ítem (con datos del parche). */
const MIN_BUILT = 0.02;

/** Datos de mi campeón: mi rol si tiene muestra, si no todos los roles. */
function champBuilds(builds: Builds | undefined, champ: DdChamp | undefined) {
  if (!builds || !champ) return {};
  const key = Object.keys(builds.champs).find((k) => k.toLowerCase() === champ.id.toLowerCase());
  const roles = key ? builds.champs[key] : undefined;
  const enough = (r?: RoleBuild) => (r && r.games >= MIN_GAMES ? r : undefined);
  return { roles, all: enough(roles?.["ALL"]) };
}

export function advise(game: LiveGame, cat: Catalog, builds?: Builds): Advice | null {
  const ap = game.activePlayer;
  if (!ap || (game.gameData && game.gameData.mapNumber !== 11)) return null;
  const me = game.allPlayers.find(
    (p) => (ap.riotId && p.riotId === ap.riotId) || (ap.summonerName && p.summonerName === ap.summonerName),
  );
  if (!me) return null;
  const champOf = champIndex(cat);
  const enemies = game.allPlayers.filter((p) => p.team !== me.team);
  if (!enemies.length) return null;

  // Amenaza del equipo enemigo: cada perfil pesa según qué tan fuerte va ese jugador comparado conmigo.
  // Si todos van parejos conmigo suma 1; si van detrás, el peso cae con el cuadrado y no se sugiere nada.
  const powers = enemies.map((p) => power(p, cat));
  const mine = power(me, cat);
  const profiles = enemies.map((p, i) => {
    const pr = profile(p, champOf(p), cat);
    // Solo cuenta como «frágil para matar» el que va fedeado.
    pr.squishy *= clamp(powers[i] / mine - 1);
    // Un combo solo es peligro si va por delante de mí: pleno desde un 25 % más de poder.
    const ahead = clamp((powers[i] / mine - 1) * 4);
    pr.physicalBurst *= ahead;
    pr.magicBurst *= ahead;
    return pr;
  });
  const weights = powers.map((pw) => (pw / mine) ** 2 / 5);
  const team = zero();
  profiles.forEach((pr, i) => THREATS.forEach((t) => (team[t] += weights[i] * pr[t])));

  const owned = new Set(ids(me));
  const covered = new Set([...owned].flatMap((id) => RULES[id] ?? []));
  // Cortacuras: no hace falta si en mi equipo ya hay uno armándose por cada curador enemigo.
  const healers = profiles.filter((pr) => pr.healing >= 0.5).length;
  const cutsHealing = (id: string) => !!RULES[id]?.includes("antiHeal");
  const arming = game.allPlayers.filter((p) => p.team === me.team && p !== me && ids(p).some(cutsHealing)).length;
  if (arming && healers <= arming) covered.add("antiHeal");
  const myChamp = champOf(me);
  const style = myStyle(me, myChamp, cat);
  const usesMana = /^man[aá]$/i.test(myChamp?.partype ?? "Maná");
  const { roles, all } = champBuilds(builds, myChamp);
  // Sin estadísticas, el crítico es de tiradores; con ellas vale si el campeón lo arma (Yasuo, Yone…).
  const crit = !!all || !!myChamp?.tags.includes("Marksman");
  const inRole = me.position ? roles?.[me.position] : undefined;
  const role = inRole && inRole.games >= MIN_GAMES ? inRole : all;
  const built = (id: string) => (all ? (all.items.find((o) => String(o.items[0]) === id)?.games ?? 0) / all.games : 1);
  const ref = (id: string): ItemRef => {
    const it = cat.items[id];
    return { id, name: it?.name ?? id, icon: `${DDRAGON}/cdn/${cat.version}/img/item/${it?.image.full ?? `${id}.png`}` };
  };

  const scored = candidates(cat, owned)
    // Con datos del parche, solo lo que este campeón arma de verdad.
    // Las botas no entran en esas estadísticas (solo cuentan ítems completos).
    .filter(([id, it]) => isTier2Boots(it) || built(id) >= MIN_BUILT)
    .map(([id, item]) => {
      const { stats, special } = counters(id, item, covered);
      const part = (v: Partial<Profile>, t: Threat) => (v[t] ?? 0) * team[t];
      const top = (v: Partial<Profile>) => THREATS.reduce((a, t) => (part(v, t) > part(v, a) ? t : a));
      const score = THREATS.reduce((sum, t) => sum + part(stats, t) + part(special, t), 0) * fit(item, style, usesMana, crit);
      // El motivo es el efecto especial del ítem si pesa algo (Corazón de Hielo: velocidad de ataque, no armadura).
      const s = top(special);
      const best = part(special, s) >= 0.1 ? s : top(stats);
      return { id, item, score, best };
    })
    .filter((x) => x.score >= MIN_SCORE)
    .sort((a, b) => b.score - a.score);

  const name = (e: LivePlayer) => champOf(e)?.name ?? e.championName;
  // Se nombra al que más se nota en el marcador (K/D/A), no al que más oro lleva en ítems:
  // una Lux 8/12/14 de soporte puede tener más oro que un Fizz 11/5/6.
  const kda = ({ scores: s }: LivePlayer) => (s.kills + s.assists / 2 + 1) / (s.deaths + 1);
  const reason = (id: string, best: Threat): Reason => {
    const rank = (j: number) => [profiles[j][best] * kda(enemies[j]), weights[j]];
    const i = enemies.reduce((top, _, j) => {
      const [a, b] = rank(j);
      const [x, y] = rank(top);
      return a > x || (a === x && b > y) ? j : top;
    }, 0);
    const e = enemies[i];
    const r: Reason = { threat: best, champ: name(e), fed: e.scores.kills - e.scores.deaths >= 3 };
    const st = cat.items[id]?.stats ?? {};
    if ((best === "physical" || best === "magic") && st["FlatArmorMod"] && st["FlatSpellBlockMod"]) {
      // Solo los que aportan al menos un 10 % de ese daño, del que más pega al que menos.
      const who = (t: "physical" | "magic") =>
        enemies
          .map((e, j) => ({ e, v: weights[j] * profiles[j][t] }))
          .filter((x) => x.v >= 0.1 * team[t] && (t === "physical") === profiles[enemies.indexOf(x.e)].physical >= 0.5)
          .sort((a, b) => b.v - a.v)
          .map((x) => name(x.e));
      const mixed = { physical: who("physical"), magic: who("magic") };
      if (mixed.physical.length && mixed.magic.length) r.mixed = mixed;
    }
    return r;
  };
  const gold = (tips: Tip[]) => (tips.length ? goldLine(tips[0].id, cat, owned, ap.currentGold) : null);

  if (role && (game.gameData?.gameTime ?? Infinity) < START_S)
    return {
      title: "start",
      start: role.start.map((o) => ({ items: o.items.map((id) => ref(String(id))), share: o.games / role.games })),
      tips: [],
      gold: null,
    };

  // Antes del primer ítem completo: lo que más se compra primero; si además contrarresta, con su motivo.
  const first = [...owned].some((id) => isCompleted(id, cat.items[id]))
    ? []
    : (role?.first ?? []).map((o) => String(o.items[0])).filter((id) => !owned.has(id) && cat.items[id]);
  if (role && first.length) {
    const tips = first.slice(0, MAX_TIPS).map((id): Tip => {
      const hit = scored.find((x) => x.id === id);
      const share = role.first.find((o) => String(o.items[0]) === id)!.games / role.games;
      return { ...ref(id), share, ...(hit && { reason: reason(id, hit.best) }) };
    });
    return { title: "first", start: [], tips, gold: gold(tips) };
  }

  const tips = scored.slice(0, MAX_TIPS).map(({ id, best }): Tip => ({ ...ref(id), reason: reason(id, best) }));
  return { title: "counter", start: [], tips, gold: gold(tips) };
}
