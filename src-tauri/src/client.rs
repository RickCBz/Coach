//! Lee la selección de campeones desde el cliente de LoL (LCU). Solo pide datos: nunca elige ni banea.

use serde_json::{json, Value};
use std::{fs, path::PathBuf, time::Duration};
use tauri::AppHandle;
use tokio::time::sleep;

const SETTINGS_YAML: &str =
    r"C:\ProgramData\Riot Games\Metadata\league_of_legends.live\league_of_legends.live.product_settings.yaml";
const DEFAULT_DIR: &str = r"C:\Riot Games\League of Legends";

/// lockfile = "LeagueClient:pid:puerto:clave:https" → (pid, puerto, clave)
fn parse_lock(s: &str) -> Option<(u32, u16, String)> {
    let p: Vec<&str> = s.trim().split(':').collect();
    Some((p.get(1)?.parse().ok()?, p.get(2)?.parse().ok()?, p.get(3)?.to_string()))
}

/// `product_install_full_path` del archivo de ajustes que deja el instalador de Riot.
fn parse_install_path(yaml: &str) -> Option<String> {
    yaml.lines().find_map(|l| {
        l.trim()
            .strip_prefix("product_install_full_path:")
            .map(|v| v.trim().trim_matches('"').to_string())
    })
}

/// Dónde buscar el lockfile. `LCOACH_LEAGUE_DIR` manda sobre todo: sirve para probar con un cliente falso.
fn league_dirs() -> Vec<PathBuf> {
    if let Some(dir) = std::env::var_os("LCOACH_LEAGUE_DIR") {
        return vec![dir.into()];
    }
    let mut dirs: Vec<PathBuf> = fs::read_to_string(SETTINGS_YAML)
        .ok()
        .and_then(|y| parse_install_path(&y))
        .into_iter()
        .map(PathBuf::from)
        .collect();
    dirs.push(DEFAULT_DIR.into());
    dirs
}

/// Un lockfile que quedó de un cliente cerrado de golpe no cuenta.
fn read_lock() -> Option<(u16, String)> {
    league_dirs().iter().find_map(|d| {
        let (pid, port, pass) = parse_lock(&fs::read_to_string(d.join("lockfile")).ok()?)?;
        client_running(pid).then_some((port, pass))
    })
}

#[cfg(windows)]
fn client_running(pid: u32) -> bool {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, GetLastError, ERROR_ACCESS_DENIED, STILL_ACTIVE},
        System::Threading::{GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION},
    };
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            // Sin permiso para abrirlo igual existe; cualquier otro error es que ya no está.
            return GetLastError() == ERROR_ACCESS_DENIED;
        }
        let mut code = 0;
        let ok = GetExitCodeProcess(h, &mut code) != 0;
        CloseHandle(h);
        ok && code == STILL_ACTIVE as u32
    }
}

#[cfg(not(windows))]
fn client_running(_: u32) -> bool {
    true
}

/// Si en esta selección me toca elegir campeón. En ARAM no hay turnos y no hay nada que recomendar.
fn my_pick(session: &Value) -> bool {
    let me = &session["localPlayerCellId"];
    me.is_number()
        && session["actions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_array)
            .flatten()
            .any(|a| a["type"] == "pick" && &a["actorCellId"] == me)
}

/// Solo lo que usa el panel: sin el reloj, la sesión cambia solo cuando alguien hace algo.
fn slim(session: &Value) -> Value {
    json!({
        "localPlayerCellId": session["localPlayerCellId"],
        "myTeam": session["myTeam"],
        "theirTeam": session["theirTeam"],
        "actions": session["actions"],
    })
}

fn http() -> reqwest::Client {
    // El certificado del cliente es propio de Riot: se acepta cualquiera porque la conexión es solo a 127.0.0.1.
    let tls = native_tls::TlsConnector::builder()
        .danger_accept_invalid_certs(true)
        .danger_accept_invalid_hostnames(true)
        .build()
        .expect("TLS");
    reqwest::Client::builder().use_preconfigured_tls(tls).timeout(Duration::from_secs(2)).build().expect("cliente HTTP")
}

/// Maestría de la cuenta conectada al cliente: [(campeón, puntos)]. None si el cliente no está abierto.
pub async fn mastery() -> Option<Vec<(i64, f64)>> {
    let (port, pass) = read_lock()?;
    let url = format!("https://127.0.0.1:{port}/lol-champion-mastery/v1/local-player/champion-mastery");
    let r = http().get(url).basic_auth("riot", Some(&pass)).send().await.ok()?;
    if !r.status().is_success() {
        return None;
    }
    let list: Vec<Value> = serde_json::from_str(&r.text().await.ok()?).ok()?;
    Some(list.iter().filter_map(|m| Some((m["championId"].as_i64()?, m["championPoints"].as_f64()?))).collect())
}

pub async fn run(app: AppHandle) {
    let http = http();
    let mut last: Option<Value> = None;
    // Un pool vacío se llena con la maestría de la cuenta la primera vez que el cliente responde.
    let mut pool_done = false;
    // Los campeones que tengo se piden una vez por selección.
    let mut pickable: Option<Value> = None;

    loop {
        let Some((port, pass)) = read_lock() else {
            if last.take().is_some() {
                crate::set_selecting(&app, None);
            }
            pickable = None;
            sleep(Duration::from_secs(5)).await;
            continue;
        };
        let get = async |path: &str| -> Option<Value> {
            let r = http.get(format!("https://127.0.0.1:{port}{path}")).basic_auth("riot", Some(&pass)).send().await.ok()?;
            if !r.status().is_success() {
                return None;
            }
            serde_json::from_str(&r.text().await.ok()?).ok()
        };
        if !pool_done {
            pool_done = crate::fill_empty_pool(&app).await;
        }
        let selecting = get("/lol-gameflow/v1/gameflow-phase").await.is_some_and(|p| p == "ChampSelect");
        let session = if selecting { get("/lol-champ-select/v1/session").await } else { None };
        match session.filter(my_pick) {
            Some(s) => {
                if pickable.is_none() {
                    pickable = Some(get("/lol-champ-select/v1/pickable-champion-ids").await.unwrap_or(Value::Null));
                }
                let data = json!({ "session": slim(&s), "pickable": pickable });
                if last.as_ref() != Some(&data) {
                    crate::set_selecting(&app, Some(data.clone()));
                    last = Some(data);
                }
                // Mantiene fresco pick.json: Listo solo le cree a una recomendación de los últimos segundos.
                crate::write_pick(&app);
            }
            None => {
                if last.take().is_some() {
                    crate::set_selecting(&app, None);
                }
                if !selecting {
                    pickable = None;
                }
            }
        }
        sleep(Duration::from_secs(if selecting { 1 } else { 3 })).await;
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn reads_lockfile() {
        assert_eq!(super::parse_lock("LeagueClient:1234:5678:abc:https"), Some((1234, 5678, "abc".into())));
        assert_eq!(super::parse_lock("basura"), None);
    }

    #[test]
    fn reads_install_path_from_settings() {
        let yaml = "product_install_root: \"C:/\"\nproduct_install_full_path: \"C:/Riot Games/League of Legends\"\n";
        assert_eq!(super::parse_install_path(yaml).as_deref(), Some("C:/Riot Games/League of Legends"));
        assert_eq!(super::parse_install_path("otra: cosa"), None);
    }

    #[test]
    fn my_pick_only_with_own_pick_action() {
        let pick = json!({"localPlayerCellId": 2, "actions": [[{"actorCellId": 7, "type": "ban"}], [{"actorCellId": 2, "type": "pick"}]]});
        assert!(super::my_pick(&pick));
        let bans = json!({"localPlayerCellId": 2, "actions": [[{"actorCellId": 2, "type": "ban"}], [{"actorCellId": 3, "type": "pick"}]]});
        assert!(!super::my_pick(&bans));
        // ARAM: no hay turnos.
        assert!(!super::my_pick(&json!({"localPlayerCellId": 2, "actions": []})));
        assert!(!super::my_pick(&json!({})));
    }

    #[test]
    fn slim_drops_the_timer() {
        let s = json!({"localPlayerCellId": 2, "myTeam": [], "theirTeam": [], "actions": [], "timer": {"adjustedTimeLeftInPhase": 1000}});
        assert_eq!(super::slim(&s), json!({"localPlayerCellId": 2, "myTeam": [], "theirTeam": [], "actions": []}));
    }

    #[cfg(windows)]
    #[test]
    fn detects_own_process_and_missing_one() {
        assert!(super::client_running(std::process::id()));
        assert!(!super::client_running(u32::MAX - 3));
    }
}
