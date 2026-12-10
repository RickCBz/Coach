//! Datos que usa el motor: el catálogo de Data Dragon y sus íconos, guardados en disco para no bajarlos en
//! cada partida ni depender de internet, y las estadísticas del parche que trae la app.

use crate::coach::{Builds, Catalog, DDRAGON};
use crate::draft::Matchups;
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::OnceLock,
    time::Duration,
};

/// Builds del parche (las genera `npm run stats`). Sin ellas, solo hay consejos situacionales.
pub fn builds() -> Option<&'static Builds> {
    static B: OnceLock<Option<Builds>> = OnceLock::new();
    B.get_or_init(|| serde_json::from_str(include_str!("../data/builds.json")).ok()).as_ref()
}

/// Enfrentamientos de los últimos parches (los genera `npm run stats`).
pub fn matchups() -> Option<&'static Matchups> {
    static M: OnceLock<Option<Matchups>> = OnceLock::new();
    M.get_or_init(|| sum_patches(include_str!("../data/matchups.json"))).as_ref()
}

/// Los parches de matchups.json en uno solo: más partidas pesan más que un parche nuevo con pocas.
pub fn sum_patches(file: &str) -> Option<Matchups> {
    #[derive(serde::Deserialize)]
    struct File {
        patches: HashMap<String, Matchups>,
    }
    let file: File = serde_json::from_str(file).ok()?;
    let mut out = Matchups::new();
    for m in file.patches.into_values() {
        for (role, champs) in m {
            for (champ, vs) in champs {
                for (enemy, [games, wins]) in vs {
                    let g = out.entry(role.clone()).or_default().entry(champ.clone()).or_default().entry(enemy).or_insert([0.0, 0.0]);
                    g[0] += games;
                    g[1] += wins;
                }
            }
        }
    }
    Some(out)
}

fn http() -> &'static reqwest::Client {
    static C: OnceLock<reqwest::Client> = OnceLock::new();
    C.get_or_init(|| reqwest::Client::builder().timeout(Duration::from_secs(15)).build().expect("cliente HTTP"))
}

async fn get(url: &str) -> Option<String> {
    let r = http().get(url).send().await.ok()?;
    r.status().is_success().then_some(())?;
    r.text().await.ok()
}

/// Ítems y campeones del parche actual en `locale`. Se guarda en `dir/<versión>/<locale>/`; de los parches
/// viejos se borra todo. Sin internet sirve lo último guardado, aunque sea de otro idioma.
pub async fn catalog(dir: &Path, locale: &str) -> Option<Catalog> {
    let version = get(&format!("{DDRAGON}/api/versions.json"))
        .await
        .and_then(|v| serde_json::from_str::<Vec<String>>(&v).ok())
        .and_then(|v| v.into_iter().next());
    let Some(version) = version else { return saved(dir, locale) };
    let here = dir.join(&version).join(locale);
    if let Some(cat) = read(&here, &version) {
        return Some(cat);
    }
    let base = format!("{DDRAGON}/cdn/{version}/data/{locale}");
    let (items_url, champs_url) = (format!("{base}/item.json"), format!("{base}/champion.json"));
    let (items, champs) = tokio::join!(get(&items_url), get(&champs_url));
    let (Some(items), Some(champs)) = (items, champs) else { return saved(dir, locale) };
    let cat = Catalog::parse(&version, &items, &champs).ok()?;
    if fs::create_dir_all(&here).is_ok() {
        let _ = fs::write(here.join("item.json"), items);
        let _ = fs::write(here.join("champion.json"), champs);
        for old in fs::read_dir(dir).into_iter().flatten().flatten() {
            if old.file_name() != version.as_str() {
                let _ = fs::remove_dir_all(old.path());
            }
        }
    }
    Some(cat)
}

fn read(dir: &Path, version: &str) -> Option<Catalog> {
    let items = fs::read_to_string(dir.join("item.json")).ok()?;
    let champs = fs::read_to_string(dir.join("champion.json")).ok()?;
    Catalog::parse(version, &items, &champs).ok()
}

/// El catálogo guardado, mejor en el idioma pedido.
fn saved(dir: &Path, locale: &str) -> Option<Catalog> {
    let version = fs::read_dir(dir).ok()?.flatten().find(|e| e.path().is_dir())?.file_name().into_string().ok()?;
    let langs: Vec<PathBuf> = fs::read_dir(dir.join(&version)).ok()?.flatten().map(|e| e.path()).collect();
    let mine = dir.join(&version).join(locale);
    let order = std::iter::once(mine).chain(langs);
    order.into_iter().find_map(|d| read(&d, &version))
}

/// Dónde se guarda un ícono de Data Dragon: `dir/<versión>/img/…`, junto al catálogo de esa versión.
pub fn icon_path(dir: &Path, url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix(&format!("{DDRAGON}/cdn/"))?;
    (!rest.contains("..")).then(|| dir.join(rest))
}

pub async fn download(url: &str, path: &Path) -> bool {
    let Ok(r) = http().get(url).send().await else { return false };
    let Some(bytes) = (if r.status().is_success() { r.bytes().await.ok() } else { None }) else { return false };
    let tmp = path.with_extension("part");
    fs::create_dir_all(path.parent().unwrap()).is_ok() && fs::write(&tmp, &bytes).is_ok() && fs::rename(&tmp, path).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_every_saved_patch() {
        let m = sum_patches(
            r#"{"patches":{"16.23":{"MIDDLE":{"Ahri":{"Veigar":[10,6]}}},"16.24":{"MIDDLE":{"Ahri":{"Veigar":[30,15],"Zed":[5,1]}},"TOP":{"Darius":{"Garen":[8,4]}}}}}"#,
        )
        .unwrap();
        assert_eq!(m["MIDDLE"]["Ahri"]["Veigar"], [40.0, 21.0]);
        assert_eq!(m["MIDDLE"]["Ahri"]["Zed"], [5.0, 1.0]);
        assert_eq!(m["TOP"]["Darius"]["Garen"], [8.0, 4.0]);
        assert!(sum_patches(r#"{"patches":{}}"#).unwrap().is_empty());
    }

    #[test]
    fn shipped_stats_load() {
        assert!(builds().is_some_and(|b| b.champs.len() > 100));
        assert!(matchups().is_some());
    }

    #[test]
    fn icons_stay_inside_the_cache() {
        let dir = Path::new("cache");
        assert_eq!(icon_path(dir, &format!("{DDRAGON}/cdn/16.24.1/img/item/3110.png")), Some(dir.join("16.24.1/img/item/3110.png")));
        assert_eq!(icon_path(dir, &format!("{DDRAGON}/cdn/../../x.png")), None);
        assert_eq!(icon_path(dir, "https://example.com/x.png"), None);
    }
}
