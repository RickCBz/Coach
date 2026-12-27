//! Lo que muestra el panel, ya en el idioma elegido: el motor da datos y aquí se arman las frases.

use crate::coach::{Advice, Carry, Catalog, Elixir, Gives, Gold, Note, Objective, Player, Reason, Room, StartSet, Threat, Tip, Title, Vision, When, WinCondition};
use crate::coach::Why as SwapWhy;
use crate::draft::{Draft, Why};
use crate::panel::{Card, Kind, Row, Section, Tone};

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

/// Por qué se sugiere: ya lo está armando, contra quién sirve, con qué ítem mío va, qué me da o, si no, porque es lo de
/// siempre.
fn tip_why(lang: &str, t: &Tip, champ: &str) -> String {
    if t.started {
        let w = pick(lang, "Ya lo estás armando", "You're already building it", "Você já está montando");
        return t.reason.as_ref().map_or(w.into(), |r| format!("{w} ({})", [Some(against(lang, r)), killer(lang, r)].into_iter().flatten().collect::<Vec<_>>().join(" - ")));
    }
    let why = t.reason.as_ref().map(|r| reason(lang, r)).unwrap_or_else(|| match (&t.with, t.gives) {
        (Some(item), _) => format!("{} {item}", pick(lang, "Va con tu", "Goes with your", "Combina com")),
        (_, Some(g)) => gives(lang, g).into(),
        // Lo que casi no arma no es «general».
        _ if t.share.is_some_and(|n| n < 0.1) => pick(lang, "Opción situacional", "Situational pick", "Escolha situacional").into(),
        _ => general(lang).into(),
    });
    t.share.map_or(why.clone(), |n| format!("{why} ({})", share(lang, n, champ)))
}

fn general(lang: &str) -> &'static str {
    pick(lang, "Elección general", "Most common choice", "Escolha geral")
}

fn gives(lang: &str, g: Gives) -> &str {
    match g {
        Gives::Damage => pick(lang, "Te da más daño", "It gives you more damage", "Te dá mais dano"),
        Gives::Life => pick(lang, "Te da más vida para aguantar", "It gives you more health to survive", "Te dá mais vida para aguentar"),
        Gives::Speed => pick(lang, "Te da velocidad para moverte y pelear", "It gives you speed to move and fight", "Te dá velocidade para se mover e lutar"),
    }
}

/// El motivo y, si alguno me viene matando, cuántas veces: «Daño mágico: Viktor, Lux (Viktor te mató 5 veces)».
pub fn reason(lang: &str, r: &Reason) -> String {
    let main = against(lang, r);
    killer(lang, r).map_or(main.clone(), |k| format!("{main} ({k})"))
}

fn killer(lang: &str, r: &Reason) -> Option<String> {
    let (champ, n) = r.killer.as_ref()?;
    // Con uno solo ya se sabe quién.
    let alone = r.mixed.is_none() && r.champs.len() == 1;
    Some(match (lang, alone) {
        ("en", true) => format!("Killed you {n} times"),
        ("en", _) => format!("{champ} killed you {n} times"),
        ("pt", true) => format!("Te matou {n} vezes"),
        ("pt", _) => format!("{champ} te matou {n} vezes"),
        (_, true) => format!("Te mató {n} veces"),
        _ => format!("{champ} te mató {n} veces"),
    })
}

/// «Vayne está fedeado y pega con críticos»; con varios, «Mucha vida: Sion, Garen»; en Jak'Sho, quién pega con cada tipo de daño.
fn against(lang: &str, r: &Reason) -> String {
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
            Threat::LowArmor => ("Llevan poca armadura", "Low armor", "Têm pouca armadura"),
            Threat::LowMr => ("Llevan poca resistencia mágica", "Low magic resist", "Têm pouca resistência mágica"),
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
        Threat::LowArmor => ("lleva poca armadura", "has low armor", "tem pouca armadura"),
        Threat::LowMr => ("lleva poca resistencia mágica", "has low magic resist", "tem pouca resistência mágica"),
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

/// Por qué ese cambio, en una frase.
fn swap_why(lang: &str, item: &str, why: &SwapWhy) -> String {
    match why {
        SwapWhy::Resist { magic, champs, have, other } => {
            let who = champs.join(", ");
            let (armor, mr) = (pick(lang, "armadura", "armor", "armadura"), pick(lang, "resistencia mágica", "magic resist", "resistência mágica"));
            let (this, that) = if *magic { (mr, armor) } else { (armor, mr) };
            match (lang, have < other) {
                ("en", true) => format!("You have {other} {that} and only {have} {this}."),
                ("en", _) => format!("What hurts you most is the {} damage from {who}.", if *magic { "magic" } else { "physical" }),
                ("pt", true) => format!("Você tem {other} de {that} e só {have} de {this}."),
                ("pt", _) => format!("O que mais te machuca é o dano {} de {who}.", if *magic { "mágico" } else { "físico" }),
                (_, true) => format!("Tienes {other} de {that} y solo {have} de {this}."),
                _ => format!("Lo que más te duele es el daño {} de {who}.", if *magic { "mágico" } else { "físico" }),
            }
        }
        SwapWhy::Enemy(r) => format!("{}.", reason(lang, r)),
        SwapWhy::Unfit => match lang {
            "en" => format!("{item} doesn't suit your champion."),
            "pt" => format!("{item} não combina com seu campeão."),
            _ => format!("{item} no va con tu campeón."),
        },
        SwapWhy::With(mine) => format!("{} {mine}.", pick(lang, "Va con tu", "It goes with your", "Combina com")),
        SwapWhy::Gives(g) => format!("{}.", gives(lang, *g)),
    }
}

/// «Viktor está muerto», «Jinx y Nami están muertas».
fn dead(lang: &str, champs: &[String], female: bool) -> String {
    let who = champs.join(pick(lang, " y ", " and ", " e "));
    match (lang, champs.len() > 1) {
        ("en", many) => format!("{who} {} dead", if many { "are" } else { "is" }),
        ("pt", many) => format!("{who} {} {}{}", if many { "estão" } else { "está" }, if female { "morta" } else { "morto" }, if many { "s" } else { "" }),
        (_, many) => format!("{who} {} {}{}", if many { "están" } else { "está" }, if female { "muerta" } else { "muerto" }, if many { "s" } else { "" }),
    }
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
            (Room::Sell, "en") => format!("Full inventory: sell {item} and buy {next}. You can afford it and it gives you more."),
            (Room::Sell, "pt") => format!("Inventário cheio: venda {item} e compre {next}. Já dá para comprar e rende mais."),
            (Room::Sell, _) => format!("Inventario lleno: vende {item} y compra {next}. Ya te alcanza y te da más."),
        },
        Note::Swap { item, next, refund, short, why } => {
            let what = match (lang, *short > 0.0) {
                ("en", false) => format!("Full build: sell {item} ({refund} gold) and buy {next}."),
                ("en", true) => format!("Full build: save {short} more gold and swap {item} for {next}."),
                ("pt", false) => format!("Build completa: venda {item} ({refund} de ouro) e compre {next}."),
                ("pt", true) => format!("Build completa: junte mais {short} de ouro e troque {item} por {next}."),
                (_, false) => format!("Build completa: vende {item} ({refund} de oro) y compra {next}."),
                (_, true) => format!("Build completa: junta {short} de oro más y cambia {item} por {next}."),
            };
            format!("{what} {}", swap_why(lang, item, why))
        }
        Note::Elixir { item, gives } => {
            let (es, en, pt) = match gives {
                Elixir::Iron => ("Más vida y menos control", "More health and less crowd control", "Mais vida e menos controle"),
                Elixir::Wrath => ("Más daño físico y te curas al pegar", "More physical damage and healing when you hit", "Mais dano físico e cura ao bater"),
                Elixir::Sorcery => ("Más poder de habilidad y daño extra", "More ability power and bonus damage", "Mais poder de habilidade e dano extra"),
            };
            match lang {
                "en" => format!("Gold to spare: buy {item}. {en} for 3 minutes."),
                "pt" => format!("Sobra ouro: compre {item}. {pt} por 3 minutos."),
                _ => format!("Te sobra oro: compra {item}. {es} por 3 minutos."),
            }
        }
        Note::Trinket { item, why } => {
            let why = match why {
                Vision::Stealth(champs) => {
                    let (who, one) = (champs.join(", "), champs.len() == 1);
                    match lang {
                        "en" => format!("{who} {}", if one { "goes unseen or sets hidden traps" } else { "go unseen or set hidden traps" }),
                        "pt" => format!("{who} {}", if one { "se esconde ou põe armadilhas invisíveis" } else { "se escondem ou põem armadilhas invisíveis" }),
                        _ => format!("{who} {}", if one { "se oculta o pone trampas invisibles" } else { "se ocultan o ponen trampas invisibles" }),
                    }
                }
                Vision::Clear => pick(lang, "encuentra y apaga sus centinelas", "it finds and disables their wards", "encontra e desativa as sentinelas deles").into(),
                Vision::Far => pick(lang, "pones visión de lejos, sin arriesgarte", "you ward from afar, without risk", "você põe visão de longe, sem se arriscar").into(),
            };
            match lang {
                "en" => format!("Swap your trinket for {item}: {why}."),
                "pt" => format!("Troque seu amuleto por {item}: {why}."),
                _ => format!("Cambia tu amuleto por {item}: {why}."),
            }
        }
        Note::Potion { item } => match lang {
            "en" => format!("Low on health and no potions: get a {item} on your next recall."),
            "pt" => format!("Pouca vida e sem poções: leve uma {item} na próxima volta à base."),
            _ => format!("Te falta vida y no llevas pociones: compra una {item} al volver a base."),
        },
        Note::Recall { when: When::RivalDead { champs, female }, buy } => {
            let who = dead(lang, champs, *female);
            match lang {
                "en" => format!("{who}: push the wave and recall. You can afford {buy}."),
                "pt" => format!("{who}: empurre a onda e volte à base. Já dá para {buy}."),
                _ => format!("{who}: empuja la oleada y vuelve a base. Te alcanza para {buy}."),
            }
        }
        Note::Recall { when: When::LowHealth, buy } => match lang {
            "en" => format!("Low health and you can afford {buy}: good time to recall."),
            "pt" => format!("Pouca vida e já dá para {buy}: bom momento para voltar à base."),
            _ => format!("Tienes poca vida y te alcanza para {buy}: buen momento para volver a base."),
        },
        Note::Recall { when: When::Gold { rivals }, buy } => {
            let who = rivals.join(pick(lang, " y ", " and ", " e "));
            match (lang, rivals.len()) {
                ("en", 0) => format!("You can afford {buy}: push the wave and recall."),
                ("en", n) => format!("You can afford {buy}. {who} {} still in lane: stay until you push the wave, then recall.", if n > 1 { "are" } else { "is" }),
                ("pt", 0) => format!("Já dá para {buy}: empurre a onda e volte à base."),
                ("pt", n) => format!("Já dá para {buy}. {who} {} na rota: fique até empurrar a onda e depois volte à base.", if n > 1 { "continuam" } else { "continua" }),
                (_, 0) => format!("Ya te alcanza para {buy}: empuja la oleada y vuelve a base."),
                (_, n) => format!("Ya te alcanza para {buy}. {who} {} en línea: quédate hasta empujar la oleada y luego vuelve a base.", if n > 1 { "siguen" } else { "sigue" }),
            }
        }
        Note::Stay { champs, female, item, short } => {
            let who = dead(lang, champs, *female);
            match lang {
                "en" => format!("{who}: stay, push the wave and hit the tower. You need {short} more gold for {item}."),
                "pt" => format!("{who}: fique, empurre a onda e bata na torre. Faltam {short} de ouro para {item}."),
                _ => format!("{who}: quédate, empuja la oleada y pega a la torre. Te faltan {short} de oro para {item}."),
            }
        }
        Note::Invade { champ, female } => {
            let who = dead(lang, std::slice::from_ref(champ), *female);
            match lang {
                "en" => format!("{who}: good time for a dragon, a gank or their jungle."),
                "pt" => format!("{who}: bom momento para um dragão, um gank ou a selva deles."),
                _ => format!("{who}: buen momento para un dragón, un gank o su jungla."),
            }
        }
        Note::Objective { dead, baron } => match (lang, baron) {
            ("en", true) => format!("{dead} enemies dead: good time for Baron, a dragon or a tower."),
            ("en", _) => format!("{dead} enemies dead: good time for a dragon or a tower."),
            ("pt", true) => format!("{dead} inimigos mortos: bom momento para Barão, um dragão ou uma torre."),
            ("pt", _) => format!("{dead} inimigos mortos: bom momento para um dragão ou uma torre."),
            (_, true) => format!("{dead} enemigos muertos: buen momento para Barón, un dragón o una torre."),
            _ => format!("{dead} enemigos muertos: buen momento para un dragón o una torre."),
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
    // Primero lo que vale solo ahora, luego los tips; quién lleva la partida puede esperar.
    let mut sections: Vec<Section> = vec![];
    for (now, head, kind) in [(true, pick(lang, "Ahora", "Now", "Agora"), Kind::Now), (false, pick(lang, "Tips", "Tips", "Dicas"), Kind::Tip)] {
        let lines: Vec<String> = a.notes.iter().filter(|n| n.now() == now).map(|n| note(lang, n)).collect();
        if !lines.is_empty() {
            sections.push(Section { head: head.into(), lines, kind });
        }
    }
    if let Some(w) = &a.win {
        sections.push(Section { head: "Win condition".into(), lines: win_lines(lang, w), kind: Kind::Plain });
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
                sub: Some(reason(lang, &Reason { threat, champs: vec![champ.into()], fed, female: false, mixed: None, killer: None })),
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
        Reason { threat, champs: vec![champ.into()], fed, female: false, mixed: None, killer: None }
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
        let tip = |id: &str, name: &str| Tip { id: id.into(), name: name.into(), icon: String::new(), reason: None, share: Some(0.5), with: None, started: false, gives: None };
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
        assert_eq!(note("es", &room(Room::Sell)), "Inventario lleno: vende Poción de Vida y compra Filo del Infinito. Ya te alcanza y te da más.");
        let swap = |short: f64, why| Note::Swap { item: "Punteras".into(), next: "Fuerza de la Naturaleza".into(), refund: 840.0, short, why };
        let mr = SwapWhy::Resist { magic: true, champs: vec!["Viktor".into()], have: 112, other: 301 };
        assert_eq!(note("es", &swap(0.0, mr.clone())), "Build completa: vende Punteras (840 de oro) y compra Fuerza de la Naturaleza. Tienes 301 de armadura y solo 112 de resistencia mágica.");
        assert_eq!(note("es", &swap(461.0, mr)), "Build completa: junta 461 de oro más y cambia Punteras por Fuerza de la Naturaleza. Tienes 301 de armadura y solo 112 de resistencia mágica.");
        assert_eq!(swap_why("es", "X", &SwapWhy::Resist { magic: false, champs: vec!["Jinx".into(), "Vi".into()], have: 200, other: 90 }), "Lo que más te duele es el daño físico de Jinx, Vi.");
        assert_eq!(swap_why("es", "X", &SwapWhy::With("Filo del Infinito".into())), "Va con tu Filo del Infinito.");
        assert_eq!(swap_why("es", "X", &SwapWhy::Gives(Gives::Damage)), "Te da más daño.");
        assert_eq!(swap_why("es", "X", &SwapWhy::Enemy(r(Threat::Healing, "Aatrox", false))), "Aatrox se cura mucho.");
        let a = Advice { champ: "Yone".into(), title: Title::Counter, start: vec![], tips: vec![], gold: None, win: None, notes: vec![Note::NoBoots] };
        let card = advice("es", &a).unwrap();
        assert_eq!((card.head.as_str(), card.sections[0].lines[0].as_str()), ("Tips", "Sin botas te mueves lento: considera unas."));
    }

    #[test]
    fn what_matters_now_goes_first_and_on_its_own() {
        let down = |champs: &[&str], female| When::RivalDead { champs: champs.iter().map(|c| c.to_string()).collect(), female };
        let recall = |when| Note::Recall { when, buy: "Cota de Malla".into() };
        assert_eq!(note("es", &recall(down(&["Viktor"], false))), "Viktor está muerto: empuja la oleada y vuelve a base. Te alcanza para Cota de Malla.");
        assert_eq!(note("es", &recall(down(&["Jinx", "Nami"], true))), "Jinx y Nami están muertas: empuja la oleada y vuelve a base. Te alcanza para Cota de Malla.");
        assert_eq!(note("pt", &recall(down(&["Jinx"], true))), "Jinx está morta: empurre a onda e volte à base. Já dá para Cota de Malla.");
        let stay = Note::Stay { champs: vec!["Viktor".into()], female: false, item: "Cota de Malla".into(), short: 250.0 };
        assert_eq!(note("es", &stay), "Viktor está muerto: quédate, empuja la oleada y pega a la torre. Te faltan 250 de oro para Cota de Malla.");
        let gold = |rivals: &[&str]| recall(When::Gold { rivals: rivals.iter().map(|r| r.to_string()).collect() });
        assert_eq!(note("es", &gold(&["Viktor"])), "Ya te alcanza para Cota de Malla. Viktor sigue en línea: quédate hasta empujar la oleada y luego vuelve a base.");
        assert_eq!(note("es", &gold(&["Jinx", "Nami"])), "Ya te alcanza para Cota de Malla. Jinx y Nami siguen en línea: quédate hasta empujar la oleada y luego vuelve a base.");
        assert_eq!(note("es", &gold(&[])), "Ya te alcanza para Cota de Malla: empuja la oleada y vuelve a base.");
        let w = WinCondition { me: true, allies: vec![], ours: Carry::Best, enemy: Player { champ: "Viktor".into(), team: "CHAOS".into(), kills: 1.0, deaths: 0.0 }, theirs: Carry::Best, objectives: vec![] };
        let a = Advice { champ: "Yone".into(), title: Title::Counter, start: vec![], tips: vec![], gold: None, win: Some(w), notes: vec![stay, Note::NoBoots] };
        let card = advice("es", &a).unwrap();
        assert_eq!((card.head.as_str(), card.sections[0].kind), ("Ahora", Kind::Now));
        assert_eq!(card.sections[1..].iter().map(|s| (s.head.as_str(), s.kind)).collect::<Vec<_>>(), [("Tips", Kind::Tip), ("Win condition", Kind::Plain)]);
    }

    #[test]
    fn reasons_say_who_kills_me() {
        let one = Reason { killer: Some(("Viktor".into(), 5)), ..r(Threat::Magic, "Viktor", false) };
        assert_eq!(reason("es", &one), "Viktor pega con daño mágico (Te mató 5 veces)");
        let many = Reason { champs: vec!["Lux".into(), "Viktor".into()], ..one.clone() };
        assert_eq!(reason("es", &many), "Daño mágico: Lux, Viktor (Viktor te mató 5 veces)");
        let tip = Tip { id: "1".into(), name: "X".into(), icon: String::new(), reason: Some(many), share: None, with: None, started: true, gives: None };
        assert_eq!(tip_why("es", &tip, "Yone"), "Ya lo estás armando (Daño mágico: Lux, Viktor - Viktor te mató 5 veces)");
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
        let rare = Tip { id: "6333".into(), name: "Danza de la Muerte".into(), icon: "6333.png".into(), reason: None, share: Some(0.05), with: None, started: false, gives: None };
        assert_eq!(tip_why("es", &rare, "Yorick"), "Opción situacional (5 % de partidas con Yorick)");
        assert_eq!(card.rows[0].icons.len(), 3);
    }

    #[test]
    fn first_item_without_reason_says_general_and_share() {
        let tip = Tip { id: "6672".into(), name: "Matakrakens".into(), icon: String::new(), reason: None, share: Some(0.45), with: None, started: false, gives: None };
        let a = Advice { champ: "Yone".into(), title: Title::First, start: vec![], tips: vec![tip], gold: Some(Gold::Next { part: "Arco".into(), item: "Matakrakens".into(), gold: 1250.0 }), win: None, notes: vec![] };
        let card = advice("en", &a).unwrap();
        assert_eq!(card.head, "Your first item");
        assert_eq!(card.rows[0].sub.as_deref(), Some("Most common choice (45% of Yone games)"));
        assert_eq!(card.foot.as_deref(), Some("With your gold (1250): Arco → Matakrakens"));
    }

    #[test]
    fn tips_say_why_they_go_with_my_build() {
        let r = Reason { threat: Threat::Healing, champs: vec!["Sett".into()], fed: false, female: false, mixed: None, killer: None };
        let sub = |lang: &str, reason: Option<Reason>, with: Option<&str>, started: bool| {
            let tip = Tip { id: "3033".into(), name: "X".into(), icon: String::new(), reason, share: None, with: with.map(Into::into), started, gives: None };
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
