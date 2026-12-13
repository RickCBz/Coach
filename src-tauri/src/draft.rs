//! Recomendación en la selección de campeones: qué elegir de tu pool y qué banear.
//! Solo usa lo que el cliente muestra: picks fijados, bans y lo que marcan tus aliados.

use crate::coach::{desc, Catalog, DdChamp, DDRAGON};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    sync::OnceLock,
};

/// Lo que manda el cliente en /lol-champ-select/v1/session (solo lo que se usa).
#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Seat {
    pub cell_id: i64,
    pub assigned_position: Option<String>,
    pub champion_id: i64,
    pub champion_pick_intent: Option<i64>,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Action {
    pub actor_cell_id: i64,
    #[serde(rename = "type")]
    pub kind: String,
    pub champion_id: i64,
    pub completed: bool,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Session {
    pub local_player_cell_id: i64,
    pub my_team: Vec<Seat>,
    pub their_team: Vec<Seat>,
    pub actions: Vec<Vec<Action>>,
}

/// La sesión y los campeones que tengo (None si no se pudo saber).
#[derive(Deserialize, Clone, Default)]
pub struct SelectData {
    pub session: Session,
    pub pickable: Option<Vec<i64>>,
}

/// Un motivo en los tres idiomas.
#[derive(Deserialize, Serialize, Clone, PartialEq, Debug)]
pub struct Text {
    pub es: String,
    pub en: String,
    pub pt: String,
}

impl Text {
    pub fn get(&self, lang: &str) -> &str {
        match lang {
            "en" => &self.en,
            "pt" => &self.pt,
            _ => &self.es,
        }
    }
}

#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Why {
    Counter { enemy: String, text: Text },
    Stats { enemy: String, winrate: f64, games: f64 },
    Synergy { ally: String, text: Text },
    Balance { need: &'static str },
    Threat { mine: String, text: Option<Text> },
    Popular,
    Main,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Suggestion {
    pub id: i64,
    pub name: String,
    pub icon: String,
    pub why: Option<Why>,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Draft {
    /// "ban" o "pick".
    pub mode: &'static str,
    pub role: String,
    pub options: Vec<Suggestion>,
}

/// Rol de Match-V5 → campeón → rival de línea → [partidas, victorias].
pub type Matchups = HashMap<String, HashMap<String, HashMap<String, [f64; 2]>>>;

/// Quién contrarresta a cada campeón y por qué (data/counters.json). Claves y `by`: id de Data Dragon.
#[derive(Deserialize)]
pub struct Counter {
    pub by: String,
    pub why: Text,
}

/// Pares que combinan bien, en cualquier orden (data/synergies.json).
#[derive(Deserialize)]
pub struct Synergy {
    pub a: String,
    pub b: String,
    pub why: Text,
}

pub fn counters() -> &'static HashMap<String, Vec<Counter>> {
    static C: OnceLock<HashMap<String, Vec<Counter>>> = OnceLock::new();
    C.get_or_init(|| serde_json::from_str(include_str!("../data/counters.json")).expect("data/counters.json"))
}

pub fn synergies() -> &'static [Synergy] {
    static S: OnceLock<Vec<Synergy>> = OnceLock::new();
    S.get_or_init(|| serde_json::from_str(include_str!("../data/synergies.json")).expect("data/synergies.json"))
}

/// Multiplicadores según la prioridad de Opciones: ganarle al rival, que el rival te gane, y sinergia
/// con equilibrio de daño. «comfort»: tu principal salvo que el rival lo contrarreste.
struct Weights {
    beats: f64,
    beaten: f64,
    team: f64,
}

fn weights(priority: &str) -> Weights {
    let (beats, beaten, team) = match priority {
        "counter" => (2.0, 2.0, 0.25),
        "synergy" => (0.5, 0.5, 3.0),
        "comfort" => (0.0, 1.0, 0.5),
        _ => (1.0, 1.0, 1.0),
    };
    Weights { beats, beaten, team }
}

/// Rol del cliente → rol de Match-V5 (el de builds.json y matchups.json).
fn match_role(role: &str) -> Option<&'static str> {
    Some(match role {
        "top" => "TOP",
        "jungle" => "JUNGLE",
        "middle" => "MIDDLE",
        "bottom" => "BOTTOM",
        "utility" => "UTILITY",
        _ => return None,
    })
}

/// Peso de un rival sin datos de dónde juega.
const UNKNOWN: f64 = 0.2;
/// Partidas mínimas para creerle a un enfrentamiento.
const MIN_VS: f64 = 30.0;
const MAX: usize = 3;

/// Busca sin distinguir mayúsculas: Match-V5 escribe "FiddleSticks" y Data Dragon "Fiddlesticks".
fn pick<'a, T>(o: Option<&'a HashMap<String, T>>, k: &str) -> Option<&'a T> {
    let o = o?;
    o.get(k).or_else(|| {
        let low = k.to_lowercase();
        o.iter().find(|(x, _)| x.to_lowercase() == low).map(|(_, v)| v)
    })
}

/// Qué parte de sus partidas juega `champ` en `role`, o None sin datos. builds.json solo guarda las líneas
/// con suficientes partidas: un campeón con pocas no tiene ninguna, y eso no dice dónde juega.
fn share(builds: Option<&crate::coach::Builds>, champ: &str, role: Option<&str>) -> Option<f64> {
    let roles = pick(builds.map(|b| &b.champs), champ)?;
    let all = roles.get("ALL").map(|r| r.games).filter(|g| *g != 0.0)?;
    let role = role?;
    if roles.keys().all(|r| r == "ALL") {
        return None;
    }
    Some(roles.get(role).map_or(0.0, |r| r.games) / all)
}

/// Campeones por línea en el pool, como en «Champion pool».
const POOL_MAX: usize = 10;
/// Parte mínima de sus partidas en una línea para ponerlo en ella: Akali va en Mid y en Top.
const LANE_SHARE: f64 = 0.2;

/// El pool armado con la maestría de la cuenta, [(campeón, puntos)]: en «Todos», los 10 con más puntos; en cada
/// línea, los que se juegan ahí según las estadísticas del parche, de más a menos puntos.
pub fn pool_from_mastery(mastery: &[(i64, f64)], cat: &Catalog, builds: Option<&crate::coach::Builds>) -> HashMap<String, Vec<i64>> {
    let by_key: HashMap<i64, &DdChamp> = cat.champs.iter().filter_map(|c| Some((c.key.parse().ok()?, c))).collect();
    let mut mine: Vec<(i64, f64, &DdChamp)> = mastery.iter().filter_map(|&(id, pts)| Some((id, pts, *by_key.get(&id)?))).collect();
    mine.sort_by(|a, b| desc(a.1, b.1));
    let mut pool = HashMap::from([("any".to_string(), mine.iter().take(POOL_MAX).map(|m| m.0).collect())]);
    for role in ["top", "jungle", "middle", "bottom", "utility"] {
        let lane = mine.iter().filter(|m| share(builds, &m.2.id, match_role(role)).is_some_and(|s| s >= LANE_SHARE));
        pool.insert(role.to_string(), lane.take(POOL_MAX).map(|m| m.0).collect());
    }
    pool
}

struct Vs {
    value: f64,
    winrate: f64,
    games: f64,
}

/// Ventaja de `a` contra `b` según las partidas: 2·(winrate − 0.5), o None con pocas partidas.
fn vs(m: Option<&Matchups>, role: Option<&str>, a: &str, b: &str) -> Option<Vs> {
    let g = pick(pick(m?.get(role?), a), b)?;
    (g[0] >= MIN_VS).then(|| Vs { value: 2.0 * (g[1] / g[0] - 0.5), winrate: g[1] / g[0], games: g[0] })
}

/// AD o AP según los ítems que más arma en las estadísticas; None sin datos.
fn damage(builds: Option<&crate::coach::Builds>, cat: &Catalog, champ: &str) -> Option<&'static str> {
    let items = pick(builds.map(|b| &b.champs), champ).and_then(|r| r.get("ALL")).map_or(&[][..], |r| &r.items[..]);
    let (mut ad, mut ap) = (0.0, 0.0);
    for o in items.iter().take(10) {
        if let Some(it) = o.items.first().and_then(|id| cat.item(&id.to_string())) {
            ad += it.stats.get("FlatPhysicalDamageMod").copied().unwrap_or(0.0);
            ap += it.stats.get("FlatMagicDamageMod").copied().unwrap_or(0.0);
        }
    }
    if ad > ap {
        Some("ad")
    } else if ap > ad {
        Some("ap")
    } else {
        None
    }
}

pub fn recommend(
    data: &SelectData,
    pool: &HashMap<String, Vec<i64>>,
    cat: &Catalog,
    builds: Option<&crate::coach::Builds>,
    matchups: Option<&Matchups>,
    priority: &str,
) -> Option<Draft> {
    let k = weights(priority);
    let s = &data.session;
    let mine: Vec<&Action> = s.actions.iter().flatten().filter(|a| a.actor_cell_id == s.local_player_cell_id).collect();
    if mine.iter().any(|a| a.kind == "pick" && a.completed) {
        return None;
    }
    let mode = if mine.iter().any(|a| a.kind == "ban" && !a.completed) { "ban" } else { "pick" };
    let role = s
        .my_team
        .iter()
        .find(|p| p.cell_id == s.local_player_cell_id)
        .and_then(|p| p.assigned_position.clone())
        .filter(|r| !r.is_empty())
        .unwrap_or_else(|| "any".into());
    let r = match_role(&role);
    let list: &[i64] = pool.get(&role).filter(|l| !l.is_empty()).or_else(|| pool.get("any")).map_or(&[], |l| l);

    let by_key: HashMap<i64, &DdChamp> = cat.champs.iter().filter_map(|c| Some((c.key.parse().ok()?, c))).collect();
    let champ = |id: i64| by_key.get(&id).copied();
    let sug = |c: &DdChamp, why: Option<Why>| Suggestion {
        id: c.key.parse().unwrap_or(0),
        name: c.name.clone(),
        icon: format!("{DDRAGON}/cdn/{}/img/champion/{}", cat.version, c.image.full),
        why,
    };
    let allies: Vec<&crate::draft::Seat> = s.my_team.iter().filter(|p| p.cell_id != s.local_player_cell_id).collect();
    let taken: HashSet<i64> = allies
        .iter()
        .flat_map(|p| [p.champion_id, p.champion_pick_intent.unwrap_or(0)])
        .chain(s.their_team.iter().map(|p| p.champion_id))
        .chain(s.actions.iter().flatten().filter(|a| a.kind == "ban" && a.completed).map(|a| a.champion_id))
        .filter(|id| *id > 0)
        .collect();
    let enemies: Vec<&DdChamp> = s.their_team.iter().filter_map(|p| champ(p.champion_id)).collect();
    let weight = |e: &DdChamp| if r.is_some() { share(builds, &e.id, r).unwrap_or(UNKNOWN) } else { UNKNOWN };
    let key = |c: &DdChamp| c.key.parse::<i64>().unwrap_or(0);

    if mode == "ban" {
        let top: Vec<&DdChamp> = list.iter().filter_map(|id| champ(*id)).take(MAX).collect();
        struct Scored<'a> {
            x: &'a DdChamp,
            threat: f64,
            score: f64,
            worst: Option<(&'a DdChamp, Option<Text>)>,
        }
        let scored: Vec<Scored> = cat
            .champs
            .iter()
            .filter(|x| !taken.contains(&key(x)) && !list.contains(&key(x)))
            .map(|x| {
                let mut threat = 0.0;
                let mut worst: Option<(&DdChamp, f64, Option<Text>)> = None;
                for (i, c) in top.iter().enumerate() {
                    let text = counters().get(&c.id).and_then(|l| l.iter().find(|t| t.by == x.id)).map(|t| t.why.clone());
                    let stat = vs(matchups, r, &x.id, &c.id).map_or(0.0, |v| v.value).max(0.0);
                    let v = (1.0 - i as f64 / MAX as f64) * ((if text.is_some() { 1.0 } else { 0.0 }) + stat);
                    threat += v;
                    if v > 0.0 && worst.as_ref().is_none_or(|w| v > w.1) {
                        worst = Some((c, v, text));
                    }
                }
                Scored { x, threat, score: threat + 0.3 * share(builds, &x.id, r).unwrap_or(0.0), worst: worst.map(|(c, _, t)| (c, t)) }
            })
            .collect();
        if scored.iter().any(|o| o.threat > 0.0) {
            let mut hit: Vec<&Scored> = scored.iter().filter(|o| o.threat > 0.0).collect();
            hit.sort_by(|a, b| desc(a.score, b.score));
            let options = hit
                .iter()
                .take(MAX)
                .map(|o| {
                    let (c, text) = o.worst.clone().expect("con amenaza hay a quién");
                    sug(o.x, Some(Why::Threat { mine: c.name.clone(), text }))
                })
                .collect();
            return Some(Draft { mode, role, options });
        }
        // Nada de mi pool tiene counters conocidos: los más jugados de mi línea.
        let games = |x: &DdChamp| pick(builds.map(|b| &b.champs), &x.id).and_then(|roles| roles.get(r.unwrap_or("ALL"))).map_or(0.0, |b| b.games);
        let mut popular: Vec<&Scored> = scored.iter().filter(|o| games(o.x) > 0.0).collect();
        popular.sort_by(|a, b| desc(games(a.x), games(b.x)));
        let options = popular.iter().take(MAX).map(|o| sug(o.x, Some(Why::Popular))).collect();
        return Some(Draft { mode, role, options });
    }

    // Tipo de daño de mi equipo: si va casi todo con uno, suma el que aporta el otro.
    let locked: Vec<&DdChamp> = allies.iter().filter_map(|p| champ(p.champion_id)).collect();
    let types: Vec<&str> = locked.iter().filter_map(|c| damage(builds, cat, &c.id)).collect();
    let lean = if types.len() >= 2 {
        ["ad", "ap"].into_iter().find(|t| types.iter().filter(|x| *x == t).count() as f64 / types.len() as f64 >= 0.75)
    } else {
        None
    };

    let mut options: Vec<(&DdChamp, f64, Option<Why>)> = list
        .iter()
        .enumerate()
        .filter_map(|(i, id)| Some((champ(*id)?, i, *id)))
        .filter(|(_, _, id)| !taken.contains(id) && data.pickable.as_ref().is_none_or(|p| p.contains(id)))
        .map(|(c, i, _)| {
            let mut parts: Vec<(f64, Why)> = vec![];
            for e in &enemies {
                let w = weight(e);
                if let Some(wins) = counters().get(&e.id).and_then(|l| l.iter().find(|t| t.by == c.id)) {
                    parts.push((k.beats * w, Why::Counter { enemy: e.name.clone(), text: wins.why.clone() }));
                }
                if counters().get(&c.id).is_some_and(|l| l.iter().any(|x| x.by == e.id)) {
                    parts.push((-k.beaten * w, Why::Main));
                }
                if let Some(st) = vs(matchups, r, &c.id, &e.id) {
                    let m = if st.value > 0.0 { k.beats } else { k.beaten };
                    parts.push((m * w * st.value, Why::Stats { enemy: e.name.clone(), winrate: st.winrate, games: st.games }));
                }
            }
            for a in &locked {
                if let Some(syn) = synergies().iter().find(|x| (x.a == c.id && x.b == a.id) || (x.b == c.id && x.a == a.id)) {
                    parts.push((k.team * 0.5, Why::Synergy { ally: a.name.clone(), text: syn.why.clone() }));
                }
            }
            if let (Some(lean), Some(mine)) = (lean, damage(builds, cat, &c.id)) {
                if mine != lean {
                    parts.push((k.team * 0.3, Why::Balance { need: mine }));
                }
            }
            let score = parts.iter().fold(0.0, |t, p| t + p.0) + 0.05 * (1.0 - i as f64 / 10.0);
            let mut good: Vec<&(f64, Why)> = parts.iter().filter(|p| p.0 > 0.0).collect();
            good.sort_by(|a, b| desc(a.0, b.0));
            let why = good.first().map(|p| p.1.clone()).or_else(|| (i == 0).then_some(Why::Main));
            (c, score, why)
        })
        .collect();
    options.sort_by(|a, b| desc(a.1, b.1));
    let options = options.into_iter().take(MAX).map(|(c, _, why)| sug(c, why)).collect();
    Some(Draft { mode, role, options })
}
