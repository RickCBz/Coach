import { describe, expect, it } from "vitest";
import { moved } from "./order";

describe("moved", () => {
  const top = ["Akali", "Warwick", "Renekton"];

  it("sube el 3 al primer lugar y los demás conservan su orden", () => {
    expect(moved(top, 2, 0)).toEqual(["Renekton", "Akali", "Warwick"]);
  });

  it("baja el principal un lugar", () => {
    expect(moved(top, 0, 1)).toEqual(["Warwick", "Akali", "Renekton"]);
  });

  it("soltarlo en una casilla vacía lo deja al final", () => {
    expect(moved(top, 0, 9)).toEqual(["Warwick", "Renekton", "Akali"]);
  });

  it("fuera de la lista o en su mismo lugar no cambia nada", () => {
    expect(moved(top, 0, -1)).toBe(top);
    expect(moved(top, 2, 3)).toBe(top);
    expect(moved(top, 1, 1)).toBe(top);
  });
});
