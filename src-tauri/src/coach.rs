//! Consejo de ítems en partida. Solo usa lo que el juego muestra a todos: ítems, K/D/A y runas.
//! Funciones puras: la misma partida da siempre el mismo consejo.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

pub const DDRAGON: &str = "https://ddragon.leagueoflegends.com";

// --- Data Dragon (solo los campos que se usan) ---

#[derive(Deserialize, Clone, Default)]
pub struct DdImage {
    pub full: String,
}

#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub struct DdGold {
    /// Lo que cuesta la receta, sin los componentes.
    pub base: f64,
    pub total: f64,
    pub purchasable: bool,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct DdItem {
    pub name: String,
    pub image: DdImage,
    pub gold: DdGold,
    pub tags: Vec<String>,
    pub maps: HashMap<String, bool>,
    pub stats: HashMap<String, f64>,
    pub from: Option<Vec<String>>,
    pub into: Option<Vec<String>>,
    pub required_champion: Option<String>,
    pub required_ally: Option<String>,
}

impl DdItem {
    fn stat(&self, k: &str) -> f64 {
        self.stats.get(k).copied().unwrap_or(0.0)
    }
    fn has(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }
}

#[derive(Deserialize, Clone, Copy)]
pub struct DdInfo {
    pub attack: f64,
    pub magic: f64,
}

const NO_INFO: DdInfo = DdInfo { attack: 5.0, magic: 5.0 };

#[derive(Deserialize, Clone)]
pub struct DdChamp {
    pub id: String,
    /// Número del campeón: el mismo que usa el cliente de LoL.
    pub key: String,
    pub name: String,
    pub image: DdImage,
    /// Recurso traducido ("Maná", "Energía"…; vacío en algunos como Bel'Veth).
    #[serde(default)]
    pub partype: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub info: DdInfo,
}

impl DdChamp {
    fn tagged(&self, t: &str) -> bool {
        self.tags.iter().any(|x| x == t)
    }
}

pub struct Catalog {
    pub version: String,
    /// Por número: se recorren en el mismo orden que en JavaScript.
    pub items: BTreeMap<u64, DdItem>,
    /// En el orden de champion.json.
    pub champs: Vec<DdChamp>,
}

impl Catalog {
    /// `items` y `champs`: item.json y champion.json de Data Dragon tal cual.
    pub fn parse(version: &str, items: &str, champs: &str) -> serde_json::Result<Self> {
        #[derive(Deserialize)]
        struct Items {
            data: HashMap<String, DdItem>,
        }
        #[derive(Deserialize)]
        struct Champs {
            data: indexmap::IndexMap<String, DdChamp>,
        }
        let mut items: Items = serde_json::from_str(items)?;
        let champs: Champs = serde_json::from_str(champs)?;
        // Data Dragon no le pone la etiqueta de botas a todas las mejoradas (Grebas de Armacero): lo que se arma con
        // botas también es botas.
        let boots: Vec<String> = items.data.iter().filter(|(_, i)| i.has("Boots")).map(|(k, _)| k.clone()).collect();
        for it in items.data.values_mut() {
            if !it.has("Boots") && it.from.iter().flatten().any(|f| boots.contains(f)) {
                it.tags.push("Boots".into());
            }
        }
        Ok(Self {
            version: version.into(),
            items: items.data.into_iter().filter_map(|(k, v)| Some((k.parse().ok()?, v))).collect(),
            champs: champs.data.into_values().collect(),
        })
    }

    pub fn item(&self, id: &str) -> Option<&DdItem> {
        self.items.get(&id.parse().ok()?)
    }
}

// --- Estadísticas del parche (builds.json, las genera `npm run stats`) ---

#[derive(Deserialize, Clone)]
pub struct BuildOption {
    pub items: Vec<i64>,
    pub games: f64,
}

#[derive(Deserialize, Clone)]
#[serde(default)]
pub struct RoleBuild {
    pub games: f64,
    pub start: Vec<BuildOption>,
    pub first: Vec<BuildOption>,
    /// Ítems completos que arma el campeón, por cuántas partidas los compró.
    pub items: Vec<BuildOption>,
    /// Botas de nivel 2, por cuántas partidas las compró.
    pub boots: Vec<BuildOption>,
}

impl Default for RoleBuild {
    fn default() -> Self {
        Self { games: 0.0, start: vec![], first: vec![], items: vec![], boots: vec![] }
    }
}

/// champs: clave = id de Data Dragon; rol = TOP | JUNGLE | MIDDLE | BOTTOM | UTILITY | ALL.
#[derive(Deserialize, Clone)]
pub struct Builds {
    pub champs: HashMap<String, HashMap<String, RoleBuild>>,
}

fn first_id(o: &BuildOption) -> Option<String> {
    o.items.first().map(|n| n.to_string())
}

// --- La partida (Live Client Data) ---

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct LivePlayer {
    pub riot_id: Option<String>,
    /// El Riot ID sin la etiqueta: así nombran los eventos a quien mató.
    pub riot_id_game_name: Option<String>,
    pub summoner_name: Option<String>,
    pub champion_name: String,
    pub raw_champion_name: Option<String>,
    pub team: String,
    pub items: Vec<LiveItem>,
    pub scores: Scores,
    pub runes: Option<Runes>,
    /// TOP, JUNGLE, MIDDLE, BOTTOM, UTILITY; vacío en personalizadas.
    pub position: Option<String>,
}

#[derive(Deserialize, Clone, Default)]
pub struct LiveItem {
    #[serde(rename = "itemID")]
    pub item_id: i64,
}

#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub struct Scores {
    pub kills: f64,
    pub deaths: f64,
    pub assists: f64,
}

#[derive(Deserialize, Clone, Default)]
pub struct Runes {
    pub keystone: Option<Keystone>,
}

#[derive(Deserialize, Clone, Default)]
pub struct Keystone {
    pub id: i64,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ActivePlayer {
    pub riot_id: Option<String>,
    pub summoner_name: Option<String>,
    pub current_gold: f64,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GameData {
    pub map_number: Option<f64>,
    pub game_time: Option<f64>,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct LiveGame {
    pub active_player: Option<ActivePlayer>,
    pub all_players: Vec<LivePlayer>,
    pub game_data: Option<GameData>,
    pub events: Events,
}

/// Lo mismo que el registro de muertes del juego: asesinatos, dragones, torres…
#[derive(Deserialize, Clone, Default)]
pub struct Events {
    #[serde(rename = "Events", default)]
    pub list: Vec<Event>,
}

#[derive(Deserialize, Clone, Default)]
pub struct Event {
    #[serde(rename = "EventName", default)]
    pub name: String,
    #[serde(rename = "KillerName")]
    pub killer: Option<String>,
}

// --- Lo que sale ---

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Threat {
    Physical,
    Magic,
    AttackSpeed,
    Crit,
    Healing,
    Armor,
    Mr,
    Health,
    PhysicalBurst,
    MagicBurst,
    Squishy,
    /// Control de masas: aturdimientos, inmovilizaciones, lanzamientos.
    Cc,
}
use Threat::*;

const THREATS: [Threat; 12] = [Physical, Magic, AttackSpeed, Crit, Healing, Armor, Mr, Health, PhysicalBurst, MagicBurst, Squishy, Cc];
type Profile = [f64; 12];

/// Ítems con armadura y RM a la vez (Jak'Sho): quién pega con cada tipo de daño.
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Mixed {
    pub physical: Vec<String>,
    pub magic: Vec<String>,
}

/// Los enemigos que aportan la amenaza que contrarresta el ítem (hasta 3, el que más primero). La vista arma la frase.
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Reason {
    pub threat: Threat,
    pub champs: Vec<String>,
    /// Si es uno solo: lleva 3 asesinatos o más por encima de sus muertes.
    pub fed: bool,
    /// Si es uno solo: es mujer («está fedeada»). Data Dragon no lo dice; sale de FEMALE.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub female: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mixed: Option<Mixed>,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct ItemRef {
    pub id: String,
    pub name: String,
    pub icon: String,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Tip {
    pub id: String,
    pub name: String,
    pub icon: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<Reason>,
    /// En «primer ítem»: qué parte de las partidas lo compró primero (0 a 1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share: Option<f64>,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct StartSet {
    pub items: Vec<ItemRef>,
    pub share: f64,
}

/// Qué hacer con el oro de ahora para el primer consejo.
#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Gold {
    Ready { item: String, gold: f64 },
    Next { part: String, item: String, gold: f64 },
    Short { item: String, gold: f64, need: f64 },
}

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Title {
    Start,
    First,
    Counter,
}

/// Un jugador como se ve en el marcador: «Akali 17/3».
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Player {
    pub champ: String,
    pub team: String,
    pub kills: f64,
    pub deaths: f64,
}

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Objective {
    Dragon,
    Baron,
    Herald,
    Grubs,
    Tower,
    Inhibitor,
}

/// Por qué alguien es la win condition de su equipo.
#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Carry {
    /// Va por delante.
    Fed,
    /// Nadie va por delante, pero su campeón escala mejor.
    Scales,
    /// Ni eso: el que más poder lleva.
    Best,
}

/// Quién lleva la partida en cada equipo; siempre hay alguien en los dos.
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct WinCondition {
    /// Yo estoy entre los que la llevan en mi equipo.
    pub me: bool,
    /// Los demás de mi equipo que la llevan.
    pub allies: Vec<Player>,
    pub ours: Carry,
    pub enemy: Player,
    pub theirs: Carry,
    /// Lo que mató ese enemigo, del que más al que menos (hasta 2 tipos).
    pub objectives: Vec<(Objective, u32)>,
}

/// Avisos sobre lo que ya llevo, del más importante al menos. La vista arma la frase.
#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Note {
    /// Un ítem que mi campeón no arma: `need` es lo que le sirve ("ad", "ap" o "damage" si el ítem es de tanque).
    Unfit { item: String, champ: String, need: &'static str },
    /// Llevo curación y `count` enemigos tienen cortacuras.
    AntiHeal { count: u32 },
    /// Mis botas no encajan con el daño enemigo; `magic`: casi todo es mágico.
    Boots { have: String, better: String, magic: bool },
    NoBoots,
    /// Inventario lleno con un ítem inicial.
    Starter { item: String },
    ControlWard { item: String },
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Advice {
    pub title: Title,
    pub start: Vec<StartSet>,
    pub tips: Vec<Tip>,
    pub gold: Option<Gold>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub win: Option<WinCondition>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<Note>,
}

// --- Lo que los stats de Data Dragon no dicen de un ítem: contra qué sirve ---
// La armadura y la RM se calculan solas desde los stats; aquí va el resto. Revisar en cada parche:
// una prueba avisa si un id desaparece.

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Effect {
    AntiAttackSpeed,
    AntiCrit,
    AntiHeal,
    ArmorPen,
    MagicPen,
    MaxHealth,
    AntiBurst,
    Burst,
    /// Tenacidad o limpiar el control.
    AntiCc,
}
use Effect::*;

pub const RULES: &[(&str, &[Effect])] = &[
    ("3110", &[AntiAttackSpeed]), // Corazón de Hielo
    ("3047", &[AntiAttackSpeed]), // Punteras de Acero Revestidas: menos daño de ataques básicos
    ("3143", &[AntiCrit]),        // Presagio de Randuin
    ("3075", &[AntiHeal]),        // Cota de Espinas
    ("3033", &[AntiHeal, ArmorPen]), // Recordatorio Mortal
    ("6609", &[AntiHeal]),        // Sierraespada Quimpunk
    ("3165", &[AntiHeal]),        // Morellonomicón
    // Componentes que ya aplican Heridas Graves: cuentan como «ya lo tengo o se lo está armando».
    ("3123", &[AntiHeal]),  // El Llamado del Verdugo
    ("3076", &[AntiHeal]),  // Vesta Espinosa
    ("3916", &[AntiHeal]),  // Orbe del Olvido
    ("3036", &[ArmorPen]),  // Recuerdos de Lord Dominik
    ("6694", &[ArmorPen]),  // Rencor de Serylda
    ("3071", &[ArmorPen]),  // Cuchilla Oscura
    ("3135", &[MagicPen]),  // Báculo del Vacío
    ("3137", &[MagicPen]),  // Criptorretoño
    ("4645", &[MagicPen]),  // Lumbría
    ("6653", &[MaxHealth]), // El Tormento de Liandry
    ("3153", &[MaxHealth]), // Espada del Rey Arruinado
    ("3157", &[AntiBurst]), // Reloj de Arena de Zhonya
    ("3102", &[AntiBurst]), // Velo de la Banshee
    ("3026", &[AntiBurst]), // Ángel Guardián
    ("3156", &[AntiBurst]), // Fauces de Malmortius
    ("3053", &[AntiBurst]), // Guantelete de Sterak
    ("3814", &[AntiBurst]), // Filo de la Noche
    ("3089", &[Burst]),     // Sombrero Mortífero de Rabadon
    ("3031", &[Burst]),     // Filo del Infinito
    ("3142", &[Burst]),     // Espada Fantasma de Youmuu
    ("6697", &[Burst]),     // Arrogancia
    ("3111", &[AntiCc]),    // Botas de Mercurio: tenacidad
    ("3139", &[AntiCc]),    // Cimitarra Mercurial: limpia el control
    ("3091", &[AntiCc]),    // Al Filo de la Cordura: tenacidad
    ("3222", &[AntiCc]),    // Bendición de Mikael: limpia el control de un aliado
];

fn rules(id: &str) -> &'static [Effect] {
    RULES.iter().find(|(k, _)| *k == id).map_or(&[], |(_, e)| e)
}

/// Keystones que cambian la amenaza de quien las lleva.
const LETHAL_TEMPO: i64 = 8008;
pub const CONQUEROR: i64 = 8010;

/// Campeones que escalan mejor que el resto hacia el final de la partida (ids de Data Dragon en minúsculas).
const SCALERS: &[&str] = &[
    "anivia", "aphelios", "aurelionsol", "azir", "belveth", "cassiopeia", "fiora", "gangplank", "gwen", "jax", "jinx", "kaisa",
    "karthus", "kassadin", "kayle", "kindred", "kogmaw", "masteryi", "nasus", "ryze", "senna", "sivir", "smolder", "tristana",
    "twitch", "vayne", "veigar", "viktor", "vladimir", "yone", "zeri",
];

/// Campeonas (ids de Data Dragon en minúsculas): «está fedeada», «la matas». Data Dragon no dice el género.
pub const FEMALE: &[&str] = &[
    "ahri", "akali", "ambessa", "anivia", "annie", "ashe", "aurora", "belveth", "briar", "caitlyn", "camille", "cassiopeia",
    "diana", "elise", "evelynn", "fiora", "gwen", "illaoi", "irelia", "janna", "jinx", "kaisa", "kalista", "karma", "katarina",
    "kayle", "leblanc", "leona", "lillia", "lissandra", "lulu", "lux", "mel", "missfortune", "morgana", "nami", "neeko",
    "nidalee", "nilah", "orianna", "poppy", "qiyana", "quinn", "reksai", "rell", "renata", "riven", "samira", "sejuani", "senna",
    "seraphine", "shyvana", "sivir", "sona", "soraka", "syndra", "taliyah", "tristana", "vayne", "vex", "vi", "xayah", "yuumi",
    "yunara", "zeri", "zoe", "zyra",
];

/// Campeones con dos o más controles fuertes (aturdir, inmovilizar, lanzar por los aires); ids en minúsculas.
const HEAVY_CC: &[&str] = &[
    "alistar", "amumu", "annie", "ashe", "bard", "blitzcrank", "braum", "chogath", "fiddlesticks", "galio", "gragas", "jarvaniv",
    "kennen", "leona", "lillia", "lissandra", "lux", "malzahar", "maokai", "morgana", "nami", "nautilus", "neeko", "nunu",
    "ornn", "pantheon", "poppy", "rakan", "rammus", "rell", "renata", "sejuani", "seraphine", "sion", "skarner", "syndra",
    "taric", "thresh", "twistedfate", "veigar", "vi", "warwick", "xerath", "zac", "zyra",
];
/// Desde cuántos de esos el control cuenta («muchos»), y entonces la tenacidad se sugiere aunque mi campeón casi
/// nunca la arme.
const MANY_CC: usize = 3;

/// Campeones que se curan o curan mucho por su kit (ids de Data Dragon en minúsculas).
const HEALERS: &[&str] = &[
    "aatrox", "briar", "drmundo", "fiddlesticks", "illaoi", "maokai", "nami", "nasus", "sona", "soraka", "swain", "sylas",
    "vladimir", "warwick", "yuumi",
];

/// Grupos de la tienda: el juego no deja tener dos ítems del mismo grupo (wiki de LoL, «Item group», diciembre de
/// 2026). Un componente no bloquea lo que se arma con él: con Brillo se puede comprar la Fuerza de la Trinidad.
pub const GROUPS: &[&[u64]] = &[
    &[3057, 3877, 2510, 3508, 6662, 3100, 3078],       // Brillo, Fuerza de la Trinidad, Guantelete del Hijo del Hielo…
    &[3003, 3040, 3155, 6673, 3156, 2525, 3053],       // Salvavidas (con el Báculo del Arcángel y su forma transformada)
    &[3035, 3071, 3036, 3033, 6694, 3302],             // Último Suspiro, Cuchilla Oscura, Terminus…
    &[3077, 6698, 3074, 6631, 3748],                   // Tiamat y las hidras
    &[3070, 3003, 3004, 2526, 3119, 3040, 3042, 3121], // Carga de maná, con sus formas transformadas
    &[6660, 3068, 6664],                               // Ceniza de Bami, Égida de Fuego Solar, Resplandor Vacío
    &[4630, 8010, 3137, 3302, 3135],                   // Joya Maldita, Báculo del Vacío, Criptorretoño…
    &[3140, 3139],                                     // Fajín y Cimitarra Mercurial
    &[4632, 3102, 3814],                               // Barrera Esmeralda, Velo de la Banshee, Filo de la Noche
    &[2420, 2421, 3157],                               // Guardabrazos y Reloj de Arena de Zhonya
    &[3803, 6657],                                     // Catalizador de Eones y Vara de las Edades
    &[1082, 3041],                                     // El Sello de la Oscuridad y Robaalmas de Mejai
];

/// Si `id` se arma con `part`, a cualquier profundidad.
fn made_from(cat: &Catalog, id: &str, part: &str) -> bool {
    cat.item(id).and_then(|i| i.from.as_ref()).is_some_and(|f| f.iter().any(|c| c == part || made_from(cat, c, part)))
}

/// Si la tienda no me deja comprar `id`: ya tengo otro de su grupo y no es uno de sus componentes.
fn blocked(cat: &Catalog, owned: &HashSet<String>, id: &str) -> bool {
    GROUPS.iter().any(|g| {
        g.iter().any(|x| x.to_string() == id)
            && g.iter().map(|x| x.to_string()).any(|o| o != id && owned.contains(&o) && !made_from(cat, id, &o))
    })
}

fn effect_threat(e: Effect) -> Threat {
    match e {
        AntiAttackSpeed => AttackSpeed,
        AntiCrit => Crit,
        AntiHeal => Healing,
        ArmorPen => Armor,
        MagicPen => Mr,
        MaxHealth => Health,
        AntiCc => Cc,
        _ => Squishy, // Burst; AntiBurst se reparte aparte
    }
}

/// El burst pesa más porque matar rápido al carry fedeado decide peleas.
fn effect_value(e: Effect) -> f64 {
    if e == Burst { 1.5 } else { 1.0 }
}

// --- Criterios de ítems (los mismos que scripts/builds.ts) ---

pub fn is_boots(it: Option<&DdItem>) -> bool {
    it.is_some_and(|it| it.has("Boots"))
}

/// Botas de nivel 2: se hacen de las botas básicas.
pub fn is_tier2_boots(it: Option<&DdItem>) -> bool {
    is_boots(it) && it.and_then(|i| i.from.as_ref()).is_some_and(|f| f.iter().any(|x| x == "1001"))
}

fn filled(s: &Option<String>) -> bool {
    s.as_deref().is_some_and(|s| !s.is_empty())
}

fn on_rift(it: &DdItem) -> bool {
    it.maps.get("11") == Some(&true)
}

/// Ítem completo de la Grieta: comprable, no se mejora en otro y cuesta como un legendario.
pub fn is_completed(id: &str, it: Option<&DdItem>) -> bool {
    let Some(it) = it else { return false };
    if id.parse::<f64>().map_or(true, |n| n >= 10000.0) || !on_rift(it) || !it.gold.purchasable {
        return false;
    }
    if filled(&it.required_champion) || filled(&it.required_ally) || it.has("Boots") {
        return false;
    }
    if it.has("Consumable") || it.has("Trinket") {
        return false;
    }
    it.into.as_ref().is_none_or(|v| v.is_empty()) && it.gold.total >= 2000.0
}

// --- Motor ---

const MAX_NOTES: usize = 2;
const STEELCAPS: &str = "3047";
const MERCURY: &str = "3111";
const CONTROL_WARD: &str = "2055";

/// Puntaje mínimo para mostrar un ítem; por debajo, la partida no pide nada especial.
const MIN_SCORE: f64 = 0.25;
const MAX_TIPS: usize = 3;
const MIN_GAMES: f64 = 20.0;
/// El inicio se muestra hasta el segundo 90.
const START_S: f64 = 90.0;
/// Por debajo de esto, el campeón no arma ese ítem (con datos del parche).
const MIN_BUILT: f64 = 0.02;
/// Un ítem que contrarresta solo con armadura o RM (Jak'Sho, Rukerno Kaénico) necesita que el campeón lo arme en 1 de
/// cada 10 partidas: si no, le quita el lugar a su daño. Los de efecto puntual (antisanación, tenacidad…) se arman solo
/// cuando hacen falta, y les basta MIN_BUILT.
const MIN_BUILT_STATS: f64 = 0.10;
/// Núcleo: lo que el campeón arma en la mitad o más de sus partidas en su rol (Yone, Filo del Infinito).
const CORE: f64 = 0.5;
/// Hasta el minuto 14 (caen las placas) se juega en línea: el rival de línea pesa la mitad de todo el equipo.
const LANE_S: f64 = 840.0;
const LANE_SHARE: f64 = 0.5;
/// Lo que ya se mostraba vale un 25 % más: el orden cambia solo si otro ítem lo supera con claridad.
const KEEP: f64 = 1.25;

/// Orden de mayor a menor que deja los empates como estaban (igual que `sort` de JavaScript).
pub fn desc(a: f64, b: f64) -> std::cmp::Ordering {
    b.partial_cmp(&a).unwrap_or(std::cmp::Ordering::Equal)
}

fn clamp(n: f64) -> f64 {
    n.max(0.0).min(1.0)
}

fn ids(p: &LivePlayer) -> Vec<String> {
    p.items.iter().map(|i| i.item_id.to_string()).collect()
}

struct Stats(HashMap<String, f64>);

impl Stats {
    fn of(item_ids: &[String], cat: &Catalog) -> Self {
        let mut s: HashMap<String, f64> = HashMap::new();
        for id in item_ids {
            for (k, v) in cat.item(id).map(|i| &i.stats).into_iter().flatten() {
                *s.entry(k.clone()).or_insert(0.0) += v;
            }
        }
        Self(s)
    }
    fn get(&self, k: &str) -> f64 {
        self.0.get(k).copied().unwrap_or(0.0)
    }
}

fn count_tag(item_ids: &[String], cat: &Catalog, tag: &str) -> f64 {
    item_ids.iter().filter(|id| cat.item(id).is_some_and(|i| i.has(tag))).count() as f64
}

/// El juego da el nombre interno en rawChampionName ("game_character_displayname_MissFortune").
fn champ_index(cat: &Catalog) -> HashMap<String, &DdChamp> {
    let mut by_key = HashMap::new();
    for c in &cat.champs {
        by_key.insert(c.id.to_lowercase(), c);
        by_key.insert(c.name.to_lowercase(), c);
    }
    by_key
}

fn champ_of<'a>(index: &HashMap<String, &'a DdChamp>, p: &LivePlayer) -> Option<&'a DdChamp> {
    let raw = p.raw_champion_name.as_deref().unwrap_or("").replacen("game_character_displayname_", "", 1);
    index.get(&raw.to_lowercase()).or_else(|| index.get(&p.champion_name.to_lowercase())).copied()
}

/// Poder visible en el marcador: oro en ítems y K/D/A.
fn power(p: &LivePlayer, cat: &Catalog) -> f64 {
    let gold = ids(p).iter().fold(0.0, |sum, id| sum + cat.item(id).map_or(0.0, |i| i.gold.total));
    let s = &p.scores;
    (gold + 300.0 * s.kills + 150.0 * s.assists - 150.0 * s.deaths).max(500.0)
}

/// Evento del juego, objetivo y cuánto suma al poder de quien lo mató (más o menos el oro que da).
const OBJECTIVES: [(&str, Objective, f64); 6] = [
    ("DragonKill", Objective::Dragon, 300.0),
    ("BaronKill", Objective::Baron, 600.0),
    ("HeraldKill", Objective::Herald, 300.0),
    ("HordeKill", Objective::Grubs, 100.0),
    ("TurretKilled", Objective::Tower, 250.0),
    ("InhibKilled", Objective::Inhibitor, 300.0),
];

fn named(p: &LivePlayer, name: &str) -> bool {
    p.riot_id_game_name.as_deref() == Some(name) || p.riot_id.as_deref().and_then(|r| r.split('#').next()) == Some(name)
}

/// Objetivos que mató el jugador, del que más al que menos.
fn objectives(game: &LiveGame, p: &LivePlayer) -> Vec<(Objective, u32)> {
    let mut out: Vec<(Objective, u32)> = OBJECTIVES
        .iter()
        .map(|&(ev, o, _)| (o, game.events.list.iter().filter(|e| e.name == ev && e.killer.as_deref().is_some_and(|k| named(p, k))).count() as u32))
        .filter(|x| x.1 > 0)
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1));
    out
}

fn keystone(p: &LivePlayer) -> Option<i64> {
    p.runes.as_ref()?.keystone.as_ref().map(|k| k.id)
}

fn profile(p: &LivePlayer, champ: Option<&DdChamp>, cat: &Catalog) -> Profile {
    let items = ids(p);
    let s = Stats::of(&items, cat);
    let info = champ.map_or(NO_INFO, |c| c.info);
    let tagged = |t: &str| champ.is_some_and(|c| c.tagged(t));
    let tank = if tagged("Tank") { 0.3 } else { 0.0 };
    let ks = keystone(p);
    // Con pocos ítems manda el campeón; luego mandan los ítems.
    let ad = s.get("FlatPhysicalDamageMod") + info.attack * 15.0;
    let ap = s.get("FlatMagicDamageMod") + info.magic * 15.0;
    let physical = if ad + ap > 0.0 { ad / (ad + ap) } else { 0.5 };
    let burst = clamp(
        (if tagged("Assassin") { 0.7 } else { 0.0 })
            + count_tag(&items, cat, "ArmorPenetration") * 0.2
            + count_tag(&items, cat, "MagicPenetration") * 0.2,
    );
    let id = champ.map_or(String::new(), |c| c.id.to_lowercase());
    let healer = HEALERS.contains(&id.as_str());
    [
        physical,
        1.0 - physical,
        clamp(
            s.get("PercentAttackSpeedMod") / 0.8
                + (if ks == Some(LETHAL_TEMPO) { 0.5 } else { 0.0 })
                + (if tagged("Marksman") { 0.3 } else { 0.0 }),
        ),
        clamp(s.get("FlatCritChanceMod") / 0.5),
        clamp(
            s.get("PercentLifeStealMod") / 0.15
                + count_tag(&items, cat, "SpellVamp") * 0.3
                + (if ks == Some(CONQUEROR) { 0.4 } else { 0.0 })
                + (if healer { 0.6 } else { 0.0 }),
        ),
        clamp(s.get("FlatArmorMod") / 150.0 + tank),
        clamp(s.get("FlatSpellBlockMod") / 120.0 + tank),
        clamp(s.get("FlatHPPoolMod") / 1500.0 + tank),
        burst * physical,
        burst * (1.0 - physical),
        clamp(
            1.0 - (s.get("FlatArmorMod") + s.get("FlatSpellBlockMod")) / 120.0
                - tank * 2.0
                - (if tagged("Fighter") { 0.3 } else { 0.0 }),
        ),
        if HEAVY_CC.contains(&id.as_str()) { 1.0 } else { 0.0 },
    ]
}

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Ad,
    Ap,
    Tank,
    Bruiser,
}

fn my_style(me: &LivePlayer, champ: Option<&DdChamp>, cat: &Catalog) -> Style {
    let tags: &[String] = champ.map_or(&[], |c| &c.tags);
    let first = tags.first().map(String::as_str);
    let has = |t: &str| tags.iter().any(|x| x == t);
    let info = champ.map_or(NO_INFO, |c| c.info);
    let base = if first == Some("Tank") || (first == Some("Support") && has("Tank")) {
        Style::Tank
    } else if first == Some("Fighter") && !has("Mage") {
        Style::Bruiser
    } else if first == Some("Mage") || info.magic > info.attack {
        Style::Ap
    } else {
        Style::Ad
    };
    if base == Style::Tank {
        return base;
    }
    // Los ítems ya comprados dicen si va AP o AD (Kai'Sa AP, Ezreal, etc.).
    let s = Stats::of(&ids(me), cat);
    let ad = s.get("FlatPhysicalDamageMod");
    let ap = s.get("FlatMagicDamageMod");
    if ap > 2.0 * ad && ap > 0.0 {
        return Style::Ap;
    }
    if ad > 2.0 * ap && base == Style::Ap {
        return Style::Ad;
    }
    base
}

/// Qué tanto encaja un ítem con mi forma de jugar (0 = nada).
fn fit(item: &DdItem, style: Style, uses_mana: bool, crit: bool) -> f64 {
    let st = |k: &str| item.stat(k);
    let has = |t: &[&str]| t.iter().any(|x| item.has(x));
    if !uses_mana && (st("FlatMPPoolMod") > 0.0 || has(&["Mana", "ManaRegen"])) {
        return 0.0;
    }
    if !crit && has(&["CriticalStrike"]) {
        return 0.0;
    }
    if has(&["Boots"]) {
        return 1.0;
    }
    let ad = st("FlatPhysicalDamageMod") > 0.0 || has(&["Damage", "CriticalStrike", "AttackSpeed"]);
    let ap = st("FlatMagicDamageMod") > 0.0 || has(&["SpellDamage"]);
    let def = st("FlatArmorMod") > 0.0
        || st("FlatSpellBlockMod") > 0.0
        || st("FlatHPPoolMod") > 0.0
        || has(&["Armor", "SpellBlock", "Health"]);
    let pure_def = def && !ad && !ap;
    match style {
        Style::Ad => if ad && !ap { 1.0 } else if pure_def { 0.2 } else { 0.0 },
        Style::Ap => if ap { 1.0 } else if pure_def { 0.2 } else { 0.0 },
        Style::Tank => if pure_def { 1.0 } else if def { 0.4 } else { 0.0 },
        Style::Bruiser => if ad && !ap { if def { 1.0 } else { 0.8 } } else if pure_def { 0.6 } else { 0.0 },
    }
}

/// Contra qué amenazas sirve un ítem y cuánto: `stats` sale de la armadura y la RM, `special` de RULES.
fn counters(id: &str, item: &DdItem, covered: &HashSet<Effect>) -> (Profile, Profile) {
    let armor = item.stat("FlatArmorMod");
    let mr = item.stat("FlatSpellBlockMod");
    let mut stats = [0.0; 12];
    stats[Physical as usize] = armor / 60.0;
    stats[Magic as usize] = mr / 50.0;
    let mut special = [0.0; 12];
    for &e in rules(id) {
        if covered.contains(&e) {
            continue; // ya tengo un ítem que hace eso
        }
        if e != AntiBurst {
            special[effect_threat(e) as usize] += effect_value(e);
        } else {
            // Contra burst: la RM protege del mágico, la armadura del físico; sin ninguna (Sterak, Filo de la Noche), de los dos.
            if mr > 0.0 || armor == 0.0 {
                special[MagicBurst as usize] += 1.0;
            }
            if armor > 0.0 || mr == 0.0 {
                special[PhysicalBurst as usize] += 1.0;
            }
        }
    }
    (stats, special)
}

fn candidates<'a>(cat: &'a Catalog, owned: &HashSet<String>) -> Vec<(String, &'a DdItem)> {
    let has_boots = owned.iter().any(|id| is_boots(cat.item(id)) && id != "1001");
    cat.items
        .iter()
        .map(|(k, it)| (k.to_string(), it))
        .filter(|(id, it)| {
            if owned.contains(id) || blocked(cat, owned, id) {
                return false;
            }
            // Botas: solo las de nivel 2 y si aún no tengo unas.
            if is_tier2_boots(Some(it)) {
                return !has_boots && on_rift(it) && it.gold.purchasable && id.parse::<f64>().is_ok_and(|n| n < 10000.0);
            }
            is_completed(id, Some(it))
        })
        .collect()
}

/// Lo que pide la tienda: como el juego, descuenta los componentes que tengo a cualquier profundidad,
/// y cada uno una sola vez (`left` son los que aún no se usaron).
fn shop_price(id: &str, cat: &Catalog, left: &mut Vec<String>) -> f64 {
    if let Some(i) = left.iter().position(|o| o == id) {
        left.swap_remove(i);
        return 0.0;
    }
    let Some(it) = cat.item(id) else { return 0.0 };
    it.gold.base + it.from.iter().flatten().map(|c| shop_price(c, cat, left)).sum::<f64>()
}

fn gold_line(id: &str, cat: &Catalog, mine: &[String], gold: f64) -> Gold {
    let item = cat.item(id).expect("los consejos salen del catálogo");
    let mut left = mine.to_vec();
    // Lo que falta de cada componente, en orden, gastando lo que tengo (dos Arcos y una Daga: la Daga va a uno solo).
    let parts: Vec<(&String, f64)> = item.from.iter().flatten().map(|c| (c, shop_price(c, cat, &mut left))).collect();
    let need = item.gold.base + parts.iter().map(|p| p.1).sum::<f64>();
    let g = gold.floor();
    if g >= need {
        return Gold::Ready { item: item.name.clone(), gold: g };
    }
    // El más caro que alcanza; si empatan, el primero de la receta (max_by da el último, por eso rev).
    let next = parts.iter().rev().filter(|p| p.1 > 0.0 && p.1 <= g).max_by(|a, b| a.1.total_cmp(&b.1));
    match next.and_then(|p| cat.item(p.0)) {
        Some(p) => Gold::Next { part: p.name.clone(), item: item.name.clone(), gold: g },
        None => Gold::Short { item: item.name.clone(), gold: g, need },
    }
}

/// Datos de mi campeón: sus roles y, si tiene muestra, el total de todos los roles.
fn champ_builds<'a>(builds: Option<&'a Builds>, champ: Option<&DdChamp>) -> (Option<&'a HashMap<String, RoleBuild>>, Option<&'a RoleBuild>) {
    let (Some(builds), Some(champ)) = (builds, champ) else { return (None, None) };
    let id = champ.id.to_lowercase();
    let roles = builds.champs.iter().find(|(k, _)| k.to_lowercase() == id).map(|(_, v)| v);
    let all = roles.and_then(|r| r.get("ALL")).filter(|r| r.games >= MIN_GAMES);
    (roles, all)
}

fn same(a: &Option<String>, b: &Option<String>) -> bool {
    filled(a) && a == b
}

/// Avisos sobre lo que llevo. `built` dice qué parte de las partidas mi campeón arma un ítem (1 sin datos).
#[allow(clippy::too_many_arguments)]
fn notes(
    game: &LiveGame,
    me: &LivePlayer,
    my_champ: Option<&DdChamp>,
    style: Style,
    team: &Profile,
    enemies: &[&LivePlayer],
    cat: &Catalog,
    built: &dyn Fn(&str) -> f64,
) -> Vec<Note> {
    let mine = ids(me);
    let item = |id: &str| cat.item(id);
    let name = |id: &str| item(id).map_or(id.to_string(), |i| i.name.clone());
    let time = game.game_data.as_ref().and_then(|g| g.game_time).unwrap_or(0.0);
    let champ = my_champ.map_or(me.champion_name.clone(), |c| c.name.clone());
    let carry = my_champ.and_then(|c| c.tags.first()).is_some_and(|t| matches!(t.as_str(), "Marksman" | "Mage" | "Assassin"));
    let mut out = vec![];

    // Un ítem completo que no encaja y que mi campeón no arma en las estadísticas (Kai'Sa AP sí existe).
    for id in mine.iter().filter(|id| is_completed(id, item(id)) && built(id) < MIN_BUILT) {
        let it = item(id).expect("is_completed lo exige");
        let ap = it.stat("FlatMagicDamageMod") > 0.0 || it.has("SpellDamage");
        let ad = it.stat("FlatPhysicalDamageMod") > 0.0 || it.has("CriticalStrike") || (it.has("AttackSpeed") && !ap);
        let tank = !ap && !ad && (it.stat("FlatArmorMod") > 0.0 || it.stat("FlatSpellBlockMod") > 0.0 || it.stat("FlatHPPoolMod") > 0.0);
        let need = match style {
            Style::Ad | Style::Bruiser if ap && !ad => Some("ad"),
            Style::Ap if ad && !ap => Some("ap"),
            Style::Ad | Style::Ap if tank && carry => Some("damage"),
            _ => None,
        };
        if let Some(need) = need {
            out.push(Note::Unfit { item: it.name.clone(), champ: champ.clone(), need });
        }
    }

    // Curación contra cortacuras.
    let heals = mine.iter().any(|id| is_completed(id, item(id)) && item(id).is_some_and(|i| i.stat("PercentLifeStealMod") > 0.0 || i.has("LifeSteal") || i.has("SpellVamp")));
    let cut = enemies.iter().filter(|p| ids(p).iter().any(|id| rules(id).contains(&AntiHeal))).count() as u32;
    if heals && cut >= 2 {
        out.push(Note::AntiHeal { count: cut });
    }

    // Botas contra el tipo de daño enemigo.
    let physical = team[Physical as usize] / (team[Physical as usize] + team[Magic as usize]).max(f64::EPSILON);
    if mine.iter().any(|id| id == STEELCAPS) && physical <= 0.25 {
        out.push(Note::Boots { have: name(STEELCAPS), better: name(MERCURY), magic: true });
    }
    if mine.iter().any(|id| id == MERCURY) && physical >= 0.75 {
        out.push(Note::Boots { have: name(MERCURY), better: name(STEELCAPS), magic: false });
    }
    // Cassiopeia no puede comprar botas.
    if time >= 900.0 && !mine.iter().any(|id| is_boots(item(id))) && my_champ.is_none_or(|c| c.id != "Cassiopeia") {
        out.push(Note::NoBoots);
    }

    // Inventario lleno con un ítem inicial (Doran, Sacrificar).
    let slots = mine.iter().filter(|id| item(id).is_none_or(|i| !i.has("Trinket"))).count();
    let starter = mine.iter().find(|id| {
        item(id).is_some_and(|i| i.has("Lane") && !i.has("Consumable") && !i.has("Trinket") && i.into.as_ref().is_none_or(|v| v.is_empty()) && i.gold.total <= 500.0)
    });
    // Solo con todo lo demás terminado: con un ítem a medias (un componente, o unas botas básicas), primero se termina ese.
    let unfinished = mine.iter().any(|id| item(id).is_some_and(|i| i.into.as_ref().is_some_and(|v| !v.is_empty()) && !(i.has("Boots") && id != "1001")));
    if let (true, true, false, Some(id)) = (time >= 1200.0, slots >= 6, unfinished, starter) {
        out.push(Note::Starter { item: name(id) });
    }

    // Visión: jungla y soporte desde el minuto 10.
    let role = me.position.as_deref().unwrap_or("");
    if time >= 600.0 && matches!(role, "JUNGLE" | "UTILITY") && !mine.iter().any(|id| id == CONTROL_WARD) {
        out.push(Note::ControlWard { item: name(CONTROL_WARD) });
    }
    out.truncate(MAX_NOTES);
    out
}

/// Rivales de línea: la misma posición; en bot, el tirador y el soporte enemigos son los dos rivales.
fn rivals(mine: &str, theirs: &str) -> bool {
    let bot = |p: &str| matches!(p, "BOTTOM" | "UTILITY");
    !mine.is_empty() && (mine == theirs || (bot(mine) && bot(theirs)))
}

fn me_index(game: &LiveGame) -> Option<usize> {
    let ap = game.active_player.as_ref()?;
    game.all_players.iter().position(|p| same(&ap.riot_id, &p.riot_id) || same(&ap.summoner_name, &p.summoner_name))
}

/// Mis ítems, ordenados: para saber si compré o vendí algo.
pub fn my_items(game: &LiveGame) -> Vec<i64> {
    let mut v: Vec<i64> = me_index(game).map_or(vec![], |i| game.all_players[i].items.iter().map(|x| x.item_id).collect());
    v.sort_unstable();
    v
}

pub fn advise(game: &LiveGame, cat: &Catalog, builds: Option<&Builds>, prev: &[String]) -> Option<Advice> {
    let ap = game.active_player.as_ref()?;
    if game.game_data.as_ref().is_some_and(|g| g.map_number != Some(11.0)) {
        return None;
    }
    let me_i = me_index(game)?;
    let me = &game.all_players[me_i];
    let index = champ_index(cat);
    let enemies: Vec<&LivePlayer> = game.all_players.iter().filter(|p| p.team != me.team).collect();
    if enemies.is_empty() {
        return None;
    }

    // Amenaza del equipo enemigo: cada perfil pesa según qué tan fuerte va ese jugador comparado conmigo.
    // Si todos van parejos conmigo suma 1; si van detrás, el peso cae con el cuadrado y no se sugiere nada.
    let powers: Vec<f64> = enemies.iter().map(|p| power(p, cat)).collect();
    let mine = power(me, cat);
    let profiles: Vec<Profile> = enemies
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let mut pr = profile(p, champ_of(&index, p), cat);
            // Solo cuenta como «frágil para matar» el que va fedeado.
            pr[Squishy as usize] *= clamp(powers[i] / mine - 1.0);
            // Un combo solo es peligro si va por delante de mí: pleno desde un 25 % más de poder.
            let ahead = clamp((powers[i] / mine - 1.0) * 4.0);
            pr[PhysicalBurst as usize] *= ahead;
            pr[MagicBurst as usize] *= ahead;
            pr
        })
        .collect();
    let time = game.game_data.as_ref().and_then(|g| g.game_time).unwrap_or(f64::INFINITY);
    // En la fase de línea, mi rival de línea se lleva la mitad del peso; el resto se reparte como venía.
    let my_pos = me.position.as_deref().unwrap_or("");
    let lane: Vec<bool> = enemies.iter().map(|e| rivals(my_pos, e.position.as_deref().unwrap_or(""))).collect();
    let laning = time < LANE_S && lane.contains(&true);
    let mut weights: Vec<f64> = powers.iter().map(|pw| (pw / mine) * (pw / mine) / 5.0).collect();
    let in_lane: f64 = weights.iter().zip(&lane).filter(|x| *x.1).map(|x| x.0).sum();
    let total: f64 = weights.iter().sum();
    if laning && in_lane < total {
        for (w, &l) in weights.iter_mut().zip(&lane) {
            *w *= if l { LANE_SHARE * total / in_lane } else { (1.0 - LANE_SHARE) * total / (total - in_lane) };
        }
    }
    // El control inmoviliza aunque quien lo tira vaya detrás: pesa la mitad como los demás y la mitad igual para
    // todos. En línea solo cuenta el de mi rival; el del resto es de las peleas en equipo.
    let n = enemies.len() as f64;
    let even: Vec<f64> = (0..enemies.len()).map(|i| if laning && !lane[i] { 0.0 } else { (weights[i] + 1.0 / n) / 2.0 }).collect();
    let cc_champs = profiles.iter().zip(&even).filter(|(pr, w)| pr[Cc as usize] >= 0.5 && **w > 0.0).count();
    let mut team = [0.0; 12];
    for (i, pr) in profiles.iter().enumerate() {
        for t in THREATS {
            team[t as usize] += if t == Cc { even[i] } else { weights[i] } * pr[t as usize];
        }
    }
    // Con uno o dos que inmovilizan mucho, la tenacidad no hace falta.
    if cc_champs < MANY_CC {
        team[Cc as usize] = 0.0;
    }
    let many_cc = cc_champs >= MANY_CC;

    let owned: HashSet<String> = ids(me).into_iter().collect();
    let mut covered: HashSet<Effect> = owned.iter().flat_map(|id| rules(id).iter().copied()).collect();
    // Cortacuras: no hace falta si en mi equipo ya hay uno armándose por cada curador enemigo.
    let healers = profiles.iter().filter(|pr| pr[Healing as usize] >= 0.5).count();
    let arming = game
        .all_players
        .iter()
        .enumerate()
        .filter(|(i, p)| p.team == me.team && *i != me_i && ids(p).iter().any(|id| rules(id).contains(&AntiHeal)))
        .count();
    if arming > 0 && healers <= arming {
        covered.insert(AntiHeal);
    }
    let my_champ = champ_of(&index, me);
    let style = my_style(me, my_champ, cat);
    let partype = my_champ.map_or("maná".to_string(), |c| c.partype.to_lowercase());
    let uses_mana = partype == "mana" || partype == "maná";
    let (roles, all) = champ_builds(builds, my_champ);
    // Sin estadísticas, el crítico es de tiradores; con ellas vale si el campeón lo arma (Yasuo, Yone…).
    let crit = all.is_some() || my_champ.is_some_and(|c| c.tagged("Marksman"));
    let in_role = me.position.as_ref().filter(|p| !p.is_empty()).and_then(|p| roles?.get(p));
    let role = in_role.filter(|r| r.games >= MIN_GAMES).or(all);
    // Sin datos de botas (estadísticas viejas), todas valen.
    let built = |id: &str| match all {
        Some(all) if !(all.boots.is_empty() && is_tier2_boots(cat.item(id))) => {
            all.items.iter().chain(&all.boots).find(|o| first_id(o).as_deref() == Some(id)).map_or(0.0, |o| o.games) / all.games
        }
        _ => 1.0,
    };
    let item_ref = |id: &str| {
        let it = cat.item(id);
        let full = it.map_or(format!("{id}.png"), |i| i.image.full.clone());
        ItemRef { id: id.into(), name: it.map_or(id.into(), |i| i.name.clone()), icon: format!("{DDRAGON}/cdn/{}/img/item/{full}", cat.version) }
    };
    let tip = |id: &str, reason: Option<Reason>, share: Option<f64>| {
        let r = item_ref(id);
        Tip { id: r.id, name: r.name, icon: r.icon, reason, share }
    };

    let part = |v: &Profile, t: Threat| v[t as usize] * team[t as usize];
    let top = |v: &Profile| THREATS[1..].iter().fold(THREATS[0], |a, &t| if part(v, t) > part(v, a) { t } else { a });
    let mut scored: Vec<(String, f64, Threat)> = candidates(cat, &owned)
        .into_iter()
        // Con datos del parche, solo lo que este campeón arma de verdad (botas incluidas: Yone, Grebas del Berserker).
        // Contra mucho control, la tenacidad entra aunque casi no la arme.
        .filter(|(id, _)| {
            let min = if rules(id).is_empty() { MIN_BUILT_STATS } else { MIN_BUILT };
            built(id) >= min || (many_cc && rules(id).contains(&AntiCc))
        })
        .map(|(id, item)| {
            let (stats, special) = counters(&id, item, &covered);
            let keep = if prev.contains(&id) { KEEP } else { 1.0 };
            let score = THREATS.iter().fold(0.0, |sum, &t| sum + part(&stats, t) + part(&special, t)) * fit(item, style, uses_mana, crit) * keep;
            // El motivo es el efecto especial del ítem si pesa algo (Corazón de Hielo: velocidad de ataque, no armadura).
            let s = top(&special);
            let best = if part(&special, s) >= 0.1 { s } else { top(&stats) };
            (id, score, best)
        })
        .filter(|x| x.1 >= MIN_SCORE)
        .collect();
    scored.sort_by(|a, b| desc(a.1, b.1));

    let name = |e: &LivePlayer| champ_of(&index, e).map_or(e.champion_name.clone(), |c| c.name.clone());
    // Se nombra al que más se nota en el marcador (K/D/A), no al que más oro lleva en ítems:
    // una Lux 8/12/14 de soporte puede tener más oro que un Fizz 11/5/6.
    let kda = |p: &LivePlayer| (p.scores.kills + p.scores.assists / 2.0 + 1.0) / (p.scores.deaths + 1.0);
    let reason = |id: &str, best: Threat| {
        let t = best as usize;
        // Vida, armadura y RM: manda lo tanque que es, no cómo le va (un Sion 2/4 sigue teniendo más vida que una Morgana 3/0).
        // El control, igual: no depende de cómo le va.
        let tank = matches!(best, Armor | Mr | Health | Cc);
        let rank = |j: usize| if tank { profiles[j][t] } else { profiles[j][t] * kda(enemies[j]) };
        let mut order: Vec<usize> = (0..enemies.len()).collect();
        order.sort_by(|&a, &b| desc(rank(a), rank(b)).then(desc(weights[a], weights[b])));
        // Los que la aportan de verdad: buena parte de su perfil y, salvo en lo tanque, al menos un 10 % del total del equipo.
        // El control, solo el de quien cuenta (en línea, mi rival).
        let counts = |j: usize| if best == Cc { even[j] > 0.0 } else { tank || weights[j] * profiles[j][t] >= 0.1 * team[t] };
        let mut named: Vec<usize> = order.iter().copied().filter(|&j| profiles[j][t] >= 0.5 && counts(j)).take(3).collect();
        if named.is_empty() {
            named.push(order[0]);
        }
        let e = enemies[named[0]];
        let fed = named.len() == 1 && e.scores.kills - e.scores.deaths >= 3.0;
        let female = named.len() == 1 && champ_of(&index, e).is_some_and(|c| FEMALE.contains(&c.id.to_lowercase().as_str()));
        let mut champs: Vec<String> = vec![];
        for n in named.iter().map(|&j| name(enemies[j])) {
            if !champs.contains(&n) {
                champs.push(n); // En «Uno para todos» puede haber dos con el mismo campeón.
            }
        }
        let mut r = Reason { threat: best, champs, fed, female, mixed: None };
        let st = cat.item(id);
        let hybrid = st.is_some_and(|s| s.stat("FlatArmorMod") != 0.0 && s.stat("FlatSpellBlockMod") != 0.0);
        if (best == Physical || best == Magic) && hybrid {
            // Solo los que aportan al menos un 10 % de ese daño, del que más pega al que menos.
            let who = |t: Threat| {
                let mut list: Vec<(usize, f64)> = (0..enemies.len())
                    .map(|j| (j, weights[j] * profiles[j][t as usize]))
                    .filter(|&(j, v)| v >= 0.1 * team[t as usize] && (t == Physical) == (profiles[j][Physical as usize] >= 0.5))
                    .collect();
                list.sort_by(|a, b| desc(a.1, b.1));
                list.into_iter().map(|(j, _)| name(enemies[j])).collect::<Vec<_>>()
            };
            let mixed = Mixed { physical: who(Physical), magic: who(Magic) };
            if !mixed.physical.is_empty() && !mixed.magic.is_empty() {
                r.mixed = Some(mixed);
            }
        }
        r
    };
    let mine = ids(me);
    let gold = |tips: &[Tip]| tips.first().map(|t| gold_line(&t.id, cat, &mine, ap.current_gold));

    // Win condition de cada equipo, siempre: el que va por delante (2 asesinatos más que muertes, o 2 objetivos sin ir
    // negativo; en mi equipo, otro más si va casi igual); si nadie, el que mejor escala; si tampoco, el de más poder.
    // En el enemigo, el poder suma los objetivos que mató él mismo; en mi equipo no (unas torres no superan a una Akali 17/3).
    let player = |p: &LivePlayer| Player { champ: name(p), team: p.team.clone(), kills: p.scores.kills, deaths: p.scores.deaths };
    let bonus = |p: &LivePlayer| objectives(game, p).iter().map(|&(o, n)| n as f64 * OBJECTIVES.iter().find(|x| x.1 == o).map_or(0.0, |x| x.2)).sum::<f64>();
    let ahead = |p: &LivePlayer| {
        let (k, d) = (p.scores.kills, p.scores.deaths);
        k >= d + 2.0 || (objectives(game, p).iter().map(|x| x.1).sum::<u32>() >= 2 && k >= d)
    };
    let scales = |p: &LivePlayer| champ_of(&index, p).is_some_and(|c| SCALERS.contains(&c.id.to_lowercase().as_str()));
    let carry = |team: &str, with_objectives: bool| -> (Vec<&LivePlayer>, Carry) {
        let mut all: Vec<(&LivePlayer, f64)> = game
            .all_players
            .iter()
            .filter(|p| p.team == team)
            .map(|p| (p, power(p, cat) + if with_objectives { bonus(p) } else { 0.0 }))
            .collect();
        all.sort_by(|a, b| desc(a.1, b.1));
        let fed: Vec<(&LivePlayer, f64)> = all.iter().copied().filter(|x| ahead(x.0)).collect();
        if let Some(&(_, top)) = fed.first() {
            let mut v: Vec<&LivePlayer> = fed.iter().take(2).filter(|x| x.1 >= 0.85 * top).map(|x| x.0).collect();
            // Se muestran como en el marcador: el de más asesinatos primero.
            v.sort_by(|a, b| desc(a.scores.kills, b.scores.kills));
            return (v, Carry::Fed);
        }
        match all.iter().find(|x| scales(x.0)) {
            Some(x) => (vec![x.0], Carry::Scales),
            None => (all.first().map(|x| vec![x.0]).unwrap_or_default(), Carry::Best),
        }
    };
    let (ours, our_kind) = carry(&me.team, false);
    let (theirs, their_kind) = carry(&enemies[0].team, true);
    let mut notes = notes(game, me, my_champ, style, &team, &enemies, cat, &built);
    let win = theirs.first().map(|&enemy| WinCondition {
        me: ours.iter().any(|&p| std::ptr::eq(p, me)),
        allies: ours.iter().filter(|&&p| !std::ptr::eq(p, me)).map(|&p| player(p)).collect(),
        ours: our_kind,
        objectives: objectives(game, enemy).into_iter().take(2).collect(),
        enemy: player(enemy),
        theirs: their_kind,
    });

    if let (Some(role), true) = (role, time < START_S) {
        return Some(Advice {
            title: Title::Start,
            start: role
                .start
                .iter()
                .map(|o| StartSet { items: o.items.iter().map(|id| item_ref(&id.to_string())).collect(), share: o.games / role.games })
                .collect(),
            tips: vec![],
            gold: None,
            win: None,
            notes: vec![],
        });
    }

    // Antes del primer ítem completo: lo que más se compra primero; si además contrarresta, con su motivo.
    let first: Vec<String> = if owned.iter().any(|id| is_completed(id, cat.item(id))) {
        vec![]
    } else {
        role.map_or(&[][..], |r| &r.first[..])
            .iter()
            .filter_map(first_id)
            .filter(|id| !owned.contains(id) && !blocked(cat, &owned, id) && cat.item(id).is_some())
            .collect()
    };
    if let (Some(role), false) = (role, first.is_empty()) {
        let tips: Vec<Tip> = first
            .iter()
            .take(MAX_TIPS)
            .map(|id| {
                let hit = scored.iter().find(|x| &x.0 == id);
                let share = role.first.iter().find(|o| first_id(o).as_ref() == Some(id)).map_or(0.0, |o| o.games) / role.games;
                tip(id, hit.map(|h| reason(id, h.2)), Some(share))
            })
            .collect();
        let gold = gold(&tips);
        return Some(Advice { title: Title::First, start: vec![], tips, gold, win, notes });
    }

    // Del más importante al menos. 1: las botas si no tengo: las que mejor contrarrestan entre las que arma mi
    // campeón o, si ninguna lo hace, las que más arma. 2: el núcleo que me falta. Luego lo que contrarresta y, hasta
    // completar tres, lo que más arma mi campeón (lo de siempre para pelear en equipo), para que el panel nunca quede
    // sin ítems.
    let free: HashSet<String> = candidates(cat, &owned).into_iter().map(|x| x.0).collect();
    let boots = |id: &str| is_tier2_boots(cat.item(id));
    let popular = |list: &[BuildOption], r: &RoleBuild| list.iter().filter_map(|o| Some((first_id(o)?, o.games / r.games))).filter(|(id, _)| free.contains(id)).collect::<Vec<_>>();
    let mut tips: Vec<Tip> = match scored.iter().find(|x| boots(&x.0)) {
        Some((id, _, best)) => vec![tip(id, Some(reason(id, *best)), None)],
        None => role.and_then(|r| popular(&r.boots, r).into_iter().next()).map(|(id, s)| tip(&id, None, Some(s))).into_iter().collect(),
    };
    if let Some((id, s)) = role.and_then(|r| popular(&r.items, r).into_iter().find(|x| x.1 >= CORE)) {
        tips.push(tip(&id, None, Some(s)));
    }
    // Los tres se pueden tener juntos: nada del grupo de otro ya sugerido (Cuchilla Oscura y Recordatorio Mortal).
    let clash = |tips: &[Tip], id: &str| blocked(cat, &tips.iter().map(|t| t.id.clone()).collect(), id);
    // Contra el control alcanza con una fuente de tenacidad (las Botas de Mercurio ya cuentan).
    let mut tenacity = tips.iter().any(|t| rules(&t.id).contains(&AntiCc));
    for (id, _, best) in scored.iter().filter(|x| !boots(&x.0)) {
        if tips.len() >= MAX_TIPS {
            break;
        }
        if (*best == Cc && tenacity) || tips.iter().any(|t| &t.id == id) || clash(&tips, id) {
            continue;
        }
        tenacity |= rules(id).contains(&AntiCc);
        tips.push(tip(id, Some(reason(id, *best)), None));
    }
    if let Some(r) = role {
        for (id, s) in popular(&r.items, r) {
            if tips.len() < MAX_TIPS && !tips.iter().any(|t| t.id == id) && !clash(&tips, &id) {
                tips.push(tip(&id, None, Some(s)));
            }
        }
    }
    if tips.iter().any(|t| boots(&t.id)) {
        notes.retain(|n| *n != Note::NoBoots);
    }
    let gold = gold(&tips);
    Some(Advice { title: Title::Counter, start: vec![], tips, gold, win, notes })
}
