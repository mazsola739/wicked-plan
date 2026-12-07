//! The game server: every game runs here, solo puzzles and games with bots alike
//! (docs/design.md, Decisions). It holds each game's `State` through the rules' `Session`,
//! runs its clock and its bots, and sends a player only their own view.
//!
//! Port 8787 (or `WP_SERVER_PORT`; not `PORT`, which the dev tools set for the page).
//!
//! HTTP
//! - `GET /api/catalogue`: the game picker's list (`GameInfo[]`).
//! - `GET /api/preview/{id}`: a game's opening view with a fixed seed, for its picker card.
//! - `/api/dev/…`: the Lab, the owner's test tables (lab.rs; not through the tunnel).
//! - anything else: the built page (`apps/web/dist`), when it has been built.
//!
//! WebSocket `/ws`: one connection per browser tab, one game at a time on it; JSON text messages.
//! Page → server:
//! - `{"type":"start","gameId":"hexagon"}`: a new game, you in seat "you", bots in the rest.
//! - `{"type":"move","move":{…}}`: your move, as the game's rules take it.
//! - `{"type":"pause","paused":true}`: while the rules or a replay are open, no game time passes.
//! - `{"type":"stop"}`: leave the game.
//!
//! Server → page:
//! - `{"type":"state","gameId":…,"view":…,"results":[…] or null,"moments":[…]}` when any of it changes.
//! - `{"type":"error","message":"…"}`: a refused move or an unknown game.

mod lab;

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::extract::Path;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::time::MissedTickBehavior;
use tower_http::services::ServeDir;
use wp_rules::YOU;
use wp_rules::game::Session;

/// How often the clock and the bots move on.
const TICK: Duration = Duration::from_millis(250);
/// The picker cards' previews use this seed, so a card always shows the same opening.
const PREVIEW_SEED: u64 = 7;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Incoming {
    Start {
        #[serde(rename = "gameId")]
        game_id: String,
    },
    Move {
        #[serde(rename = "move")]
        mv: Value,
    },
    Pause {
        paused: bool,
    },
    Stop,
}

fn error(message: impl Into<String>) -> Value {
    json!({ "type": "error", "message": message.into() })
}

/// One browser tab's game. No network here, so it is tested directly.
#[derive(Default)]
struct Table {
    game: Option<(String, Box<dyn Session>)>,
    paused: bool,
    /// The last state sent, so an unchanged one is not sent again.
    last: String,
}

impl Table {
    /// The answers to one message from the page.
    fn handle(&mut self, text: &str, seed: u64) -> Vec<Value> {
        let msg: Incoming = match serde_json::from_str(text) {
            Ok(m) => m,
            Err(e) => return vec![error(format!("Bad message: {e}"))],
        };
        match msg {
            Incoming::Start { game_id } => match wp_rules::new_table(&game_id, seed) {
                Ok(session) => {
                    self.game = Some((game_id, session));
                    self.paused = false;
                    self.last.clear();
                    self.state().into_iter().collect()
                }
                Err(e) => vec![error(e)],
            },
            Incoming::Move { mv } => {
                let Some((_, session)) = self.game.as_mut() else {
                    return vec![error("No game is being played")];
                };
                let mut out = Vec::new();
                if let Err(e) = session.apply(YOU, mv) {
                    out.push(error(e));
                }
                out.extend(self.state());
                out
            }
            Incoming::Pause { paused } => {
                self.paused = paused;
                Vec::new()
            }
            Incoming::Stop => {
                self.game = None;
                Vec::new()
            }
        }
    }

    /// `ms` of game time pass (none while paused or after the end); the new state if it changed.
    fn tick(&mut self, ms: u64) -> Option<Value> {
        let (_, session) = self.game.as_mut()?;
        if self.paused || session.is_over() {
            return None;
        }
        session.tick(ms);
        self.state()
    }

    fn state(&mut self) -> Option<Value> {
        let (id, session) = self.game.as_ref()?;
        let results = if session.is_over() { json!(session.results()) } else { Value::Null };
        let msg = json!({
            "type": "state",
            "gameId": id,
            "view": session.view(YOU),
            "results": results,
            "moments": session.moments(YOU),
        });
        let text = msg.to_string();
        if text == self.last {
            return None;
        }
        self.last = text;
        Some(msg)
    }
}

/// A new seed for every game; the rules stay seeded and pure, the server picks the seed.
fn seed() -> u64 {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    (nanos as u64) ^ ((nanos >> 64) as u64)
}

async fn ws(upgrade: WebSocketUpgrade) -> Response {
    upgrade.on_upgrade(play)
}

async fn play(mut socket: WebSocket) {
    let mut table = Table::default();
    let mut timer = tokio::time::interval(TICK);
    timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut last = Instant::now();
    loop {
        let out: Vec<Value> = tokio::select! {
            msg = socket.recv() => match msg {
                Some(Ok(Message::Text(text))) => table.handle(text.as_str(), seed()),
                Some(Ok(Message::Close(_)) | Err(_)) | None => return,
                Some(Ok(_)) => continue,
            },
            _ = timer.tick() => {
                let now = Instant::now();
                let ms = u64::try_from(now.duration_since(last).as_millis()).unwrap_or(u64::MAX);
                last = now;
                table.tick(ms).into_iter().collect()
            }
        };
        for msg in out {
            if socket.send(Message::Text(msg.to_string().into())).await.is_err() {
                return;
            }
        }
    }
}

async fn catalogue() -> Response {
    axum::Json(wp_rules::catalogue()).into_response()
}

async fn preview(Path(id): Path<String>) -> Response {
    match wp_rules::new_table(&id, PREVIEW_SEED) {
        Ok(session) => axum::Json(session.view(YOU)).into_response(),
        Err(e) => (StatusCode::NOT_FOUND, e).into_response(),
    }
}

fn app(dist: &str) -> Router {
    Router::new()
        .route("/ws", get(ws))
        .route("/api/catalogue", get(catalogue))
        .route("/api/preview/{id}", get(preview))
        .merge(lab::routes())
        .fallback_service(ServeDir::new(dist))
}

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("WP_SERVER_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8787);
    let dist = std::env::var("WP_DIST").unwrap_or_else(|_| "apps/web/dist".into());
    let listener = match tokio::net::TcpListener::bind(("127.0.0.1", port)).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Cannot listen on port {port}: {e}");
            std::process::exit(1);
        }
    };
    println!("Wicked Plan server on http://localhost:{port}");
    if let Err(e) = axum::serve(listener, app(&dist)).await {
        eprintln!("Server stopped: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(v: &Value) -> &str {
        v["type"].as_str().unwrap_or_default()
    }

    #[test]
    fn plays_a_solo_game_to_the_end() {
        let mut t = Table::default();
        let out = t.handle(r#"{"type":"start","gameId":"hexagon"}"#, 7);
        assert_eq!(out.len(), 1);
        assert_eq!(kind(&out[0]), "state");
        assert_eq!(out[0]["view"]["studying"], true);
        t.handle(r#"{"type":"move","move":{"type":"ready"}}"#, 7);
        // No round clock: any three different cells end a round.
        let mut last = Vec::new();
        for _ in 0..5 {
            last = t.handle(r#"{"type":"move","move":{"type":"answer","cells":[0,1,2]}}"#, 7);
        }
        let state = last.iter().find(|m| kind(m) == "state").cloned().unwrap_or_default();
        assert!(state["results"].as_array().is_some_and(|r| r.iter().any(|p| p["playerId"] == "you")));
    }

    #[test]
    fn the_clock_runs_on_the_server_and_waits_while_paused() {
        let mut t = Table::default();
        t.handle(r#"{"type":"start","gameId":"find-the-differences"}"#, 7);
        assert!(t.handle(r#"{"type":"pause","paused":true}"#, 7).is_empty());
        assert!(t.tick(5000).is_none(), "no time passes while paused");
        t.handle(r#"{"type":"pause","paused":false}"#, 7);
        assert!(t.tick(5000).is_some(), "the round clock moves on");
    }

    #[test]
    fn refuses_bad_messages_and_unknown_games() {
        let mut t = Table::default();
        assert_eq!(kind(&t.handle("not json", 7)[0]), "error");
        assert_eq!(kind(&t.handle(r#"{"type":"start","gameId":"no-such-game"}"#, 7)[0]), "error");
        assert_eq!(kind(&t.handle(r#"{"type":"move","move":{}}"#, 7)[0]), "error");
        t.handle(r#"{"type":"start","gameId":"hexagon"}"#, 7);
        let out = t.handle(r#"{"type":"move","move":{"type":"nonsense"}}"#, 7);
        assert_eq!(kind(&out[0]), "error");
    }

    #[test]
    fn every_game_starts_and_its_clock_runs() {
        for info in wp_rules::catalogue() {
            let mut t = Table::default();
            let out = t.handle(&format!(r#"{{"type":"start","gameId":"{}"}}"#, info.id), 7);
            assert_eq!(kind(&out[0]), "state", "{}", info.id);
            for _ in 0..20 {
                t.tick(250);
            }
        }
    }
}
