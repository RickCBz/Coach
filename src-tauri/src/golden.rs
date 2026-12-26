//! Pruebas del motor con partidas grabadas.
//!
//! `fixtures/golden.jsonl` guarda, por escenario, la entrada y lo que responde el motor (nació de las pruebas
//! del motor en TypeScript: tanque contra Jinx fedeada, partidas reales anonimizadas, bans, prioridades…).
//! Si un cambio de reglas lo mueve a propósito, el fallo dice qué escenario cambió: se revisa y se regraba con
//! `COACH_GOLDEN_WRITE=1`.
//! `COACH_GOLDEN=<archivo>` corre otro archivo con el mismo formato (por ejemplo, capturas propias).

use crate::coach::{self, Builds, Catalog, LiveGame, GROUPS, RULES};
use crate::draft::{self, counters, synergies, Matchups, SelectData};
use serde_json::{json, Value};
use std::{collections::HashMap, fs, path::PathBuf};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures").join(name)
}

fn catalog() -> Catalog {
    let read = |n| fs::read_to_string(fixture(n)).unwrap();
    Catalog::parse("16.24.1", &read("item.json"), &read("champion.json")).unwrap()
}

/// Los números se comparan como f64 redondeados a 12 decimales: JavaScript no distingue 1250 de 1250.0, y al
/// leer el archivo el último dígito de 0.1904761904761905 puede caer distinto.
fn norm(v: Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().map(|x| (x * 1e12).round() / 1e12)),
        Value::Array(a) => Value::Array(a.into_iter().map(norm).collect()),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, norm(v))).collect()),
        v => v,
    }
}

fn builds(v: &Value) -> Option<Builds> {
    match v {
        Value::Null => None,
        Value::String(_) => crate::ddragon::builds().cloned(),
        v => Some(serde_json::from_value(v.clone()).unwrap()),
    }
}

fn run(case: &Value, cat: &Catalog) -> Value {
    let input = &case["input"];
    let out = match case["fn"].as_str().unwrap() {
        "advise" => {
            let game = match input["game"]["fixture"].as_str() {
                Some(f) => fs::read_to_string(fixture(f)).unwrap(),
                None => input["game"].to_string(),
            };
            let game: LiveGame = serde_json::from_str(&game).unwrap();
            serde_json::to_value(coach::advise(&game, cat, builds(&input["builds"]).as_ref(), &[], input["focus"].as_str().unwrap_or("balanced")))
        }
        _ => {
            let data: SelectData = serde_json::from_value(input["data"].clone()).unwrap();
            let pool: HashMap<String, Vec<i64>> = serde_json::from_value(input["pool"].clone()).unwrap();
            let m: Option<Matchups> = serde_json::from_value(input["matchups"].clone()).unwrap();
            let priority = input["priority"].as_str().unwrap_or("balanced");
            serde_json::to_value(draft::recommend(&data, &pool, cat, builds(&input["builds"]).as_ref(), m.as_ref(), priority))
        }
    };
    out.unwrap()
}

#[test]
fn same_answers_as_the_recorded_games() {
    let path = std::env::var("COACH_GOLDEN").map_or(fixture("golden.jsonl"), PathBuf::from);
    let cat = catalog();
    let text = fs::read_to_string(&path).unwrap();
    let mut cases: Vec<Value> = text.lines().filter(|l| !l.trim().is_empty()).map(|l| serde_json::from_str(l).unwrap()).collect();
    let mut wrong = vec![];
    for case in &mut cases {
        let got = run(case, &cat);
        if norm(got.clone()) != norm(case["out"].clone()) {
            wrong.push(format!("{}\n  antes: {}\n  ahora: {}", case["name"], case["out"], got));
            case["out"] = got;
        }
    }
    if std::env::var_os("COACH_GOLDEN_WRITE").is_some() {
        let lines: Vec<String> = cases.iter().map(Value::to_string).collect();
        fs::write(&path, lines.join("\n") + "\n").unwrap();
        return;
    }
    assert!(cases.len() > 50, "pocos escenarios en {}", path.display());
    assert!(wrong.is_empty(), "{} de {} escenarios cambiaron:\n{}", wrong.len(), cases.len(), wrong.join("\n"));
}

#[test]
fn rules_and_groups_exist_in_the_patch() {
    let cat = catalog();
    for (id, _) in RULES {
        let it = cat.item(id).unwrap_or_else(|| panic!("ítem {id}"));
        assert!(it.maps.get("11") == Some(&true) && it.gold.purchasable, "ítem {id} ({})", it.name);
    }
    for id in GROUPS.iter().flat_map(|g| g.iter()) {
        assert!(cat.items.contains_key(id), "{id}");
    }
}

#[test]
fn counter_and_synergy_tables_hold_up() {
    let cat = catalog();
    let ids: Vec<&str> = cat.champs.iter().map(|c| c.id.as_str()).collect();
    let c = counters();
    let used = c.keys().map(String::as_str).chain(c.values().flatten().map(|x| x.by.as_str())).chain(synergies().iter().flat_map(|s| [s.a.as_str(), s.b.as_str()]));
    let unknown: Vec<&str> = used.filter(|id| !ids.contains(id)).collect();
    assert!(unknown.is_empty(), "no están en champion.json: {unknown:?}");

    for (k, list) in c {
        let mut by: Vec<&str> = list.iter().map(|x| x.by.as_str()).collect();
        assert!(!by.contains(&k.as_str()), "{k} se contrarresta a sí mismo");
        by.sort();
        by.dedup();
        assert_eq!(by.len(), list.len(), "counters repetidos en {k}");
    }
    let mut pairs: Vec<String> = synergies().iter().map(|s| if s.a < s.b { format!("{}+{}", s.a, s.b) } else { format!("{}+{}", s.b, s.a) }).collect();
    assert!(synergies().iter().all(|s| s.a != s.b));
    pairs.sort();
    let n = pairs.len();
    pairs.dedup();
    assert_eq!(pairs.len(), n, "pares de sinergia repetidos");

    let texts = c.values().flatten().map(|x| &x.why).chain(synergies().iter().map(|s| &s.why));
    for t in texts {
        assert!(!t.es.trim().is_empty() && !t.en.trim().is_empty() && !t.pt.trim().is_empty(), "{t:?}");
    }
    // Los ejemplos del usuario: Veigar ← Katarina; Briar ← Warwick y Nocturne.
    let by = |k: &str| c[k].iter().map(|x| x.by.clone()).collect::<Vec<_>>();
    assert!(by("Veigar").contains(&"Katarina".into()));
    assert!(by("Briar").contains(&"Warwick".into()) && by("Briar").contains(&"Nocturne".into()));
    assert!(c.len() >= 140 && synergies().len() >= 50);
}

fn real(name: &str) -> LiveGame {
    serde_json::from_str(&fs::read_to_string(fixture(name)).unwrap()).unwrap()
}

/// Bel'Veth contra Garen, Nunu, Sion, Vladimir y Morgana (partida real anonimizada).
#[test]
fn reasons_name_every_enemy_that_counts() {
    // Con botas, para que los tres lugares sean ítems contra ellos, y pasada la fase de línea (cuenta todo el equipo).
    let advice = |me: &str| {
        let mut g = real("belveth-min13-2.json");
        g.all_players.iter_mut().find(|p| p.champion_name == "Bel'Veth").unwrap().items.push(coach::LiveItem { item_id: 3006 });
        g.game_data.as_mut().unwrap().game_time = Some(1200.0);
        if me != "Bel'Veth" {
            swap(&mut g, "Bel'Veth", me);
        }
        coach::advise(&g, &catalog(), crate::ddragon::builds(), &[], "balanced").unwrap()
    };
    let reason = |a: &coach::Advice, item: &str| a.tips.iter().find(|t| t.name == item).and_then(|t| t.reason.clone()).unwrap_or_else(|| panic!("{item}: {:?}", a.tips));
    // Jak'Sho (armadura y RM), con Ornn, que lo arma (Bel'Veth casi nunca): quién pega con daño mágico.
    let magic = reason(&advice("Ornn"), "Jak'Sho, el Proteico").mixed.unwrap().magic;
    for c in ["Morgana", "Vladimir", "Nunu y Willump"] {
        assert!(magic.contains(&c.to_string()), "{c} falta en {magic:?}");
    }
    // Los tres que inmovilizan mucho, aunque Sion vaya 2/5 y Nunu 1/4: el control no depende de cómo les va.
    let cc = reason(&advice("Bel'Veth"), "Al Filo de la Cordura");
    assert_eq!(cc.threat, coach::Threat::Cc);
    for c in ["Morgana", "Sion", "Nunu y Willump"] {
        assert!(cc.champs.contains(&c.to_string()), "{c} falta en {:?}", cc.champs);
    }
}

#[test]
fn win_condition_names_who_carries_each_team() {
    use coach::Carry;
    let cat = catalog();
    let g = real("belveth-min27-2.json");
    let win = |g: &LiveGame| coach::advise(g, &cat, crate::ddragon::builds(), &[], "balanced").unwrap().win.unwrap();
    let champs = |v: &[coach::Player]| v.iter().map(|p| p.champ.clone()).collect::<Vec<_>>();
    // Akali 17/3 y Yone 13/3; Bel'Veth (yo) va 5/5.
    let w = win(&g);
    assert!(!w.me);
    assert_eq!((champs(&w.allies), w.ours), (vec!["Akali".to_string(), "Yone".into()], Carry::Fed));
    // Los enemigos van todos negativos (Nunu tiene 2 dragones pero va 2/11): queda el que mejor escala.
    assert_eq!((w.enemy.champ.as_str(), w.enemy.team.as_str(), w.theirs), ("Vladimir", "CHAOS", Carry::Scales));
    // En el minuto 13, Morgana iba 3/0.
    let early = win(&real("belveth-min13-2.json"));
    assert_eq!((early.enemy.champ.as_str(), early.theirs), ("Morgana", Carry::Fed));
    // Sin nadie por delante ni campeones que escalen: el de más poder. Siempre hay alguien en cada equipo.
    let mut even = g.clone();
    even.events.list.clear();
    for p in &mut even.all_players {
        p.scores = Default::default();
        p.champion_name = "Garen".into();
        p.raw_champion_name = None;
    }
    let w = win(&even);
    assert_eq!((w.ours, w.theirs), (Carry::Best, Carry::Best));
    assert!(w.me || !w.allies.is_empty());
    // Si la que la lleva soy yo, lo dice.
    let mut g2 = g.clone();
    let akali = g2.all_players.iter().find(|p| p.champion_name == "Akali").unwrap().riot_id.clone();
    let ap = g2.active_player.as_mut().unwrap();
    (ap.riot_id, ap.summoner_name) = (akali.clone(), akali);
    let w2 = win(&g2);
    assert!(w2.me);
    assert_eq!(champs(&w2.allies), ["Yone"]);
}

#[test]
fn pool_from_the_account_mastery() {
    // (campeón, puntos de maestría), sin orden: Akali, Katarina, Bel'Veth, Warwick, Orianna, Aphelios, Maestro Yi,
    // Leona, Diana, Briar, Teemo con pocos puntos y un id que no existe.
    let m = [(55, 54254.0), (84, 74104.0), (200, 29324.0), (19, 29122.0), (61, 27504.0), (523, 25661.0), (11, 23533.0), (89, 18156.0), (131, 16400.0), (233, 12631.0), (17, 300.0), (99999, 90000.0)];
    let pool = draft::pool_from_mastery(&m, &catalog(), crate::ddragon::builds());
    // «Todos»: los 10 de más maestría, del que más al que menos; Teemo queda afuera y el id desconocido no entra.
    assert_eq!(pool["any"], [84, 55, 200, 19, 61, 523, 11, 89, 131, 233]);
    // Cada línea: los que se juegan ahí, también de más a menos maestría.
    assert!(pool["middle"].starts_with(&[84, 55]) && pool["middle"].contains(&61));
    assert!([200, 11].iter().all(|c| pool["jungle"].contains(c)));
    // Briar no tiene partidas suficientes en las estadísticas: no se sabe su línea y queda solo en «Todos».
    assert!(pool.iter().all(|(k, l)| k == "any" || !l.contains(&233)));
    assert!(pool["bottom"].contains(&523) && pool["utility"].contains(&89));
    assert!(!pool["utility"].contains(&84) && !pool["bottom"].contains(&89));
    assert!(pool.values().all(|l| l.len() <= 10));
}

#[test]
fn always_suggests_items_after_the_first_one() {
    // Partida real: Yorick con Fuerza de la Trinidad; nada pasaba el filtro de amenazas y el panel quedaba sin ítems.
    let a = coach::advise(&real("yorick-min09-2.json"), &catalog(), crate::ddragon::builds(), &[], "balanced").unwrap();
    assert!(!a.tips.is_empty(), "sin ítems que sugerir");
    // Lo que más arma su campeón, con cuántas partidas lo arman.
    assert!(a.tips.iter().all(|t| t.reason.is_none() && t.share.is_some_and(|s| s > 0.0)));
}

#[test]
fn gold_counts_what_the_shop_counts() {
    use coach::{Gold, LiveItem};
    let cat = catalog();
    // Al Filo de la Cordura (2800) = Arco Recurvado (Daga + 450) + Capa de Negatrones (850) + Arco Recurvado + 550.
    // Con un Arco y una Daga, la tienda pide 550 + 850 + 450 = 1850: cada componente cuenta una vez y la Daga
    // descuenta del segundo Arco.
    let gold = |g: f64| {
        let mut game = real("belveth-min13-2.json");
        let me = game.all_players.iter_mut().find(|p| p.champion_name == "Bel'Veth").unwrap();
        // Con botas: sin ellas, lo primero que sugiere son unas.
        me.items.extend([LiveItem { item_id: 1043 }, LiveItem { item_id: 1042 }, LiveItem { item_id: 3006 }]);
        game.active_player.as_mut().unwrap().current_gold = g;
        coach::advise(&game, &cat, crate::ddragon::builds(), &[], "balanced").unwrap().gold.unwrap()
    };
    let item = "Al Filo de la Cordura".to_string();
    assert_eq!(gold(300.0), Gold::Short { item: item.clone(), gold: 300.0, need: 1850.0 });
    // Con 500 alcanza para el segundo Arco: solo falta su receta, porque la Daga ya está.
    assert_eq!(gold(500.0), Gold::Next { part: "Arco Recurvado".into(), item: item.clone(), gold: 500.0 });
    assert_eq!(gold(1850.0), Gold::Ready { item, gold: 1850.0 });
}

#[test]
fn tips_about_what_i_carry() {
    use coach::{LiveItem, Note};
    let cat = catalog();
    let base = real("belveth-min27-2.json");
    let notes = |g: &LiveGame| coach::advise(g, &cat, crate::ddragon::builds(), &[], "balanced").unwrap().notes;
    fn me(g: &mut LiveGame) -> &mut Vec<LiveItem> {
        &mut g.all_players.iter_mut().find(|p| p.champion_name == "Bel'Veth").unwrap().items
    }
    let item = |id: i64| LiveItem { item_id: id };

    // Tal cual: jungla sin Centinela de Control desde el minuto 10.
    assert_eq!(notes(&base), [Note::ControlWard { item: "Centinela de Control".into() }]);

    // Rabadon en Bel'Veth: su daño es físico y no lo arma nunca.
    let mut g = base.clone();
    me(&mut g).push(item(3089));
    assert_eq!(notes(&g)[0], Note::Unfit { item: "Sombrero Mortífero de Rabadon".into(), champ: "Bel'Veth".into(), need: "ad" });

    // Robo de vida (Espada del Rey Arruinado) contra dos cortacuras (Garen ya tiene Recordatorio Mortal).
    let mut g = base.clone();
    g.all_players.iter_mut().find(|p| p.champion_name == "Sion").unwrap().items.push(item(3075));
    assert_eq!(notes(&g)[0], Note::AntiHeal { count: 2 });

    // Sin botas en el minuto 27: las sugiere primero, y entonces no repite el aviso.
    let mut g = base.clone();
    me(&mut g).retain(|i| i.item_id != 3111);
    let a = coach::advise(&g, &cat, crate::ddragon::builds(), &[], "balanced").unwrap();
    assert!(coach::is_tier2_boots(cat.item(&a.tips[0].id)), "{:?}", a.tips);
    assert!(!a.notes.contains(&Note::NoBoots));

    // Nunca más de dos tips, aunque haya que hacer sitio.
    let mut g = base.clone();
    me(&mut g).extend([item(3089), item(1055), item(1054)]);
    assert!((1..=2).contains(&notes(&g).len()), "{:?}", notes(&g));
}

/// Me vuelvo el jugador de ese campeón en la partida y devuelvo mi jugador.
fn me_as<'a>(g: &'a mut LiveGame, champ: &str) -> &'a mut coach::LivePlayer {
    let id = g.all_players.iter().find(|p| p.champion_name == champ).unwrap().riot_id.clone();
    let ap = g.active_player.as_mut().unwrap();
    (ap.riot_id, ap.summoner_name) = (id.clone(), id.clone());
    g.all_players.iter_mut().find(|p| p.riot_id == id).unwrap()
}

/// Cambia el campeón de un jugador (por el nombre que muestra) por otro (id de Data Dragon).
fn swap(g: &mut LiveGame, from: &str, to: &str) {
    let p = g.all_players.iter_mut().find(|p| p.champion_name == from).unwrap();
    p.champion_name = to.into();
    p.raw_champion_name = Some(format!("game_character_displayname_{to}"));
}

/// Yone sin botas, en el minuto 13, contra Garen, Kayn, Zed, Vladimir y Morgana (solo Morgana inmoviliza mucho).
fn yone_without_boots() -> LiveGame {
    let mut g = real("belveth-min13-2.json");
    me_as(&mut g, "Yone").items.retain(|i| i.item_id != 3006);
    swap(&mut g, "Nunu y Willump", "Kayn");
    swap(&mut g, "Sion", "Zed");
    g
}

#[test]
fn boots_are_the_ones_my_champion_builds() {
    let g = yone_without_boots();
    let a = coach::advise(&g, &catalog(), crate::ddragon::builds(), &[], "balanced").unwrap();
    // Yone arma Grebas del Berserker en casi todas sus partidas: van primero, con cuántas partidas las arman.
    // Las Punteras de Acero (menos del 2 % de sus partidas) no aparecen.
    assert_eq!(a.tips[0].id, "3006", "{:?}", a.tips);
    assert!(a.tips[0].share.is_some_and(|s| s > 0.9));
    assert!(!a.tips.iter().any(|t| t.id == "3047"), "{:?}", a.tips);
    // Siempre tres, del más importante al menos.
    assert_eq!(a.tips.len(), 3);
    // Ya con botas en el inventario, no sugiere otras ni avisa que faltan.
    let mut g2 = real("belveth-min13-2.json");
    me_as(&mut g2, "Yone");
    let a = coach::advise(&g2, &catalog(), crate::ddragon::builds(), &[], "balanced").unwrap();
    assert!(a.tips.iter().all(|t| !coach::is_boots(catalog().item(&t.id))), "{:?}", a.tips);
}

#[test]
fn many_stuns_ask_for_tenacity() {
    let cat = catalog();
    let mut g = yone_without_boots();
    // Minuto 20: ya se pelea en equipo (en línea solo cuenta el control de mi rival).
    g.game_data.as_mut().unwrap().game_time = Some(1200.0);
    let mut three = g.clone();
    swap(&mut three, "Morgana", "Leona");
    swap(&mut three, "Kayn", "Nautilus");
    swap(&mut three, "Zed", "Lissandra");
    let a = coach::advise(&three, &cat, crate::ddragon::builds(), &[], "balanced").unwrap();
    // Tres que inmovilizan: Botas de Mercurio (tenacidad), y dice quiénes. Una sola fuente de tenacidad.
    assert_eq!(a.tips[0].id, "3111", "{:?}", a.tips);
    let r = a.tips[0].reason.clone().unwrap();
    assert_eq!(r.threat, coach::Threat::Cc);
    for c in ["Leona", "Nautilus", "Lissandra"] {
        assert!(r.champs.contains(&c.to_string()), "{c} falta en {:?}", r.champs);
    }
    assert!(a.tips[1..].iter().all(|t| t.reason.as_ref().is_none_or(|r| r.threat != coach::Threat::Cc)), "{:?}", a.tips);
    // Con una sola, siguen las botas de siempre.
    let mut one = g.clone();
    swap(&mut one, "Morgana", "Leona");
    assert_eq!(coach::advise(&one, &cat, crate::ddragon::builds(), &[], "balanced").unwrap().tips[0].id, "3006");
}

#[test]
fn early_tips_beat_my_lane_opponent() {
    let cat = catalog();
    let mut g = real("belveth-min13-2.json");
    me_as(&mut g, "Yone");
    let garen = g.all_players.iter_mut().find(|p| p.champion_name == "Garen").unwrap();
    (garen.scores.kills, garen.scores.deaths) = (7.0, 1.0);
    // Minuto 13: lo que más pesa es Garen 7/1, mi rival de línea, aunque Vladimir y Morgana hacen más daño mágico.
    let first = |g: &LiveGame| coach::advise(g, &cat, crate::ddragon::builds(), &[], "balanced").unwrap().tips.into_iter().find_map(|t| t.reason).map(|r| r.champs);
    assert_eq!(first(&g).as_deref().and_then(|c| c.first()).map(String::as_str), Some("Garen"), "{:?}", first(&g));
    // Pasado el minuto 14 ya cuenta todo el equipo.
    g.game_data.as_mut().unwrap().game_time = Some(1500.0);
    assert_ne!(first(&g), Some(vec!["Garen".to_string()]));
}

#[test]
fn shown_items_keep_their_place() {
    let cat = catalog();
    let g = real("belveth-min22.json");
    let ids = |prev: &[String]| coach::advise(&g, &cat, crate::ddragon::builds(), prev, "balanced").unwrap().tips.into_iter().map(|t| t.id).collect::<Vec<_>>();
    // Primero el Matakrakens (su núcleo). Después, Danza de la Muerte y Presagio de Randuin puntúan parecido (la Danza va
    // mejor con su Cuchilla Oscura): si el Presagio ya se mostraba antes, sigue antes.
    assert_eq!(ids(&[]), ["6672", "6333", "3143"]);
    assert_eq!(ids(&["3143".into()]), ["6672", "3143", "6333"]);
}

#[test]
fn reasons_use_the_champion_gender() {
    let cat = catalog();
    let ids: Vec<&str> = cat.champs.iter().map(|c| c.id.as_str()).collect();
    let unknown: Vec<&&str> = coach::FEMALE.iter().filter(|id| !ids.iter().any(|x| x.to_lowercase() == **id)).collect();
    assert!(unknown.is_empty(), "no están en champion.json: {unknown:?}");
    for c in ["jinx", "leona", "ahri", "missfortune", "belveth", "ambessa"] {
        assert!(coach::FEMALE.contains(&c), "{c}");
    }
    // El escenario grabado del tanque contra Jinx fedeada: «Jinx está fedeada».
    let text = fs::read_to_string(fixture("golden.jsonl")).unwrap();
    let case: Value = text.lines().map(|l| serde_json::from_str::<Value>(l).unwrap()).find(|c| c["name"].as_str().unwrap().starts_with("tanque contra un ADC")).unwrap();
    let reason = &run(&case, &cat)["tips"][0]["reason"];
    assert_eq!((reason["champs"][0].as_str(), reason["female"].as_bool()), (Some("Jinx"), Some(true)), "{reason}");
}

/// Para afinar reglas: muestra el panel de cada captura de una carpeta (las de `%LOCALAPPDATA%\pe.coach.app\capturas`).
/// `COACH_REPLAY=<carpeta> cargo test replay -- --ignored --nocapture`. Con `COACH_FOCUS=counter`, otro enfoque.
#[test]
#[ignore]
fn replay() {
    let dir = std::env::var("COACH_REPLAY").unwrap();
    let focus = std::env::var("COACH_FOCUS").unwrap_or("balanced".into());
    let cat = catalog();
    let b = crate::ddragon::builds().cloned();
    let mut files: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    // Lo que mostraba el minuto anterior de la misma partida (los archivos son <partida>-min-NN.json).
    let (mut game, mut prev): (String, Vec<String>) = (String::new(), vec![]);
    for f in files {
        let g: LiveGame = serde_json::from_str(&fs::read_to_string(&f).unwrap()).unwrap();
        let id = f.file_name().unwrap().to_string_lossy().split('-').next().unwrap_or("").to_string();
        if id != game {
            (game, prev) = (id, vec![]);
        }
        let a = coach::advise(&g, &cat, b.as_ref(), &prev, &focus);
        prev = a.as_ref().map_or(vec![], |a| a.tips.iter().map(|t| t.id.clone()).collect());
        let card = a.as_ref().and_then(|a| crate::view::advice("es", a));
        println!("== {}", f.file_name().unwrap().to_string_lossy());
        if let Some(c) = card {
            for r in c.rows { println!("  {} | {}", r.title, r.sub.unwrap_or_default()); }
            for sec in c.sections { println!("  [{}] {}", sec.head, sec.lines.join(" / ")); }
            if let Some(foot) = c.foot { println!("  > {foot}"); }
        }
    }
}


/// Yone en mid, minuto 14, con Arcoescudo y botas, contra Sett, Jax, Vladimir, Jinx y Swain (partida real anonimizada).
fn yone_min14() -> coach::Advice {
    let mut g = real("yone-min14.json");
    me_as(&mut g, "Yone");
    coach::advise(&g, &catalog(), crate::ddragon::builds(), &[], "balanced").unwrap()
}

#[test]
fn core_item_goes_first() {
    // Filo del Infinito: Yone en mid lo arma en más de la mitad de sus partidas. Sin eso, lo demás rinde menos.
    let a = yone_min14();
    assert_eq!(a.tips[0].id, "3031", "{:?}", a.tips);
}

#[test]
fn rare_defense_does_not_push_out_what_my_champion_builds() {
    // Jak'Sho y Rukerno Kaénico (3 % y 2 % de sus partidas) solo suman armadura y RM: no van si casi nunca los arma.
    // Lo que contrarresta y sí arma se queda: Danza de la Muerte (físico) y Recordatorio Mortal (curación).
    let ids: Vec<String> = yone_min14().tips.into_iter().map(|t| t.id).collect();
    assert!(!ids.contains(&"6665".into()) && !ids.contains(&"2504".into()), "{ids:?}");
    assert!(ids.contains(&"6333".into()) && ids.contains(&"3033".into()), "{ids:?}");
}

/// Yorick (Fuerza de la Trinidad, Presagio de Randuin) y Yone (Grebas de Armacero) en el minuto 22 (partida real
/// anonimizada).
fn yorick_yone(me: &str, items: impl FnOnce(&mut Vec<coach::LiveItem>)) -> coach::Advice {
    let mut g = real("yorick-yone-min22.json");
    items(&mut me_as(&mut g, me).items);
    coach::advise(&g, &catalog(), crate::ddragon::builds(), &[], "balanced").unwrap()
}

fn tip_ids(a: coach::Advice) -> Vec<String> {
    a.tips.into_iter().map(|t| t.id).collect()
}

#[test]
fn upgraded_boots_are_boots() {
    // Grebas de Armacero (las Grebas del Berserker mejoradas): Data Dragon no les pone la etiqueta de botas.
    let cat = catalog();
    let a = yorick_yone("Yone", |_| {});
    assert!(!a.tips.iter().any(|t| coach::is_boots(cat.item(&t.id))), "{:?}", a.tips);
    assert!(!a.notes.contains(&coach::Note::NoBoots), "{:?}", a.notes);
}

#[test]
fn one_item_per_shop_group() {
    // Con la Fuerza de la Trinidad no se puede comprar el Guantelete del Hijo del Hielo: los dos son de Brillo.
    let ids = tip_ids(yorick_yone("Yorick", |_| {}));
    assert!(!ids.contains(&"6662".into()), "{ids:?}");
    // Con el Último Suspiro, tampoco la Cuchilla Oscura (no se arma con él).
    let ids = tip_ids(yorick_yone("Yorick", |it| it.push(coach::LiveItem { item_id: 3035 })));
    assert!(!ids.contains(&"3071".into()), "{ids:?}");
}

#[test]
fn first_item_follows_the_shop_groups_too() {
    // Sin ítems completos y con el Último Suspiro: el primer ítem no puede ser la Cuchilla Oscura.
    let a = yorick_yone("Yorick", |it| {
        it.retain(|i| ![3078, 3143].contains(&i.item_id));
        it.push(coach::LiveItem { item_id: 3035 });
    });
    assert_eq!(a.title, coach::Title::First);
    let ids = tip_ids(a);
    assert!(!ids.contains(&"3071".into()), "{ids:?}");
}

#[test]
fn the_three_tips_can_be_owned_together() {
    // Yorick con la Fuerza de la Trinidad contra Warwick fedeado (partida real anonimizada): la Cuchilla Oscura y el
    // Recordatorio Mortal son del mismo grupo; «Considera» no puede pedir los dos, aunque los dos ya se mostraban.
    let prev = ["3143".to_string(), "3071".into(), "3033".into()];
    let a = coach::advise(&real("yorick-min20.json"), &catalog(), crate::ddragon::builds(), &prev, "balanced").unwrap();
    let ids = tip_ids(a);
    for g in GROUPS {
        let same: Vec<&String> = ids.iter().filter(|id| g.iter().any(|x| x.to_string() == **id)).collect();
        assert!(same.len() < 2, "{same:?} de {ids:?}");
    }
}

#[test]
fn a_component_does_not_block_what_is_built_from_it() {
    // Con Brillo en vez de la Fuerza de la Trinidad, la Trinidad (su núcleo) sí va: se arma con él.
    let a = yorick_yone("Yorick", |it| it.iter_mut().filter(|i| i.item_id == 3078).for_each(|i| i.item_id = 3057));
    assert_eq!(a.tips[0].id, "3078", "{:?}", a.tips);
}

/// Yorick de letalidad 14/3 en el minuto 26 (Cicloespada Voltaica, Rencor de Serylda, Lanza de Shojin) contra una
/// Kai'Sa 16/4 (partida real anonimizada).
fn lethal_yorick(focus: &str, items: impl FnOnce(&mut Vec<coach::LiveItem>)) -> coach::Advice {
    let mut g = real("yorick-letalidad-min26.json");
    items(&mut me_as(&mut g, "Yorick").items);
    coach::advise(&g, &catalog(), crate::ddragon::builds(), &[], focus).unwrap()
}

#[test]
fn general_choice_goes_with_my_build() {
    // Yorick arma la Fuerza de la Trinidad en 13 de 21 partidas, pero casi nadie la junta con la Cicloespada Voltaica.
    for focus in ["balanced", "counter", "synergy", "comfort"] {
        let a = lethal_yorick(focus, |_| {});
        assert!(a.tips.len() == 3 && !a.tips.iter().any(|t| t.id == "3078"), "{focus}: {:?}", a.tips);
        // Salvo en «Hacer counter», alguno es de su build y dice con cuál de sus ítems va.
        assert!(focus == "counter" || a.tips.iter().any(|t| matches!(t.with.as_deref(), Some("Cicloespada Voltaica" | "Rencor de Serylda" | "Lanza de Shojin"))), "{focus}: {:?}", a.tips);
    }
    // Sin nada terminado, la Trinidad sigue siendo su primera opción.
    let a = lethal_yorick("balanced", |it| it.clear());
    assert_eq!((a.title, a.tips[0].id.as_str()), (coach::Title::First, "3078"));
}

#[test]
fn a_mana_item_needs_a_champion_that_builds_it() {
    // Manamune va con la Espada Fantasma de Youmuu por Jayce, que gasta y junta maná; Yorick no la arma nunca.
    let a = lethal_yorick("comfort", |it| *it = [3009, 3142, 3161].map(|item_id| coach::LiveItem { item_id }).into());
    assert!(!a.tips.iter().any(|t| t.id == "3004"), "{:?}", a.tips);
}

#[test]
fn a_fed_enemy_always_counts() {
    // Voy 14/3 y casi todos van muy por detrás, pero Kai'Sa va 16/4: es a quien hay que contrarrestar.
    let a = lethal_yorick("balanced", |_| {});
    let r = a.tips[0].reason.as_ref().unwrap_or_else(|| panic!("{:?}", a.tips));
    assert!(r.champs.contains(&"Kai'Sa".to_string()), "{r:?}");
}

#[test]
fn focus_changes_the_build() {
    let counters = |focus: &str| lethal_yorick(focus, |_| {}).tips.iter().map(|t| t.reason.is_some()).collect::<Vec<_>>();
    // Equilibrado: contra el enemigo y, al menos uno, de mi build. Counter: todo contra el enemigo. Principal: mi build primero.
    assert_eq!(counters("balanced"), [true, true, false]);
    assert_eq!(counters("counter"), [true, true, true]);
    assert_eq!(counters("comfort"), [false, false, true]);
    assert_eq!(counters("synergy"), counters("balanced"));
}

#[test]
fn what_i_started_goes_first() {
    let cat = catalog();
    let tips = |ids: &[i64]| {
        let mut g = real("yorick-letalidad-min20.json");
        me_as(&mut g, "Yorick").items = ids.iter().map(|&item_id| coach::LiveItem { item_id }).collect();
        coach::advise(&g, &cat, crate::ddragon::builds(), &[], "balanced").unwrap().tips
    };
    // Cicloespada, El Llamado del Verdugo y Último Suspiro: más de la mitad del Recordatorio Mortal ya está pagada.
    let a = tips(&[3009, 6699, 3123, 3035]);
    assert_eq!((a[0].id.as_str(), a[0].started), ("3033", true), "{a:?}");
    // Con el Bacteriófago y el Hacha Hogareña decidió ir por la Trinidad: se respeta.
    let a = tips(&[3009, 6699, 3033, 3044, 3051]);
    assert_eq!((a[0].id.as_str(), a[0].started), ("3078", true), "{a:?}");
    // Un componente suelto no decide nada.
    assert!(tips(&[3009, 6699, 3033, 3044]).iter().all(|t| !t.started));
    // Antes del primer ítem, igual: El Brutalizador y dos Espadas Largas no van a la Trinidad.
    let a = tips(&[1055, 2020, 1036, 1036]);
    assert!(a[0].started && a[0].id != "3078", "{a:?}");
}

/// Lo que dice el inventario lleno: qué soltar, para comprar qué y cómo.
fn room(a: &coach::Advice) -> Option<(&str, &str, coach::Room)> {
    a.notes.iter().find_map(|n| match n {
        coach::Note::Room { item, next, how } => Some((item.as_str(), next.as_str(), *how)),
        _ => None,
    })
}

fn yorick_with(focus: &str, ids: &[i64]) -> coach::Advice {
    lethal_yorick(focus, |it| *it = ids.iter().map(|&item_id| coach::LiveItem { item_id }).collect())
}

#[test]
fn a_full_inventory_says_what_to_let_go() {
    use coach::Room;
    // Botas, Cicloespada Voltaica y las otras casillas ocupadas: sale primero lo que menos cuesta soltar.
    for (rest, item, how) in [
        (&[1055, 2003, 2055, 3161][..], "Poción de Vida", Room::Use),
        (&[1055, 2031, 2055, 3161], "Poción Reutilizable", Room::Sell),
        (&[1055, 3110, 2055, 3161], "Espada de Doran", Room::Sell),
        (&[3143, 3110, 2055, 3161], "Centinela de Control", Room::Place),
        // La Varita Explosiva no sirve para nada de lo que sugiere.
        (&[3143, 3110, 1026, 3161], "Varita Explosiva", Room::Sell),
    ] {
        let ids: Vec<i64> = [3009, 6699].iter().chain(rest).copied().collect();
        let a = yorick_with("balanced", &ids);
        // Para el primer consejo o, si el oro solo da para una parte, para esa parte.
        let next = match &a.gold {
            Some(coach::Gold::Next { part, .. }) => part,
            _ => &a.tips[0].name,
        };
        assert_eq!(room(&a), Some((item, next.as_str(), how)), "{a:?}");
    }
    // Con una casilla libre no hay nada que soltar.
    assert_eq!(room(&yorick_with("balanced", &[3009, 6699, 6694, 3161, 1055])), None);
    // Antes del primer ítem también.
    let a = yorick_with("balanced", &[1001, 1055, 2003, 2055, 1026, 1026]);
    assert_eq!((a.title, room(&a).map(|r| r.0)), (coach::Title::First, Some("Poción de Vida")));
}

#[test]
fn what_uses_my_components_makes_its_own_room() {
    let cat = catalog();
    let part = |id: &str| cat.item(id).unwrap().from.as_ref().unwrap()[0].parse::<i64>().unwrap();
    let full = [3009, 6699, 6694, 3161, 1055];
    // El primer consejo se arma con un componente que ya tengo: al comprarlo entero se libera su casilla.
    let first = yorick_with("balanced", &full).tips[0].id.clone();
    let mut g = real("yorick-letalidad-min26.json");
    g.active_player.as_mut().unwrap().current_gold = 5000.0;
    me_as(&mut g, "Yorick").items = full.iter().chain(&[part(&first)]).map(|&item_id| coach::LiveItem { item_id }).collect();
    let advise = |g: &LiveGame| coach::advise(g, &cat, crate::ddragon::builds(), &[], "balanced").unwrap();
    let a = advise(&g);
    assert_eq!((a.tips[0].id.as_str(), room(&a)), (first.as_str(), None), "{a:?}");
    // Si el oro solo da para otro componente, ese sí necesita una casilla.
    g.active_player.as_mut().unwrap().current_gold = 1000.0;
    let a = advise(&g);
    if let Some(coach::Gold::Next { part, .. }) = &a.gold {
        assert_eq!(room(&a), Some(("Espada de Doran", part.as_str(), coach::Room::Sell)), "{a:?}");
    } else {
        panic!("{a:?}");
    }
}

#[test]
fn support_and_jungle_items_are_never_let_go() {
    // El ítem de soporte y la cría de la jungla ocupan casilla, pero no se venden.
    for keep in [3869, 3865, 1102] {
        for rest in [&[1055, 3161][..], &[3110, 3161], &[2003, 1026]] {
            let ids: Vec<i64> = [3009, 6699, 6694, keep].iter().chain(rest).copied().collect();
            let a = yorick_with("balanced", &ids);
            let name = catalog().item(&keep.to_string()).unwrap().name.clone();
            assert!(room(&a).is_none_or(|r| r.0 != name), "{a:?}");
        }
    }
}

fn swapped(a: &coach::Advice) -> Option<(&str, &str)> {
    a.notes.iter().find_map(|n| match n {
        coach::Note::Swap { item, next, .. } => Some((item.as_str(), next.as_str())),
        _ => None,
    })
}

/// Cada campeón con muestra y su build más común: unas botas y sus cinco ítems que más arma y se pueden tener juntos.
fn common_builds(cat: &Catalog) -> Vec<(String, Vec<i64>)> {
    let mut out: Vec<(String, Vec<i64>)> = crate::ddragon::builds().unwrap().champs.iter().filter_map(|(champ, roles)| {
        let all = roles.get("ALL").filter(|r| r.games >= 20.0)?;
        let mut five: Vec<i64> = vec![];
        for o in &all.items {
            let id = o.items[0];
            let group = |g: &[u64]| g.contains(&(id as u64)) && five.iter().any(|&x| g.contains(&(x as u64)));
            if five.len() < 5 && !GROUPS.iter().any(|g| group(g)) && coach::is_completed(&id.to_string(), cat.item(&id.to_string())) {
                five.push(id);
            }
        }
        five.push(all.boots.first()?.items[0]);
        (five.len() == 6).then(|| (champ.clone(), five))
    }).collect();
    out.sort();
    out
}

fn as_champ(champ: &str, ids: &[i64], focus: &str, cat: &Catalog) -> coach::Advice {
    let mut g = real("yorick-letalidad-min26.json");
    swap(&mut g, "Yorick", champ);
    me_as(&mut g, champ).items = ids.iter().map(|&item_id| coach::LiveItem { item_id }).collect();
    coach::advise(&g, cat, crate::ddragon::builds(), &[], focus).unwrap()
}

#[test]
fn a_finished_build_says_what_to_swap_with_any_champion() {
    let cat = catalog();
    let all = common_builds(&cat);
    assert!(all.len() > 80, "{}", all.len());
    // Repartido en hilos: son unos 200 consejos.
    std::thread::scope(|s| {
        for part in 0..4 {
            let (cat, all) = (&cat, &all);
            s.spawn(move || all.iter().enumerate().skip(part).step_by(4).for_each(|(i, (champ, ids))| finished(i, champ, ids, cat)));
        }
    });
}

fn finished(i: usize, champ: &str, ids: &[i64], cat: &Catalog) {
    let name = |id: i64| cat.item(&id.to_string()).unwrap().name.as_str();
    let role = &crate::ddragon::builds().unwrap().champs[champ]["ALL"];
    // Un enfoque por campeón, por turnos: los tres con los 100 tardan mucho.
    let a = as_champ(champ, ids, ["balanced", "counter", "comfort"][i % 3], cat);
    match swapped(&a) {
        // Lo que vende lo tengo y no es mi núcleo; lo que compra es el único consejo y cabe con el resto.
        Some((item, next)) => {
            let sold = ids.iter().copied().find(|&id| name(id) == item).unwrap();
            let share = role.items.iter().find(|o| o.items[0] == sold).unwrap().games / role.games;
            assert!(share < 0.7, "{champ}: vende {item} ({share})");
            assert_eq!((a.tips.len(), a.tips[0].name.as_str()), (1, next), "{champ}");
            let buy: u64 = a.tips[0].id.parse().unwrap();
            assert!(!GROUPS.iter().any(|g| g.contains(&buy) && ids.iter().any(|&x| x != sold && g.contains(&(x as u64)))), "{champ}: {next}");
        }
        None => assert!(a.tips.is_empty() && a.gold.is_none() && a.notes.contains(&coach::Note::Done), "{champ}: {a:?}"),
    }
    assert!(room(&a).is_none());
    // Con un ítem que no le sirve en vez del quinto, ese es el que se vende.
    let ap = cat.champs.iter().find(|c| c.id.eq_ignore_ascii_case(champ)).unwrap().info.magic > 6.0;
    let wrong = if ap { 6676 } else { 3089 };
    if ids.contains(&wrong) || role.items.iter().any(|o| o.items[0] == wrong) {
        return;
    }
    let mut bad = ids.to_vec();
    bad[4] = wrong;
    let a = as_champ(champ, &bad, "balanced", cat);
    assert_eq!(swapped(&a).map(|s| s.0), Some(name(wrong)), "{champ}: {:?}", a.notes);
}

#[test]
fn what_grows_with_the_game_is_not_sold() {
    // Muramaná ya se transformó, y el Corazón de Acero y el Robaalmas de Mejai llevan acumulaciones: venderlos las pierde.
    for keep in [3042, 3084, 3041] {
        let a = yorick_with("balanced", &[3009, 6699, 6694, 3161, 3814, keep]);
        let name = catalog().item(&keep.to_string()).unwrap().name.clone();
        assert!(swapped(&a).is_none_or(|s| s.0 != name), "{a:?}");
    }
}

#[test]
fn a_swap_counts_what_the_shop_gives_back() {
    let cat = catalog();
    let gold = |g: f64| {
        let mut game = real("yorick-letalidad-min26.json");
        me_as(&mut game, "Yorick").items = [3009, 6699, 6694, 3161, 3814, 3089].map(|item_id| coach::LiveItem { item_id }).into();
        game.active_player.as_mut().unwrap().current_gold = g;
        coach::advise(&game, &cat, crate::ddragon::builds(), &[], "balanced").unwrap()
    };
    let a = gold(0.0);
    assert_eq!(swapped(&a).unwrap().0, "Sombrero Mortífero de Rabadon", "{a:?}");
    // El Sombrero de Rabadon devuelve el 70 % de lo que cuesta.
    let need = cat.item(&a.tips[0].id).unwrap().gold.total - cat.item("3089").unwrap().gold.sell;
    let item = a.tips[0].name.clone();
    assert_eq!(a.gold, Some(coach::Gold::Short { item: item.clone(), gold: 0.0, need }));
    assert_eq!(gold(need).gold, Some(coach::Gold::Ready { item, gold: need }));
}
