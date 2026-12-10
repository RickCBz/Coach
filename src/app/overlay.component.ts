import { Component, OnDestroy, OnInit, signal } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Advice, advise, Catalog, LiveGame, Reason, StartSet } from "./coach/coach";
import type { Builds, Matchups } from "./coach/items";
import { Config, getConfig } from "./config";
import { loadBuilds, loadCatalog, loadMatchups } from "./ddragon";
import { Draft, Priority, recommend, SelectData, Why } from "./draft/draft";
import { TEXTS } from "./i18n";

/** Lo que muestra el panel de ejemplo al moverlo. */
const SAMPLE = [
  { id: "3110", threat: "attackSpeed", champ: "Jinx", fed: true },
  { id: "3143", threat: "crit", champ: "Jinx", fed: true },
  { id: "3075", threat: "healing", champ: "Aatrox", fed: false },
] as const;

@Component({
  selector: "app-overlay",
  templateUrl: "./overlay.component.html",
})
export class OverlayComponent implements OnInit, OnDestroy {
  /** Ventana «mover»: el mismo panel con un ejemplo, para arrastrarlo adonde se quiera. */
  readonly moving = getCurrentWindow().label === "mover";
  /** Solo se repinta cuando cambia el consejo, no en cada lectura de la partida. */
  advice = signal<Advice | null>(null, { equal: (a, b) => JSON.stringify(a) === JSON.stringify(b) });
  /** En la selección de campeones, en lugar del consejo de ítems. */
  draft = signal<Draft | null>(null, { equal: (a, b) => JSON.stringify(a) === JSON.stringify(b) });
  noData = signal(false);
  opacity = signal(1);
  t = TEXTS["es"];
  private lang = "";
  private cat?: Catalog;
  private builds?: Builds;
  private matchups?: Matchups;
  private pool: Record<string, number[]> = {};
  private priority: Priority = "balanced";
  private last: LiveGame | null = null;
  private select: SelectData | null = null;
  /** Lo último mandado a Rust para Listo, para no repetirlo en cada cambio de la selección. */
  private sent = "";
  private unlisten: UnlistenFn[] = [];

  async ngOnInit() {
    const [cfg, builds, matchups] = await Promise.all([getConfig(), loadBuilds(), loadMatchups()]);
    this.builds = builds;
    this.matchups = matchups;
    await this.apply(cfg);
    this.unlisten.push(await listen<Config>("config", (e) => this.apply(e.payload)));
    if (this.moving) return;
    this.unlisten.push(
      await listen<LiveGame | null>("game", (e) => {
        this.last = e.payload;
        this.refresh();
      }),
      await listen<SelectData | null>("select", (e) => {
        this.select = e.payload;
        this.refresh();
      }),
    );
    // El panel se abre después de que empezó la selección: lo que ya pasó se pide.
    this.select = await invoke<SelectData | null>("get_select");
    this.refresh();
  }

  /** El motivo, en el idioma del panel. */
  reason(r: Reason): string {
    return r.mixed ? this.t.mixed(r.mixed.physical, r.mixed.magic) : this.t.reason[r.threat](r.fed ? this.t.fed(r.champ) : r.champ);
  }

  /** «Sortija de Doran + Poción de Vida ×2». */
  names(s: StartSet): string {
    const count = new Map<string, number>();
    for (const i of s.items) count.set(i.name, (count.get(i.name) ?? 0) + 1);
    return [...count].map(([name, n]) => (n > 1 ? `${name} ×${n}` : name)).join(" + ");
  }

  why(w: Why | null): string {
    const d = this.t.draft;
    const lang = this.lang as "es" | "en" | "pt";
    switch (w?.kind) {
      case "counter":
        return d.counter(w.enemy, w.text[lang] ?? w.text.es);
      case "stats":
        return d.stats(w.enemy, w.winrate, w.games);
      case "synergy":
        return w.text[lang] ?? w.text.es;
      case "balance":
        return d.balance(w.need);
      case "threat":
        return d.threat(w.mine, w.text ? (w.text[lang] ?? w.text.es) : null);
      case "popular":
        return d.popular;
      case "main":
        return d.main;
      default:
        return "";
    }
  }

  ngOnDestroy() {
    this.unlisten.forEach((u) => u());
  }

  drag() {
    if (this.moving) getCurrentWindow().startDragging();
  }

  private async apply(cfg: Config) {
    this.opacity.set(cfg.opacity);
    this.pool = cfg.pool ?? {};
    this.priority = cfg.priority ?? "balanced";
    if (cfg.lang === this.lang && this.cat) return this.refresh();
    this.lang = cfg.lang;
    this.t = TEXTS[cfg.lang] ?? TEXTS["es"];
    try {
      this.cat = await loadCatalog(this.t.ddragon);
      this.noData.set(false);
    } catch {
      this.noData.set(true);
    }
    this.refresh();
  }

  private refresh() {
    const cat = this.cat;
    if (!cat) return this.advice.set(null);
    if (this.moving) {
      const ref = (id: string) => ({ id, name: cat.items[id]?.name ?? id, icon: `https://ddragon.leagueoflegends.com/cdn/${cat.version}/img/item/${id}.png` });
      return this.advice.set({
        title: "counter",
        start: [],
        tips: SAMPLE.map((s) => ({ ...ref(s.id), reason: { threat: s.threat, champ: s.champ, fed: s.fed } })),
        gold: null,
      });
    }
    if (this.select) {
      const d = recommend(this.select, this.pool, cat, this.builds, this.matchups, this.priority);
      this.draft.set(d);
      this.advice.set(null);
      this.share(d);
      return;
    }
    this.draft.set(null);
    this.sent = "";
    this.advice.set(this.last ? advise(this.last, cat, this.builds) : null);
  }

  /** Lo que Listo puede seguir: el primero de la lista, como pick o como ban según el turno. */
  private share(d: Draft | null) {
    const first = d?.options[0]?.id ?? null;
    const pick = { champion: d?.mode === "pick" ? first : null, ban: d?.mode === "ban" ? first : null, role: d?.role ?? "" };
    const key = JSON.stringify(pick);
    if (key === this.sent) return;
    this.sent = key;
    invoke("set_pick", pick);
  }
}
