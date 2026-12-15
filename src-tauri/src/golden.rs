//! Pruebas del motor con partidas grabadas.
//!
//! `fixtures/golden.jsonl` guarda, por escenario, la entrada y lo que responde el motor (nació de las pruebas
//! del motor en TypeScript: tanque contra Jinx fedeada, partidas reales anonimizadas, bans, prioridades…).
//! Si un cambio de reglas lo mueve a propósito, el fallo dice qué escenario cambió: se revisa y se regraba con
//! `LCOACH_GOLDEN_WRITE=1`.
//! `LCOACH_GOLDEN=<archivo>` corre otro archivo con el mismo formato (por ejemplo, capturas propias).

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
            serde_json::to_value(coach::advise(&game, cat, builds(&input["builds"]).as_ref(), &[]))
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
    let path = std::env::var("LCOACH_GOLDEN").map_or(fixture("golden.jsonl"), PathBuf::from);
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
    if std::env::var_os("LCOACH_GOLDEN_WRITE").is_some() {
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
        coach::advise(&g, &catalog(), crate::ddragon::builds(), &[]).unwrap()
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
    let win = |g: &LiveGame| coach::advise(g, &cat, crate::ddragon::builds(), &[]).unwrap().win.unwrap();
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
    let a = coach::advise(&real("yorick-min09-2.json"), &catalog(), crate::ddragon::builds(), &[]).unwrap();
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
        coach::advise(&game, &cat, crate::ddragon::builds(), &[]).unwrap().gold.unwrap()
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
    let notes = |g: &LiveGame| coach::advise(g, &cat, crate::ddragon::builds(), &[]).unwrap().notes;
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
    let a = coach::advise(&g, &cat, crate::ddragon::builds(), &[]).unwrap();
    assert!(coach::is_tier2_boots(cat.item(&a.tips[0].id)), "{:?}", a.tips);
    assert!(!a.notes.contains(&Note::NoBoots));

    // Inventario lleno con un Doran, pero con un Cristal de Rubí y una Daga a medio armar: primero se terminan esos.
    let starter = Note::Starter { item: "Espada de Doran".into() };
    let mut g = base.clone();
    me(&mut g).push(item(1055));
    assert!(!notes(&g).contains(&starter));
    // Con todo lo demás terminado (las Botas de Mercurio cuentan como terminadas), considera venderlo.
    // Nunca más de dos tips.
    let mut full = g.clone();
    for i in me(&mut full).iter_mut().filter(|i| [1028, 1042].contains(&i.item_id)) {
        i.item_id = if i.item_id == 1028 { 3071 } else { 3026 };
    }
    let n = notes(&full);
    assert!(n.contains(&starter), "{n:?}");
    assert!(n.len() <= 2);
    // Unas botas básicas también están a medias.
    let mut g = full.clone();
    me(&mut g).iter_mut().filter(|i| i.item_id == 3111).for_each(|i| i.item_id = 1001);
    assert!(!notes(&g).contains(&starter));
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
    let a = coach::advise(&g, &catalog(), crate::ddragon::builds(), &[]).unwrap();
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
    let a = coach::advise(&g2, &catalog(), crate::ddragon::builds(), &[]).unwrap();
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
    let a = coach::advise(&three, &cat, crate::ddragon::builds(), &[]).unwrap();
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
    assert_eq!(coach::advise(&one, &cat, crate::ddragon::builds(), &[]).unwrap().tips[0].id, "3006");
}

#[test]
fn early_tips_beat_my_lane_opponent() {
    let cat = catalog();
    let mut g = real("belveth-min13-2.json");
    me_as(&mut g, "Yone");
    let garen = g.all_players.iter_mut().find(|p| p.champion_name == "Garen").unwrap();
    (garen.scores.kills, garen.scores.deaths) = (7.0, 1.0);
    // Minuto 13: lo que más pesa es Garen 7/1, mi rival de línea, aunque Vladimir y Morgana hacen más daño mágico.
    let first = |g: &LiveGame| coach::advise(g, &cat, crate::ddragon::builds(), &[]).unwrap().tips.into_iter().find_map(|t| t.reason).map(|r| r.champs);
    assert_eq!(first(&g).as_deref().and_then(|c| c.first()).map(String::as_str), Some("Garen"), "{:?}", first(&g));
    // Pasado el minuto 14 ya cuenta todo el equipo.
    g.game_data.as_mut().unwrap().game_time = Some(1500.0);
    assert_ne!(first(&g), Some(vec!["Garen".to_string()]));
}

#[test]
fn shown_items_keep_their_place() {
    let cat = catalog();
    let g = real("belveth-min22.json");
    let ids = |prev: &[String]| coach::advise(&g, &cat, crate::ddragon::builds(), prev).unwrap().tips.into_iter().map(|t| t.id).collect::<Vec<_>>();
    // Primero el Matakrakens (su núcleo). Después, Presagio de Randuin y Danza de la Muerte puntúan parecido: si la
    // Danza ya se mostraba antes, sigue antes.
    assert_eq!(ids(&[]), ["6672", "3143", "6333"]);
    assert_eq!(ids(&["6333".into()]), ["6672", "6333", "3143"]);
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

/// Para afinar reglas: muestra el panel de cada captura de una carpeta (las de `%LOCALAPPDATA%\pe.lcoach.app\capturas`).
/// `LCOACH_REPLAY=<carpeta> cargo test replay -- --ignored --nocapture`
#[test]
#[ignore]
fn replay() {
    let dir = std::env::var("LCOACH_REPLAY").unwrap();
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
        let a = coach::advise(&g, &cat, b.as_ref(), &prev);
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
    coach::advise(&g, &catalog(), crate::ddragon::builds(), &[]).unwrap()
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
    coach::advise(&g, &catalog(), crate::ddragon::builds(), &[]).unwrap()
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
    let a = coach::advise(&real("yorick-min20.json"), &catalog(), crate::ddragon::builds(), &prev).unwrap();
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
