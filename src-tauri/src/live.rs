//! Lee la partida en curso desde la API local del juego (Live Client Data, puerto 2999).
//! Solo existe mientras hay una partida abierta: si no responde, no hay partida.

use serde_json::Value;
use std::{
    fs,
    path::Path,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Manager};
use tokio::time::sleep;

const URL: &str = "https://127.0.0.1:2999/liveclientdata/allgamedata";

/// Una respuesta sirve solo si ya trae a los jugadores; en la pantalla de carga aún no.
fn as_game(body: &str) -> Option<Value> {
    serde_json::from_str::<Value>(body).ok().filter(|v| v["allPlayers"].is_array())
}

/// Guarda la partida tal como la ve el juego, para afinar las reglas y armar pruebas. No sale de la PC.
fn capture(dir: &Path, started: u64, game: &Value) {
    let minute = game["gameData"]["gameTime"].as_f64().unwrap_or(0.0) as u64 / 60;
    let dir = dir.join(started.to_string());
    if fs::create_dir_all(&dir).is_ok() {
        let _ = fs::write(dir.join(format!("min-{minute:02}.json")), game.to_string());
    }
}

pub async fn run(app: AppHandle) {
    // El certificado del juego es propio de Riot: se acepta cualquiera porque la conexión es solo a 127.0.0.1.
    // Si algún día hace falta validarlo, Riot publica riotgames.pem.
    let tls = native_tls::TlsConnector::builder()
        .danger_accept_invalid_certs(true)
        .danger_accept_invalid_hostnames(true)
        .build()
        .expect("TLS");
    let http = reqwest::Client::builder()
        .use_preconfigured_tls(tls)
        .timeout(Duration::from_secs(2))
        .build()
        .expect("cliente HTTP");
    let captures = app.path().app_local_data_dir().ok().map(|d| d.join("capturas"));
    let mut started: Option<u64> = None;
    let mut last_capture: Option<Instant> = None;

    loop {
        let body = match http.get(URL).send().await {
            Ok(r) if r.status().is_success() => r.text().await.ok(),
            _ => None,
        };
        match body.as_deref().and_then(as_game) {
            Some(game) => {
                let start = *started.get_or_insert_with(|| {
                    crate::set_in_game(&app, true);
                    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
                });
                crate::set_game(&app, Some(&game));
                if let Some(dir) = &captures {
                    if last_capture.is_none_or(|t| t.elapsed() >= Duration::from_secs(60)) {
                        last_capture = Some(Instant::now());
                        capture(dir, start, &game);
                    }
                }
                sleep(Duration::from_secs(3)).await;
            }
            None => {
                if started.take().is_some() {
                    last_capture = None;
                    crate::set_game(&app, None);
                    crate::set_in_game(&app, false);
                }
                sleep(Duration::from_secs(5)).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_full_games_count() {
        assert!(super::as_game(r#"{"allPlayers":[],"gameData":{"gameTime":1}}"#).is_some());
        // En la pantalla de carga la API responde con un error en JSON.
        assert!(super::as_game(r#"{"errorCode":"RESOURCE_NOT_FOUND","httpStatus":404}"#).is_none());
        assert!(super::as_game("no es json").is_none());
    }
}
