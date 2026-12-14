import { Component, computed, effect, ElementRef, OnDestroy, OnInit, signal, viewChild } from "@angular/core";
import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { check, Update } from "@tauri-apps/plugin-updater";
import { Config, getConfig, Priority, saveConfig } from "./config";
import { DDRAGON, loadCatalog } from "./ddragon";
import { LANGS, TEXTS } from "./i18n";
import { moved } from "./order";

interface UpdateState {
  state: "idle" | "checking" | "latest" | "available" | "downloading" | "error";
  version?: string;
  progress?: number;
}

/** Enlace de donación (Ko-fi), el mismo de Listo. */
const DONATE_URL = "https://ko-fi.com/rickcb";
/** Landing de Listo, la app hermana. */
const LISTO_URL = "https://rickcbz.github.io/Listo/";
/** Opacidad del panel de fábrica: la misma que Config::default en lib.rs. */
const DEFAULT_OPACITY = 0.5;
/** Campeones por línea en «Champion pool». */
const POOL_MAX = 10;

interface Champ {
  id: number;
  name: string;
  icon: string;
}

/** Sin tildes ni signos: «kaisa» encuentra a Kai'Sa y «nunu» a Nunu y Willump. */
const norm = (s: string) =>
  s.normalize("NFD").replace(/[̀-ͯ]/g, "").replace(/[^a-z0-9]/gi, "").toLowerCase();

@Component({
  selector: "app-home",
  templateUrl: "./home.component.html",
})
export class HomeComponent implements OnInit, OnDestroy {
  /** Mismo atajo que hotkey() en lib.rs. */
  readonly hotkey = "Ctrl+Shift+B";
  readonly year = new Date().getFullYear();
  readonly langs = LANGS;
  readonly roles = ["top", "jungle", "middle", "bottom", "utility", "any"];
  readonly priorities: Priority[] = ["balanced", "counter", "synergy", "comfort"];
  readonly slots = Array.from({ length: POOL_MAX }, (_, i) => i);
  inGame = signal(false);
  version = signal("");
  update = signal<UpdateState>({ state: "idle" });
  private pending?: Update;
  cfg = signal<Config>({ lang: "es", opacity: DEFAULT_OPACITY, panel: null, pool: {}, priority: "balanced" });
  resetting = signal(false);
  moving = signal(false);
  tab = signal<"pool" | "options">("pool");
  role = signal("middle");
  picking = signal(false);
  query = signal("");
  champs = signal<Champ[]>([]);
  champsError = signal(false);
  t = computed(() => (TEXTS[this.cfg().lang] ?? TEXTS["es"]).home);
  private ddragon = computed(() => (TEXTS[this.cfg().lang] ?? TEXTS["es"]).ddragon);
  private byId = computed(() => new Map(this.champs().map((c) => [c.id, c])));
  list = computed(() => this.cfg().pool[this.role()] ?? []);
  /** Primero los que empiezan con lo escrito ("vi" → Vi antes que Anivia), para que Enter acierte. */
  filtered = computed(() => {
    const q = norm(this.query());
    // Los que ya están en la línea se ven pero no se agregan: «ze» + Enter con Zed ya puesto no suma a Zeri.
    const hits = this.champs().filter((c) => norm(c.name).includes(q));
    const starts = (c: Champ) => norm(c.name).startsWith(q);
    return [...hits.filter(starts), ...hits.filter((c) => !starts(c))];
  });
  private search = viewChild<ElementRef<HTMLInputElement>>("search");
  /** Posición del campeón que se está arrastrando y de la casilla bajo el puntero. */
  dragging = signal<number | null>(null);
  over = signal<number | null>(null);
  importing = signal(false);
  confirming = signal(false);
  importFailed = signal(false);
  private unlisten: UnlistenFn[] = [];

  constructor() {
    effect(() => this.search()?.nativeElement.focus());
    effect(() => this.loadChamps(this.ddragon()));
  }

  async ngOnInit() {
    this.cfg.set(await getConfig());
    this.inGame.set(await invoke<boolean>("in_game"));
    this.unlisten = [
      await listen<boolean>("in_game", (e) => this.inGame.set(e.payload)),
      // L Coach llenó el pool vacío con la maestría de la cuenta.
      await listen("config", async () => {
        this.cfg.set(await getConfig());
        this.importFailed.set(false);
      }),
    ];
    getVersion().then((v) => this.version.set(v));
    this.checkUpdate(false);
  }

  /** Al abrir la ventana se busca en silencio; un fallo solo se muestra si lo pidió el usuario. */
  async checkUpdate(manual: boolean) {
    this.update.set({ state: "checking" });
    try {
      this.pending = (await check()) ?? undefined;
      this.update.set(this.pending ? { state: "available", version: this.pending.version } : { state: "latest" });
    } catch {
      this.update.set({ state: manual ? "error" : "idle" });
    }
  }

  /** Descarga e instala; en Windows el instalador cierra la app para reemplazarla. */
  async installUpdate() {
    const u = this.pending;
    if (!u) return;
    let total = 0;
    let done = 0;
    this.update.set({ state: "downloading", version: u.version });
    try {
      await u.downloadAndInstall((e) => {
        if (e.event === "Started") total = e.data.contentLength ?? 0;
        if (e.event === "Progress" && total) {
          done += e.data.chunkLength;
          this.update.set({ state: "downloading", version: u.version, progress: Math.round((done * 100) / total) });
        }
      });
    } catch {
      this.update.set({ state: "error" });
    }
  }

  ngOnDestroy() {
    this.unlisten.forEach((u) => u());
  }

  donate() {
    openUrl(DONATE_URL);
  }

  tryListo() {
    openUrl(LISTO_URL);
  }

  /** Cambia un ajuste; `save` en false solo lo muestra (mientras se arrastra la opacidad). */
  set(patch: Partial<Config>, save = true) {
    this.cfg.update((c) => ({ ...c, ...patch }));
    if (save) saveConfig(this.cfg());
  }

  private async loadChamps(locale: string) {
    try {
      const cat = await loadCatalog(locale);
      // Si se cambió de idioma mientras descargaba, manda la descarga más nueva.
      if (locale !== this.ddragon()) return;
      const list = Object.values(cat.champs).map((c) => ({
        id: Number(c.key),
        name: c.name,
        icon: `${DDRAGON}/cdn/${cat.version}/img/champion/${c.image.full}`,
      }));
      this.champs.set(list.sort((a, b) => a.name.localeCompare(b.name, locale.slice(0, 2))));
      this.champsError.set(false);
    } catch {
      this.champsError.set(true);
    }
  }

  champ(id: number | undefined) {
    return id === undefined ? undefined : this.byId().get(id);
  }

  selectTab(tab: "pool" | "options") {
    this.tab.set(tab);
    this.cancel();
  }

  selectRole(role: string) {
    this.role.set(role);
    this.cancel();
  }

  open() {
    this.query.set("");
    this.picking.set(true);
    this.search()?.nativeElement.focus();
  }

  cancel() {
    this.query.set("");
    this.picking.set(false);
    this.confirming.set(false);
  }

  choose(c: Champ | undefined) {
    if (!c || this.list().includes(c.id)) return;
    this.setList([...this.list(), c.id]);
    this.query.set("");
    // Con la línea llena se cierra el buscador; si no, queda abierto para seguir agregando.
    if (this.list().length >= POOL_MAX) this.picking.set(false);
    else this.search()?.nativeElement.focus();
  }

  remove(i: number) {
    this.setList(this.list().filter((_, j) => j !== i));
  }

  dragStart(e: DragEvent, i: number) {
    this.dragging.set(i);
    e.dataTransfer!.effectAllowed = "move";
    e.dataTransfer!.setData("text/plain", String(i));
  }

  dragOver(e: DragEvent, i: number) {
    // Solo se suelta un campeón del pool; un archivo o un texto de afuera no hace nada.
    if (this.dragging() === null) return;
    e.preventDefault();
    e.dataTransfer!.dropEffect = "move";
    this.over.set(i);
  }

  drop(i: number) {
    const from = this.dragging();
    if (from !== null) this.move(from, i);
    this.dragEnd();
  }

  dragEnd() {
    this.dragging.set(null);
    this.over.set(null);
  }

  /** Flechas del teclado: un lugar a la izquierda o a la derecha, y el foco lo sigue. */
  step(i: number, by: number) {
    if (this.move(i, i + by)) setTimeout(() => document.querySelector<HTMLElement>(`.pool [data-slot="${i + by}"]`)?.focus());
  }

  private move(from: number, to: number) {
    const list = moved(this.list(), from, to);
    const changed = list !== this.list();
    if (changed) this.setList(list);
    return changed;
  }

  /** «Traer mis campeones»: reemplaza el pool con la maestría de la cuenta abierta en el cliente. */
  async importPool(sure = false) {
    // El aviso de un intento anterior se borra al volver a intentar, también si antes pide confirmar.
    this.importFailed.set(false);
    if (!sure && Object.values(this.cfg().pool).some((l) => l.length)) return this.confirming.set(true);
    this.confirming.set(false);
    this.importing.set(true);
    this.importFailed.set(false);
    try {
      this.set({ pool: await invoke<Record<string, number[]>>("my_pool") });
    } catch {
      this.importFailed.set(true);
    } finally {
      this.importing.set(false);
    }
  }

  private setList(list: number[]) {
    this.set({ pool: { ...this.cfg().pool, [this.role()]: list.slice(0, POOL_MAX) } });
  }

  /** «Restablecer»: opacidad, posición del panel y prioridad de fábrica. El pool y el idioma no se tocan. */
  async resetOptions() {
    this.resetting.set(false);
    if (this.moving()) await this.toggleMove();
    this.set({ opacity: DEFAULT_OPACITY, panel: null, priority: "balanced" });
  }

  async toggleMove() {
    const on = !this.moving();
    await invoke("move_panel", { on });
    this.moving.set(on);
    // Al guardar, Rust escribió la posición nueva: se relee para no pisarla al cambiar otro ajuste.
    if (!on) this.cfg.set(await getConfig());
  }
}
