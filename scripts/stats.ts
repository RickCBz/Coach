// Estadísticas de builds del parche actual con la API oficial de Riot (Match-V5).
// Uso, una vez por parche: definir RIOT_API_KEY (clave de developer.riotgames.com) y correr `npm run stats`.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import type { DdItem } from "./items.ts";
import { aggregate, keepPatches, matchups, picksFromMatch, together, type Picks } from "./builds.ts";

const KEY = process.env["RIOT_API_KEY"];
if (!KEY) {
  console.error("Falta RIOT_API_KEY (clave de desarrollador de developer.riotgames.com)");
  process.exit(1);
}

const TARGET = 1500;
const GAP_MS = 1250; // la clave de desarrollador permite 100 pedidos cada 2 minutos por host
// Cada ruta regional tiene su propio límite: más rutas, más partidas por minuto.
const PLATFORMS: Record<string, string> = { kr: "asia", euw1: "europe", na1: "americas", la1: "americas", oc1: "sea", vn2: "sea" };
const OUT = new URL("../src-tauri/data/builds.json", import.meta.url);
const VS = new URL("../src-tauri/data/matchups.json", import.meta.url);
// Avance de la corrida, para retomarla si se corta: junta partidas por una hora o más.
const CACHE = new URL("../node_modules/.cache/coach-stats.json", import.meta.url);
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

class KeyError extends Error {}

async function request(host: string, path: string): Promise<any> {
  for (let tries = 0; tries < 6; tries++) {
    let r: Response;
    try {
      r = await fetch(`https://${host}${path}`, { headers: { "X-Riot-Token": KEY! } });
    } catch {
      // Corte de red momentáneo: sin esto, una sola caída terminaba la corrida entera.
      await sleep(5000);
      continue;
    }
    if (r.status === 401 || r.status === 403) throw new KeyError("La clave no es válida o ya venció (dura 24 horas).");
    if (r.status === 429) {
      await sleep((Number(r.headers.get("retry-after")) || 10) * 1000);
      continue;
    }
    if (r.status >= 500) {
      await sleep(5000);
      continue;
    }
    if (!r.ok) return null; // 404 de una partida borrada, por ejemplo: se salta
    return r.json();
  }
  return null;
}

// Una cola por host para respetar el límite de cada uno; los hosts corren en paralelo.
const queues = new Map<string, Promise<unknown>>();
function get(host: string, path: string): Promise<any> {
  const run = (queues.get(host) ?? Promise.resolve()).then(() => request(host, path));
  queues.set(host, run.then(() => sleep(GAP_MS), () => sleep(GAP_MS)));
  return run;
}

const dd = "https://ddragon.leagueoflegends.com";
const version: string = (await (await fetch(`${dd}/api/versions.json`)).json())[0];
const patch = version.split(".").slice(0, 2).join(".");
const items: Record<string, DdItem> = (await (await fetch(`${dd}/cdn/${version}/data/en_US/item.json`)).json()).data;
const champions: Record<string, { tags: string[] }> = (await (await fetch(`${dd}/cdn/${version}/data/en_US/champion.json`)).json()).data;
const classes = Object.fromEntries(Object.entries(champions).map(([id, c]) => [id.toLowerCase(), c.tags[0]]));
console.log(`Parche ${patch}: juntando hasta ${TARGET} partidas de Challenger y Grandmaster…`);

const prev = existsSync(CACHE) ? JSON.parse(readFileSync(CACHE, "utf8")) : null;
const resume = prev?.patch === patch;
const picks: Picks[] = resume ? prev.picks : [];
const seen = new Set<string>(resume ? prev.seen : []);
const done = new Set<string>(resume ? prev.done : []); // jugadores ya recorridos
let games: number = resume ? prev.games : 0;
if (resume) console.log(`Retomando: ${games} partidas ya juntadas`);
const save = () => {
  writeFileSync(OUT, JSON.stringify({ ...aggregate(picks, patch), together: together(picks, classes) }));
  mkdirSync(new URL(".", CACHE), { recursive: true });
  writeFileSync(CACHE, JSON.stringify({ patch, games, picks, seen: [...seen], done: [...done] }));
};

async function region(route: string, platforms: string[]) {
  const puuids: string[] = [];
  for (const pl of platforms)
    for (const tier of ["challengerleagues", "grandmasterleagues"]) {
      const league = await get(`${pl}.api.riotgames.com`, `/lol/league/v4/${tier}/by-queue/RANKED_SOLO_5x5`);
      puuids.push(...(league?.entries ?? []).map((e: any) => e.puuid).filter(Boolean));
    }
  const host = `${route}.api.riotgames.com`;
  for (const puuid of puuids) {
    if (games >= TARGET) return;
    if (done.has(puuid)) continue;
    const ids: string[] = (await get(host, `/lol/match/v5/matches/by-puuid/${puuid}/ids?queue=420&count=20`)) ?? [];
    for (const id of ids) {
      if (games >= TARGET) return;
      if (seen.has(id)) continue;
      seen.add(id);
      const match = await get(host, `/lol/match/v5/matches/${id}`);
      if (!match) continue;
      // Vienen de la más nueva a la más vieja: la primera del parche anterior cierra la lista de este jugador.
      if (!match.info.gameVersion?.startsWith(patch + ".")) break;
      // Sin rendiciones tempranas (las builds quedan a medias).
      if (match.info.gameDuration < 900) continue;
      const timeline = await get(host, `/lol/match/v5/matches/${id}/timeline`);
      if (!timeline) continue;
      picks.push(...picksFromMatch(match, timeline, items));
      if (++games % 50 === 0) {
        console.log(`${games} partidas`);
        save();
      }
    }
    done.add(puuid);
  }
}

const routes = new Map<string, string[]>();
for (const [pl, route] of Object.entries(PLATFORMS)) routes.set(route, [...(routes.get(route) ?? []), pl]);
try {
  await Promise.all([...routes].map(([route, pls]) => region(route, pls)));
} catch (e) {
  if (!(e instanceof KeyError)) throw e;
  console.error(e.message);
  if (!games) process.exit(1);
}
save();
const old = existsSync(VS) ? JSON.parse(readFileSync(VS, "utf8")) : { patches: {} };
writeFileSync(VS, JSON.stringify(keepPatches(old, patch, matchups(picks))));
const b = aggregate(picks, patch);
const roles = Object.values(b.champs).reduce((n, r) => n + Object.keys(r).length - 1, 0);
console.log(`Listo: ${games} partidas, ${Object.keys(b.champs).length} campeones con datos y ${roles} campeón-rol sobre el mínimo.`);
