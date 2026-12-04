//! Color Link (final duel, 2 players). Rules page: docs/games/color-link.md
//!
//! An 11×11 board with a few blocked squares; 14 colours (A–N) with two pieces each.
//! Players take turns placing pieces (1 on the round's first turn, then 2 of different
//! colours). Every colour on the board must stay joinable by a path of 6 or more squares,
//! no two paths sharing a square. A player may declare it impossible; the one who just
//! placed must then prove it with a full set of paths. Points go to the side that was right.

use serde::{Deserialize, Serialize};

use crate::game::{Game, GameInfo, Moment, Moments, PlayerResult, rank_by_score};
use crate::rng::Rng;

pub const SIZE: usize = 11;
pub const CELLS: usize = SIZE * SIZE;
pub const COLOURS: usize = 14;
/// The shortest allowed path, counting both end squares.
pub const MIN_PATH: usize = 6;
pub const PLACE_MS: i64 = 3 * 60_000;
pub const ORDER_MS: i64 = 3 * 60_000;
pub const PROOF_MS: i64 = 5 * 60_000;
/// The pause that shows a round's result before the next round.
pub const RESULT_MS: i64 = 6_000;
pub const ROUNDS: u32 = 5;
pub const TO_WIN: u32 = 3;

/// Cell codes: empty, a piece of colour 0–13, or a blocked square.
pub const EMPTY: i8 = -1;
pub const BLACK: i8 = 14;
pub const WHITE: i8 = 15;

/// Search sizes (nodes). The rules' own check when every piece is placed is fixed; the bot's
/// searches are smaller in tests so a thousand bot games stay quick.
pub const RULES_NODES: usize = 60_000;
const BOT_DECLARE_NODES: usize = if cfg!(test) { 150 } else { 25_000 };
const BOT_PROOF_NODES: usize = if cfg!(test) { 400 } else { 60_000 };
const BOT_EVAL_NODES: usize = if cfg!(test) { 150 } else { 3_000 };
const BOT_CANDIDATES: usize = if cfg!(test) { 2 } else { 10 };

/// Each square's side neighbours, `CELLS` where there are fewer than 4. A table because the
/// searches ask for them very often.
const NEIGHBOURS: [[usize; 4]; CELLS] = {
    let mut out = [[CELLS; 4]; CELLS];
    let mut c = 0;
    while c < CELLS {
        let (x, y) = (c % SIZE, c / SIZE);
        let mut k = 0;
        if x > 0 {
            out[c][k] = c - 1;
            k += 1;
        }
        if x + 1 < SIZE {
            out[c][k] = c + 1;
            k += 1;
        }
        if y > 0 {
            out[c][k] = c - SIZE;
            k += 1;
        }
        if y + 1 < SIZE {
            out[c][k] = c + SIZE;
        }
        c += 1;
    }
    out
};

fn neighbours(c: usize) -> impl Iterator<Item = usize> {
    NEIGHBOURS[c].into_iter().take_while(|&n| n < CELLS)
}

fn adjacent(a: usize, b: usize) -> bool {
    neighbours(a).any(|n| n == b)
}

fn manhattan(a: usize, b: usize) -> usize {
    (a % SIZE).abs_diff(b % SIZE) + (a / SIZE).abs_diff(b / SIZE)
}

const FAR: u16 = u16::MAX;

/// Steps from `src` to every free square reachable through free squares (`src` itself may be taken).
fn bfs(occ: &[bool; CELLS], src: usize) -> [u16; CELLS] {
    bfs_until(occ, src, &[])
}

/// Like `bfs`, but stops once every square in `want` has its distance (all of them when empty).
fn bfs_until(occ: &[bool; CELLS], src: usize, want: &[usize]) -> [u16; CELLS] {
    let mut dist = [FAR; CELLS];
    let mut missing = want.len();
    let mut queue = [0usize; CELLS];
    let (mut head, mut tail) = (0, 1);
    dist[src] = 0;
    queue[0] = src;
    while head < tail {
        let c = queue[head];
        head += 1;
        for n in neighbours(c) {
            if !occ[n] && dist[n] == FAR {
                dist[n] = dist[c] + 1;
                queue[tail] = n;
                tail += 1;
                if want.contains(&n) {
                    missing -= 1;
                    if missing == 0 {
                        return dist;
                    }
                }
            }
        }
    }
    dist
}

/// Whether at least `k` free squares are reachable from `src`.
fn reaches(occ: &[bool; CELLS], src: usize, k: usize) -> bool {
    let mut seen = [false; CELLS];
    let mut queue = [0usize; CELLS];
    let (mut head, mut tail) = (0, 1);
    seen[src] = true;
    queue[0] = src;
    while head < tail {
        let c = queue[head];
        head += 1;
        for n in neighbours(c) {
            if !occ[n] && !seen[n] {
                seen[n] = true;
                queue[tail] = n;
                tail += 1;
                if tail > k {
                    return true;
                }
            }
        }
    }
    false
}

/// The fewest squares of a path from `a` to `b` (both counted), given the distances from `b`.
fn min_cells(dist_b: &[u16; CELLS], a: usize, b: usize) -> Option<usize> {
    neighbours(a).filter_map(|n| if n == b { Some(2) } else { (dist_b[n] != FAR).then(|| dist_b[n] as usize + 2) }).min()
}

/// The shortest allowed length for a pair: at least `MIN_PATH`, with the parity a grid path between them has.
fn length_floor(a: usize, b: usize) -> usize {
    if (MIN_PATH - 1) % 2 == manhattan(a, b) % 2 { MIN_PATH } else { MIN_PATH + 1 }
}

/// What a search found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Solve {
    /// A full set of paths, one per colour on the board (each from its piece; a lone piece's
    /// path ends on an empty square where its partner goes).
    Found(Vec<Vec<usize>>),
    /// The search went through every possibility: no full set exists.
    Impossible,
    /// The node limit ran out first.
    Unknown,
}

struct Task {
    a: usize,
    b: Option<usize>,
}

struct Solver {
    occ: [bool; CELLS],
    tasks: Vec<Task>,
    paths: Vec<Vec<usize>>,
    nodes: usize,
    limit: usize,
    aborted: bool,
    /// Tie-breaks for this restart: none on the first, random later.
    rng: Rng,
    jitter: i64,
    /// Whether a path prefers squares beside walls and other paths over squares nearer its end.
    hug_first: bool,
}

impl Solver {
    fn tick(&mut self) -> bool {
        self.nodes += 1;
        if self.nodes > self.limit {
            self.aborted = true;
        }
        !self.aborted
    }

    /// Routes every task in `rest`; true when all fit.
    fn solve_rest(&mut self, rest: &[usize]) -> bool {
        if rest.is_empty() {
            return true;
        }
        if !self.tick() {
            return false;
        }
        let free = self.occ.iter().filter(|&&o| !o).count();
        let mut need = 0;
        let mut best: Option<(usize, usize, usize, usize)> = None;
        for &ti in rest {
            let Task { a, b } = self.tasks[ti];
            match b {
                Some(b) => {
                    let ends: Vec<usize> = neighbours(a).filter(|&n| !self.occ[n]).collect();
                    let dist = bfs_until(&self.occ, b, &ends);
                    let Some(d) = min_cells(&dist, a, b) else { return false };
                    let floor = d.max(length_floor(a, b));
                    need += floor - 2;
                    let exits =
                        [a, b].iter().map(|&e| neighbours(e).filter(|&n| !self.occ[n] || n == a || n == b).count()).min().unwrap_or(0);
                    let noise = if self.jitter > 0 { self.rng.int(0, self.jitter) as usize } else { 0 };
                    let key = (exits * 100 + d + noise, 0, ti, floor);
                    if best.is_none_or(|bk| key.0 < bk.0) {
                        best = Some(key);
                    }
                }
                None => {
                    if !reaches(&self.occ, a, MIN_PATH - 1) {
                        return false;
                    }
                    need += MIN_PATH - 1;
                }
            }
        }
        if need > free {
            return false;
        }
        let Some((_, _, ti, floor)) = best else {
            // Only lone pieces are left: route the first.
            let ti = rest[0];
            let others: Vec<usize> = rest[1..].to_vec();
            let mut path = vec![self.tasks[ti].a];
            return self.extend_single(ti, &mut path, &others);
        };
        let others: Vec<usize> = rest.iter().copied().filter(|&t| t != ti).collect();
        let a = self.tasks[ti].a;
        // Shorter paths first: every length from the floor up, two squares at a time.
        let mut min_excl = 0;
        let mut max_len = floor;
        while max_len <= free + 2 {
            let mut path = vec![a];
            if self.extend_pair(ti, &mut path, max_len, min_excl, &others) {
                return true;
            }
            if self.aborted {
                return false;
            }
            min_excl = max_len;
            max_len += 2;
        }
        false
    }

    fn extend_pair(&mut self, ti: usize, path: &mut Vec<usize>, max_len: usize, min_excl: usize, rest: &[usize]) -> bool {
        if !self.tick() {
            return false;
        }
        let b = self.tasks[ti].b.expect("pair");
        let head = *path.last().expect("path");
        let len = path.len();
        if len + 1 >= MIN_PATH && len + 1 > min_excl && len < max_len && adjacent(head, b) {
            path.push(b);
            if self.solve_rest(rest) {
                self.paths[ti] = path.clone();
                return true;
            }
            path.pop();
            if self.aborted {
                return false;
            }
        }
        let next: Vec<usize> = neighbours(head).filter(|&n| !self.occ[n]).collect();
        if next.is_empty() {
            return false;
        }
        let dist = bfs_until(&self.occ, b, &next);
        let mut options: Vec<(i64, usize)> = neighbours(head)
            .filter(|&n| !self.occ[n] && dist[n] != FAR && len + 1 + dist[n] as usize <= max_len)
            .map(|n| {
                let (d, open) = (i64::from(dist[n]), 4 - neighbours(n).filter(|&m| self.occ[m]).count() as i64);
                let noise = if self.jitter > 0 { self.rng.int(0, 2) } else { 0 };
                (if self.hug_first { open * 16 + d * 4 } else { d * 16 + open * 4 } + noise, n)
            })
            .collect();
        options.sort_unstable();
        for (_, n) in options {
            self.occ[n] = true;
            path.push(n);
            let done = self.extend_pair(ti, path, max_len, min_excl, rest);
            path.pop();
            self.occ[n] = false;
            if done {
                return true;
            }
            if self.aborted {
                return false;
            }
        }
        false
    }

    /// A lone piece: a path of exactly `MIN_PATH` squares is enough (a longer one could be cut).
    fn extend_single(&mut self, ti: usize, path: &mut Vec<usize>, rest: &[usize]) -> bool {
        if !self.tick() {
            return false;
        }
        if path.len() == MIN_PATH {
            if self.solve_rest(rest) {
                self.paths[ti] = path.clone();
                return true;
            }
            return false;
        }
        let head = *path.last().expect("path");
        let mut options: Vec<(usize, usize)> =
            neighbours(head).filter(|&n| !self.occ[n]).map(|n| (4 - neighbours(n).filter(|&m| self.occ[m]).count(), n)).collect();
        options.sort_unstable();
        for (_, n) in options {
            self.occ[n] = true;
            path.push(n);
            let done = self.extend_single(ti, path, rest);
            path.pop();
            self.occ[n] = false;
            if done {
                return true;
            }
            if self.aborted {
                return false;
            }
        }
        false
    }
}

/// Searches for a full set of paths on `cells`, within `limit` nodes. Also returns the nodes used.
pub fn solve(cells: &[i8], limit: usize) -> (Solve, usize) {
    let mut occ = [false; CELLS];
    for (o, &c) in occ.iter_mut().zip(cells) {
        *o = c != EMPTY;
    }
    let mut tasks = Vec::new();
    for colour in 0..COLOURS as i8 {
        let at: Vec<usize> = (0..CELLS).filter(|&c| cells[c] == colour).collect();
        match at[..] {
            [a, b] => tasks.push(Task { a, b: Some(b) }),
            [a] => tasks.push(Task { a, b: None }),
            _ => {}
        }
    }
    let n = tasks.len();
    let all: Vec<usize> = (0..n).collect();
    let mut s = Solver {
        occ,
        tasks,
        paths: vec![Vec::new(); n],
        nodes: 0,
        limit: 0,
        aborted: false,
        rng: Rng::new(0x00c0_10e5),
        jitter: 0,
        hug_first: false,
    };
    // Restarts with growing budgets and shuffled tie-breaks: a fixed schedule, so a bigger
    // `limit` finds the same paths a smaller one found. A restart that runs to its end without
    // a set of paths has tried everything.
    let mut used = 0;
    let mut budget = 120.0_f64;
    for restart in 0.. {
        if used >= limit {
            break;
        }
        s.nodes = 0;
        s.limit = (budget as usize).min(limit - used);
        s.aborted = false;
        s.jitter = if restart == 0 { 0 } else { 40 };
        s.hug_first = restart % 2 == 1;
        let ok = s.solve_rest(&all);
        used += s.nodes.min(s.limit);
        if ok {
            return (Solve::Found(s.paths), used);
        }
        if !s.aborted {
            return (Solve::Impossible, used);
        }
        budget = (budget * 1.35).min(20_000.0);
    }
    (Solve::Unknown, used)
}

/// Checks a proof: one path per colour on the board, each from its piece to its partner (or, for
/// a lone piece, to an empty square), `MIN_PATH` squares or more, through empty squares, no square
/// used twice. Returns how many empty squares the paths leave unused.
pub fn check_proof(cells: &[i8], paths: &[Vec<usize>]) -> Result<usize, String> {
    let mut used = [false; CELLS];
    let mut done = [false; COLOURS];
    for path in paths {
        let mut path = path.clone();
        if path.iter().any(|&c| c >= CELLS) {
            return Err("A path leaves the board".into());
        }
        if path.len() < MIN_PATH {
            return Err(format!("Every path needs {MIN_PATH} squares or more"));
        }
        if cells[path[0]] == EMPTY {
            path.reverse();
        }
        let colour = cells[path[0]];
        if !(0..COLOURS as i8).contains(&colour) {
            return Err("A path must start at a piece".into());
        }
        let k = colour as usize;
        if done[k] {
            return Err("One path per colour".into());
        }
        done[k] = true;
        if path.windows(2).any(|w| !adjacent(w[0], w[1])) {
            return Err("Paths go square to square across a side".into());
        }
        let pair = cells.iter().filter(|&&c| c == colour).count() == 2;
        let last = *path.last().expect("path");
        if pair && (cells[last] != colour || last == path[0]) {
            return Err("A path must join both pieces of its colour".into());
        }
        if !pair && cells[last] != EMPTY {
            return Err("A lone piece's path must end on an empty square".into());
        }
        let inner_end = if pair { path.len() - 1 } else { path.len() };
        if path[1..inner_end].iter().any(|&c| cells[c] != EMPTY) {
            return Err("Paths cross only empty squares".into());
        }
        for &c in &path {
            if used[c] {
                return Err("Paths may not overlap or cross".into());
            }
            used[c] = true;
        }
    }
    if (0..COLOURS).any(|k| !done[k] && cells.contains(&(k as i8))) {
        return Err("Every colour on the board needs a path".into());
    }
    Ok((0..CELLS).filter(|&c| cells[c] == EMPTY && !used[c]).count())
}

/// Whether 14 paths of `MIN_PATH` squares fit on an empty board with these blocks (greedy
/// random snakes, a few tries).
fn fits_all(cells: &[i8], rng: &mut Rng) -> bool {
    'attempt: for _ in 0..30 {
        let mut occ = [false; CELLS];
        for (o, &c) in occ.iter_mut().zip(cells) {
            *o = c != EMPTY;
        }
        for _ in 0..COLOURS {
            let mut placed = false;
            for _ in 0..40 {
                let free: Vec<usize> = (0..CELLS).filter(|&c| !occ[c]).collect();
                if free.is_empty() {
                    continue 'attempt;
                }
                let mut path = vec![*rng.pick(&free)];
                let mut trial = occ;
                trial[path[0]] = true;
                while path.len() < MIN_PATH {
                    let head = *path.last().expect("path");
                    let options: Vec<usize> = neighbours(head).filter(|&n| !trial[n]).collect();
                    if options.is_empty() {
                        break;
                    }
                    // Hug walls and other snakes, so the free area stays in one piece.
                    let most = options.iter().map(|&n| neighbours(n).filter(|&m| trial[m]).count()).max().unwrap_or(0);
                    let hugging: Vec<usize> =
                        options.into_iter().filter(|&n| neighbours(n).filter(|&m| trial[m]).count() == most).collect();
                    let n = *rng.pick(&hugging);
                    trial[n] = true;
                    path.push(n);
                }
                if path.len() == MIN_PATH {
                    occ = trial;
                    placed = true;
                    break;
                }
            }
            if !placed {
                continue 'attempt;
            }
        }
        return true;
    }
    false
}

/// A new board: 6–10 blocked squares (a short wall, some at the edge), all free squares in one
/// piece, room for every colour.
pub fn new_board(rng: &mut Rng) -> Vec<i8> {
    loop {
        let mut cells = vec![EMPTY; CELLS];
        let blocks = rng.int(6, 10) as usize;
        let kind = |rng: &mut Rng| if rng.next_f64() < 0.5 { BLACK } else { WHITE };
        // A short wall of 2–3 squares inside the board.
        let len = rng.int(2, 3) as usize;
        let wall_kind = kind(rng);
        if rng.next_f64() < 0.5 {
            let (x, y) = (rng.int(1, (SIZE - 1 - len) as i64) as usize, rng.int(1, SIZE as i64 - 2) as usize);
            for k in 0..len {
                cells[y * SIZE + x + k] = wall_kind;
            }
        } else {
            let (x, y) = (rng.int(1, SIZE as i64 - 2) as usize, rng.int(1, (SIZE - 1 - len) as i64) as usize);
            for k in 0..len {
                cells[(y + k) * SIZE + x] = wall_kind;
            }
        }
        let edge: Vec<usize> =
            (0..CELLS).filter(|&c| c % SIZE == 0 || c % SIZE == SIZE - 1 || c / SIZE == 0 || c / SIZE == SIZE - 1).collect();
        let mut on_edge = 0;
        while cells.iter().filter(|&&c| c != EMPTY).count() < blocks {
            let c = if on_edge < 2 { *rng.pick(&edge) } else { rng.index(CELLS) };
            if cells[c] == EMPTY {
                cells[c] = kind(rng);
                on_edge += 1;
            }
        }
        let mut occ = [false; CELLS];
        for (o, &c) in occ.iter_mut().zip(&cells) {
            *o = c != EMPTY;
        }
        let Some(start) = (0..CELLS).find(|&c| !occ[c]) else { continue };
        let reach = bfs(&occ, start).iter().filter(|&&d| d != FAR).count();
        if reach == CELLS - blocks && fits_all(&cells, rng) {
            return cells;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    /// The loser of the last round chooses who goes first.
    Order,
    Place,
    /// After a declaration: the player who just placed draws every path.
    Prove,
    Result,
    Over,
}

/// Why a round ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    /// The player to place ran out of time.
    Timeout,
    /// The declaration was wrong: the proof holds.
    Proved,
    /// The declaration was right: the proof failed.
    ProofFailed,
    /// The prover ran out of time.
    ProofTimeout,
    /// Every piece placed, and a full set of paths exists.
    FullSolved,
    /// Every piece placed, and no full set of paths was found.
    FullStuck,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundEnd {
    pub round: u32,
    pub winner: String,
    /// The seat the reason is about (who ran out of time, proved or failed; the last placer on a full board).
    pub who: String,
    pub reason: Reason,
}

#[derive(Clone, Debug)]
pub struct State {
    pub players: [String; 2],
    pub scores: [u32; 2],
    pub round: u32,
    pub phase: Phase,
    pub cells: Vec<i8>,
    /// The seat to place, to prove, or to choose the order.
    pub turn: usize,
    /// Placement turns made this round (the first places 1 piece).
    pub turns: u32,
    pub last_placed: Vec<usize>,
    pub time_left_ms: i64,
    pub declarer: Option<usize>,
    /// The paths that settled the round (a proof, or the rules' own set on a full board).
    pub proof: Option<Vec<Vec<usize>>>,
    pub last_end: Option<RoundEnd>,
    pub rng: Rng,
    /// Replay moments, only in the round that decides the game: a declaration that fails, a
    /// declaration that wins, a proof that leaves one empty square.
    pub moments: Moments,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Piece {
    pub colour: usize,
    pub x: usize,
    pub y: usize,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Move {
    Place { pieces: Vec<Piece> },
    Declare,
    Proof { paths: Vec<Vec<usize>> },
    Order { first: bool },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeatView {
    pub id: String,
    pub score: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub size: usize,
    /// -1 empty, 0–13 a piece of colour A–N, 14 a black block, 15 a white block.
    pub cells: Vec<i8>,
    /// Pieces of each colour not yet on the board (0–2).
    pub left: Vec<u8>,
    pub phase: Phase,
    pub round: u32,
    pub rounds: u32,
    pub to_win: u32,
    pub min_path: usize,
    pub seats: Vec<SeatView>,
    pub you: usize,
    pub turn: Option<String>,
    pub your_turn: bool,
    /// Pieces to place this turn.
    pub need: usize,
    pub can_declare: bool,
    pub time_left_ms: i64,
    pub total_ms: i64,
    pub last_placed: Vec<usize>,
    pub declarer: Option<String>,
    /// Shown once the round is settled.
    pub proof: Option<Vec<Vec<usize>>>,
    pub result: Option<RoundEnd>,
    pub over: bool,
}

impl State {
    fn seat(&self, id: &str) -> Option<usize> {
        self.players.iter().position(|p| p == id)
    }

    fn count(&self, colour: usize) -> usize {
        self.cells.iter().filter(|&&c| c == colour as i8).count()
    }

    /// Colours with a piece still to place.
    fn open_colours(&self) -> Vec<usize> {
        (0..COLOURS).filter(|&k| self.count(k) < 2).collect()
    }

    /// Pieces the player to move must place now.
    pub fn need(&self) -> usize {
        let open = self.open_colours().len();
        let empty = self.cells.iter().filter(|&&c| c == EMPTY).count();
        if self.turns == 0 { 1.min(open) } else { 2.min(open) }.min(empty)
    }

    fn start_round(&mut self, first: usize) {
        self.round += 1;
        self.cells = new_board(&mut self.rng);
        self.turn = first;
        self.turns = 0;
        self.last_placed.clear();
        self.declarer = None;
        self.proof = None;
        self.phase = Phase::Place;
        self.time_left_ms = PLACE_MS;
    }

    /// Whether a point to `seat` now wins the game: replay moments fire only in that round, so they
    /// stay rare (almost every round ends with a declaration).
    fn deciding(&self, seat: usize) -> bool {
        self.scores[seat] + 1 >= TO_WIN || self.round >= ROUNDS
    }

    fn end_round(&mut self, winner: usize, who: usize, reason: Reason) {
        self.scores[winner] += 1;
        self.last_end = Some(RoundEnd { round: self.round, winner: self.players[winner].clone(), who: self.players[who].clone(), reason });
        self.phase = Phase::Result;
        self.time_left_ms = RESULT_MS;
    }

    fn after_result(&mut self) {
        if self.scores.iter().any(|&p| p >= TO_WIN) || self.round >= ROUNDS {
            self.phase = Phase::Over;
            self.time_left_ms = 0;
            return;
        }
        let loser = self.last_end.as_ref().and_then(|e| self.seat(&e.winner)).map_or(0, |w| 1 - w);
        self.phase = Phase::Order;
        self.turn = loser;
        self.time_left_ms = ORDER_MS;
    }

    fn place(&mut self, seat: usize, pieces: &[Piece]) -> Result<(), String> {
        if pieces.len() != self.need() {
            return Err(format!("Place {} piece(s) this turn", self.need()));
        }
        let mut cells: Vec<usize> = Vec::new();
        for p in pieces {
            if p.colour >= COLOURS || p.x >= SIZE || p.y >= SIZE {
                return Err("No such colour or square".into());
            }
            let c = p.y * SIZE + p.x;
            if self.cells[c] != EMPTY || cells.contains(&c) {
                return Err("That square is not empty".into());
            }
            if self.count(p.colour) >= 2 {
                return Err("That colour is already placed twice".into());
            }
            cells.push(c);
        }
        if pieces.len() == 2 && pieces[0].colour == pieces[1].colour {
            return Err("The two pieces must be of different colours".into());
        }
        for (p, &c) in pieces.iter().zip(&cells) {
            self.cells[c] = p.colour as i8;
        }
        self.last_placed = cells;
        self.turns += 1;
        if self.need() == 0 {
            // Nothing more can be placed: the rules decide at once.
            let (found, _) = solve(&self.cells, RULES_NODES);
            match found {
                Solve::Found(paths) => {
                    self.proof = Some(paths);
                    self.end_round(seat, seat, Reason::FullSolved);
                }
                _ => self.end_round(1 - seat, seat, Reason::FullStuck),
            }
            return Ok(());
        }
        self.turn = 1 - seat;
        self.time_left_ms = PLACE_MS;
        Ok(())
    }

    fn prove(&mut self, paths: Vec<Vec<usize>>) {
        let prover = self.turn;
        let declarer = 1 - prover;
        match check_proof(&self.cells, &paths) {
            Ok(left) if self.deciding(prover) => {
                self.moments.push(&self.players[prover].clone(), "Proof made it");
                if left == 1 {
                    self.moments.push(&self.players[prover].clone(), "Proof filled every square but one");
                }
                self.proof = Some(paths);
                self.end_round(prover, prover, Reason::Proved);
            }
            Ok(_) => {
                self.proof = Some(paths);
                self.end_round(prover, prover, Reason::Proved);
            }
            Err(_) => {
                if self.deciding(declarer) {
                    self.moments.push(&self.players[declarer].clone(), "Called impossible, and it was");
                }
                self.end_round(declarer, prover, Reason::ProofFailed);
            }
        }
    }
}

pub struct Rules;

impl Game for Rules {
    type State = State;
    type Move = Move;
    type View = View;

    fn info() -> GameInfo {
        GameInfo {
            id: "color-link",
            kind: "final-duel",
            difficulty: "hard",
            tags: &["logic-puzzles", "strategy-territory"],
            min_players: 2,
            max_players: 2,
            name: "Color Link",
            short: "Place coloured pieces so every colour can still be joined by a long path, and call \"impossible\" when it cannot.",
        }
    }

    fn setup(players: &[String], seed: u64) -> Result<State, String> {
        let [a, b] = players else { return Err("Color Link is for 2 players".into()) };
        let mut rng = Rng::new(seed);
        let first = rng.index(2);
        let mut s = State {
            players: [a.clone(), b.clone()],
            scores: [0; 2],
            round: 0,
            phase: Phase::Place,
            cells: Vec::new(),
            turn: first,
            turns: 0,
            last_placed: Vec::new(),
            time_left_ms: PLACE_MS,
            declarer: None,
            proof: None,
            last_end: None,
            rng,
            moments: Moments::default(),
        };
        s.start_round(first);
        Ok(s)
    }

    fn apply_move(s: &mut State, player: &str, mv: Move) -> Result<(), String> {
        let seat = s.seat(player).ok_or("Not in this game")?;
        if matches!(s.phase, Phase::Result | Phase::Over) || seat != s.turn {
            return Err("Not your turn".into());
        }
        match (mv, s.phase) {
            (Move::Place { pieces }, Phase::Place) => s.place(seat, &pieces),
            (Move::Declare, Phase::Place) => {
                if s.turns == 0 {
                    return Err("Nothing has been placed yet".into());
                }
                s.declarer = Some(seat);
                s.turn = 1 - seat;
                s.phase = Phase::Prove;
                s.time_left_ms = PROOF_MS;
                Ok(())
            }
            (Move::Proof { paths }, Phase::Prove) => {
                s.prove(paths);
                Ok(())
            }
            (Move::Order { first }, Phase::Order) => {
                s.start_round(if first { seat } else { 1 - seat });
                Ok(())
            }
            _ => Err("Not now".into()),
        }
    }

    fn tick(s: &mut State, ms: u64) {
        if s.phase == Phase::Over {
            return;
        }
        s.time_left_ms -= ms as i64;
        if s.time_left_ms > 0 {
            return;
        }
        match s.phase {
            Phase::Order => s.start_round(1 - s.turn),
            Phase::Place => s.end_round(1 - s.turn, s.turn, Reason::Timeout),
            Phase::Prove => {
                let prover = s.turn;
                if s.deciding(1 - prover) {
                    s.moments.push(&s.players[1 - prover].clone(), "Called impossible, and it was");
                }
                s.end_round(1 - prover, prover, Reason::ProofTimeout);
            }
            Phase::Result => s.after_result(),
            Phase::Over => {}
        }
    }

    fn view_for(s: &State, player: &str) -> View {
        let you = s.seat(player).unwrap_or(0);
        let acting = !matches!(s.phase, Phase::Result | Phase::Over);
        let your_turn = acting && s.turn == you;
        View {
            size: SIZE,
            cells: s.cells.clone(),
            left: (0..COLOURS).map(|k| 2 - s.count(k) as u8).collect(),
            phase: s.phase,
            round: s.round,
            rounds: ROUNDS,
            to_win: TO_WIN,
            min_path: MIN_PATH,
            seats: s.players.iter().zip(s.scores).map(|(id, score)| SeatView { id: id.clone(), score }).collect(),
            you,
            turn: acting.then(|| s.players[s.turn].clone()),
            your_turn,
            need: if s.phase == Phase::Place { s.need() } else { 0 },
            can_declare: your_turn && s.phase == Phase::Place && s.turns > 0,
            time_left_ms: s.time_left_ms.max(0),
            total_ms: match s.phase {
                Phase::Order => ORDER_MS,
                Phase::Place => PLACE_MS,
                Phase::Prove => PROOF_MS,
                Phase::Result => RESULT_MS,
                Phase::Over => 0,
            },
            last_placed: s.last_placed.clone(),
            declarer: s.declarer.map(|d| s.players[d].clone()),
            proof: if matches!(s.phase, Phase::Result | Phase::Over) { s.proof.clone() } else { None },
            result: s.last_end.clone(),
            over: s.phase == Phase::Over,
        }
    }

    fn is_over(s: &State) -> bool {
        s.phase == Phase::Over
    }

    fn results(s: &State) -> Vec<PlayerResult> {
        rank_by_score(&s.players.iter().zip(s.scores).map(|(id, p)| (id.clone(), i64::from(p))).collect::<Vec<_>>())
    }

    fn to_move(s: &State) -> Vec<String> {
        match s.phase {
            Phase::Order | Phase::Place | Phase::Prove => vec![s.players[s.turn].clone()],
            _ => Vec::new(),
        }
    }

    /// Searches before every placement: keeps a full set of paths possible and, among the
    /// placements it tries, picks the one that leaves the least room. Declares when its search
    /// proves no set is left, or finds none in a tight position (with a small chance of a mistake).
    fn bot_move(s: &State, _player: &str, seed: u64) -> Move {
        let mut rng = Rng::new(seed);
        match s.phase {
            Phase::Order => Move::Order { first: rng.next_f64() < 0.4 },
            Phase::Prove => match solve(&s.cells, BOT_PROOF_NODES).0 {
                Solve::Found(paths) => Move::Proof { paths },
                _ => Move::Proof { paths: Vec::new() },
            },
            _ => {
                if s.turns > 0 {
                    let tight = s.cells.iter().filter(|&&c| (0..COLOURS as i8).contains(&c)).count() >= 14;
                    let declare = match solve(&s.cells, BOT_DECLARE_NODES).0 {
                        Solve::Impossible => true,
                        Solve::Unknown => tight && rng.next_f64() < 0.85,
                        Solve::Found(_) => tight && rng.next_f64() < 0.02,
                    };
                    if declare {
                        return Move::Declare;
                    }
                }
                bot_placement(s, &mut rng)
            }
        }
    }

    fn moments(s: &State, player: &str) -> Vec<Moment> {
        s.moments.for_seat(player)
    }
}

/// A few random placements, each checked by a search: the one that still has a full set of paths
/// and needs the most squares for it wins.
fn bot_placement(s: &State, rng: &mut Rng) -> Move {
    let need = s.need();
    let empty: Vec<usize> = (0..CELLS).filter(|&c| s.cells[c] == EMPTY).collect();
    let mut best: Option<(i64, Vec<(usize, usize)>)> = None;
    let mut fallback = None;
    for _ in 0..BOT_CANDIDATES {
        let mut picks: Vec<(usize, usize)> = Vec::new();
        let mut cells = s.cells.clone();
        for _ in 0..need {
            let open: Vec<usize> =
                (0..COLOURS).filter(|&k| cells.iter().filter(|&&c| c == k as i8).count() < 2 && picks.iter().all(|p| p.0 != k)).collect();
            if open.is_empty() {
                break;
            }
            // Often finish a lone colour, else start a new one.
            let lone: Vec<usize> = open.iter().copied().filter(|&k| cells.contains(&(k as i8))).collect();
            let colour = if !lone.is_empty() && rng.next_f64() < 0.6 { *rng.pick(&lone) } else { *rng.pick(&open) };
            let free: Vec<usize> = empty.iter().copied().filter(|&c| cells[c] == EMPTY).collect();
            if free.is_empty() {
                break;
            }
            let c = *rng.pick(&free);
            cells[c] = colour as i8;
            picks.push((colour, c));
        }
        if picks.len() != need {
            continue;
        }
        fallback.get_or_insert_with(|| picks.clone());
        if let (Solve::Found(paths), nodes) = solve(&cells, BOT_EVAL_NODES) {
            let used: usize = paths.iter().map(Vec::len).sum();
            let score = used as i64 * 4 + nodes as i64 / 50 + rng.int(0, 3);
            if best.as_ref().is_none_or(|(b, _)| score > *b) {
                best = Some((score, picks));
            }
        }
    }
    let picks = best.map(|(_, p)| p).or(fallback).unwrap_or_default();
    Move::Place { pieces: picks.into_iter().map(|(colour, c)| Piece { colour, x: c % SIZE, y: c / SIZE }).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::testing::{bot_games_with, moment_stats};

    fn ids() -> Vec<String> {
        vec!["p1".into(), "p2".into()]
    }

    fn at(x: usize, y: usize) -> usize {
        y * SIZE + x
    }

    fn piece(colour: usize, c: usize) -> Piece {
        Piece { colour, x: c % SIZE, y: c / SIZE }
    }

    /// An empty board with no blocks, `p1` to place, past the first turn.
    fn open_state() -> State {
        let mut s = Rules::setup(&ids(), 1).unwrap();
        s.cells = vec![EMPTY; CELLS];
        s.turn = 0;
        s.turns = 1;
        s
    }

    #[test]
    fn boards_have_6_to_10_blocks_and_room_for_every_colour() {
        let mut rng = Rng::new(9);
        for _ in 0..50 {
            let b = new_board(&mut rng);
            let blocks = b.iter().filter(|&&c| c == BLACK || c == WHITE).count();
            assert!((6..=10).contains(&blocks), "{blocks} blocks");
            assert!(b.iter().all(|&c| c == EMPTY || c == BLACK || c == WHITE));
        }
    }

    #[test]
    fn first_turn_places_one_then_two_of_different_colours() {
        let mut s = Rules::setup(&ids(), 3).unwrap();
        let p = s.players[s.turn].clone();
        let free: Vec<usize> = (0..CELLS).filter(|&c| s.cells[c] == EMPTY).collect();
        assert!(Rules::apply_move(&mut s, &p, Move::Declare).is_err(), "nothing to declare on yet");
        assert!(Rules::apply_move(&mut s, &p, Move::Place { pieces: vec![piece(0, free[0]), piece(1, free[1])] }).is_err());
        Rules::apply_move(&mut s, &p, Move::Place { pieces: vec![piece(0, free[0])] }).unwrap();
        let q = s.players[s.turn].clone();
        assert_ne!(p, q);
        assert!(Rules::apply_move(&mut s, &p, Move::Place { pieces: vec![piece(1, free[1]), piece(2, free[2])] }).is_err());
        assert!(Rules::apply_move(&mut s, &q, Move::Place { pieces: vec![piece(1, free[1]), piece(1, free[2])] }).is_err());
        assert!(Rules::apply_move(&mut s, &q, Move::Place { pieces: vec![piece(1, free[0]), piece(2, free[2])] }).is_err());
        Rules::apply_move(&mut s, &q, Move::Place { pieces: vec![piece(0, free[1]), piece(2, free[2])] }).unwrap();
        // Colour A is placed twice now.
        assert!(Rules::apply_move(&mut s, &p, Move::Place { pieces: vec![piece(0, free[3]), piece(3, free[4])] }).is_err());
        assert_eq!(Rules::view_for(&s, &p).left[0], 0);
    }

    #[test]
    fn the_solver_finds_paths_and_proves_a_wall() {
        let mut cells = vec![EMPTY; CELLS];
        // Two pairs side by side: easy.
        cells[at(0, 0)] = 0;
        cells[at(0, 1)] = 0;
        cells[at(5, 5)] = 1;
        cells[at(9, 9)] = 1;
        cells[at(3, 3)] = 2;
        let (found, _) = solve(&cells, 10_000);
        let Solve::Found(paths) = found else { panic!("no paths: {found:?}") };
        assert_eq!(paths.len(), 3);
        assert!(check_proof(&cells, &paths).is_ok());
        // A corner piece closed in by blocks has no path at all.
        let mut cells = vec![EMPTY; CELLS];
        cells[at(0, 0)] = 0;
        cells[at(5, 5)] = 0;
        cells[at(1, 0)] = BLACK;
        cells[at(0, 1)] = WHITE;
        assert_eq!(solve(&cells, 10_000).0, Solve::Impossible);
        // A lone piece in a pocket of four squares cannot reach six.
        let mut cells = vec![EMPTY; CELLS];
        cells[at(0, 0)] = 3;
        for c in [at(0, 2), at(1, 2), at(2, 1), at(2, 0)] {
            cells[c] = BLACK;
        }
        assert_eq!(solve(&cells, 10_000).0, Solve::Impossible);
    }

    #[test]
    fn a_proof_is_checked_square_by_square() {
        let mut cells = vec![EMPTY; CELLS];
        cells[at(0, 0)] = 0;
        cells[at(0, 1)] = 0;
        cells[at(4, 4)] = 1;
        // Colour A the long way round, B a lone piece walking right.
        let a = vec![at(0, 0), at(1, 0), at(2, 0), at(2, 1), at(1, 1), at(0, 1)];
        let b = vec![at(4, 4), at(5, 4), at(6, 4), at(7, 4), at(8, 4), at(9, 4)];
        assert!(check_proof(&cells, &[a.clone(), b.clone()]).is_ok());
        assert!(check_proof(&cells, std::slice::from_ref(&a)).is_err(), "colour B is missing");
        assert!(check_proof(&cells, &[vec![at(0, 0), at(0, 1)], b.clone()]).is_err(), "too short");
        let jump = vec![at(4, 4), at(5, 4), at(6, 4), at(7, 4), at(8, 4), at(10, 4)];
        assert!(check_proof(&cells, &[a.clone(), jump]).is_err());
        let crossing = vec![at(4, 4), at(4, 3), at(4, 2), at(4, 1), at(4, 0), at(3, 0)];
        let a_wide = vec![at(0, 0), at(1, 0), at(2, 0), at(3, 0), at(3, 1), at(2, 1), at(1, 1), at(0, 1)];
        assert!(check_proof(&cells, &[a_wide, crossing]).is_err(), "paths share a square");
        let reversed: Vec<usize> = b.iter().rev().copied().collect();
        assert!(check_proof(&cells, &[a, reversed]).is_ok(), "a path may be drawn from either end");
    }

    #[test]
    fn a_wrong_declaration_gives_the_prover_the_point() {
        let mut s = open_state();
        s.cells[at(5, 5)] = 0;
        Rules::apply_move(&mut s, "p1", Move::Place { pieces: vec![piece(0, at(5, 10)), piece(1, at(1, 1))] }).unwrap();
        Rules::apply_move(&mut s, "p2", Move::Declare).unwrap();
        assert_eq!(s.phase, Phase::Prove);
        assert_eq!(Rules::to_move(&s), vec!["p1".to_string()]);
        let proof = vec![(5..=10).map(|y| at(5, y)).collect::<Vec<_>>(), vec![at(1, 1), at(2, 1), at(3, 1), at(4, 1), at(5, 1), at(6, 1)]];
        Rules::apply_move(&mut s, "p1", Move::Proof { paths: proof }).unwrap();
        assert_eq!(s.phase, Phase::Result);
        assert_eq!(s.scores, [1, 0]);
        assert_eq!(s.last_end.as_ref().unwrap().reason, Reason::Proved);
        // Not the deciding round, so no replay moment.
        assert!(Rules::moments(&s, "p2").is_empty());
        assert!(Rules::view_for(&s, "p2").proof.is_some());
        // After the pause the loser chooses who starts.
        Rules::tick(&mut s, RESULT_MS as u64);
        assert_eq!(s.phase, Phase::Order);
        assert_eq!(Rules::to_move(&s), vec!["p2".to_string()]);
        Rules::apply_move(&mut s, "p2", Move::Order { first: false }).unwrap();
        assert_eq!((s.phase, s.turn, s.round), (Phase::Place, 0, 2));
    }

    #[test]
    fn a_failed_or_late_proof_gives_the_declarer_the_point() {
        let mut s = open_state();
        // The declarer stands at 2, so this point decides the game and is a replay moment.
        s.scores = [0, 2];
        Rules::apply_move(&mut s, "p1", Move::Place { pieces: vec![piece(0, at(0, 0)), piece(1, at(3, 3))] }).unwrap();
        Rules::apply_move(&mut s, "p2", Move::Declare).unwrap();
        Rules::apply_move(&mut s, "p1", Move::Proof { paths: Vec::new() }).unwrap();
        assert_eq!((s.scores, s.last_end.as_ref().unwrap().reason), ([0, 3], Reason::ProofFailed));
        assert_eq!(Rules::moments(&s, "p1")[0].text, "Called impossible, and it was");
        let mut s = open_state();
        Rules::apply_move(&mut s, "p1", Move::Place { pieces: vec![piece(0, at(0, 0)), piece(1, at(3, 3))] }).unwrap();
        Rules::apply_move(&mut s, "p2", Move::Declare).unwrap();
        Rules::tick(&mut s, PROOF_MS as u64);
        assert_eq!((s.scores, s.last_end.as_ref().unwrap().reason), ([0, 1], Reason::ProofTimeout));
    }

    #[test]
    fn running_out_of_time_loses_the_round_and_the_order_defaults_to_the_other() {
        let mut s = open_state();
        Rules::tick(&mut s, PLACE_MS as u64 - 1);
        assert_eq!(s.phase, Phase::Place);
        Rules::tick(&mut s, 1);
        assert_eq!((s.scores, s.last_end.as_ref().unwrap().reason), ([0, 1], Reason::Timeout));
        Rules::tick(&mut s, RESULT_MS as u64);
        assert_eq!((s.phase, s.turn), (Phase::Order, 0));
        Rules::tick(&mut s, ORDER_MS as u64);
        assert_eq!((s.phase, s.turn), (Phase::Place, 1), "the chooser's opponent goes first");
    }

    #[test]
    fn a_full_board_is_settled_by_the_rules() {
        let mut s = open_state();
        // Every colour but N placed twice, each pair six squares apart in a free line; N has one piece.
        for k in 0..11 {
            s.cells[at(0, k)] = k as i8;
            s.cells[at(5, k)] = k as i8;
        }
        for (k, x) in [(11, 6), (12, 7)] {
            s.cells[at(x, 0)] = k;
            s.cells[at(x, 5)] = k;
        }
        s.cells[at(10, 0)] = 13;
        assert_eq!(s.need(), 1);
        Rules::apply_move(&mut s, "p1", Move::Place { pieces: vec![piece(13, at(10, 10))] }).unwrap();
        assert_eq!(s.phase, Phase::Result);
        assert_eq!(s.last_end.as_ref().unwrap().reason, Reason::FullSolved);
        assert_eq!(s.scores, [1, 0]);
        assert!(check_proof(&s.cells, s.proof.as_ref().unwrap()).is_ok());
    }

    #[test]
    fn first_to_three_wins() {
        let mut s = open_state();
        for _ in 0..3 {
            let t = s.turn;
            Rules::tick(&mut s, PLACE_MS as u64);
            assert_eq!(s.scores[1 - t] + s.scores[t], s.round);
            Rules::tick(&mut s, RESULT_MS as u64);
            if Rules::is_over(&s) {
                break;
            }
            Rules::tick(&mut s, ORDER_MS as u64);
        }
        // Each timeout goes to the other seat, which alternates: play on until someone has 3.
        while !Rules::is_over(&s) {
            Rules::tick(&mut s, 60_000);
        }
        assert!(s.scores.contains(&TO_WIN));
        assert!(s.round <= ROUNDS);
        let r = Rules::results(&s);
        assert_eq!(r.iter().filter(|x| x.rank == 1).count(), 1);
    }

    #[test]
    fn the_bot_proves_what_its_own_search_found() {
        let mut proved = 0;
        for seed in 1..=12 {
            let mut s = Rules::setup(&ids(), seed).unwrap();
            for k in 0..8 {
                let p = s.players[s.turn].clone();
                let Move::Place { pieces } = bot_placement(&s, &mut Rng::new(seed * 31 + k)) else { panic!("a placement") };
                Rules::apply_move(&mut s, &p, Move::Place { pieces }).unwrap();
                // Whenever the search the bot places with finds paths, its proof holds.
                if let Solve::Found(_) = solve(&s.cells, BOT_EVAL_NODES).0 {
                    let mut t = s.clone();
                    let (declarer, prover) = (t.players[t.turn].clone(), t.players[1 - t.turn].clone());
                    Rules::apply_move(&mut t, &declarer, Move::Declare).unwrap();
                    let mv = Rules::bot_move(&t, &prover, seed);
                    Rules::apply_move(&mut t, &prover, mv).unwrap();
                    assert_eq!(t.last_end.as_ref().unwrap().reason, Reason::Proved, "seed {seed}");
                    proved += 1;
                }
            }
        }
        assert!(proved >= 40, "only {proved} positions solved");
    }

    #[test]
    fn the_bot_declares_when_no_path_is_left() {
        let mut s = open_state();
        s.cells[at(0, 0)] = 0;
        s.cells[at(6, 6)] = 0;
        s.cells[at(1, 0)] = 1;
        s.cells[at(0, 1)] = 2;
        s.turn = 1;
        assert!(matches!(Rules::bot_move(&s, "p2", 1), Move::Declare));
    }

    #[test]
    fn a_proof_leaving_one_square_is_a_replay_moment() {
        let mut s = open_state();
        // A lone piece's 6-square path on a board of 7 open squares.
        s.cells = vec![BLACK; CELLS];
        for x in 0..7 {
            s.cells[at(x, 0)] = EMPTY;
        }
        s.cells[at(0, 0)] = 0;
        s.turn = 1;
        s.scores = [2, 0];
        Rules::apply_move(&mut s, "p2", Move::Declare).unwrap();
        let path: Vec<usize> = (0..6).map(|x| at(x, 0)).collect();
        Rules::apply_move(&mut s, "p1", Move::Proof { paths: vec![path] }).unwrap();
        let texts: Vec<String> = Rules::moments(&s, "p1").into_iter().map(|m| m.text).collect();
        assert_eq!(texts, ["Proof made it", "Proof filled every square but one"]);
    }

    #[test]
    fn views_are_public_and_the_proof_shows_after_the_round() {
        let s = Rules::setup(&ids(), 5).unwrap();
        let (a, b) = (Rules::view_for(&s, "p1"), Rules::view_for(&s, "p2"));
        assert_eq!(a.cells, b.cells);
        assert_ne!(a.your_turn, b.your_turn);
        assert_eq!(a.need, 1);
        assert!(!a.can_declare && !b.can_declare);
        assert!(a.proof.is_none());
    }

    #[test]
    fn thousand_bot_games() {
        bot_games_with::<Rules>(1000, 2, 4_000);
    }

    #[test]
    fn replay_moments_are_rare_but_happen() {
        let stats = moment_stats::<Rules>(200, 2, 4_000);
        // Only the deciding round can have them, so a game has at most two.
        assert!(stats.with_any * 4 >= stats.games, "too rare: {stats:?}");
        assert!(stats.most <= 2, "too many in one game: {stats:?}");
    }
}
