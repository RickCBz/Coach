mod client;
mod coach;
mod ddragon;
mod draft;
#[cfg(test)]
mod golden;
mod live;
mod panel;
mod view;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    fs,
    collections::HashSet,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const GRAY: [u8; 3] = [120, 120, 128];
const GOLD: [u8; 3] = [255, 200, 87];
/// Panel sobre el juego (ancho y alto típico), en píxeles lógicos, y su separación del borde derecho.
const PANEL: (f64, f64) = (300.0, 240.0);
const MARGIN: f64 = 16.0;
/// Ventana «Abrir».
const HOME: (f64, f64) = (420.0, 640.0);

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// es, en o pt; vacío hasta el primer arranque, que toma el de Windows.
    pub lang: String,
    /// Del panel, de 0.3 a 1.
    pub opacity: f64,
    /// Esquina superior izquierda del panel en píxeles lógicos; sin guardar, va al borde derecho.
    pub panel: Option<[f64; 2]>,
    /// Campeones por línea (top, jungle, middle, bottom, utility, any), en orden de preferencia.
    pub pool: HashMap<String, Vec<i64>>,
    /// Qué pesa más al recomendar campeón (draft.rs) e ítems (coach.rs): balanced, counter, synergy o comfort.
    pub priority: String,
}

impl Default for Config {
    fn default() -> Self {
        Self { lang: "es".into(), opacity: 0.5, panel: None, pool: HashMap::new(), priority: "balanced".into() }
    }
}

#[derive(Default)]
struct Shared {
    in_game: AtomicBool,
    /// El jugador ocultó el panel con el atajo; se respeta en la siguiente partida.
    hidden: AtomicBool,
    /// El panel de ejemplo está abierto para arrastrarlo.
    moving: AtomicBool,
    /// En la selección de campeones, con un turno para elegir.
    selecting: AtomicBool,
    /// Lo último que mandó el cliente: {session, pickable}.
    select: Mutex<Option<draft::SelectData>>,
    /// La partida en curso, tal como la da el juego.
    game: Mutex<Option<coach::LiveGame>>,
    /// Catálogo de Data Dragon en el idioma del panel.
    data: Mutex<Data>,
    /// Íconos que se están bajando o que no se pudieron bajar en esta sesión.
    icons: Mutex<HashSet<String>>,
    /// La última tarjeta de la partida que cambió, para no cambiarla antes de HOLD.
    held: Mutex<Option<Held>>,
    /// Los ítems que sugirió el motor la última vez: se mantienen salvo que otro los supere con claridad.
    tips: Mutex<Vec<String>>,
    /// Lo que el panel recomienda ahora: (campeón, ban, línea).
    pick: Mutex<Option<(Option<i64>, Option<i64>, String)>>,
    cfg: Mutex<Config>,
}

#[derive(Default)]
struct Data {
    lang: String,
    cat: Option<Arc<coach::Catalog>>,
    loading: bool,
    /// Último intento fallido: sin internet se reintenta cada tanto, no en cada lectura de la partida.
    failed: Option<Instant>,
}

impl Shared {
    fn cfg(&self) -> Config {
        self.cfg.lock().unwrap().clone()
    }

    /// El panel existe en partida y en la selección de campeones.
    fn panel_wanted(&self) -> bool {
        self.in_game.load(Ordering::Relaxed) || self.selecting.load(Ordering::Relaxed)
    }
}

/// Textos de Rust en es, en y pt. Una clave desconocida da "".
const TEXTS: &[(&str, [&str; 3])] = &[
    ("open", ["Abrir", "Open", "Abrir"]),
    ("toggle", ["Mostrar u ocultar panel", "Show or hide panel", "Mostrar ou ocultar painel"]),
    ("quit", ["Salir", "Quit", "Sair"]),
    ("in_game", ["Coach (En partida)", "Coach (In game)", "Coach (Em partida)"]),
    ("waiting", ["Coach (Esperando partida)", "Coach (Waiting for a game)", "Coach (Aguardando partida)"]),
];

fn t(lang: &str, key: &str) -> &'static str {
    let i = match lang {
        "en" => 1,
        "pt" => 2,
        _ => 0,
    };
    TEXTS.iter().find(|(k, _)| *k == key).map_or("", |(_, v)| v[i])
}

/// La app se llamaba L Coach: lo que guardó en `pe.lcoach.app` pasa a la carpeta nueva, sin pisar nada.
/// Se mueve cosa por cosa: lo que Windows todavía tenga abierto se queda y pasa en el próximo inicio.
fn adopt(new: &Path) {
    let old = new.with_file_name("pe.lcoach.app");
    let Ok(entries) = fs::read_dir(&old) else { return };
    let _ = fs::create_dir_all(new);
    for e in entries.flatten() {
        let to = new.join(e.file_name());
        if !to.exists() {
            let _ = fs::rename(e.path(), to);
        }
    }
    // Solo se borra si quedó vacía.
    let _ = fs::remove_dir(old);
}

fn config_path(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join("config.json"))
}

fn load_config(app: &AppHandle) -> Config {
    config_path(app)
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_config(app: &AppHandle, cfg: &Config) -> Result<(), String> {
    let path = config_path(app).ok_or("sin carpeta de configuración")?;
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(&path, serde_json::to_string_pretty(cfg).unwrap()).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_config(state: State<Shared>) -> Config {
    state.cfg()
}

#[tauri::command]
fn set_config(app: AppHandle, state: State<Shared>, mut cfg: Config) -> Result<(), String> {
    cfg.opacity = cfg.opacity.clamp(0.3, 1.0);
    save_config(&app, &cfg)?;
    let old = std::mem::replace(&mut *state.cfg.lock().unwrap(), cfg.clone());
    if old.lang != cfg.lang {
        refresh_tray(&app);
    }
    if old.priority != cfg.priority {
        // En plena partida, el enfoque nuevo se ve al momento: ni espera HOLD ni mantiene los ítems del anterior.
        *state.held.lock().unwrap() = None;
        state.tips.lock().unwrap().clear();
    }
    refresh(&app);
    Ok(())
}

/// «Traer mis campeones»: el pool armado con la maestría de la cuenta abierta en el cliente. No lo guarda.
#[tauri::command]
async fn my_pool(app: AppHandle) -> Result<HashMap<String, Vec<i64>>, String> {
    let mastery = client::mastery().await.ok_or("sin cliente")?;
    let cat = ensure_catalog(&app).ok_or("sin catálogo")?;
    Ok(draft::pool_from_mastery(&mastery, &cat, ddragon::builds()))
}

/// Con el pool vacío, lo llena con la maestría de la cuenta y avisa a la ventana. Devuelve si ya no hace falta
/// volver a intentarlo: el pool tiene algo o ya se llenó (aunque la cuenta no tenga maestría).
pub async fn fill_empty_pool(app: &AppHandle) -> bool {
    let empty = |c: &Config| c.pool.values().all(Vec::is_empty);
    if !empty(&app.state::<Shared>().cfg()) {
        return true;
    }
    let Ok(pool) = my_pool(app.clone()).await else { return false };
    let st = app.state::<Shared>();
    let mut cfg = st.cfg();
    // Si mientras tanto el jugador armó su pool, se respeta.
    if empty(&cfg) {
        cfg.pool = pool;
        if save_config(app, &cfg).is_ok() {
            *st.cfg.lock().unwrap() = cfg;
            let _ = app.emit("config", ());
        }
    }
    true
}

/// Encendido: muestra un panel de ejemplo que se puede arrastrar. Apagado: guarda dónde quedó y vuelve al normal.
#[tauri::command]
fn move_panel(app: AppHandle, state: State<Shared>, on: bool) -> Result<(), String> {
    if !on && state.moving.load(Ordering::Relaxed) {
        if let Some((x, y)) = panel::origin() {
            let scale = scale_at(&panel::screens(), x as f64, y as f64, true);
            let mut cfg = state.cfg();
            cfg.panel = Some([x as f64 / scale, y as f64 / scale]);
            save_config(&app, &cfg)?;
            *state.cfg.lock().unwrap() = cfg;
        }
    }
    state.moving.store(on, Ordering::Relaxed);
    refresh(&app);
    Ok(())
}

pub fn set_selecting(app: &AppHandle, data: Option<Value>) {
    let st = app.state::<Shared>();
    let on = data.is_some();
    let was = st.selecting.swap(on, Ordering::Relaxed);
    *st.select.lock().unwrap() = data.and_then(|d| serde_json::from_value(d).ok());
    if !on && was {
        *st.pick.lock().unwrap() = None;
        remove_pick(app);
    }
    refresh(app);
}

/// La partida en curso (None al terminar); llega cada pocos segundos.
pub fn set_game(app: &AppHandle, game: Option<&Value>) {
    {
        let st = app.state::<Shared>();
        let mut cur = st.game.lock().unwrap();
        let mut next = game.and_then(|g| coach::LiveGame::deserialize(g).ok());
        if let Some(g) = &mut next {
            coach::follow(cur.as_ref(), g);
        }
        *cur = next;
    }
    refresh(app);
}

/// Lo que el panel recomienda, para Listo: el primero de la lista, como pick o como ban según el turno.
/// Sin nada que recomendar se borra.
fn share_pick(app: &AppHandle, d: Option<&draft::Draft>) {
    let st = app.state::<Shared>();
    let first = d.and_then(|d| d.options.first()).map(|o| o.id);
    let (champion, ban) = match d.map(|d| d.mode) {
        Some("pick") => (first, None),
        Some("ban") => (None, first),
        _ => (None, None),
    };
    let some = st.selecting.load(Ordering::Relaxed) && (champion.is_some() || ban.is_some());
    let pick = some.then(|| (champion, ban, d.map_or(String::new(), |d| d.role.clone())));
    let mut cur = st.pick.lock().unwrap();
    if *cur == pick {
        return;
    }
    *cur = pick;
    drop(cur);
    write_pick(app);
}

fn pick_path(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_local_data_dir().ok()?.join("pick.json"))
}

/// Contrato con Listo (ver README): {"champion", "ban", "role", "at"}; `at` en milisegundos.
fn pick_json(champion: Option<i64>, ban: Option<i64>, role: &str, at: u64) -> String {
    json!({ "champion": champion, "ban": ban, "role": role, "at": at }).to_string()
}

/// Se reescribe cada segundo de la selección para que `at` diga que Coach sigue ahí.
pub fn write_pick(app: &AppHandle) {
    let st = app.state::<Shared>();
    let pick = st.pick.lock().unwrap().clone();
    let (Some((champion, ban, role)), Some(path)) = (pick, pick_path(app)) else {
        return remove_pick(app);
    };
    let at = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    let _ = fs::create_dir_all(path.parent().unwrap());
    let _ = fs::write(path, pick_json(champion, ban, &role, at));
}

fn remove_pick(app: &AppHandle) {
    if let Some(p) = pick_path(app) {
        let _ = fs::remove_file(p);
    }
}

/// La posición guardada vale si su esquina cae en alguna pantalla [x, y, ancho, alto, …]; si no, la de siempre.
fn panel_position<const N: usize>(saved: Option<[f64; 2]>, screens: &[[f64; N]], default: [f64; 2]) -> [f64; 2] {
    match saved {
        Some([x, y]) if screens.iter().any(|s| x >= s[0] && x < s[0] + s[2] && y >= s[1] && y < s[1] + s[3]) => [x, y],
        _ => default,
    }
}

fn refresh_tray(app: &AppHandle) {
    let lang = app.state::<Shared>().cfg().lang;
    if let Some(tray) = app.tray_by_id("main") {
        if let Ok(menu) = tray_menu(app, &lang) {
            let _ = tray.set_menu(Some(menu));
        }
        let on = app.state::<Shared>().in_game.load(Ordering::Relaxed);
        let _ = tray.set_tooltip(Some(t(&lang, if on { "in_game" } else { "waiting" })));
    }
}

fn tray_menu<R: tauri::Runtime, M: Manager<R>>(app: &M, lang: &str) -> tauri::Result<Menu<R>> {
    let item = |id: &str| MenuItem::with_id(app, id, t(lang, id), true, None::<&str>);
    Menu::with_items(app, &[&item("open")?, &item("toggle")?, &item("quit")?])
}

/// Muestra u oculta el panel. Es el mismo texto que `hotkey` en home.component.ts.
fn hotkey() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyB)
}

#[tauri::command]
fn in_game(state: State<Shared>) -> bool {
    state.in_game.load(Ordering::Relaxed)
}

pub fn set_in_game(app: &AppHandle, on: bool) {
    app.state::<Shared>().in_game.store(on, Ordering::Relaxed);
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_icon(Some(mark(if on { GOLD } else { GRAY })));
    }
    refresh_tray(app);
    let _ = app.emit("in_game", on);
    refresh(app);
}

/// Escala de la pantalla donde cae el punto (lógico, o físico si `physical`); la de la principal si no cae en ninguna.
fn scale_at(screens: &[[f64; 5]], x: f64, y: f64, physical: bool) -> f64 {
    let k = |s: &[f64; 5]| if physical { s[4] } else { 1.0 };
    screens
        .iter()
        .find(|s| x >= s[0] * k(s) && x < (s[0] + s[2]) * k(s) && y >= s[1] * k(s) && y < (s[1] + s[3]) * k(s))
        .or(screens.first())
        .map_or(1.0, |s| s[4])
}

/// Borde derecho de la pantalla principal, un poco arriba de la mitad: ahí el HUD de LoL está libre (el minimapa queda abajo).
fn overlay_position(screens: &[[f64; 5]]) -> [f64; 2] {
    screens.first().map_or([0.0, 0.0], |s| [s[0] + s[2] - PANEL.0 - MARGIN, s[1] + s[3] * 0.4 - PANEL.1 / 2.0])
}

fn toggle_overlay(app: &AppHandle) {
    app.state::<Shared>().hidden.fetch_xor(true, Ordering::Relaxed);
    refresh(app);
}

fn ddragon_dir(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_local_data_dir().ok()?.join("ddragon"))
}

/// Baja el catálogo si falta o cambió el idioma. Sin internet reintenta como mucho una vez por minuto.
fn ensure_catalog(app: &AppHandle) -> Option<Arc<coach::Catalog>> {
    let st = app.state::<Shared>();
    let lang = st.cfg().lang;
    let mut data = st.data.lock().unwrap();
    let fresh = data.lang == lang && data.cat.is_some();
    let waiting = data.loading || data.failed.is_some_and(|t| data.lang == lang && t.elapsed() < Duration::from_secs(60));
    if !fresh && !waiting {
        data.loading = true;
        let (app, dir) = (app.clone(), ddragon_dir(app));
        tauri::async_runtime::spawn(async move {
            let cat = match dir {
                Some(dir) => ddragon::catalog(&dir, view::locale(&lang)).await,
                None => None,
            };
            {
                let st = app.state::<Shared>();
                let mut data = st.data.lock().unwrap();
                data.loading = false;
                data.failed = cat.is_none().then(Instant::now);
                data.lang = lang;
                if let Some(cat) = cat {
                    data.cat = Some(Arc::new(cat));
                }
            }
            refresh(&app);
        });
    }
    // Mientras baja el de otro idioma, sirve el que hay.
    data.cat.clone()
}

/// Lo mínimo que se queda una tarjeta de la partida, para alcanzar a leerla (el juego se lee cada 3 s).
const HOLD: Duration = Duration::from_secs(10);

struct Held {
    at: Instant,
    /// Mis ítems cuando se mostró.
    items: Vec<i64>,
    card: panel::Card,
}

/// La tarjeta de la partida cambia como mucho cada HOLD. El oro va al día si habla del mismo ítem que la
/// primera fila que se ve. Cambia al toque si compré o vendí algo (la de antes puede sugerir lo que ya tengo)
/// o si la línea de oro cambia de color (ya me alcanza para algo).
fn hold(held: &mut Option<Held>, card: panel::Card, items: Vec<i64>, now: Instant) -> panel::Card {
    if let Some(h) = held {
        if h.card == card {
            return card;
        }
        // Lo que vale solo ahora (tu rival está muerto) entra y se va al toque; que cambie el oro que falta, no.
        let urgent = |c: &panel::Card| {
            let now = c.sections.iter().find(|s| s.kind == panel::Kind::Now);
            now.map(|s| s.lines.concat().replace(|c: char| c.is_ascii_digit(), ""))
        };
        if h.items == items && h.card.tone == card.tone && urgent(&h.card) == urgent(&card) && now - h.at < HOLD {
            let mut shown = h.card.clone();
            if shown.rows.first().map(|r| &r.title) == card.rows.first().map(|r| &r.title) {
                shown.foot = card.foot;
            }
            return shown;
        }
    }
    *held = Some(Held { at: now, items, card: card.clone() });
    card
}

/// Rehace el panel con lo último de la partida o de la selección. El panel solo se repinta si cambió algo.
pub fn refresh(app: &AppHandle) {
    let st = app.state::<Shared>();
    let cfg = st.cfg();
    let moving = st.moving.load(Ordering::Relaxed);
    let cat = ensure_catalog(app);
    let select = st.select.lock().unwrap().clone();
    // La recomendación se calcula aunque el panel esté oculto: Listo la sigue leyendo de pick.json.
    let draft = match (&cat, select) {
        (Some(cat), Some(sel)) => draft::recommend(&sel, &cfg.pool, cat, ddragon::builds(), ddragon::matchups(), &cfg.priority),
        _ => None,
    };
    share_pick(app, draft.as_ref());
    let card = if moving {
        Some(view::sample(&cfg.lang, cat.as_deref()))
    } else if st.hidden.load(Ordering::Relaxed) || !st.panel_wanted() {
        None
    } else if let Some(cat) = &cat {
        if st.selecting.load(Ordering::Relaxed) {
            draft.map(|d| view::draft(&cfg.lang, &d))
        } else {
            let game = st.game.lock().unwrap().clone();
            let mut prev = st.tips.lock().unwrap();
            let Some(g) = game else {
                prev.clear(); // Partida nueva, ítems nuevos.
                return panel::hide();
            };
            let advice = coach::advise(&g, cat, ddragon::builds(), &prev, &cfg.priority);
            *prev = advice.as_ref().map_or(vec![], |a| a.tips.iter().map(|t| t.id.clone()).collect());
            let card = advice.and_then(|a| view::advice(&cfg.lang, &a));
            card.map(|card| hold(&mut st.held.lock().unwrap(), card, coach::my_items(&g), Instant::now()))
        }
    } else {
        let failed = st.data.lock().unwrap().failed.is_some();
        failed.then(|| view::no_data(&cfg.lang))
    };
    let Some(mut card) = card else { return panel::hide() };
    if let Some(dir) = ddragon_dir(app) {
        for icon in card.rows.iter_mut().flat_map(|r| r.icons.iter_mut()) {
            let Some(path) = ddragon::icon_path(&dir, icon) else {
                icon.clear();
                continue;
            };
            if path.is_file() {
                *icon = path.to_string_lossy().into_owned();
                continue;
            }
            if st.icons.lock().unwrap().insert(icon.clone()) {
                let (app, url) = (app.clone(), icon.clone());
                tauri::async_runtime::spawn(async move {
                    if ddragon::download(&url, &path).await {
                        app.state::<Shared>().icons.lock().unwrap().remove(&url);
                        refresh(&app);
                    }
                });
            }
            // Recuadro vacío hasta que baje: entonces la tarjeta cambia y el panel se repinta.
            icon.clear();
        }
    }
    let screens = panel::screens();
    let [x, y] = panel_position(cfg.panel, &screens, overlay_position(&screens));
    let scale = scale_at(&screens, x, y, false);
    panel::show(card, (x * scale).round() as i32, (y * scale).round() as i32, scale, cfg.opacity);
}

/// La ventana solo existe mientras está abierta: al cerrarla se libera WebView2.
fn open_home(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.set_focus();
        return;
    }
    // Sin el manejador de archivos soltados: en Windows se come el arrastrar del HTML (ordenar el pool).
    let built = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
        .disable_drag_drop_handler()
        .title("Coach")
        .inner_size(HOME.0, HOME.1)
        .resizable(false)
        .maximizable(false)
        .center()
        .build();
    if let Ok(w) = built {
        let _ = w.set_focus();
    }
}

/// Icono de bandeja: la marca de la app (app-icon.svg) en el color del estado, dibujada sin archivos.
fn mark(rgb: [u8; 3]) -> Image<'static> {
    const N: u32 = 32;
    // La flecha de app-icon.svg: la línea de tendencia y su punta.
    const ARROW: [((f32, f32), (f32, f32)); 5] = [
        ((9.5, 19.0), (14.0, 14.5)),
        ((14.0, 14.5), (17.5, 18.0)),
        ((17.5, 18.0), (22.5, 13.0)),
        ((18.5, 13.0), (22.5, 13.0)),
        ((22.5, 13.0), (22.5, 17.0)),
    ];
    let seg = |p: (f32, f32), a: (f32, f32), b: (f32, f32)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
    };
    let mut px = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let p = (x as f32 + 0.5, y as f32 + 0.5);
            // Cuadrado redondeado (lado 28, radio 9) con la flecha recortada (trazo 3.2).
            let q = ((p.0 - 16.0).abs() - 5.0, (p.1 - 16.0).abs() - 5.0);
            let rect = q.0.max(0.0).hypot(q.1.max(0.0)) + q.0.max(q.1).min(0.0) - 9.0;
            let arrow = ARROW.iter().map(|(a, b)| seg(p, *a, *b)).fold(f32::MAX, f32::min) - 1.6;
            let alpha = (0.5 - rect).clamp(0.0, 1.0) * (0.5 + arrow).clamp(0.0, 1.0);
            px.extend_from_slice(&[rgb[0], rgb[1], rgb[2], (alpha * 255.0) as u8]);
        }
    }
    Image::new_owned(px, N, N)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| open_home(app)))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, e| {
                    if e.state() == ShortcutState::Pressed {
                        toggle_overlay(app);
                    }
                })
                .build(),
        )
        .manage(Shared::default())
        .on_window_event(|w, e| {
            // Cerrar «Abrir» a mitad de mover guarda la posición y quita el ejemplo, como «Guardar posición».
            if w.label() == "main" && matches!(e, tauri::WindowEvent::Destroyed) {
                let _ = move_panel(w.app_handle().clone(), w.state::<Shared>(), false);
            }
        })
        .invoke_handler(tauri::generate_handler![in_game, get_config, set_config, move_panel, my_pool])
        .setup(|app| {
            for dir in [app.path().app_config_dir(), app.path().app_local_data_dir()].into_iter().flatten() {
                adopt(&dir);
            }
            let cfg = load_config(app.handle());
            let lang = cfg.lang.clone();
            *app.state::<Shared>().cfg.lock().unwrap() = cfg;
            TrayIconBuilder::with_id("main")
                .icon(mark(GRAY))
                .tooltip(t(&lang, "waiting"))
                .menu(&tray_menu(app, &lang)?)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "open" => open_home(app),
                    "toggle" => toggle_overlay(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        open_home(tray.app_handle());
                    }
                })
                .build(app)?;
            // Si otro programa ya usa el atajo, el panel se sigue manejando desde la bandeja.
            let _ = app.global_shortcut().register(hotkey());
            tauri::async_runtime::spawn(live::run(app.handle().clone()));
            tauri::async_runtime::spawn(client::run(app.handle().clone()));
            // El catálogo se baja de entrada para tenerlo listo al empezar la partida.
            ensure_catalog(app.handle());
            open_home(app.handle());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error al iniciar Coach")
        .run(|_, e| {
            // Cerrar la ventana no cierra la app; solo "Salir" (con código) la termina.
            if let RunEvent::ExitRequested { code: None, api, .. } = e {
                api.prevent_exit();
            }
        });
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_card_stays_long_enough_to_read_it() {
        use super::{hold, HOLD};
        use crate::panel::{Card, Row, Tone};
        use std::time::{Duration, Instant};
        let t0 = Instant::now();
        let s = Duration::from_secs;
        let card = |first: &str, why: &str, foot: &str, tone: Tone| Card {
            rows: vec![Row { title: first.into(), sub: Some(why.into()), ..Default::default() }],
            foot: Some(foot.into()),
            tone,
            ..Default::default()
        };
        let mut held = None;
        let a = card("Al Filo de la Cordura", "Daño mágico: Morgana", "Con tu oro (500)", Tone::Muted);
        assert_eq!(hold(&mut held, a.clone(), vec![1055], t0), a, "la primera se muestra al toque");
        // A los 3 s cambia el motivo y sube el oro: el motivo espera, el oro va al día porque es del mismo ítem.
        let b = card("Al Filo de la Cordura", "Daño mágico: Morgana, Vladimir", "Con tu oro (560)", Tone::Muted);
        assert_eq!(hold(&mut held, b.clone(), vec![1055], t0 + s(3)), Card { foot: b.foot.clone(), ..a.clone() });
        // Si la primera fila es otro ítem, sigue la de antes entera: el oro hablaría de un ítem que no se ve.
        let c = card("Jak'Sho, el Proteico", "Daño físico: Garen", "Con tu oro (620)", Tone::Muted);
        assert_eq!(hold(&mut held, c.clone(), vec![1055], t0 + s(6)), a);
        // Pasado HOLD desde que se mostró, entra la nueva.
        assert_eq!(hold(&mut held, c.clone(), vec![1055], t0 + HOLD), c);
        // Al alcanzarle para algo, cambia al toque.
        let d = card("Al Filo de la Cordura", "Daño mágico: Morgana", "Ya te alcanza", Tone::Ready);
        assert_eq!(hold(&mut held, d.clone(), vec![1055], t0 + HOLD + s(3)), d);
        // Si compró o vendió, también: lo de antes puede sugerir lo que ya tiene.
        let e = card("Jak'Sho, el Proteico", "Daño físico: Garen", "Con tu oro (100)", Tone::Muted);
        assert_eq!(hold(&mut held, e.clone(), vec![1055, 3091], t0 + HOLD + s(6)), e);
        // Lo que vale solo ahora entra y se va al toque.
        let stay = |gold: &str| Card { sections: vec![crate::panel::Section { kind: crate::panel::Kind::Now, lines: vec![format!("Viktor está muerto. Te faltan {gold}")], ..Default::default() }], ..e.clone() };
        let now = stay("90");
        assert_eq!(hold(&mut held, now.clone(), vec![1055, 3091], t0 + HOLD + s(7)), now);
        assert_eq!(hold(&mut held, stay("60"), vec![1055, 3091], t0 + HOLD + s(7)), now);
        assert_eq!(hold(&mut held, e.clone(), vec![1055, 3091], t0 + HOLD + s(8)), e);
    }

    #[test]
    fn tray_mark_has_body_arrow_and_corners() {
        let img = super::mark([1, 2, 3]);
        let alpha = |x: u32, y: u32| img.rgba()[((y * 32 + x) * 4 + 3) as usize];
        assert_eq!(alpha(0, 0), 0, "esquina transparente");
        assert_eq!(alpha(6, 26), 255, "cuerpo opaco");
        assert_eq!(alpha(13, 14), 0, "flecha recortada");
        assert_eq!(alpha(22, 13), 0, "punta recortada");
    }

    #[test]
    fn saved_panel_must_be_on_a_screen() {
        let screens = [[0.0, 0.0, 1920.0, 1080.0]];
        assert_eq!(super::panel_position(Some([100.0, 200.0]), &screens, [1600.0, 300.0]), [100.0, 200.0]);
        // Guardada en un segundo monitor que ya no está.
        assert_eq!(super::panel_position(Some([2500.0, 200.0]), &screens, [1600.0, 300.0]), [1600.0, 300.0]);
        assert_eq!(super::panel_position(None, &screens, [1600.0, 300.0]), [1600.0, 300.0]);
    }

    #[test]
    fn data_saved_as_l_coach_moves_to_the_new_folder() {
        use std::fs;
        let base = std::env::temp_dir().join(format!("coach-adopt-{}", std::process::id()));
        let (old, new) = (base.join("pe.lcoach.app"), base.join("pe.coach.app"));
        fs::create_dir_all(old.join("capturas")).unwrap();
        fs::write(old.join("capturas/1.json"), "{}").unwrap();
        fs::write(old.join("config.json"), "viejo").unwrap();
        super::adopt(&new);
        assert_eq!(fs::read_to_string(new.join("config.json")).unwrap(), "viejo");
        assert!(new.join("capturas/1.json").exists());
        assert!(!old.exists(), "la carpeta anterior no queda vacía");

        // Lo guardado con el nombre nuevo nunca se pisa, y lo anterior no se borra.
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("config.json"), "otro").unwrap();
        super::adopt(&new);
        assert_eq!(fs::read_to_string(new.join("config.json")).unwrap(), "viejo");
        assert_eq!(fs::read_to_string(old.join("config.json")).unwrap(), "otro");
        fs::remove_dir_all(&base).unwrap();

        super::adopt(&new);
        assert!(!new.exists(), "sin nada anterior, no crea nada");
    }

    #[test]
    fn pick_json_follows_the_contract() {
        let v: serde_json::Value = serde_json::from_str(&super::pick_json(Some(103), None, "middle", 42)).unwrap();
        assert_eq!(v, serde_json::json!({"champion": 103, "ban": null, "role": "middle", "at": 42}));
    }

    #[test]
    fn tray_texts_fall_back_to_spanish() {
        assert_eq!(super::t("pt", "quit"), "Sair");
        assert_eq!(super::t("fr", "quit"), "Salir");
    }

    #[test]
    fn config_defaults() {
        let c: super::Config = serde_json::from_str("{}").unwrap();
        assert_eq!((c.opacity, c.panel), (0.5, None));
        assert!(c.pool.is_empty());
        assert_eq!(c.priority, "balanced");
        assert_eq!(c.lang, "es");
        // Uno de antes, con la opción «Enviar a Listo» que ya no existe: se ignora.
        let c: super::Config = serde_json::from_str(r#"{"pool":{"middle":[103,55]},"share_listo":false}"#).unwrap();
        assert_eq!(c.pool["middle"], [103, 55]);
        let c: super::Config = serde_json::from_str(r#"{"opacity":0.5,"panel":[10.0,20.0]}"#).unwrap();
        assert_eq!((c.opacity, c.panel), (0.5, Some([10.0, 20.0])));
    }
}
