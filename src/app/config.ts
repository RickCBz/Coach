import { invoke } from "@tauri-apps/api/core";
/** Qué pesa más al recomendar campeón de tu pool (lo aplica el motor, en Rust). */
export type Priority = "balanced" | "counter" | "synergy" | "comfort";

/** Igual que Config en lib.rs. */
export interface Config {
  lang: string;
  opacity: number;
  panel: [number, number] | null;
  /** Campeones por línea (top, jungle, middle, bottom, utility, any), el primero es el principal. */
  pool: Record<string, number[]>;
  /** Qué pesa más al recomendar campeón en la selección e ítems en la partida. */
  priority: Priority;
}

export const getConfig = () => invoke<Config>("get_config");
export const saveConfig = (cfg: Config) => invoke("set_config", { cfg });
