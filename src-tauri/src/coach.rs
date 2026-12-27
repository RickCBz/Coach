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
    /// Lo que devuelve la tienda al venderlo.
    pub sell: f64,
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
    pub fn stat(&self, k: &str) -> f64 {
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

/// Lo que da el campeón sin ítems.
#[derive(Deserialize, Clone, Copy, Default)]
#[serde(default)]
pub struct DdStats {
    hp: f64,
    hpperlevel: f64,
    armor: f64,
    armorperlevel: f64,
    spellblock: f64,
    spellblockperlevel: f64,
    attackrange: f64,
}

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
    #[serde(default)]
    pub stats: DdStats,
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
    /// Qué ítems van juntos, por clase de campeón (la primera etiqueta de Data Dragon).
    #[serde(default)]
    pub together: HashMap<String, Together>,
}

/// Los jugadores de una clase: cuántos son, cuántos armaron cada ítem completo y, por par («menor-mayor»), cuánto más
/// los arman juntos que por azar (ver `together` en scripts/builds.ts).
#[derive(Deserialize, Clone)]
pub struct Together {
    pub games: f64,
    pub items: HashMap<String, f64>,
    pub lift: HashMap<String, f64>,
}

impl Together {
    fn count(&self, id: &str) -> f64 {
        self.items.get(id).copied().unwrap_or(0.0)
    }
    /// 1 = da igual; Fuerza de la Trinidad con Cicloespada Voltaica, 0.17.
    fn lift(&self, own: &str, id: &str) -> f64 {
        let num = |s: &str| s.parse::<u64>().unwrap_or(0);
        let (a, b) = if num(own) < num(id) { (own, id) } else { (id, own) };
        self.lift.get(&format!("{a}-{b}")).copied().unwrap_or(1.0)
    }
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
    pub level: f64,
    pub is_dead: bool,
    /// Segundos para revivir, los mismos que se ven con Tab.
    pub respawn_timer: f64,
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
    pub champion_stats: Option<MyStats>,
}

/// Mis números de ahora, los que salen en el panel del campeón.
#[derive(Deserialize, Clone, Copy, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct MyStats {
    pub armor: f64,
    pub magic_resist: f64,
    pub max_health: f64,
    pub current_health: f64,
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
    /// Lo que el juego dejó de mostrar (ver `follow`).
    #[serde(skip)]
    pub seen: Seen,
}

/// Lo que solo se sabe por haber mirado antes.
#[derive(Clone, Default)]
pub struct Seen {
    /// Ítems que dejé de tener sin venderlos: entre ellos, las botas del tirador cuando pasan a la casilla de la misión.
    pub gone: Vec<i64>,
    /// Hasta qué segundo de la partida dura el elixir que tomé.
    pub elixir: f64,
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
    #[serde(rename = "VictimName")]
    pub victim: Option<String>,
    #[serde(rename = "Assisters", default)]
    pub assisters: Vec<String>,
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
    /// Casi sin armadura o RM en ítems: más daño les duele más. Solo son un motivo, no una amenaza (no van en THREATS).
    LowArmor,
    LowMr,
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
    /// Quién de ellos me mató más y cuántas veces, desde 2.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub killer: Option<(String, u32)>,
}

/// Lo que da un ítem cuando no hay un motivo de esta partida que nombrar.
#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Gives {
    Damage,
    Life,
    Speed,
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
    /// El ítem que ya tengo con el que mejor va: «Va con tu Cicloespada Voltaica».
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with: Option<String>,
    /// Ya pagué buena parte en componentes (STARTED).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub started: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gives: Option<Gives>,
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
    /// Inventario lleno: qué soltar para que entre `next`.
    Room { item: String, next: String, how: Room },
    /// Build completa: `next` me ayuda más que `item`, que devuelve `refund` de oro; `short` es lo que falta para pagarlo.
    Swap { item: String, next: String, refund: f64, short: f64, why: Why },
    /// Build completa y ningún cambio ayuda más.
    Done,
    ControlWard { item: String },
    /// Build completa y oro de sobra.
    Elixir { item: String, gives: Elixir },
    /// Otro amuleto me sirve más que el que llevo.
    Trinket { item: String, why: Vision },
    /// En línea, con poca vida y sin pociones.
    Potion { item: String },
    /// Buen momento para volver a base: alcanza para `buy`.
    Recall { when: When, buy: String },
    /// Mi rival está muerto, pero me falta oro para algo que valga la pena.
    Stay { champs: Vec<String>, female: bool, item: String, short: f64 },
    /// Juego la jungla y el jungla enemigo está muerto.
    Invade { champ: String, female: bool },
    /// Varios enemigos muertos a la vez, y los míos vivos.
    Objective { dead: u32, baron: bool },
}

impl Note {
    /// Vale solo en este momento: se muestra al toque y aparte de los tips.
    pub fn now(&self) -> bool {
        matches!(self, Note::Recall { .. } | Note::Stay { .. } | Note::Invade { .. } | Note::Objective { .. })
    }
    /// Orden en el panel: lo que se hace ya, lo que se compra y lo que puede esperar.
    fn rank(&self) -> u8 {
        match self {
            n if n.now() => 0,
            Note::Swap { .. } | Note::Room { .. } => 1,
            Note::Unfit { .. } => 2,
            Note::Elixir { .. } => 3,
            Note::Boots { .. } | Note::NoBoots => 4,
            Note::AntiHeal { .. } => 5,
            Note::Trinket { .. } => 6,
            Note::ControlWard { .. } => 7,
            Note::Potion { .. } => 8,
            _ => 9,
        }
    }
}

/// Por qué el cambio, con mis números.
#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Why {
    /// Lo que más me entra es el daño de `champs`: tengo `have` de esta resistencia y `other` de la otra.
    Resist { magic: bool, champs: Vec<String>, have: u32, other: u32 },
    /// Contra ellos.
    Enemy(Reason),
    /// Mi campeón no lo arma.
    Unfit,
    /// El nuevo va con este ítem mío.
    With(String),
    Gives(Gives),
}

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Elixir {
    Iron,
    Wrath,
    Sorcery,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Vision {
    /// Se ocultan o ponen trampas que no se ven.
    Stealth(Vec<String>),
    /// Soporte o jungla: limpiar la visión enemiga.
    Clear,
    /// De lejos, sin arriesgarse.
    Far,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum When {
    /// Mi rival de línea (o los dos, en bot) está muerto.
    RivalDead { champs: Vec<String>, female: bool },
    LowHealth,
    /// En línea y ya alcanza para el ítem entero, con mis rivales vivos.
    Gold { rivals: Vec<String> },
}

/// Cómo se libera una casilla.
#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Room {
    /// Pociones y elixires.
    Use,
    /// El Centinela de Control.
    Place,
    Sell,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Advice {
    /// Mi campeón, para decir de quién son los porcentajes.
    #[serde(skip)]
    pub champ: String,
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

/// Armadura y RM que un ítem da en pelea y que sus stats no traen: Fuerza de la Naturaleza da 70 de RM tras 8 golpes mágicos;
/// cuenta la mitad porque hay que recibirlos.
fn resists(id: &str, item: &DdItem) -> (f64, f64) {
    (item.stat("FlatArmorMod"), item.stat("FlatSpellBlockMod") + if id == "4401" { 35.0 } else { 0.0 })
}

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

const MAX_NOTES: usize = 3;
const STEELCAPS: &str = "3047";
const MERCURY: &str = "3111";
const CONTROL_WARD: &str = "2055";
const TEAR: &str = "3070";
/// La Galleta Definitiva: se come, pero Data Dragon no la marca como consumible.
const COOKIE: &str = "2010";
/// Casillas del inventario, sin la del amuleto.
const SLOTS: usize = 6;
/// Lo que ganan con la partida se pierde al venderlos: Robaalmas de Mejai, Corazón de Acero, Vara de las Edades,
/// Arrogancia, Yun Tal y los de la Lágrima de la Diosa, que se transforman. Revisar en cada parche.
const GROWS: &[&str] = &["3041", "3084", "6657", "6697", "3032", "3003", "3004", "3119", "2526"];
/// Con la build completa, un cambio vale la pena si lo nuevo me sirve al menos esto por lo que vendo.
const SWAP: f64 = 2.0;
/// Lo que valen unas botas por moverse más rápido, en puntos como los de los ítems, y lo que recupera de eso un ítem que
/// también da velocidad (Fuerza de la Naturaleza, Placa del Hombre Muerto).
const MOVE: f64 = 0.5;
const MOVE_BACK: f64 = 0.3;
/// Las botas cuestan menos de la mitad que un ítem y su efecto también es menor (Punteras: 10 % menos daño de los ataques).
const FEET: f64 = 0.5;
/// Cambiar las botas pide menos que cambiar un ítem: lo que sobra de oro ya no tiene otro uso y se pierde poco al venderlas.
/// En la jungla no: recorre todo el mapa (en las partidas guardadas, 11 de 12 terminan con botas).
const SWAP_FEET: f64 = 1.5;
/// Cuánto puntúa aguantar el doble contra su daño: con las resistencias normales de media partida, un ítem de armadura da
/// casi lo mismo que su armadura entre 60, y con 300 de armadura, casi nada.
const TOUGH: f64 = 3.5;
/// Quien pelea de lejos recibe menos golpes: aguantar le sirve menos que hacer daño.
const FAR: f64 = 0.75;
/// Quien me mata pesa más: con 4 muertes, un tercio del peso va según quién me mató; nunca más de la mitad.
const DEATHS: f64 = 8.0;
const KILLER_SHARE: f64 = 0.5;
/// Por menos de esto en ítems no se vuelve a base.
const WORTH: f64 = 700.0;
/// Si revive antes, no da tiempo de empujar la oleada y volver a base (el regreso tarda 8 s).
const AWAY_S: f64 = 12.0;
/// Hasta aquí se habla de la línea.
const LANE_CALLS_S: f64 = 1200.0;
const LOW_HEALTH: f64 = 0.35;
/// Con menos de esto en armadura o RM de sus ítems, un enemigo todavía es blando.
const SOFT: f64 = 40.0;
/// La armadura o la RM de un ítem sirve si protege de al menos esta parte de su daño.
const USEFUL: f64 = 0.35;
const POTION: &str = "2003";
const ELIXIR_GOLD: f64 = 500.0;
const YELLOW: &str = "3340";
const FARSIGHT: &str = "3363";
const ORACLE: &str = "3364";

/// Campeones que se vuelven invisibles o ponen trampas que no se ven (wiki de LoL, «Stealth», diciembre de 2026): el
/// Lente del Oráculo los detecta. Sin los que se ocultan solo un instante.
const STEALTH: &[&str] = &["akali", "akshan", "evelynn", "jhin", "khazix", "nidalee", "pyke", "rengar", "shaco", "talon", "teemo", "twitch"];

/// Cuerpo a cuerpo con un salto o una embestida: sin botas igual llegan. Los demás solo las cambian por un ítem que
/// también dé velocidad.
const MOBILE: &[&str] = &[
    "aatrox", "akali", "alistar", "ambessa", "amumu", "belveth", "braum", "briar", "camille", "diana", "ekko", "fiora", "fizz",
    "galio", "gnar", "gragas", "gwen", "irelia", "jarvaniv", "jax", "kassadin", "katarina", "kayn", "khazix", "kled", "ksante",
    "leesin", "leona", "malphite", "maokai", "masteryi", "monkeyking", "naafiri", "nautilus", "nilah", "nocturne", "ornn",
    "pantheon", "poppy", "pyke", "qiyana", "rakan", "reksai", "rell", "renekton", "rengar", "riven", "sejuani", "shaco", "shen",
    "shyvana", "sylas", "talon", "tryndamere", "vi", "viego", "warwick", "xinzhao", "yasuo", "yone", "zaahen", "zac", "zed",
];
/// Su daño o su habilidad principal sale de la velocidad de movimiento.
const NEEDS_BOOTS: &[&str] = &["hecarim", "singed"];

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
/// Después de la línea, los enemigos fedeados (3 asesinatos o más por encima de sus muertes) pesan al menos la mitad.
const FED_SHARE: f64 = 0.5;
/// Mi núcleo no va si los de mi clase lo juntan con mi build menos de la mitad de lo normal.
const CLASH: f64 = 0.5;
/// Desde cuánto más de lo normal se arma con uno de mis ítems para decir que va con él.
const GOES: f64 = 1.5;
/// Las estadísticas de mi campeón se mezclan con 20 partidas de su clase: las 21 de Yorick solas dicen poco.
const PRIOR: f64 = 20.0;
/// Con esta parte del ítem ya pagada en componentes, ya decidí armarlo.
const STARTED: f64 = 0.6;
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

fn my_style(me: &LivePlayer, champ: Option<&DdChamp>, all: Option<&RoleBuild>, cat: &Catalog) -> Style {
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
    // Data Dragon se equivoca con algunos (Qiyana, «mágica»; Locke, «físico»): manda lo que arma de verdad.
    let made = |k: &str| {
        let gives = |o: &&BuildOption| first_id(o).is_some_and(|id| cat.item(&id).is_some_and(|i| i.stat(k) > 0.0));
        all.map_or(0.0, |r| r.items.iter().filter(gives).map(|o| o.games).sum::<f64>())
    };
    let (ad, ap) = (made("FlatPhysicalDamageMod"), made("FlatMagicDamageMod"));
    let base = match base {
        Style::Ap if ad > 2.0 * ap => Style::Ad,
        Style::Ad | Style::Bruiser if ap > 2.0 * ad => Style::Ap,
        same => same,
    };
    // Los ítems ya comprados dicen si va AP o AD (Kai'Sa AP, Ezreal, etc.), salvo uno que mi campeón no arma nunca: ese es
    // un error, no otra forma de jugar.
    let known = |id: &String| all.is_none_or(|r| r.items.iter().any(|o| first_id(o).as_ref() == Some(id)));
    let mine: Vec<String> = ids(me).into_iter().filter(|id| !is_completed(id, cat.item(id)) || known(id)).collect();
    let s = Stats::of(&mine, cat);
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

/// Contra qué amenazas sirve un ítem por lo que hace (RULES). Lo que aguanta por su armadura y su RM depende de lo que ya
/// tengo: ver `Body`.
fn counters(id: &str, item: &DdItem, covered: &HashSet<Effect>) -> Profile {
    let armor = item.stat("FlatArmorMod");
    let mr = item.stat("FlatSpellBlockMod");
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
    special
}

/// Lo que aguanto: mi armadura, mi RM y mi vida de ahora.
#[derive(Clone, Copy)]
struct Body {
    armor: f64,
    mr: f64,
    hp: f64,
}

impl Body {
    /// Los números que da el juego; si no vienen, los del campeón a su nivel más sus ítems.
    fn of(game: &LiveGame, me: &LivePlayer, champ: Option<&DdChamp>, cat: &Catalog) -> Self {
        if let Some(s) = game.active_player.as_ref().and_then(|a| a.champion_stats).filter(|s| s.max_health > 0.0) {
            return Self { armor: s.armor, mr: s.magic_resist, hp: s.max_health };
        }
        let s = Stats::of(&ids(me), cat);
        let c = champ.map_or(DdStats::default(), |c| c.stats);
        let up = (if me.level > 0.0 { me.level } else { 11.0 }) - 1.0;
        let grown = |base: f64, per: f64| base + per * up * (0.7025 + 0.0175 * up);
        Self {
            armor: grown(c.armor, c.armorperlevel) + s.get("FlatArmorMod"),
            mr: grown(c.spellblock, c.spellblockperlevel) + s.get("FlatSpellBlockMod"),
            hp: (grown(c.hp, c.hpperlevel) + s.get("FlatHPPoolMod")).max(500.0),
        }
    }
    fn plus(self, armor: f64, mr: f64) -> Self {
        Self { armor: self.armor + armor, mr: self.mr + mr, ..self }
    }
    fn without(self, it: &DdItem) -> Self {
        Self { hp: self.hp - it.stat("FlatHPPoolMod"), ..self.plus(-it.stat("FlatArmorMod"), -it.stat("FlatSpellBlockMod")) }
    }
    /// Qué parte de su daño me entra, si `physical` y `magic` es cuánto hacen de cada uno.
    fn taken(self, physical: f64, magic: f64) -> f64 {
        let through = |r: f64| 100.0 / (100.0 + r.max(0.0));
        physical * through(self.armor) + magic * through(self.mr)
    }
}

/// Cuántas veces me mató cada enemigo y en cuántas muertes mías ayudó, como en el registro de muertes.
fn deaths_by(game: &LiveGame, me: &LivePlayer, enemies: &[&LivePlayer]) -> Vec<(u32, u32)> {
    let mine: Vec<&Event> = game.events.list.iter().filter(|e| e.name == "ChampionKill" && e.victim.as_deref().is_some_and(|v| named(me, v))).collect();
    let count = |f: &dyn Fn(&Event) -> bool| mine.iter().filter(|e| f(e)).count() as u32;
    enemies.iter().map(|p| (count(&|e| e.killer.as_deref().is_some_and(|k| named(p, k))), count(&|e| e.assisters.iter().any(|a| named(p, a))))).collect()
}

/// El juego solo cuenta lo de este momento: aquí se recuerda lo que se vio en la lectura anterior. Al completar su misión,
/// las botas del tirador pasan a otra casilla que no se ve; y con el inventario lleno, un elixir se toma al comprarlo, así
/// que solo se nota en el oro.
pub fn follow(prev: Option<&LiveGame>, now: &mut LiveGame) {
    let time = |g: &LiveGame| g.game_data.as_ref().and_then(|d| d.game_time).unwrap_or(0.0);
    let Some(prev) = prev.filter(|p| time(p) <= time(now)) else { return };
    now.seen = prev.seen.clone();
    let gold = |g: &LiveGame| g.active_player.as_ref().map_or(0.0, |a| a.current_gold);
    let spent = gold(prev) - gold(now);
    let (before, after) = (my_items(prev), my_items(now));
    let gone: Vec<i64> = before.iter().copied().filter(|i| !after.contains(i)).collect();
    let elixir = |i: &i64| (2138..=2140).contains(i);
    if (before == after && (400.0..=ELIXIR_GOLD + 20.0).contains(&spent)) || gone.iter().any(elixir) {
        now.seen.elixir = time(now) + 180.0;
    }
    // Al vender unas botas el oro sube al menos 600; la misión da 300.
    if spent > -600.0 {
        now.seen.gone.extend(gone.into_iter().filter(|i| !elixir(i)));
    }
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

/// Lo que falta pagar del ítem y de cada componente, en orden, gastando lo que tengo (dos Arcos y una Daga: la Daga va a
/// uno solo).
fn receipt<'a>(id: &str, cat: &'a Catalog, mine: &[String]) -> (f64, Vec<(&'a str, f64)>) {
    let item = cat.item(id).expect("los consejos salen del catálogo");
    let mut left = mine.to_vec();
    let parts: Vec<(&str, f64)> = item.from.iter().flatten().map(|c| (c.as_str(), shop_price(c, cat, &mut left))).collect();
    (item.gold.base + parts.iter().map(|p| p.1).sum::<f64>(), parts)
}

/// Lo que se puede comprar ya: el ítem entero o el componente más caro que alcanza.
fn affordable<'a>(id: &'a str, cat: &'a Catalog, mine: &[String], gold: f64) -> Option<&'a str> {
    let (need, parts) = receipt(id, cat, mine);
    if gold.floor() >= need {
        return Some(id);
    }
    // Si empatan, el primero de la receta (max_by da el último, por eso rev).
    parts.iter().rev().filter(|p| p.1 > 0.0 && p.1 <= gold.floor()).max_by(|a, b| a.1.total_cmp(&b.1)).map(|p| p.0)
}

fn gold_line(id: &str, cat: &Catalog, mine: &[String], gold: f64) -> Gold {
    let name = |id: &str| cat.item(id).map_or(id.to_string(), |i| i.name.clone());
    let (item, g) = (name(id), gold.floor());
    match affordable(id, cat, mine, gold) {
        Some(x) if x == id => Gold::Ready { item, gold: g },
        Some(part) => Gold::Next { part: name(part), item, gold: g },
        None => Gold::Short { item, gold: g, need: receipt(id, cat, mine).0 },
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
    owned: &HashSet<String>,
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
    if time >= 900.0 && !owned.iter().any(|id| is_boots(item(id))) && my_champ.is_none_or(|c| c.id != "Cassiopeia") {
        out.push(Note::NoBoots);
    }

    // Visión: la jungla desde el minuto 10, si le cabe. Los centinelas del soporte van a la casilla de su misión, que el
    // juego no muestra: no se sabe si lleva.
    let role = me.position.as_deref().unwrap_or("");
    if time >= 600.0 && slots(&mine, cat) < SLOTS && role == "JUNGLE" && !mine.iter().any(|id| id == CONTROL_WARD) {
        out.push(Note::ControlWard { item: name(CONTROL_WARD) });
    }
    // El amuleto: gratis de cambiar en base.
    if mine.iter().any(|id| id == YELLOW || id == FARSIGHT) {
        let index = champ_index(cat);
        let hides = |p: &LivePlayer| champ_of(&index, p).filter(|c| STEALTH.contains(&c.id.to_lowercase().as_str())).map(|c| c.name.clone());
        let hidden: Vec<String> = enemies.iter().filter_map(|p| hides(p)).take(3).collect();
        let rival = enemies.iter().any(|p| rivals(role, p.position.as_deref().unwrap_or("")) && hides(p).is_some());
        let covered = game.all_players.iter().any(|p| p.team == me.team && ids(p).iter().any(|id| id == ORACLE));
        let vision = matches!(role, "JUNGLE" | "UTILITY");
        let why = if !hidden.is_empty() && time >= 300.0 && (vision || rival || (!covered && (900.0..1200.0).contains(&time))) {
            Some(Vision::Stealth(hidden))
        } else if time >= 600.0 && (role == "UTILITY" || (role == "JUNGLE" && !covered)) {
            Some(Vision::Clear)
        } else {
            // shortcut: solo del minuto 20 al 23, para no repetirlo toda la partida a quien prefiere el amarillo. Arriba,
            // igual: a quien no le toca la visión se lo dice del 15 al 20.
            let far = matches!(role, "BOTTOM" | "MIDDLE") && ranged(my_champ) && me.level >= 9.0 && (1200.0..1380.0).contains(&time);
            (far && mine.iter().any(|id| id == YELLOW)).then_some(Vision::Far)
        };
        out.extend(why.map(|why| Note::Trinket { item: name(if why == Vision::Far { FARSIGHT } else { ORACLE }), why }));
    }
    out
}

/// Ataca de lejos.
pub fn ranged(champ: Option<&DdChamp>) -> bool {
    champ.is_some_and(|c| c.stats.attackrange > 300.0)
}

/// Casillas ocupadas, sin contar el amuleto.
fn slots(mine: &[String], cat: &Catalog) -> usize {
    mine.iter().filter(|id| cat.item(id).is_none_or(|i| !i.has("Trinket"))).count()
}

/// Qué soltar cuando no hay casilla, del que menos cuesta al que más: lo que se gasta, lo inicial (Doran, Sacrificar), el
/// centinela y un componente que no sirve para nada de lo que sugiero (`useful`). Los ítems de soporte y de jungla se
/// quedan. El número es el orden: 3 es el componente.
fn spare<'a>(mine: &'a [String], cat: &Catalog, useful: impl Fn(&str) -> bool) -> Option<(u8, &'a String, Room)> {
    let kind = |id: &String| {
        let i = cat.item(id).filter(|i| i.gold.total > 0.0 && !i.has("GoldPer") && !i.has("Trinket") && !i.has("Boots"))?;
        let part = i.into.as_ref().is_some_and(|v| !v.is_empty());
        match () {
            _ if i.has("Vision") => Some((2, Room::Place)),
            _ if id == COOKIE || (i.has("Consumable") && !i.has("Active")) => Some((0, Room::Use)),
            // La Poción Reutilizable no se acaba: se vende, como los Doran.
            _ if i.has("Consumable") || (i.has("Lane") && !part && i.gold.total <= 500.0) => Some((1, Room::Sell)),
            _ if part && id != TEAR && !useful(id) => Some((3, Room::Sell)),
            _ => None,
        }
    };
    let price = |id: &str| cat.item(id).map_or(0.0, |i| i.gold.total);
    mine.iter().filter_map(|id| kind(id).map(|(n, how)| (n, id, how))).min_by(|a, b| a.0.cmp(&b.0).then(price(a.1).total_cmp(&price(b.1))))
}

/// Todas las casillas con ítems terminados, botas mejoradas o el ítem de soporte.
fn complete(mine: &[String], cat: &Catalog) -> bool {
    slots(mine, cat) >= SLOTS
        && mine.iter().filter_map(|id| Some((id, cat.item(id)?))).all(|(id, i)| {
            // Los que se transforman (Muramaná) no se compran, pero están terminados.
            let evolved = !i.gold.purchasable && i.gold.total >= 2000.0;
            i.has("Trinket") || i.has("GoldPer") || (i.has("Boots") && id != "1001") || is_completed(id, Some(i)) || evolved
        })
}

/// Hace daño.
fn deals(i: &DdItem) -> bool {
    i.stat("FlatPhysicalDamageMod") > 0.0 || i.stat("FlatMagicDamageMod") > 0.0 || ["Damage", "CriticalStrike", "AttackSpeed", "SpellDamage"].iter().any(|t| i.has(t))
}

fn guards(i: &DdItem) -> bool {
    i.stat("FlatArmorMod") > 0.0 || i.stat("FlatSpellBlockMod") > 0.0 || i.stat("FlatHPPoolMod") > 0.0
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

pub fn advise(game: &LiveGame, cat: &Catalog, builds: Option<&Builds>, prev: &[String], focus: &str) -> Option<Advice> {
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
    // Con un enemigo fedeado hay a quién contrarrestar aunque yo vaya muy por delante de los demás: el equipo pesa al
    // menos como uno parejo conmigo y el fedeado se lleva su parte.
    let fed: Vec<bool> = enemies.iter().map(|e| e.scores.kills - e.scores.deaths >= 3.0).collect();
    if !laning && fed.contains(&true) {
        let in_fed: f64 = weights.iter().zip(&fed).filter(|x| *x.1).map(|x| x.0).sum();
        let share = if in_fed < total { (in_fed / total).max(FED_SHARE) } else { 1.0 };
        for (w, &f) in weights.iter_mut().zip(&fed) {
            *w *= total.max(1.0) * if f { share / in_fed } else { (1.0 - share) / (total - in_fed) };
        }
    }
    // Quien me viene matando pesa más, vaya como vaya en el marcador.
    let killers = deaths_by(game, me, &enemies);
    let hits: Vec<f64> = killers.iter().map(|k| k.0 as f64 + k.1 as f64 / 2.0).collect();
    let all_hits: f64 = hits.iter().sum();
    if all_hits > 0.0 {
        let deaths = killers.iter().map(|k| k.0 as f64).sum::<f64>();
        let share = (deaths / (deaths + DEATHS)).min(KILLER_SHARE);
        let sum: f64 = weights.iter().sum();
        for (w, h) in weights.iter_mut().zip(&hits) {
            *w = (1.0 - share) * *w + share * sum * h / all_hits;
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

    let mut owned: HashSet<String> = ids(me).into_iter().collect();
    // Las botas del tirador, en la casilla de la misión: las que tenía o, si Coach se abrió después, unas cualquiera.
    if my_pos == "BOTTOM" && !owned.iter().any(|id| is_boots(cat.item(id))) {
        let had = game.seen.gone.iter().rev().map(|i| i.to_string()).find(|id| is_boots(cat.item(id)) && id != "1001");
        owned.extend(had.or((time >= 900.0).then(|| "3006".into())));
    }
    let owned = owned;
    // Cortacuras: no hace falta si en mi equipo ya hay uno armándose por cada curador enemigo.
    let healers = profiles.iter().filter(|pr| pr[Healing as usize] >= 0.5).count();
    let arming = game
        .all_players
        .iter()
        .enumerate()
        .filter(|(i, p)| p.team == me.team && *i != me_i && ids(p).iter().any(|id| rules(id).contains(&AntiHeal)))
        .count();
    let cover = |own: &HashSet<String>| -> HashSet<Effect> {
        let team = (arming > 0 && healers <= arming).then_some(AntiHeal);
        own.iter().flat_map(|id| rules(id).iter().copied()).chain(team).collect()
    };
    let covered = cover(&owned);
    let my_champ = champ_of(&index, me);
    let partype = my_champ.map_or("maná".to_string(), |c| c.partype.to_lowercase());
    let uses_mana = partype == "mana" || partype == "maná";
    let (roles, all) = champ_builds(builds, my_champ);
    let style = my_style(me, my_champ, all, cat);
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
    // Qué va con mi build: lo que arma mi campeón, según lo que suelen juntar los de su clase con lo que ya terminé.
    let mine = ids(me);
    let done: Vec<&String> = mine.iter().filter(|id| is_completed(id, cat.item(id))).collect();
    let class = my_champ.and_then(|c| c.tags.first()).and_then(|t| builds?.together.get(t));
    let goes_in = |own: &[&String], id: &str| class.map_or(1.0, |t| own.iter().map(|o| t.lift(o, id)).product::<f64>());
    let goes = |id: &str| goes_in(&done, id);
    let share_of = |id: &str| role.map_or(0.0, |r| r.items.iter().find(|o| first_id(o).as_deref() == Some(id)).map_or(0.0, |o| o.games) / r.games);
    let likely_in = |own: &[&String], id: &str| {
        let Some(t) = class else { return share_of(id) };
        // Los de la Lágrima de la Diosa (Manamune), solo en quien los arma.
        if share_of(id) == 0.0 && made_from(cat, id, TEAR) {
            return 0.0;
        }
        let games = role.map_or(0.0, |r| r.games);
        // Un ítem que mi campeón casi no arma dice que voy por otro camino: lo que va con él cuenta doble.
        let odd: f64 = own.iter().filter(|o| share_of(o) < MIN_BUILT_STATS).map(|o| t.lift(o, id)).product();
        (share_of(id) * games + PRIOR * t.count(id) / t.games) / (games + PRIOR) * goes_in(own, id) * odd
    };
    let likely = |id: &str| likely_in(&done, id);
    let item_ref = |id: &str| {
        let it = cat.item(id);
        let full = it.map_or(format!("{id}.png"), |i| i.image.full.clone());
        ItemRef { id: id.into(), name: it.map_or(id.into(), |i| i.name.clone()), icon: format!("{DDRAGON}/cdn/{}/img/item/{full}", cat.version) }
    };
    let tip = |id: &str, reason: Option<Reason>, share: Option<f64>| {
        let r = item_ref(id);
        Tip { id: r.id, name: r.name, icon: r.icon, reason, share, with: None, started: false, gives: None }
    };

    let part = |v: &Profile, t: Threat| v[t as usize] * team[t as usize];
    let top = |v: &Profile| THREATS[1..].iter().fold(THREATS[0], |a, &t| if part(v, t) > part(v, a) { t } else { a });
    // Cuánto sirve contra el enemigo, contra qué y si es por un efecto especial.
    // Lo que aguanta: cuánto menos daño suyo me entra si le sumo la armadura y la RM del ítem a las que ya tengo.
    let body = Body::of(game, me, my_champ, cat);
    let (physical, magic) = (team[Physical as usize], team[Magic as usize]);
    let tough = TOUGH * if ranged(my_champ) { FAR } else { 1.0 };
    let tougher = |b: Body, armor: f64, mr: f64| match b.plus(armor, mr).taken(physical, magic) {
        after if after > 0.0 => tough * (physical + magic) * (b.taken(physical, magic) / after - 1.0),
        _ => 0.0,
    };
    let against = |id: &str, item: &DdItem, covered: &HashSet<Effect>, body: Body| {
        let special = counters(id, item, covered);
        let s = top(&special);
        let on_point = part(&special, s) >= 0.1;
        let (armor, mr) = resists(id, item);
        let effects = THREATS.iter().map(|&t| part(&special, t)).sum::<f64>();
        let score = (tougher(body, armor, mr) + effects) * fit(item, style, uses_mana, crit);
        let stats = if tougher(body, 0.0, mr) > tougher(body, armor, 0.0) { Magic } else { Physical };
        // El motivo es el efecto especial del ítem si pesa algo (Corazón de Hielo: velocidad de ataque, no armadura).
        (score, if on_point { s } else { stats }, on_point)
    };
    // Con datos del parche, solo lo que este campeón arma de verdad (botas incluidas: Yone, Grebas del Berserker) o lo que
    // va con mi build. Contra mucho control, la tenacidad entra aunque casi no la arme; con «Hacer counter», todo lo que
    // tenga un efecto contra ellos.
    let suits = |own: &[&String], id: &str, on_point: bool| {
        let min = if rules(id).is_empty() { MIN_BUILT_STATS } else { MIN_BUILT };
        built(id) >= min || likely_in(own, id) >= MIN_BUILT_STATS || (focus == "counter" && on_point) || (many_cc && rules(id).contains(&AntiCc))
    };
    let mut scored: Vec<(String, f64, Threat)> = candidates(cat, &owned)
        .into_iter()
        .filter_map(|(id, item)| {
            let (score, best, on_point) = against(&id, item, &covered, body);
            if !suits(&done, &id, on_point) {
                return None;
            }
            // Manda el enemigo; mi build desempata: lo que va con ella vale hasta un 25 % más y lo que choca, la mitad.
            let keep = if prev.contains(&id) { KEEP } else { 1.0 } * goes(&id).clamp(0.5, 1.25);
            let score = score * keep;
            (score >= MIN_SCORE).then_some((id, score, best))
        })
        .collect();
    scored.sort_by(|a, b| desc(a.1, b.1));

    let name = |e: &LivePlayer| champ_of(&index, e).map_or(e.champion_name.clone(), |c| c.name.clone());
    let champ = name(me);
    // Se nombra al que más se nota en el marcador (K/D/A), no al que más oro lleva en ítems:
    // una Lux 8/12/14 de soporte puede tener más oro que un Fizz 11/5/6.
    let kda = |p: &LivePlayer| (p.scores.kills + p.scores.assists / 2.0 + 1.0) / (p.scores.deaths + 1.0);
    let reason = |id: &str, best: Threat| {
        let t = best as usize;
        // Vida, armadura y RM: manda lo tanque que es, no cómo le va (un Sion 2/4 sigue teniendo más vida que una Morgana 3/0).
        // El control, igual: no depende de cómo le va.
        let tank = matches!(best, Armor | Mr | Health | Cc);
        let rank = |j: usize| if tank { profiles[j][t] } else { profiles[j][t] * kda(enemies[j]) * (1.0 + killers[j].0 as f64 / 3.0) };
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
        let mut r = Reason { threat: best, champs, fed, female, mixed: None, killer: None };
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
        if matches!(best, Physical | Magic | PhysicalBurst | MagicBurst | Crit | AttackSpeed) {
            let shown = |j: usize| named.contains(&j) || r.mixed.as_ref().is_some_and(|m| m.physical.iter().chain(&m.magic).any(|c| *c == name(enemies[j])));
            r.killer = (0..enemies.len()).filter(|&j| shown(j) && killers[j].0 >= 2).max_by_key(|&j| killers[j].0).map(|j| (name(enemies[j]), killers[j].0));
        }
        r
    };
    // Más daño les duele más a los que casi no llevan armadura o RM en sus ítems.
    let soft = |ap: bool| {
        let (stat, threat) = if ap { ("FlatSpellBlockMod", LowMr) } else { ("FlatArmorMod", LowArmor) };
        let mut list: Vec<usize> = (0..enemies.len()).filter(|&j| Stats::of(&ids(enemies[j]), cat).get(stat) < SOFT).collect();
        list.sort_by(|&a, &b| desc(powers[a], powers[b]));
        let mut champs: Vec<String> = vec![];
        for n in list.into_iter().map(|j| name(enemies[j])) {
            if !champs.contains(&n) {
                champs.push(n);
            }
        }
        champs.truncate(3);
        (!champs.is_empty()).then_some(Reason { threat, champs, fed: false, female: false, mixed: None, killer: None })
    };
    let gold = |tips: &[Tip]| tips.first().map(|t| gold_line(&t.id, cat, &mine, ap.current_gold));
    // Con el inventario lleno, lo que se compra ahora (el primer consejo o el componente para el que alcanza) necesita una
    // casilla, salvo que se arme con algo que ya tengo.
    let make_room = |tips: &mut Vec<Tip>, notes: &mut Vec<Note>| {
        let Some(first) = tips.first().map(|t| t.id.clone()) else { return };
        let uses = |id: &str| mine.iter().any(|o| made_from(cat, id, o));
        if slots(&mine, cat) < SLOTS || uses(affordable(&first, cat, &mine, ap.current_gold).unwrap_or(&first)) {
            return;
        }
        let found = spare(&mine, cat, |id| tips.iter().any(|t| made_from(cat, &t.id, id)));
        // Antes de vender un componente, mejor comprar otro de los consejos que se arme con lo que tengo.
        if found.is_none_or(|f| f.0 == 3) && let Some(i) = tips.iter().position(|t| uses(&t.id)) {
            tips[..=i].rotate_right(1);
            return;
        }
        // Soltar algo sin oro para comprar solo quita lo que da: se avisa cuando alcanza, contando lo que devuelve la venta, y
        // lo nuevo vale más. Un Doran da más de lo que cuesta: lo que lo reemplaza tiene que costar el doble.
        let Some((kind, id, how)) = found else { return };
        let price = |id: &str| cat.item(id).map_or(0.0, |i| i.gold.total);
        let refund = if how == Room::Sell { cat.item(id).map_or(0.0, |i| i.gold.sell) } else { 0.0 };
        let Some(next) = affordable(&first, cat, &mine, ap.current_gold + refund) else { return };
        if how != Room::Sell || price(next) >= price(id) * if kind == 1 { 2.0 } else { 1.0 } {
            notes.push(Note::Room { item: item_ref(id).name, next: item_ref(next).name, how });
        }
    };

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
    let mut notes = notes(game, me, my_champ, style, &team, &enemies, cat, &owned, &built);
    let win = theirs.first().map(|&enemy| WinCondition {
        me: ours.iter().any(|&p| std::ptr::eq(p, me)),
        allies: ours.iter().filter(|&&p| !std::ptr::eq(p, me)).map(|&p| player(p)).collect(),
        ours: our_kind,
        objectives: objectives(game, enemy).into_iter().take(2).collect(),
        enemy: player(enemy),
        theirs: their_kind,
    });

    // Para qué volver a base: lo mejor de `id` que alcanza ahora o, si nada que valga la pena alcanza, lo más barato y cuánto
    // falta.
    let goal = |id: &str| {
        let (need, parts) = receipt(id, cat, &mine);
        let g = ap.current_gold.floor();
        let all: Vec<(&str, f64)> = parts.into_iter().filter(|p| p.1 >= WORTH).chain([(id, need)]).collect();
        let can = all.iter().filter(|x| x.1 <= g).max_by(|a, b| a.1.total_cmp(&b.1));
        let (id, price) = can.or(all.iter().min_by(|a, b| a.1.total_cmp(&b.1))).copied().unwrap_or((id, need));
        (item_ref(id).name, (price - g).max(0.0))
    };
    let health = ap.champion_stats.filter(|s| s.max_health > 0.0).map_or(1.0, |s| s.current_health / s.max_health);
    // Lo que vale solo ahora. El juego no dice dónde están los súbditos ni los enemigos: solo quién está muerto, por cuánto
    // tiempo, mi vida y mi oro.
    let call = |tips: &[Tip]| -> Option<Note> {
        if me.is_dead {
            return None;
        }
        let away = |j: usize| enemies[j].is_dead && enemies[j].respawn_timer >= AWAY_S;
        let female = |list: &[usize]| list.iter().all(|&j| champ_of(&index, enemies[j]).is_some_and(|c| FEMALE.contains(&c.id.to_lowercase().as_str())));
        let facing: Vec<usize> = (0..enemies.len()).filter(|&j| lane[j]).collect();
        let dead = (0..enemies.len()).filter(|&j| away(j)).count() as u32;
        let alive = game.all_players.iter().filter(|p| p.team == me.team && !p.is_dead).count();
        if dead >= 3 && alive >= 3 {
            return Some(Note::Objective { dead, baron: time >= 1200.0 });
        }
        let down = !facing.is_empty() && facing.iter().all(|&j| away(j));
        if my_pos == "JUNGLE" {
            return (down && time >= 180.0).then(|| Note::Invade { champ: name(enemies[facing[0]]), female: female(&facing) });
        }
        if time >= LANE_CALLS_S {
            return None;
        }
        let (buy, short) = goal(&tips.first()?.id);
        if down {
            let champs = facing.iter().map(|&j| name(enemies[j])).collect();
            let female = female(&facing);
            return Some(if short > 0.0 { Note::Stay { champs, female, item: buy, short } } else { Note::Recall { when: When::RivalDead { champs, female }, buy } });
        }
        if short > 0.0 {
            return None;
        }
        let whole = time < LANE_S && buy == tips[0].name;
        if health <= LOW_HEALTH {
            return Some(Note::Recall { when: When::LowHealth, buy });
        }
        let rivals = facing.iter().filter(|&&j| !enemies[j].is_dead).map(|&j| name(enemies[j])).collect();
        whole.then_some(Note::Recall { when: When::Gold { rivals }, buy })
    };
    // Sin pociones en línea y con poca vida, si no hay nada más urgente que decir.
    let thirsty = (START_S..LANE_S).contains(&time)
        && !matches!(my_pos, "" | "JUNGLE")
        && health < 0.7
        && slots(&mine, cat) < SLOTS
        && ap.current_gold >= 50.0
        && !mine.iter().any(|id| id == COOKIE || cat.item(id).is_some_and(|i| i.has("Consumable") && i.has("HealthRegen")));
    let finish = |title: Title, mut tips: Vec<Tip>, gold: Option<Gold>, mut notes: Vec<Note>| {
        // Quién me viene matando se dice una vez, en el primer ítem que protege de él.
        let mut said: HashSet<String> = HashSet::new();
        for r in tips.iter_mut().filter_map(|t| t.reason.as_mut()) {
            r.killer = r.killer.take().filter(|k| said.insert(k.0.clone()));
        }
        notes.extend(call(&tips));
        if notes.is_empty() && thirsty {
            notes.push(Note::Potion { item: item_ref(POTION).name });
        }
        notes.sort_by_key(Note::rank);
        notes.truncate(MAX_NOTES);
        Some(Advice { champ: champ.clone(), title, start: vec![], tips, gold, win: win.clone(), notes })
    };

    if let (Some(role), true) = (role, time < START_S) {
        return Some(Advice {
            champ: champ.clone(),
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

    // Lo que ya empecé a armar. Si los mismos componentes sirven para varios, el que más va con mi build.
    let free: HashSet<String> = candidates(cat, &owned).into_iter().map(|x| x.0).collect();
    let boots = |id: &str| is_tier2_boots(cat.item(id));
    let paid = |id: &str| 1.0 - shop_price(id, cat, &mut mine.clone()) / cat.item(id).map_or(1.0, |i| i.gold.total);
    let started = free
        .iter()
        .filter(|id| !boots(id))
        .filter(|id| paid(id) >= STARTED)
        .max_by(|a, b| likely(a).total_cmp(&likely(b)).then(b.cmp(a)))
        .map(|id| Tip { started: true, ..tip(id, scored.iter().find(|x| &x.0 == id).map(|x| reason(id, x.2)), None) });

    // Antes del primer ítem completo: lo que más se compra primero; si además contrarresta, con su motivo.
    let mut first: Vec<String> = if owned.iter().any(|id| is_completed(id, cat.item(id))) {
        vec![]
    } else {
        role.map_or(&[][..], |r| &r.first[..])
            .iter()
            .filter_map(first_id)
            .filter(|id| !owned.contains(id) && !blocked(cat, &owned, id) && cat.item(id).is_some())
            .collect()
    };
    if let (Some(role), false) = (role, first.is_empty()) {
        let points = |id: &String| scored.iter().find(|x| &x.0 == id).map_or(0.0, |x| x.1);
        if focus == "counter" {
            first.sort_by(|a, b| desc(points(a), points(b)));
        }
        first.retain(|id| started.as_ref().is_none_or(|s| &s.id != id));
        let options = first
            .iter()
            .map(|id| {
                let hit = scored.iter().find(|x| &x.0 == id);
                let share = role.first.iter().find(|o| first_id(o).as_ref() == Some(id)).map_or(0.0, |o| o.games) / role.games;
                tip(id, hit.map(|h| reason(id, h.2)), Some(share))
            });
        let mut tips: Vec<Tip> = started.into_iter().chain(options).take(MAX_TIPS).collect();
        make_room(&mut tips, &mut notes);
        let gold = gold(&tips);
        return finish(Title::First, tips, gold, notes);
    }

    // Lo de mi build: lo que arma mi campeón y lo que va muy bien con lo que ya terminé.
    let goes_with = |own: &[&String], id: &str| own.iter().map(|o| (*o, class.map_or(1.0, |t| t.lift(o, id)))).filter(|x| x.1 >= GOES).max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0.clone());
    // De qué parte de su daño protege la armadura o la RM de un ítem; None si no da ninguna.
    let shields = |id: &str, it: &DdItem| {
        let (armor, mr) = resists(id, it);
        let from = (if armor > 0.0 { physical } else { 0.0 }) + (if mr > 0.0 { magic } else { 0.0 });
        (armor + mr > 0.0).then_some(from / (physical + magic).max(f64::EPSILON))
    };
    // El motivo es de esta partida, no de las estadísticas: contra quién protege, con qué ítem mío va o a quién le duele más.
    let build_tip = |own: &[&String], id: &str| {
        let Some(it) = cat.item(id) else { return tip(id, None, None) };
        if shields(id, it).is_some_and(|part| part >= USEFUL) {
            return tip(id, Some(reason(id, against(id, it, &covered, body).1)), None);
        }
        if let Some(o) = goes_with(own, id) {
            return Tip { with: cat.item(&o).map(|i| i.name.clone()), ..tip(id, None, None) };
        }
        let why = if deals(it) { soft(it.stat("FlatMagicDamageMod") > 0.0) } else { None };
        let gives = why.is_none().then_some(if deals(it) { Gives::Damage } else { Gives::Life });
        Tip { gives, ..tip(id, why, None) }
    };

    // Build completa: ya no cabe nada, así que el único consejo es cambiar el que menos me sirve por el que más ganaría en
    // su lugar. Cada uno vale lo que hace contra el enemigo más lo que va con el resto de mi build, según el enfoque. Sin
    // estadísticas no se sabe qué va con mi build: no se pide vender nada.
    if class.is_some() && complete(&mine, cat) {
        notes.retain(|n| *n != Note::NoBoots);
        let (vs, mine_too) = match focus {
            "counter" => (1.0, 0.5),
            "comfort" => (0.5, 1.0),
            _ => (1.0, 1.0),
        };
        // Primero lo que mi campeón no arma; si todo le sirve, el cambio con el que más gana.
        let mut best: Option<((bool, f64), &String, Tip, Why)> = None;
        // Las botas también se cambian al final por un sexto ítem, si llego igual a las peleas. Las del mid mejoraron con su
        // misión y las del tirador no ocupan casilla: esas se quedan. Quien pelea de lejos las necesita para que no lo alcancen.
        let id_of = my_champ.map_or(String::new(), |c| c.id.to_lowercase());
        let walks = !matches!(my_pos, "TOP" | "JUNGLE" | "UTILITY") || ranged(my_champ) || NEEDS_BOOTS.contains(&id_of.as_str());
        let mobile = MOBILE.contains(&id_of.as_str());
        let feet = mine.iter().filter(|id| !walks && boots(id));
        for old in done.iter().copied().filter(|id| !GROWS.contains(&id.as_str())).chain(feet) {
            let feet = boots(old);
            let own: Vec<&String> = done.iter().copied().filter(|o| *o != old).collect();
            // El núcleo de mi campeón se queda, si va con lo demás.
            if !feet && share_of(old) >= CORE && goes_in(&own, old) >= CLASH {
                continue;
            }
            let rest: HashSet<String> = owned.iter().filter(|o| *o != old).cloned().collect();
            let covered = cover(&rest);
            let Some(it) = cat.item(old) else { continue };
            // Sin él, lo que aguanto; lo que da cada uno se mide desde ahí. La vida también cuenta: los dos la dan.
            let body = body.without(it);
            let worth = |score: f64, id: &str, i: &DdItem| {
                let life = tough * (physical + magic) * i.stat("FlatHPPoolMod") / body.hp.max(500.0) * fit(i, style, uses_mana, crit);
                vs * (score + life) + mine_too * likely_in(&own, id).min(1.0)
            };
            let now = if feet {
                let guard = tougher(body, it.stat("FlatArmorMod"), it.stat("FlatSpellBlockMod"));
                vs * (guard + FEET * (against(old, it, &covered, body).0 - guard)) + MOVE
            } else {
                worth(against(old, it, &covered, body).0, old, it)
            };
            // Daño por daño y defensa por defensa, salvo que venda las botas o algo que no le sirve (poder de habilidad en un
            // campeón físico). Que en Challenger lo armen poco no alcanza para venderlo.
            let odd = !feet && fit(it, style, uses_mana, crit) == 0.0 && built(old) < MIN_BUILT_STATS;
            for (id, new) in candidates(cat, &rest) {
                let swaps = if feet { mobile || new.has("NonbootsMovement") } else { odd || if deals(it) { deals(new) } else { guards(new) } };
                if &id == old || boots(&id) || !swaps {
                    continue;
                }
                let (score, threat, on_point) = against(&id, new, &covered, body);
                if !(suits(&own, &id, on_point) || (odd && share_of(&id) > 0.0)) || fit(new, style, uses_mana, crit) == 0.0 {
                    continue;
                }
                let moves = if feet && new.has("NonbootsMovement") { MOVE_BACK } else { 0.0 };
                let value = (worth(score, &id, new) + moves) * if prev.contains(&id) { KEEP } else { 1.0 };
                let gain = value - now;
                // Cambiar cuesta oro: que responda al enemigo y se note, salvo que lo viejo no le sirva a mi campeón.
                let clear = odd || (score >= MIN_SCORE && gain >= MIN_SCORE);
                if value >= if feet && my_pos != "JUNGLE" { SWAP_FEET } else { SWAP } * now && gain > 0.0 && clear && best.as_ref().is_none_or(|b| (odd, gain) > b.0) {
                    let new = if score >= MIN_SCORE { tip(&id, Some(reason(&id, threat)), None) } else { build_tip(&own, &id) };
                    let why = match &new.reason {
                        _ if odd => Why::Unfit,
                        Some(r) if matches!(r.threat, Physical | Magic) => {
                            let now = Body::of(game, me, my_champ, cat);
                            let (armor, mr) = (now.armor.round() as u32, now.mr.round() as u32);
                            let magic = r.threat == Magic;
                            let champs = match &r.mixed {
                                Some(m) if magic => m.magic.clone(),
                                Some(m) => m.physical.clone(),
                                None => r.champs.clone(),
                            };
                            Why::Resist { magic, champs, have: if magic { mr } else { armor }, other: if magic { armor } else { mr } }
                        }
                        Some(r) => Why::Enemy(r.clone()),
                        None => new.with.clone().map_or(Why::Gives(new.gives.unwrap_or(Gives::Damage)), Why::With),
                    };
                    best = Some(((odd, gain), old, new, why));
                }
            }
        }
        let (mut tips, mut gold) = (vec![], None);
        let note = match best {
            Some((_, old, new, why)) => {
                let refund = cat.item(old).map_or(0.0, |i| i.gold.sell);
                let (have, need) = (ap.current_gold.floor(), cat.item(&new.id).map_or(0.0, |i| i.gold.total) - refund);
                let item = new.name.clone();
                gold = Some(if have >= need { Gold::Ready { item, gold: have } } else { Gold::Short { item, gold: have, need } });
                let old = item_ref(old).name;
                // «No le sirve a mi campeón: considera venderlo» ya lo dice este aviso.
                notes.retain(|n| !matches!(n, Note::Unfit { item, .. } if *item == old));
                let note = Note::Swap { item: old, next: new.name.clone(), refund, short: (need - have).max(0.0), why };
                tips.push(new);
                note
            }
            // Ya no hay en qué gastar: un elixir, que con el inventario lleno se toma al comprarlo. Dura 3 minutos.
            None if ap.current_gold >= ELIXIR_GOLD && me.level >= 9.0 && time >= game.seen.elixir => {
                let kind = match style {
                    Style::Tank => Elixir::Iron,
                    Style::Bruiser if many_cc => Elixir::Iron,
                    Style::Ap => Elixir::Sorcery,
                    _ => Elixir::Wrath,
                };
                let id = match kind {
                    Elixir::Iron => "2138",
                    Elixir::Sorcery => "2139",
                    Elixir::Wrath => "2140",
                };
                Note::Elixir { item: item_ref(id).name, gives: kind }
            }
            None => Note::Done,
        };
        notes.push(note);
        return finish(Title::Counter, tips, gold, notes);
    }

    // Del más importante al menos. 1: las botas si no tengo: las que mejor contrarrestan entre las que arma mi
    // campeón o, si ninguna lo hace, las que más arma. 2: lo que ya empecé. Luego, según el enfoque, lo que contrarresta
    // y lo que va con mi build, hasta completar tres: el panel nunca queda sin ítems.
    let mut tips: Vec<Tip> = match scored.iter().find(|x| boots(&x.0)) {
        Some((id, _, best)) => vec![tip(id, Some(reason(id, *best)), None)],
        None => role
            .and_then(|r| r.boots.iter().filter_map(|o| Some((first_id(o)?, o.games / r.games))).find(|x| free.contains(&x.0)))
            .map(|(id, _)| Tip { gives: Some(Gives::Speed), ..tip(&id, None, None) })
            .into_iter()
            .collect(),
    };
    tips.extend(started);
    let rank = |id: &str| role.and_then(|r| r.items.iter().position(|o| first_id(o).as_deref() == Some(id)));
    let mut build: Vec<(&String, f64)> = free
        .iter()
        .filter(|id| !boots(id) && (share_of(id) > 0.0 || (goes_with(&done, id).is_some() && cat.item(id).is_some_and(|i| fit(i, style, uses_mana, crit) > 0.0))))
        // Por más que mi campeón lo arme siempre, la armadura contra magos (o la RM contra físicos) va al final.
        .map(|id| (id, likely(id) * if cat.item(id).is_some_and(|i| !deals(i) && shields(id, i).is_some_and(|p| p < USEFUL)) { 0.05 } else { 1.0 }))
        .filter(|x| x.1 > 0.0)
        .collect();
    build.sort_by(|a, b| desc(a.1, b.1).then(desc(share_of(a.0), share_of(b.0))).then(rank(a.0).cmp(&rank(b.0))).then(a.0.cmp(b.0)));
    // Los tres se pueden tener juntos: nada del grupo de otro ya sugerido (Cuchilla Oscura y Recordatorio Mortal).
    let clash = |tips: &[Tip], id: &str| tips.iter().any(|t| t.id == id) || blocked(cat, &tips.iter().map(|t| t.id.clone()).collect(), id);
    // Equilibrado: su núcleo si va con mi build, dos contra el enemigo y uno de mi build. «Sinergia» es de la selección:
    // en partida, igual. Hacer counter: contra el enemigo. Tu principal: dos de mi build y uno contra el enemigo.
    if let Some(&(id, _)) = build.iter().find(|x| share_of(x.0) >= CORE && goes(x.0) >= CLASH && focus != "counter" && !clash(&tips, x.0)) {
        tips.push(build_tip(&done, id));
    }
    let plan: &[(bool, usize)] = match focus {
        "counter" => &[(true, 3), (false, 3)],
        "comfort" => &[(false, 2), (true, 3), (false, 3)],
        _ => &[(true, 2), (false, 3), (true, 3)],
    };
    for &(versus, upto) in plan {
        if versus {
            while tips.len() < MAX_TIPS {
                let seen: Vec<Threat> = tips.iter().filter(|t| !boots(&t.id)).filter_map(|t| t.reason.as_ref()).map(|r| r.threat).collect();
                if seen.len() >= upto {
                    break;
                }
                // Contra el control alcanza con una fuente de tenacidad (las Botas de Mercurio ya cuentan).
                let tenacity = tips.iter().any(|t| rules(&t.id).contains(&AntiCc));
                // Si puntúan parecido, antes lo que cubre otra amenaza (curación, críticos…) que dos contra lo mismo.
                // Se compran en orden: el segundo ya cuenta con la armadura y la RM que da el primero.
                let then = tips.iter().filter_map(|t| cat.item(&t.id).map(|i| resists(&t.id, i))).fold(body, |b, (armor, mr)| b.plus(armor, mr));
                let points = |x: &(String, f64, Threat)| {
                    let worth = |b: Body| cat.item(&x.0).map_or(0.0, |i| against(&x.0, i, &covered, b).0);
                    x.1 * worth(then) / worth(body).max(f64::EPSILON) * if seen.contains(&x.2) { 1.0 } else { KEEP }
                };
                let next = scored.iter().filter(|x| !boots(&x.0) && !(x.2 == Cc && tenacity) && !clash(&tips, &x.0)).rev().max_by(|a, b| points(a).total_cmp(&points(b)));
                let Some((id, _, best)) = next else { break };
                tips.push(tip(id, Some(reason(id, *best)), None));
            }
        } else {
            for &(id, _) in &build {
                if tips.len() < MAX_TIPS.min(upto) && !clash(&tips, id) {
                    tips.push(build_tip(&done, id));
                }
            }
        }
    }
    if tips.iter().any(|t| boots(&t.id)) {
        notes.retain(|n| *n != Note::NoBoots);
    }
    make_room(&mut tips, &mut notes);
    let gold = gold(&tips);
    finish(Title::Counter, tips, gold, notes)
}
