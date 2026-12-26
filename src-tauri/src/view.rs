//! Lo que muestra el panel, ya en el idioma elegido: el motor da datos y aquí se arman las frases.

use crate::coach::{Advice, Carry, Catalog, Gold, Note, Objective, Player, Reason, Room, StartSet, Threat, Tip, Title, WinCondition};
use crate::draft::{Draft, Why};
use crate::panel::{Card, Row, Section, Tone};

/// Data Dragon en el idioma del panel.
pub fn locale(lang: &str) -> &'static str {
    match lang {
        "en" => "en_US",
        "pt" => "pt_BR",
        _ => "es_MX",
    }
}

fn pick<'a>(lang: &str, es: &'a str, en: &'a str, pt: &'a str) -> &'a str {
    match lang {
        "en" => en,
        "pt" => pt,
        _ => es,
    }
}

fn title(lang: &str, t: Title) -> &'static str {
    match t {
        Title::Start => pick(lang, "Inicio", "Start", "Início"),
        Title::First => pick(lang, "Tu primer ítem", "Your first item", "Seu primeiro item"),
        Title::Counter => pick(lang, "Considera", "Consider", "Considere"),
    }
}

/// «62 % de partidas con Yorick»: cuántos lo arman, no cuánto gana ni algo de esta partida.
fn share(lang: &str, n: f64, champ: &str) -> String {
    let p = (n * 100.0).round();
    match lang {
        "en" => format!("{p}% of {champ} games"),
        "pt" => format!("{p}% das partidas com {champ}"),
        _ => format!("{p} % de partidas con {champ}"),
    }
}

/// Por qué se sugiere: ya lo está armando, contra quién sirve, con qué ítem mío va o, si no, porque es lo de siempre.
fn tip_why(lang: &str, t: &Tip, champ: &str) -> String {
    let against = t.reason.as_ref().map(|r| reason(lang, r));
    if t.started {
        let w = pick(lang, "Ya lo estás armando", "You're already building it", "Você já está montando");
        return against.map_or(w.into(), |r| format!("{w} ({r})"));
    }
    let why = against.unwrap_or_else(|| match &t.with {
        Some(item) => format!("{} {item}", pick(lang, "Va con tu", "Goes with your", "Combina com")),
        // Lo que casi no arma no es «general».
        None if t.share.is_some_and(|n| n < 0.1) => pick(lang, "Opción situacional", "Situational pick", "Escolha situacional").into(),
        None => general(lang).into(),
    });
    t.share.map_or(why.clone(), |n| format!("{why} ({})", share(lang, n, champ)))
}

fn general(lang: &str) -> &'static str {
    pick(lang, "Elección general", "Most common choice", "Escolha geral")
}

/// «Vayne está fedeado y pega con críticos»; con varios, «Mucha vida: Sion, Garen»; en Jak'Sho, quién pega con cada tipo de daño.
pub fn reason(lang: &str, r: &Reason) -> String {
    if let Some(m) = &r.mixed {
        let (p, g) = (m.physical.join(", "), m.magic.join(", "));
        return match lang {
            "en" => format!("Physical damage: {p} - Magic damage: {g}"),
            "pt" => format!("Dano físico: {p} - Dano mágico: {g}"),
            _ => format!("Daño físico: {p} - Daño mágico: {g}"),
        };
    }
    // Con comas y sin «y»: «Nunu y Willump» ya lleva una.
    if r.champs.len() > 1 {
        let (es, en, pt) = match r.threat {
            Threat::Physical => ("Daño físico", "Physical damage", "Dano físico"),
            Threat::Magic => ("Daño mágico", "Magic damage", "Dano mágico"),
            Threat::AttackSpeed => ("Velocidad de ataque", "Attack speed", "Velocidade de ataque"),
            Threat::Crit => ("Críticos", "Crits", "Críticos"),
            Threat::Healing => ("Se curan mucho", "Heavy healing", "Se curam muito"),
            Threat::Armor => ("Mucha armadura", "High armor", "Muita armadura"),
            Threat::Mr => ("Mucha resistencia mágica", "High magic resist", "Muita resistência mágica"),
            Threat::Health => ("Mucha vida", "High health", "Muita vida"),
            Threat::PhysicalBurst | Threat::MagicBurst => ("Te pueden matar de un combo", "Can kill you in one combo", "Podem te matar num combo"),
            Threat::Squishy => ("Frágiles: los matas más rápido", "Squishy: you kill them faster", "Frágeis: você os mata mais rápido"),
            Threat::Cc => ("Te inmovilizan mucho", "Heavy crowd control", "Te imobilizam muito"),
        };
        return format!("{}: {}", pick(lang, es, en, pt), r.champs.join(", "));
    }
    let champ = r.champs.first().map_or("", String::as_str);
    // «Jinx está fedeada», «Ahri es frágil: la matas»: Reason.female dice si es campeona.
    let f = r.female;
    let w = if r.fed {
        match lang {
            "en" => format!("{champ} is fed and"),
            "pt" => format!("{champ} está {} e", if f { "fedada" } else { "fedado" }),
            _ => format!("{champ} está {} y", if f { "fedeada" } else { "fedeado" }),
        }
    } else {
        champ.to_string()
    };
    let (es, en, pt) = match r.threat {
        Threat::Physical => ("pega con daño físico", "deals physical damage", "causa dano físico"),
        Threat::Magic => ("pega con daño mágico", "deals magic damage", "causa dano mágico"),
        Threat::AttackSpeed => ("pega con velocidad de ataque", "hits with attack speed", "bate com velocidade de ataque"),
        Threat::Crit => ("pega con críticos", "hits with crits", "bate com críticos"),
        Threat::Healing => ("se cura mucho", "heals a lot", "se cura muito"),
        Threat::Armor => ("acumula armadura", "stacks armor", "acumula armadura"),
        Threat::Mr => ("acumula resistencia mágica", "stacks magic resist", "acumula resistência mágica"),
        Threat::Health => ("tiene mucha vida", "has a lot of health", "tem muita vida"),
        Threat::PhysicalBurst | Threat::MagicBurst => ("te puede matar de un combo", "can kill you in one combo", "pode te matar num combo"),
        Threat::Squishy if f => ("es frágil: la matas más rápido", "is squishy: you kill them faster", "é frágil: você a mata mais rápido"),
        Threat::Squishy => ("es frágil: lo matas más rápido", "is squishy: you kill them faster", "é frágil: você o mata mais rápido"),
        Threat::Cc => ("te inmoviliza mucho", "crowd-controls you a lot", "te imobiliza muito"),
    };
    format!("{w} {}", pick(lang, es, en, pt))
}

fn gold(lang: &str, g: &Gold) -> String {
    match (g, lang) {
        (Gold::Ready { item, gold }, "en") => format!("You can afford {item} ({gold} gold)"),
        (Gold::Ready { item, gold }, "pt") => format!("Já dá para {item} ({gold} de ouro)"),
        (Gold::Ready { item, gold }, _) => format!("Ya te alcanza para {item} ({gold} de oro)"),
        (Gold::Next { part, item, gold }, "en") => format!("With your gold ({gold}): {part} → {item}"),
        (Gold::Next { part, item, gold }, "pt") => format!("Com seu ouro ({gold}): {part} → {item}"),
        (Gold::Next { part, item, gold }, _) => format!("Con tu oro ({gold}): {part} → {item}"),
        (Gold::Short { item, gold, need }, "en") => format!("You have {gold} of {need} gold for {item}"),
        (Gold::Short { item, gold, need }, "pt") => format!("Você tem {gold} de {need} de ouro para {item}"),
        (Gold::Short { item, gold, need }, _) => format!("Tienes {gold} de {need} de oro para {item}"),
    }
}

/// «Akali 17/3».
fn kd(p: &Player) -> String {
    format!("{} {}/{}", p.champ, p.kills, p.deaths)
}

/// «2 Dragones».
fn objective(lang: &str, o: Objective, n: u32) -> String {
    let (es, en, pt) = match o {
        Objective::Dragon => (("Dragón", "Dragones"), ("Dragon", "Dragons"), ("Dragão", "Dragões")),
        Objective::Baron => (("Barón", "Barones"), ("Baron", "Barons"), ("Barão", "Barões")),
        Objective::Herald => (("Heraldo", "Heraldos"), ("Herald", "Heralds"), ("Arauto", "Arautos")),
        Objective::Grubs => (("Larva", "Larvas"), ("Grub", "Grubs"), ("Larva", "Larvas")),
        Objective::Tower => (("Torre", "Torres"), ("Tower", "Towers"), ("Torre", "Torres")),
        Objective::Inhibitor => (("Inhibidor", "Inhibidores"), ("Inhibitor", "Inhibitors"), ("Inibidor", "Inibidores")),
    };
    let (one, many) = match lang {
        "en" => en,
        "pt" => pt,
        _ => es,
    };
    format!("{n} {}", if n == 1 { one } else { many })
}

/// «Equipo: Akali 17/3 y Yone 13/3» y «Enemigo: Vladimir 7/10 (Escala mejor - 2 Dragones)». Sin «·»: lo pidió el usuario.
pub fn win_lines(lang: &str, w: &WinCondition) -> Vec<String> {
    let allies = w.allies.iter().map(kd).collect::<Vec<_>>().join(pick(lang, " y ", " and ", " e "));
    let mut team = match (w.me, allies.is_empty()) {
        (true, true) => pick(lang, "Tú eres la win condition", "You are the win condition", "Você é a win condition").to_string(),
        (true, false) => format!("{}{allies}", pick(lang, "Tú eres la win condition, con ", "You are the win condition, with ", "Você é a win condition, com ")),
        _ => allies,
    };
    if w.ours == Carry::Scales {
        team += if w.me { pick(lang, " (Escalas mejor)", " (You scale best)", " (Você escala melhor)") } else { pick(lang, " (Escala mejor)", " (Scales best)", " (Escala melhor)") };
    }
    let mut more: Vec<String> = vec![];
    if w.theirs == Carry::Scales {
        more.push(pick(lang, "Escala mejor", "Scales best", "Escala melhor").into());
    }
    more.extend(w.objectives.iter().map(|&(o, n)| objective(lang, o, n)));
    let mut enemy = kd(&w.enemy);
    if !more.is_empty() {
        enemy += &format!(" ({})", more.join(" - "));
    }
    vec![format!("{}: {team}", pick(lang, "Equipo", "Team", "Equipe")), format!("{}: {enemy}", pick(lang, "Enemigo", "Enemy", "Inimigo"))]
}

/// Un tip: «Tienen 2 cortacuras: más curación te rinde menos.»
pub fn note(lang: &str, n: &Note) -> String {
    match n {
        Note::Unfit { item, champ, need: "damage" } => match lang {
            "en" => format!("{item} is a tank item: {champ} gets more out of damage."),
            "pt" => format!("{item} é de tanque: com {champ} o dano rende mais."),
            _ => format!("{item} es de tanque: con {champ} te rinde más el daño."),
        },
        Note::Unfit { item, champ, need } => {
            let ad = *need == "ad";
            match lang {
                "en" => format!("{item} doesn't suit {champ}: their damage is {}. Consider selling it.", if ad { "physical" } else { "magic" }),
                "pt" => format!("{item} não serve para {champ}: o dano é {}. Considere vendê-lo.", if ad { "físico" } else { "mágico" }),
                _ => format!("{item} no le sirve a {champ}: su daño es {}. Considera venderlo.", if ad { "físico" } else { "mágico" }),
            }
        }
        Note::AntiHeal { count } => match lang {
            "en" => format!("They have {count} anti-heal items: more healing does less for you."),
            "pt" => format!("Eles têm {count} itens de anticura: mais cura rende menos."),
            _ => format!("Tienen {count} cortacuras: más curación te rinde menos."),
        },
        Note::Boots { have, better, magic } => {
            let (es, en, pt) = if *magic { ("mágico", "magic", "mágico") } else { ("físico", "physical", "físico") };
            match lang {
                "en" => format!("Their damage is almost all {en}: {better} beat {have}."),
                "pt" => format!("O dano deles é quase todo {pt}: {better} rendem mais que {have}."),
                _ => format!("Su daño es casi todo {es}: {better} te rinden más que {have}."),
            }
        }
        Note::NoBoots => pick(lang, "Sin botas te mueves lento: considera unas.", "No boots, you move slowly: consider some.", "Sem botas você anda devagar: considere comprar.").into(),
        Note::Room { item, next, how } => match (how, lang) {
            (Room::Use, "en") => format!("Full inventory: use {item} to make room for {next}."),
            (Room::Use, "pt") => format!("Inventário cheio: use {item} para abrir espaço para {next}."),
            (Room::Use, _) => format!("Inventario lleno: usa {item} para hacerle sitio a {next}."),
            (Room::Place, "en") => format!("Full inventory: place {item} to make room for {next}."),
            (Room::Place, "pt") => format!("Inventário cheio: coloque {item} para abrir espaço para {next}."),
            (Room::Place, _) => format!("Inventario lleno: coloca {item} para hacerle sitio a {next}."),
            (Room::Sell, "en") => format!("Full inventory: sell {item} to buy {next}."),
            (Room::Sell, "pt") => format!("Inventário cheio: venda {item} para comprar {next}."),
            (Room::Sell, _) => format!("Inventario lleno: vende {item} para comprar {next}."),
        },
        Note::Swap { item, next, refund } => match lang {
            "en" => format!("Full build: sell {item} ({refund} gold) and buy {next}."),
            "pt" => format!("Build completa: venda {item} ({refund} de ouro) e compre {next}."),
            _ => format!("Build completa: vende {item} ({refund} de oro) y compra {next}."),
        },
        Note::Done => pick(lang, "Build completa: ningún cambio te ayuda más por ahora.", "Full build: no swap helps you more for now.", "Build completa: nenhuma troca ajuda mais por enquanto.").into(),
        Note::ControlWard { item } => match lang {
            "en" => format!("No {item}: consider one for vision."),
            "pt" => format!("Sem {item}: considere uma para ter visão."),
            _ => format!("No llevas {item}: considera uno para tener visión."),
        },
    }
}

/// «Sortija de Doran + Poción de Vida ×2».
fn names(s: &StartSet) -> String {
    let mut count: Vec<(&str, usize)> = vec![];
    for i in &s.items {
        match count.iter_mut().find(|(n, _)| *n == i.name) {
            Some(c) => c.1 += 1,
            None => count.push((&i.name, 1)),
        }
    }
    count.iter().map(|(n, k)| if *k > 1 { format!("{n} ×{k}") } else { n.to_string() }).collect::<Vec<_>>().join(" + ")
}

/// Consejo de ítems; None si no hay nada que mostrar.
pub fn advice(lang: &str, a: &Advice) -> Option<Card> {
    let mut sections: Vec<Section> = vec![];
    if let Some(w) = &a.win {
        sections.push(Section { head: "Win condition".into(), lines: win_lines(lang, w) });
    }
    if !a.notes.is_empty() {
        sections.push(Section { head: pick(lang, "Tips", "Tips", "Dicas").into(), lines: a.notes.iter().map(|n| note(lang, n)).collect() });
    }
    if a.start.is_empty() && a.tips.is_empty() && sections.is_empty() {
        return None;
    }
    let start = a.start.iter().map(|s| Row {
        icons: s.items.iter().map(|i| i.icon.clone()).collect(),
        big: false,
        title: names(s),
        sub: Some(format!("{} ({})", general(lang), share(lang, s.share, &a.champ))),
    });
    // En «Considera» van por prioridad: 1 es lo que más impacto tiene. «Tu primer ítem» son opciones, sin número.
    let numbered = a.title == Title::Counter;
    let tips = a.tips.iter().enumerate().map(|(i, t)| Row {
        icons: vec![t.icon.clone()],
        big: false,
        title: if numbered { format!("{}. {}", i + 1, t.name) } else { t.name.clone() },
        sub: Some(tip_why(lang, t, &a.champ)),
    });
    let rows: Vec<Row> = start.chain(tips).collect();
    // Sin ítems que mostrar, la primera sección hace de título.
    let head = if rows.is_empty() { std::mem::take(&mut sections[0].head) } else { title(lang, a.title).into() };
    let tone = match a.gold {
        Some(Gold::Ready { .. }) => Tone::Ready,
        Some(Gold::Next { .. }) => Tone::Near,
        _ => Tone::Muted,
    };
    Some(Card { head, rows, sections, foot: a.gold.as_ref().map(|g| gold(lang, g)), tone, moving: false })
}

fn why(lang: &str, w: &Why) -> String {
    match w {
        Why::Counter { enemy, text } => format!("{} {enemy}: {}", pick(lang, "Contra", "Vs", "Contra"), text.get(lang)),
        Why::Stats { enemy, winrate, games } => {
            let p = (winrate * 100.0).round();
            match lang {
                "en" => format!("Wins {p}% vs {enemy} ({games} games)"),
                "pt" => format!("Vence {p}% contra {enemy} ({games} partidas)"),
                _ => format!("Gana el {p} % contra {enemy} ({games} partidas)"),
            }
        }
        Why::Synergy { text, .. } => text.get(lang).into(),
        Why::Balance { need } => match *need {
            "ap" => pick(lang, "Tu equipo necesita daño mágico", "Your team needs magic damage", "Seu time precisa de dano mágico"),
            _ => pick(lang, "Tu equipo necesita daño físico", "Your team needs physical damage", "Seu time precisa de dano físico"),
        }
        .into(),
        Why::Threat { mine, text: Some(text) } => format!("{} {mine}: {}", pick(lang, "Contra tu", "Vs your", "Contra seu"), text.get(lang)),
        Why::Threat { mine, text: None } => format!("{} {mine}", pick(lang, "Le gana a tu", "Beats your", "Vence o seu")),
        Why::Popular => pick(lang, "Muy jugado en tu línea", "Popular in your role", "Muito jogado na sua rota").into(),
        Why::Main => pick(lang, "Tu principal", "Your main", "Seu principal").into(),
    }
}

/// Recomendación en la selección de campeones: el primero, más grande.
pub fn draft(lang: &str, d: &Draft) -> Card {
    Card {
        head: if d.mode == "ban" { pick(lang, "Banea", "Ban", "Bana") } else { pick(lang, "Elige", "Pick", "Escolha") }.into(),
        rows: d
            .options
            .iter()
            .enumerate()
            .map(|(i, o)| Row { icons: vec![o.icon.clone()], big: i == 0, title: o.name.clone(), sub: o.why.as_ref().map(|w| why(lang, w)) })
            .collect(),
        foot: d.options.is_empty().then(|| {
            pick(lang, "Agrega campeones en Champion pool", "Add champions in Champion pool", "Adicione campeões em Champion pool").into()
        }),
        ..Default::default()
    }
}

pub fn no_data(lang: &str) -> Card {
    Card {
        head: pick(
            lang,
            "Coach no pudo bajar los datos de ítems. Revisa tu internet.",
            "Coach couldn't download the item data. Check your internet.",
            "O Coach não conseguiu baixar os dados dos itens. Verifique sua internet.",
        )
        .into(),
        ..Default::default()
    }
}

/// El panel de ejemplo para arrastrarlo adonde se quiera.
pub fn sample(lang: &str, cat: Option<&Catalog>) -> Card {
    let rows = [("3110", Threat::AttackSpeed, "Jinx", true), ("3143", Threat::Crit, "Jinx", true), ("3075", Threat::Healing, "Aatrox", false)]
        .into_iter()
        .map(|(id, threat, champ, fed)| {
            let it = cat.and_then(|c| c.item(id));
            let version = cat.map_or("", |c| &c.version);
            Row {
                icons: vec![format!("{}/cdn/{version}/img/item/{id}.png", crate::coach::DDRAGON)],
                big: false,
                title: it.map_or(id.into(), |i| i.name.clone()),
                sub: Some(reason(lang, &Reason { threat, champs: vec![champ.into()], fed, female: false, mixed: None })),
            }
        })
        .collect();
    Card { head: pick(lang, "Arrástrame", "Drag me", "Arraste-me").into(), rows, moving: true, ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coach::{Carry, ItemRef, Mixed, Note, Objective, Player, WinCondition};

    fn r(threat: Threat, champ: &str, fed: bool) -> Reason {
        Reason { threat, champs: vec![champ.into()], fed, female: false, mixed: None }
    }

    #[test]
    fn reasons_follow_the_champion_gender() {
        let jinx = Reason { female: true, ..r(Threat::Crit, "Jinx", true) };
        assert_eq!(reason("es", &jinx), "Jinx está fedeada y pega con críticos");
        assert_eq!(reason("pt", &jinx), "Jinx está fedada e bate com críticos");
        assert_eq!(reason("en", &jinx), "Jinx is fed and hits with crits");
        let ahri = Reason { female: true, ..r(Threat::Squishy, "Ahri", false) };
        assert_eq!(reason("es", &ahri), "Ahri es frágil: la matas más rápido");
        assert_eq!(reason("pt", &ahri), "Ahri é frágil: você a mata mais rápido");
        assert_eq!(reason("es", &r(Threat::Squishy, "Zed", false)), "Zed es frágil: lo matas más rápido");
    }

    #[test]
    fn crowd_control_reads_naturally() {
        assert_eq!(reason("es", &r(Threat::Cc, "Leona", false)), "Leona te inmoviliza mucho");
        let many = Reason { champs: vec!["Leona".into(), "Nautilus".into(), "Lissandra".into()], ..r(Threat::Cc, "", false) };
        assert_eq!(reason("es", &many), "Te inmovilizan mucho: Leona, Nautilus, Lissandra");
        assert_eq!(reason("en", &many), "Heavy crowd control: Leona, Nautilus, Lissandra");
    }

    #[test]
    fn counter_tips_are_numbered_by_priority() {
        let tip = |id: &str, name: &str| Tip { id: id.into(), name: name.into(), icon: String::new(), reason: None, share: Some(0.5), with: None, started: false };
        let a = Advice { champ: "Yone".into(), title: Title::Counter, start: vec![], tips: vec![tip("3006", "Grebas del Berserker"), tip("6673", "Filo Inmortal")], gold: None, win: None, notes: vec![] };
        let titles: Vec<String> = advice("es", &a).unwrap().rows.into_iter().map(|r| r.title).collect();
        assert_eq!(titles, ["1. Grebas del Berserker", "2. Filo Inmortal"]);
        // «Tu primer ítem» son opciones, no un orden: sin números.
        let first = Advice { champ: "Yone".into(), title: Title::First, ..a };
        assert_eq!(advice("es", &first).unwrap().rows[0].title, "Grebas del Berserker");
    }

    #[test]
    fn gold_line_lights_up_when_it_is_enough() {
        let tone = |g: Gold| advice("es", &Advice { champ: "Yone".into(), title: Title::Counter, start: vec![], tips: vec![], gold: Some(g), win: None, notes: vec![Note::NoBoots] }).unwrap().tone;
        assert_eq!(tone(Gold::Ready { item: "X".into(), gold: 3000.0 }), Tone::Ready);
        assert_eq!(tone(Gold::Next { part: "Y".into(), item: "X".into(), gold: 900.0 }), Tone::Near);
        assert_eq!(tone(Gold::Short { item: "X".into(), gold: 100.0, need: 3000.0 }), Tone::Muted);
    }

    #[test]
    fn tips_read_naturally() {
        let unfit = Note::Unfit { item: "Sombrero Mortífero de Rabadon".into(), champ: "Bel'Veth".into(), need: "ad" };
        assert_eq!(note("es", &unfit), "Sombrero Mortífero de Rabadon no le sirve a Bel'Veth: su daño es físico. Considera venderlo.");
        let tank = Note::Unfit { item: "Corazón de Hielo".into(), champ: "Jinx".into(), need: "damage" };
        assert_eq!(note("es", &tank), "Corazón de Hielo es de tanque: con Jinx te rinde más el daño.");
        assert_eq!(note("es", &Note::AntiHeal { count: 2 }), "Tienen 2 cortacuras: más curación te rinde menos.");
        let boots = Note::Boots { have: "Punteras".into(), better: "Botas de Mercurio".into(), magic: true };
        assert_eq!(note("en", &boots), "Their damage is almost all magic: Botas de Mercurio beat Punteras.");
        let room = |how| Note::Room { item: "Poción de Vida".into(), next: "Filo del Infinito".into(), how };
        assert_eq!(note("es", &room(Room::Use)), "Inventario lleno: usa Poción de Vida para hacerle sitio a Filo del Infinito.");
        assert_eq!(note("es", &room(Room::Sell)), "Inventario lleno: vende Poción de Vida para comprar Filo del Infinito.");
        let swap = Note::Swap { item: "Cota de Espinas".into(), next: "Presagio de Randuin".into(), refund: 1715.0 };
        assert_eq!(note("es", &swap), "Build completa: vende Cota de Espinas (1715 de oro) y compra Presagio de Randuin.");
        let a = Advice { champ: "Yone".into(), title: Title::Counter, start: vec![], tips: vec![], gold: None, win: None, notes: vec![Note::NoBoots] };
        let card = advice("es", &a).unwrap();
        assert_eq!((card.head.as_str(), card.sections[0].lines[0].as_str()), ("Tips", "Sin botas te mueves lento: considera unas."));
    }

    #[test]
    fn win_condition_lines() {
        let p = |champ: &str, kills: f64, deaths: f64, team: &str| Player { champ: champ.into(), team: team.into(), kills, deaths };
        let w = WinCondition {
            me: false,
            allies: vec![p("Akali", 17.0, 3.0, "ORDER"), p("Yone", 13.0, 3.0, "ORDER")],
            ours: Carry::Fed,
            enemy: p("Vladimir", 7.0, 10.0, "CHAOS"),
            theirs: Carry::Scales,
            objectives: vec![(Objective::Dragon, 2), (Objective::Tower, 1)],
        };
        assert_eq!(win_lines("es", &w), ["Equipo: Akali 17/3 y Yone 13/3", "Enemigo: Vladimir 7/10 (Escala mejor - 2 Dragones - 1 Torre)"]);
        let me = WinCondition { me: true, allies: vec![p("Akali", 17.0, 3.0, "ORDER")], theirs: Carry::Best, objectives: vec![], ..w.clone() };
        assert_eq!(win_lines("es", &me), ["Equipo: Tú eres la win condition, con Akali 17/3", "Enemigo: Vladimir 7/10"]);
        let alone = WinCondition { allies: vec![], ours: Carry::Scales, ..me };
        assert_eq!(win_lines("en", &alone)[0], "Team: You are the win condition (You scale best)");
    }

    #[test]
    fn several_enemies_go_in_one_list() {
        let many = Reason { champs: vec!["Morgana".into(), "Vladimir".into(), "Nunu y Willump".into()], ..r(Threat::Magic, "", false) };
        assert_eq!(reason("es", &many), "Daño mágico: Morgana, Vladimir, Nunu y Willump");
        let tanks = Reason { champs: vec!["Sion".into(), "Garen".into()], ..r(Threat::Health, "", false) };
        assert_eq!(reason("en", &tanks), "High health: Sion, Garen");
    }

    #[test]
    fn reasons_read_naturally() {
        assert_eq!(reason("es", &r(Threat::Crit, "Vayne", true)), "Vayne está fedeado y pega con críticos");
        assert_eq!(reason("en", &r(Threat::Healing, "Aatrox", false)), "Aatrox heals a lot");
        let mixed = Reason { mixed: Some(Mixed { physical: vec!["Zed".into(), "Vayne".into()], magic: vec!["Fizz".into()] }), ..r(Threat::Physical, "Zed", false) };
        assert_eq!(reason("es", &mixed), "Daño físico: Zed, Vayne - Daño mágico: Fizz");
    }

    #[test]
    fn start_items_have_names_and_a_reason() {
        let item = |id: &str, name: &str| ItemRef { id: id.into(), name: name.into(), icon: format!("{id}.png") };
        let a = Advice {
            champ: "Yone".into(),
            title: Title::Start,
            start: vec![StartSet { items: vec![item("1056", "Anillo de Doran"), item("2003", "Poción de Vida"), item("2003", "Poción de Vida")], share: 0.62 }],
            tips: vec![],
            gold: None,
            win: None,
            notes: vec![],
        };
        let card = advice("es", &a).unwrap();
        assert_eq!(card.rows[0].title, "Anillo de Doran + Poción de Vida ×2");
        assert_eq!(card.rows[0].sub.as_deref(), Some("Elección general (62 % de partidas con Yone)"));
        let rare = Tip { id: "6333".into(), name: "Danza de la Muerte".into(), icon: "6333.png".into(), reason: None, share: Some(0.05), with: None, started: false };
        assert_eq!(tip_why("es", &rare, "Yorick"), "Opción situacional (5 % de partidas con Yorick)");
        assert_eq!(card.rows[0].icons.len(), 3);
    }

    #[test]
    fn first_item_without_reason_says_general_and_share() {
        let tip = Tip { id: "6672".into(), name: "Matakrakens".into(), icon: String::new(), reason: None, share: Some(0.45), with: None, started: false };
        let a = Advice { champ: "Yone".into(), title: Title::First, start: vec![], tips: vec![tip], gold: Some(Gold::Next { part: "Arco".into(), item: "Matakrakens".into(), gold: 1250.0 }), win: None, notes: vec![] };
        let card = advice("en", &a).unwrap();
        assert_eq!(card.head, "Your first item");
        assert_eq!(card.rows[0].sub.as_deref(), Some("Most common choice (45% of Yone games)"));
        assert_eq!(card.foot.as_deref(), Some("With your gold (1250): Arco → Matakrakens"));
    }

    #[test]
    fn tips_say_why_they_go_with_my_build() {
        let r = Reason { threat: Threat::Healing, champs: vec!["Sett".into()], fed: false, female: false, mixed: None };
        let sub = |lang: &str, reason: Option<Reason>, with: Option<&str>, started: bool| {
            let tip = Tip { id: "3033".into(), name: "X".into(), icon: String::new(), reason, share: None, with: with.map(Into::into), started };
            let a = Advice { champ: "Yone".into(), title: Title::Counter, start: vec![], tips: vec![tip], gold: None, win: None, notes: vec![] };
            advice(lang, &a).unwrap().rows.remove(0).sub.unwrap()
        };
        assert_eq!(sub("es", None, Some("Cicloespada Voltaica"), false), "Va con tu Cicloespada Voltaica");
        assert_eq!(sub("en", None, Some("Voltaic Cyclosword"), false), "Goes with your Voltaic Cyclosword");
        assert_eq!(sub("es", None, None, true), "Ya lo estás armando");
        assert_eq!(sub("es", Some(r.clone()), None, true), "Ya lo estás armando (Sett se cura mucho)");
        assert_eq!(sub("es", Some(r), None, false), "Sett se cura mucho");
    }

    #[test]
    fn empty_advice_shows_nothing() {
        assert!(advice("es", &Advice { champ: "Yone".into(), title: Title::Counter, start: vec![], tips: vec![], gold: None, win: None, notes: vec![] }).is_none());
    }

    #[test]
    fn empty_pool_asks_for_champions() {
        let card = draft("pt", &Draft { mode: "pick", role: "middle".into(), options: vec![] });
        assert_eq!((card.head.as_str(), card.foot.as_deref()), ("Escolha", Some("Adicione campeões em Champion pool")));
    }
}
