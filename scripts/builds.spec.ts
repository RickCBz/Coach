import { describe, expect, it } from "vitest";
import { aggregate, keepPatches, together, matchups, picksFromMatch, type Picks } from "./builds.ts";
import items from "../src-tauri/fixtures/item.json";

const buy = (participantId: number, itemId: number, timestamp: number) => ({ type: "ITEM_PURCHASED", participantId, itemId, timestamp });
const match = {
  info: {
    gameVersion: "16.24.1.123",
    participants: [
      { participantId: 1, championName: "Belveth", teamPosition: "JUNGLE", win: true },
      { participantId: 2, championName: "Lux", teamPosition: "MIDDLE", win: false },
    ],
  },
};
const timeline = {
  info: {
    frames: [
      { events: [buy(1, 1101, 5000), buy(1, 2003, 5000), buy(1, 3340, 6000), { type: "ITEM_UNDO", participantId: 1, beforeId: 2003, afterId: 0, timestamp: 7000 }, buy(2, 1056, 3000)] },
      { events: [buy(1, 1001, 600000), buy(1, 3006, 601000), buy(1, 3153, 900000), buy(1, 6672, 901000)] },
    ],
  },
};
const byChamp = Object.fromEntries(picksFromMatch(match, timeline, items.data as any).map((p) => [p.champ, p]));
const pick = (first: number, win: boolean): Picks => ({ champ: "Belveth", role: "JUNGLE", win, start: [1101], first, boots: 3006, items: [first], vs: null });

describe("picksFromMatch", () => {
  it("inicio sin trinkets ni compras deshechas", () => expect(byChamp["Belveth"].start).toEqual([1101]));
  it("primer ítem completo, botas de nivel 2 y todos los ítems completos", () => {
    expect(byChamp["Belveth"].first).toBe(3153);
    expect(byChamp["Belveth"].boots).toBe(3006);
    expect(byChamp["Belveth"].items).toEqual([3153, 6672]);
    expect(byChamp["Belveth"].win).toBe(true);
    expect(byChamp["Lux"].first).toBeNull();
    expect(byChamp["Lux"].start).toEqual([1056]);
  });
});

describe("aggregate", () => {
  it("agrega por rol y en ALL, ordenado por partidas", () => {
    const b = aggregate([pick(6672, true), pick(6672, false), pick(3153, false)], "16.24", 1);
    expect(b.patch).toBe("16.24");
    expect(b.champs["Belveth"]["JUNGLE"].first[0]).toEqual({ items: [6672], games: 2, wins: 1 });
    expect(b.champs["Belveth"]["JUNGLE"].start[0]).toEqual({ items: [1101], games: 3, wins: 1 });
    expect(b.champs["Belveth"]["ALL"].games).toBe(3);
    expect(b.champs["Belveth"]["ALL"].items.map((o) => o.items[0])).toEqual([6672, 3153]);
  });
  it("descarta roles con menos partidas que el mínimo", () => {
    const b = aggregate([{ champ: "Lux", role: "MIDDLE", win: true, start: [1056], first: 6655, boots: 3020, items: [6655], vs: null }], "16.24", 20);
    expect(b.champs["Lux"]?.["MIDDLE"]).toBeUndefined();
  });
});

describe("together", () => {
  const p = (champ: string, items: number[]): Picks => ({ champ, role: "TOP", win: true, start: [], first: null, boots: null, items, vs: null });
  const many = (n: number, champ: string, items: number[]) => Array.from({ length: n }, () => p(champ, items));
  const classes = { yorick: "Fighter", pantheon: "Fighter", zed: "Assassin" };

  it("cuenta jugadores e ítems por clase; un campeón que Data Dragon no trae no entra", () => {
    const t = together([p("Yorick", [6699, 6694]), p("Pantheon", [6699]), p("Zed", [6699]), p("Nuevo", [6699])], classes);
    expect(Object.keys(t)).toEqual(["Fighter", "Assassin"]);
    expect([t["Fighter"].games, t["Fighter"].items]).toEqual([2, { 6699: 2, 6694: 1 }]);
  });

  it("dos ítems que el mismo campeón arma por separado chocan; los que arma a la vez van juntos", () => {
    const t = together([...many(20, "Yorick", [6699, 3814]), ...many(20, "Yorick", [3078])], classes)["Fighter"].lift;
    // Por azar serían 10 de 40 juntos: (0 + 2) / (10 + 2) y (20 + 2) / (10 + 2), igual en la clase que en el campeón.
    expect(t["3078-6699"]).toBe(0.17);
    expect(t["3814-6699"]).toBe(1.83);
  });

  it("si son de campeones distintos, chocan menos: nadie los arma por separado", () => {
    const t = together([...many(20, "Yorick", [6699]), ...many(20, "Pantheon", [3078])], classes)["Fighter"].lift;
    expect(t["3078-6699"]).toBe(0.41); // raíz de 2/12 por 1
  });
});

describe("enfrentamientos", () => {
  const p = (participantId: number, championName: string, teamPosition: string, teamId: number, win: boolean) => ({ participantId, championName, teamPosition, teamId, win });
  const duel = {
    info: {
      gameVersion: "16.24.1.123",
      participants: [p(1, "Katarina", "MIDDLE", 100, true), p(2, "Veigar", "MIDDLE", 200, false), p(3, "Belveth", "JUNGLE", 100, true), p(4, "Lux", "", 200, false)],
    },
  };
  const vs = Object.fromEntries(picksFromMatch(duel, { info: { frames: [] } }, items.data as any).map((x) => [x.champ, x.vs]));

  it("el rival de línea es el del mismo rol en el otro equipo", () => {
    expect(vs["Katarina"]).toBe("Veigar");
    expect(vs["Veigar"]).toBe("Katarina");
    // Sin rival con su rol (Lux sin posición), no hay enfrentamiento.
    expect(vs["Belveth"]).toBeNull();
    expect(vs["Lux"]).toBeNull();
  });

  it("cuenta partidas y victorias por rol, campeón y rival", () => {
    const k = (win: boolean): Picks => ({ champ: "Katarina", role: "MIDDLE", win, start: [], first: null, boots: null, items: [], vs: "Veigar" });
    expect(matchups([k(true), k(false)])["MIDDLE"]["Katarina"]["Veigar"]).toEqual([2, 1]);
  });

  it("guarda los 3 parches más nuevos, ordenados por número", () => {
    const m = { MIDDLE: { Katarina: { Veigar: [1, 1] as [number, number] } } };
    let file = { patches: {} as Record<string, typeof m> };
    for (const v of ["16.9", "16.21", "16.10", "16.22"]) file = keepPatches(file, v, m);
    expect(Object.keys(file.patches).sort()).toEqual(["16.10", "16.21", "16.22"]);
  });
});
