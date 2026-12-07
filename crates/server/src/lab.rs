//! The Puppeteer (the dev pages' Lab): the owner's test tables (apps/web/src/dev/Lab.tsx, docs/dev.md). Any game with any
//! seed and any number of seats; every seat's view at once; a move for any seat; the clock moved by
//! hand; one step back. A table is its seed plus a log of what happened, so stepping back replays
//! the log one shorter, and a bug report (game, seed, seats, log) rebuilds the same table anywhere.
//!
//! Only for this machine: a request through the tunnel (it carries `cf-connecting-ip`) is refused,
//! so friends who play through the tunnel cannot look at secrets.
//!
//! `GET /api/dev/tables` lists the tables; `POST /api/dev/tables` makes one
//! (`{gameId, seed?, seats?, bots?, log?}`); `GET /api/dev/tables/{id}` shows one;
//! `POST /api/dev/tables/{id}/act` adds an event to it (`{type:"move",seat,move}`,
//! `{type:"tick",ms}`, `{type:"bot",seat}`); `POST /api/dev/tables/{id}/back` drops the last
//! `steps` events; `DELETE /api/dev/tables/{id}` removes it.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::extract::{Path, Request, State};
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wp_rules::game::{Session, with_bots};

/// One thing that happened at a table, in order. Replaying them from the seed gives the same table.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Event {
    Move {
        seat: String,
        #[serde(rename = "move")]
        mv: Value,
    },
    Tick {
        ms: u64,
    },
    Bot {
        seat: String,
    },
}

struct LabTable {
    game_id: String,
    seed: u64,
    seats: Vec<String>,
    bots: Vec<String>,
    log: Vec<Event>,
    session: Box<dyn Session>,
}

fn build(game_id: &str, seed: u64, seats: &[String], bots: &[String]) -> Result<Box<dyn Session>, String> {
    let inner = wp_rules::new_session(game_id, seats, seed)?;
    Ok(if bots.is_empty() { inner } else { with_bots(inner, bots.to_vec(), seed) })
}

/// A bot move's seed: fixed by the table's seed and its place in the log, so a replay repeats it.
fn bot_seed(seed: u64, at: usize) -> u64 {
    seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(at as u64 + 1)
}

impl LabTable {
    fn apply(&mut self, event: &Event) -> Result<(), String> {
        match event {
            Event::Move { seat, mv } => self.session.apply(seat, mv.clone()),
            Event::Tick { ms } => {
                self.session.tick(*ms);
                Ok(())
            }
            Event::Bot { seat } => self.session.bot_act(seat, bot_seed(self.seed, self.log.len())),
        }
    }

    /// Adds `event` if the rules take it.
    fn act(&mut self, event: Event) -> Result<(), String> {
        self.apply(&event)?;
        self.log.push(event);
        Ok(())
    }

    /// The table again from its seed, with `log` replayed; an event the rules refuse stops it.
    fn replay(game_id: &str, seed: u64, seats: Vec<String>, bots: Vec<String>, log: Vec<Event>) -> Result<LabTable, String> {
        let session = build(game_id, seed, &seats, &bots)?;
        let mut table = LabTable { game_id: game_id.into(), seed, seats, bots, log: Vec::new(), session };
        for (i, event) in log.into_iter().enumerate() {
            table.act(event).map_err(|e| format!("Event {} of the log is refused: {e}", i + 1))?;
        }
        Ok(table)
    }

    fn show(&self, id: u32) -> Value {
        let s = &self.session;
        let seats: Vec<Value> = self
            .seats
            .iter()
            .map(|seat| json!({ "id": seat, "bot": self.bots.contains(seat), "view": s.view(seat), "moments": s.moments(seat) }))
            .collect();
        json!({
            "id": id,
            "gameId": self.game_id,
            "seed": self.seed,
            "seats": seats,
            "toMove": s.to_move(),
            "over": s.is_over(),
            "results": if s.is_over() { json!(s.results()) } else { Value::Null },
            "log": self.log,
        })
    }
}

#[derive(Default)]
pub struct Lab {
    next: u32,
    tables: BTreeMap<u32, LabTable>,
}

type Shared = Arc<Mutex<Lab>>;

fn lock(lab: &Shared) -> std::sync::MutexGuard<'_, Lab> {
    lab.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn refused(e: impl Into<String>) -> Response {
    (StatusCode::BAD_REQUEST, Json(json!({ "error": e.into() }))).into_response()
}

fn missing() -> Response {
    (StatusCode::NOT_FOUND, Json(json!({ "error": "No such table" }))).into_response()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NewTable {
    game_id: String,
    seed: Option<u64>,
    seats: Option<u32>,
    /// The seats that move by themselves; default none (you move every seat).
    #[serde(default)]
    bots: Vec<String>,
    #[serde(default)]
    log: Vec<Event>,
}

async fn list(State(lab): State<Shared>) -> Response {
    let lab = lock(&lab);
    let rows: Vec<Value> = lab
        .tables
        .iter()
        .map(|(id, t)| json!({ "id": id, "gameId": t.game_id, "seed": t.seed, "events": t.log.len(), "over": t.session.is_over() }))
        .collect();
    Json(rows).into_response()
}

async fn create(State(lab): State<Shared>, Json(req): Json<NewTable>) -> Response {
    let Some(info) = wp_rules::catalogue().into_iter().find(|g| g.id == req.game_id) else {
        return refused(format!("Unknown game: {}", req.game_id));
    };
    let count = req.seats.unwrap_or_else(|| info.seats()).clamp(info.min_players, info.max_players);
    let seats: Vec<String> = (0..count).map(|i| if i == 0 { wp_rules::YOU.to_string() } else { format!("bot-{i}") }).collect();
    let bots: Vec<String> = req.bots.into_iter().filter(|b| seats.contains(b)).collect();
    let seed = req.seed.unwrap_or_else(crate::seed) % (1 << 32);
    match LabTable::replay(&req.game_id, seed, seats, bots, req.log) {
        Ok(table) => {
            let mut lab = lock(&lab);
            lab.next += 1;
            let id = lab.next;
            let out = table.show(id);
            lab.tables.insert(id, table);
            Json(out).into_response()
        }
        Err(e) => refused(e),
    }
}

async fn show(State(lab): State<Shared>, Path(id): Path<u32>) -> Response {
    match lock(&lab).tables.get(&id) {
        Some(t) => Json(t.show(id)).into_response(),
        None => missing(),
    }
}

async fn act(State(lab): State<Shared>, Path(id): Path<u32>, Json(event): Json<Event>) -> Response {
    let mut lab = lock(&lab);
    let Some(t) = lab.tables.get_mut(&id) else { return missing() };
    match t.act(event) {
        Ok(()) => Json(t.show(id)).into_response(),
        Err(e) => refused(e),
    }
}

#[derive(Deserialize)]
struct Back {
    steps: usize,
}

async fn back(State(lab): State<Shared>, Path(id): Path<u32>, Json(req): Json<Back>) -> Response {
    let mut lab = lock(&lab);
    let Some(t) = lab.tables.get(&id) else { return missing() };
    let keep = t.log.len().saturating_sub(req.steps);
    let log = t.log[..keep].to_vec();
    match LabTable::replay(&t.game_id, t.seed, t.seats.clone(), t.bots.clone(), log) {
        Ok(table) => {
            let out = table.show(id);
            lab.tables.insert(id, table);
            Json(out).into_response()
        }
        Err(e) => refused(e),
    }
}

async fn remove(State(lab): State<Shared>, Path(id): Path<u32>) -> Response {
    lock(&lab).tables.remove(&id);
    StatusCode::NO_CONTENT.into_response()
}

/// Refuses requests that came through the tunnel: the Lab shows every secret.
async fn only_here(headers: HeaderMap, req: Request, next: Next) -> Response {
    if headers.contains_key("cf-connecting-ip") {
        return (StatusCode::FORBIDDEN, "The Puppeteer works only on the owner's machine").into_response();
    }
    next.run(req).await
}

pub fn routes() -> Router {
    Router::new()
        .route("/api/dev/tables", get(list).post(create))
        .route("/api/dev/tables/{id}", get(show).delete(remove))
        .route("/api/dev/tables/{id}/act", post(act))
        .route("/api/dev/tables/{id}/back", post(back))
        .route_layer(middleware::from_fn(only_here))
        .with_state(Shared::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seats(n: usize) -> Vec<String> {
        (0..n).map(|i| if i == 0 { "you".to_string() } else { format!("bot-{i}") }).collect()
    }

    #[test]
    fn a_step_back_gives_the_same_table_as_before_the_step() {
        let mut t = LabTable::replay("nine-mens-morris", 7, seats(2), Vec::new(), Vec::new()).unwrap_or_else(|e| panic!("{e}"));
        let start = t.show(1);
        t.act(Event::Bot { seat: "you".into() }).unwrap_or_else(|e| panic!("{e}"));
        assert_ne!(t.show(1)["seats"], start["seats"]);
        let log = t.log[..0].to_vec();
        let again = LabTable::replay("nine-mens-morris", 7, seats(2), Vec::new(), log).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(again.show(1), start);
    }

    #[test]
    fn a_log_rebuilds_the_same_table_with_bots_and_time() {
        let mut t = LabTable::replay("sniper-holdem", 11, seats(4), seats(4)[1..].to_vec(), Vec::new()).unwrap_or_else(|e| panic!("{e}"));
        for _ in 0..30 {
            let _ = t.act(Event::Bot { seat: "you".into() });
            t.act(Event::Tick { ms: 1000 }).unwrap_or_else(|e| panic!("{e}"));
        }
        let copy = LabTable::replay("sniper-holdem", 11, t.seats.clone(), t.bots.clone(), t.log.clone()).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(copy.show(1), t.show(1));
    }

    #[test]
    fn every_seat_moves_by_hand_and_a_refused_move_stays_out_of_the_log() {
        let mut t = LabTable::replay("nine-mens-morris", 7, seats(2), Vec::new(), Vec::new()).unwrap_or_else(|e| panic!("{e}"));
        assert!(t.act(Event::Move { seat: "you".into(), mv: json!({ "type": "nonsense" }) }).is_err());
        assert!(t.log.is_empty());
        let first = t.session.to_move();
        t.act(Event::Bot { seat: first[0].clone() }).unwrap_or_else(|e| panic!("{e}"));
        let second = t.session.to_move();
        assert_ne!(first, second, "the other seat moves next");
        t.act(Event::Bot { seat: second[0].clone() }).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(t.log.len(), 2);
    }
}
