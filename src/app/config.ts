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
  /** Escribe la recomendación de la selección para que Listo la pueda seguir. */
  share_listo: boolean;
  /** Qué pesa más al recomendar en la selección. */
  priority: Priority;
}

export const getConfig = () => invoke<Config>("get_config");
export const saveConfig = (cfg: Config) => invoke("set_config", { cfg });
