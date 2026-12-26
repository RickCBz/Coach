// Criterios de ítems del script de estadísticas: los mismos que usa el motor en Rust (src-tauri/src/coach.rs).

export interface DdItem {
  name: string;
  image: { full: string };
  gold: { total: number; purchasable: boolean };
  tags: string[];
  maps: Record<string, boolean>;
  stats: Record<string, number>;
  from?: string[];
  into?: string[];
  requiredChampion?: string;
  requiredAlly?: string;
}

export const isBoots = (it: DdItem | undefined) => !!it?.tags.includes("Boots");

/** Botas de nivel 2: se hacen de las botas básicas. */
export const isTier2Boots = (it: DdItem | undefined) => isBoots(it) && !!it!.from?.includes("1001");

/** Ítem completo de la Grieta: comprable, no se mejora en otro y cuesta como un legendario. */
export function isCompleted(id: string, it: DdItem | undefined): boolean {
  if (!it || Number(id) >= 10000 || !it.maps["11"] || !it.gold.purchasable) return false;
  if (it.requiredChampion || it.requiredAlly || isBoots(it)) return false;
  if (it.tags.includes("Consumable") || it.tags.includes("Trinket")) return false;
  return !it.into?.length && it.gold.total >= 2000;
}

export interface BuildOption {
  items: number[];
  games: number;
  wins: number;
}
export interface RoleBuild {
  games: number;
  start: BuildOption[];
  first: BuildOption[];
  boots: BuildOption[];
  /** Ítems completos que arma el campeón, por cuántas partidas los compró. */
  items: BuildOption[];
}
/** champs: clave = id de Data Dragon; rol = TOP | JUNGLE | MIDDLE | BOTTOM | UTILITY | ALL. */
export interface Builds {
  patch: string;
  champs: Record<string, Record<string, RoleBuild>>;
}

/** Los jugadores de una clase: cuántos son, cuántos armaron cada ítem completo y qué ítems van juntos. */
export interface Together {
  games: number;
  items: Record<string, number>;
  /** Par («menor-mayor») → cuánto más se arman juntos que por azar: 1 da igual, 0.2 casi nunca. Sin par, 1. */
  lift: Record<string, number>;
}

/** Rol de Match-V5 → campeón → rival de línea → [partidas, victorias]. */
export type Matchups = Record<string, Record<string, Record<string, [number, number]>>>;
