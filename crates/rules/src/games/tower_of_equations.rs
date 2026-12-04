//! Tower of Equations (prison game, 3 seats). Rules page: docs/games/tower-of-equations.md
//!
//! Fifteen number and operator blocks lie in three stacks. Each round asks for a tower of so many
//! floors that equals a target; the players bid how few moves they need, and the lowest bidder
//! builds it in exactly that many moves. First to 7 is safe; the lowest score is out.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::game::{Game, GameInfo, Moment, Moments, PlayerResult, rank_by_score};
use crate::rng::Rng;

pub const STACKS: usize = 3;
pub const PER_STACK: usize = 5;
/// Plain number blocks among the 15; the rest are operators.
pub const PLAIN: usize = 5;
pub const GOAL: i64 = 7;
/// The page's shortened windows (the show: 5, 2 and 2 minutes).
pub const BID_MS: i64 = 90_000;
pub const EXTRA_MS: i64 = 30_000;
pub const BUILD_MS: i64 = 60_000;
pub const RESULT_MS: i64 = 5_000;
pub const MAX_BID: u32 = 20;
pub const MIN_FLOORS: usize = 3;
pub const MAX_FLOORS: usize = 6;
pub const MAX_TARGET: i64 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Plain,
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    pub op: Op,
    pub n: u8,
}

impl Block {
    /// "7", "+3", "−3", "×3", "÷3".
    pub fn label(self) -> String {
        let sign = match self.op {
            Op::Plain => "",
            Op::Add => "+",
            Op::Sub => "−",
            Op::Mul => "×",
            Op::Div => "÷",
        };
        format!("{sign}{}", self.n)
    }
}

/// The three stacks, each bottom first (the last block is the top floor).
pub type Layout = [Vec<Block>; STACKS];

/// One move: the top `count` blocks of `from` go onto `to`, reversed when `flip`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shift {
    pub from: usize,
    pub count: usize,
    pub to: usize,
    pub flip: bool,
}

/// The value of a formula read from the top floor down (`blocks` top first): the top block must
/// be plain, every other block applies its operator, left to right with no precedence, and every
/// step must stay a whole number.
fn value_top_down(mut blocks: impl Iterator<Item = Block>) -> Option<i64> {
    let top = blocks.next()?;
    if top.op != Op::Plain {
        return None;
    }
    let mut v = i64::from(top.n);
    for b in blocks {
        let n = i64::from(b.n);
        v = match b.op {
            Op::Plain => return None,
            Op::Add => v + n,
            Op::Sub => v - n,
            Op::Mul => v * n,
            Op::Div if n != 0 && v % n == 0 => v / n,
            Op::Div => return None,
        };
    }
    Some(v)
}

/// The value of a stack (bottom first), or None when its formula is invalid.
pub fn value(stack: &[Block]) -> Option<i64> {
    value_top_down(stack.iter().rev().copied())
}

/// The problem a stack would answer: (floors, target) when both are in range.
fn goal_of(height: usize, v: Option<i64>) -> Option<(usize, i64)> {
    let v = v?;
    ((MIN_FLOORS..=MAX_FLOORS).contains(&height) && (1..=MAX_TARGET).contains(&v)).then_some((height, v))
}

pub fn apply_shift(layout: &mut Layout, sh: Shift) -> Result<(), String> {
    if sh.from >= STACKS || sh.to >= STACKS {
        return Err("No such stack".into());
    }
    let len = layout[sh.from].len();
    if sh.count == 0 || sh.count > len {
        return Err("Lift one or more blocks from the top of a stack".into());
    }
    if sh.from == sh.to && !sh.flip {
        return Err("Put the blocks on another stack, or flip them".into());
    }
    let mut group = layout[sh.from].split_off(len - sh.count);
    if sh.flip {
        group.reverse();
    }
    layout[sh.to].extend(group);
    Ok(())
}

/// Every move that changes the layout, each layout change once.
fn shifts(layout: &Layout) -> Vec<Shift> {
    let mut out = Vec::new();
    for (from, stack) in layout.iter().enumerate() {
        for count in 1..=stack.len() {
            for to in 0..STACKS {
                for flip in [false, true] {
                    let same = from == to;
                    // A single block flipped is the same block; on its own stack it is no change.
                    if (same && !flip) || (count == 1 && flip && !same) || (count == 1 && same) {
                        continue;
                    }
                    out.push(Shift { from, count, to, flip });
                }
            }
        }
    }
    out
}

fn after(layout: &Layout, sh: Shift) -> Layout {
    let mut l = layout.clone();
    let _ = apply_shift(&mut l, sh);
    l
}

/// The goal of the stack `sh` builds on `to`, without building it: the blocks left on `to`
/// (or on `from`, when it is the same stack) with the lifted group on top.
fn landed_goal(layout: &Layout, sh: Shift) -> Option<(usize, i64)> {
    let src = &layout[sh.from];
    let group = &src[src.len() - sh.count..];
    let base: &[Block] = if sh.from == sh.to { &src[..src.len() - sh.count] } else { &layout[sh.to] };
    let height = base.len() + group.len();
    if !(MIN_FLOORS..=MAX_FLOORS).contains(&height) {
        return None;
    }
    let below = base.iter().rev().copied();
    let v = if sh.flip {
        value_top_down(group.iter().copied().chain(below))
    } else {
        value_top_down(group.iter().rev().copied().chain(below))
    };
    goal_of(height, v)
}

/// Whether some stack is a tower of `floors` floors equal to `target`.
pub fn is_built(layout: &Layout, floors: usize, target: i64) -> bool {
    layout.iter().any(|s| s.len() == floors && value(s) == Some(target))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub floors: usize,
    pub target: i64,
    /// The fewest moves that build it (proven by the search).
    pub best: u32,
    /// One way in `best` moves (the bots' plan).
    pub plan: Vec<Shift>,
}

/// A problem the current layout can build in 1–3 moves, with its exact minimum: a full
/// breadth-first search to 2 moves records every tower reachable so far, then random 3-move
/// paths find towers it did not reach. None when the layout offers nothing new.
pub fn generate(layout: &Layout, rng: &mut Rng) -> Option<Problem> {
    let mut known: BTreeMap<(usize, i64), Vec<Shift>> = BTreeMap::new();
    for s in layout {
        if let Some(g) = goal_of(s.len(), value(s)) {
            known.entry(g).or_default();
        }
    }
    let first: Vec<(Shift, Layout)> = shifts(layout).into_iter().map(|m| (m, after(layout, m))).collect();
    for (m, l) in &first {
        for s in l {
            if let Some(g) = goal_of(s.len(), value(s)) {
                known.entry(g).or_insert_with(|| vec![*m]);
            }
        }
    }
    for (m, l) in &first {
        for m2 in shifts(l) {
            // Only the stack the blocks land on and the one they leave change.
            let src = &l[m2.from];
            let left = &src[..src.len() - m2.count];
            for g in [landed_goal(l, m2), if m2.from == m2.to { None } else { goal_of(left.len(), value(left)) }]
                .into_iter()
                .flatten()
            {
                known.entry(g).or_insert_with(|| vec![*m, m2]);
            }
        }
    }
    let roll = rng.next_f64();
    let want = if roll < 0.2 {
        1
    } else if roll < 0.6 {
        2
    } else {
        3
    };
    for depth in [want, 3, 2, 1] {
        if depth == 3 {
            if first.is_empty() {
                continue;
            }
            for _ in 0..300 {
                let (m1, l1) = &first[rng.index(first.len())];
                let n1 = shifts(l1);
                let m2 = n1[rng.index(n1.len())];
                let l2 = after(l1, m2);
                let n2 = shifts(&l2);
                let m3 = n2[rng.index(n2.len())];
                let l3 = after(&l2, m3);
                let fresh: Vec<(usize, i64)> =
                    l3.iter().filter_map(|s| goal_of(s.len(), value(s))).filter(|g| !known.contains_key(g)).collect();
                if !fresh.is_empty() {
                    let (floors, target) = fresh[rng.index(fresh.len())];
                    return Some(Problem { floors, target, best: 3, plan: vec![*m1, m2, m3] });
                }
            }
        } else {
            let found: Vec<(&(usize, i64), &Vec<Shift>)> = known.iter().filter(|(_, p)| p.len() == depth).collect();
            if !found.is_empty() {
                let (&(floors, target), plan) = found[rng.index(found.len())];
                return Some(Problem { floors, target, best: depth as u32, plan: plan.clone() });
            }
        }
    }
    None
}

fn random_block(rng: &mut Rng, plain: bool) -> Block {
    if plain {
        return Block { op: Op::Plain, n: rng.int(1, 9) as u8 };
    }
    let roll = rng.int(1, 20);
    let (op, low) = match roll {
        1..=7 => (Op::Add, 1),
        8..=12 => (Op::Sub, 1),
        13..=17 => (Op::Mul, 2),
        _ => (Op::Div, 2),
    };
    Block { op, n: rng.int(low, 9) as u8 }
}

/// Deals `blocks` (shuffled) into three stacks of five.
fn deal(blocks: &mut [Block], rng: &mut Rng) -> Layout {
    rng.shuffle(blocks);
    let mut l: Layout = Default::default();
    for (i, b) in blocks.iter().enumerate() {
        l[(i / PER_STACK).min(STACKS - 1)].push(*b);
    }
    l
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    /// The first window: anyone may buzz.
    Bid,
    /// After the first buzz: the others may name a lower number.
    Extra,
    Build,
    Result,
    Over,
}

#[derive(Clone, Debug)]
pub struct Seat {
    pub id: String,
    pub score: i64,
    pub bid: Option<u32>,
    /// The bid came in the extra window (worth ±2).
    pub extra: bool,
    pub passed: bool,
    /// The most this seat ever trailed the leader by.
    pub worst_gap: i64,
    /// A bot of this seat bids once this much of the window has passed.
    pub ready_ms: i64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub round: u32,
    pub floors: usize,
    pub target: i64,
    /// The fewest moves the problem needed.
    pub best: u32,
    /// None: nobody buzzed, the problem was void.
    pub builder: Option<String>,
    pub bid: u32,
    pub moves: u32,
    pub extra: bool,
    pub built: bool,
    pub delta: i64,
}

#[derive(Clone, Debug)]
pub struct ToeState {
    pub seats: Vec<Seat>,
    pub stacks: Layout,
    pub problem: Problem,
    pub phase: Phase,
    pub round: u32,
    pub time_left_ms: i64,
    /// Time since the current window opened.
    pub elapsed_ms: i64,
    pub builder: Option<usize>,
    pub moves_used: u32,
    /// The layout before the attempt, restored on a failure.
    pub before: Layout,
    /// Seats in the order they reached 7.
    pub safe: Vec<usize>,
    /// The seats tied for lowest that play on; empty before any overtime.
    pub overtime: Vec<usize>,
    pub last: Option<Outcome>,
    pub rng: Rng,
    /// Replay moments: a +2 undercut, a −2 undercut, reaching 7 after trailing by 4 or more.
    pub moments: Moments,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ToeMove {
    Bid { moves: u32 },
    /// Not buzzing this round (ends the wait once everyone has bid or passed).
    Pass,
    Move { from: usize, count: usize, to: usize, flip: bool },
    Submit,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeatView {
    pub id: String,
    pub score: i64,
    pub bid: Option<u32>,
    pub extra: bool,
    pub passed: bool,
    /// Plays this round (not yet safe, and in the overtime if there is one).
    pub active: bool,
    /// 1 for the first to reach 7, 2 for the next.
    pub safe: Option<usize>,
    pub out: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToeView {
    pub phase: Phase,
    pub round: u32,
    pub goal: i64,
    /// Block labels per stack, bottom first.
    pub stacks: Vec<Vec<String>>,
    /// Each stack's formula value, None when invalid.
    pub values: Vec<Option<i64>>,
    pub floors: usize,
    pub target: i64,
    pub time_left_ms: i64,
    pub total_ms: i64,
    pub seats: Vec<SeatView>,
    pub lowest: Option<u32>,
    pub builder: Option<String>,
    pub bid: Option<u32>,
    pub moves: u32,
    pub overtime: bool,
    pub last: Option<Outcome>,
    pub max_bid: u32,
}

impl ToeState {
    fn seat(&self, id: &str) -> Option<usize> {
        self.seats.iter().position(|s| s.id == id)
    }

    fn active(&self, i: usize) -> bool {
        !self.safe.contains(&i) && (self.overtime.is_empty() || self.overtime.contains(&i))
    }

    fn acted(&self, i: usize) -> bool {
        self.seats[i].bid.is_some() || self.seats[i].passed
    }

    fn lowest(&self) -> Option<(usize, u32)> {
        self.seats.iter().enumerate().filter_map(|(i, s)| s.bid.map(|b| (i, b))).min_by_key(|&(_, b)| b)
    }

    /// Opens a bidding window: odd seats are greedy bots (10–30% of the window), even seats careful (40–60%).
    fn open_window(&mut self, total: i64) {
        self.time_left_ms = total;
        self.elapsed_ms = 0;
        for i in 0..self.seats.len() {
            let pct = if i % 2 == 1 { self.rng.int(10, 30) } else { self.rng.int(40, 60) };
            self.seats[i].ready_ms = total * pct / 100;
        }
    }

    fn start_round(&mut self) {
        self.round += 1;
        for s in &mut self.seats {
            s.bid = None;
            s.extra = false;
            s.passed = false;
        }
        self.builder = None;
        self.moves_used = 0;
        self.problem = loop {
            if let Some(p) = generate(&self.stacks, &mut self.rng) {
                break p;
            }
            // Nothing new within reach (rare): the blocks are dealt again.
            let mut all: Vec<Block> = self.stacks.iter().flatten().copied().collect();
            self.stacks = deal(&mut all, &mut self.rng);
        };
        self.phase = Phase::Bid;
        self.open_window(BID_MS);
    }

    fn after_act(&mut self) {
        if (0..self.seats.len()).filter(|&i| self.active(i)).all(|i| self.acted(i)) {
            self.close_bidding();
        }
    }

    fn close_bidding(&mut self) {
        match self.lowest() {
            Some((i, _)) => {
                self.builder = Some(i);
                self.moves_used = 0;
                self.before = self.stacks.clone();
                self.phase = Phase::Build;
                self.time_left_ms = BUILD_MS;
                self.elapsed_ms = 0;
            }
            None => {
                self.last = Some(Outcome {
                    round: self.round,
                    floors: self.problem.floors,
                    target: self.problem.target,
                    best: self.problem.best,
                    builder: None,
                    bid: 0,
                    moves: 0,
                    extra: false,
                    built: false,
                    delta: 0,
                });
                self.phase = Phase::Result;
                self.time_left_ms = RESULT_MS;
            }
        }
    }

    fn finish_build(&mut self) {
        let Some(b) = self.builder else { return };
        let bid = self.seats[b].bid.unwrap_or(0);
        let extra = self.seats[b].extra;
        let built = self.moves_used == bid && is_built(&self.stacks, self.problem.floors, self.problem.target);
        let delta = if extra { 2 } else { 1 } * if built { 1 } else { -1 };
        if !built {
            self.stacks = self.before.clone();
        }
        self.seats[b].score += delta;
        let lead = self.seats.iter().map(|s| s.score).max().unwrap_or(0);
        for s in &mut self.seats {
            s.worst_gap = s.worst_gap.max(lead - s.score);
        }
        let id = self.seats[b].id.clone();
        if extra {
            let moves = if bid == 1 { "move" } else { "moves" };
            let text = if built {
                format!("Undercut to {bid} {moves} and built it (+2)")
            } else {
                format!("Undercut to {bid} {moves} and fell short (-2)")
            };
            self.moments.push(&id, text);
        }
        if built && self.seats[b].score >= GOAL && !self.safe.contains(&b) {
            self.safe.push(b);
            let gap = self.seats[b].worst_gap;
            if gap >= 4 {
                self.moments.push(&id, format!("Reached 7 after trailing by {gap}"));
            }
        }
        self.last = Some(Outcome {
            round: self.round,
            floors: self.problem.floors,
            target: self.problem.target,
            best: self.problem.best,
            builder: Some(id),
            bid,
            moves: self.moves_used,
            extra,
            built,
            delta,
        });
        self.phase = Phase::Result;
        self.time_left_ms = RESULT_MS;
    }

    /// After the result pause: the next round, an overtime between the seats tied for lowest, or the end.
    fn after_result(&mut self) {
        let pool: Vec<usize> =
            if self.overtime.is_empty() { (0..self.seats.len()).collect() } else { self.overtime.clone() };
        if !pool.iter().any(|i| self.safe.contains(i)) {
            self.start_round();
            return;
        }
        let rest: Vec<usize> = pool.into_iter().filter(|i| !self.safe.contains(i)).collect();
        let low = rest.iter().map(|&i| self.seats[i].score).min().unwrap_or(0);
        let tied: Vec<usize> = rest.into_iter().filter(|&i| self.seats[i].score == low).collect();
        if tied.len() >= 2 {
            self.overtime = tied;
            self.start_round();
        } else {
            self.phase = Phase::Over;
            self.time_left_ms = 0;
        }
    }
}

pub struct Rules;

impl Game for Rules {
    type State = ToeState;
    type Move = ToeMove;
    type View = ToeView;

    fn info() -> GameInfo {
        GameInfo {
            id: "tower-of-equations",
            kind: "prison",
            difficulty: "hard",
            tags: &["logic-puzzles", "speed-risk"],
            min_players: 3,
            max_players: 3,
            name: "Tower of Equations",
            short: "Bid how few moves you need to stack number and operator blocks into a tower that equals the target; first to 7.",
        }
    }

    fn setup(players: &[String], seed: u64) -> Result<ToeState, String> {
        if players.len() != 3 {
            return Err("Tower of Equations needs 3 players".into());
        }
        let mut rng = Rng::new(seed);
        let mut blocks: Vec<Block> = (0..STACKS * PER_STACK).map(|i| random_block(&mut rng, i < PLAIN)).collect();
        let stacks = deal(&mut blocks, &mut rng);
        let seats = players
            .iter()
            .map(|id| Seat { id: id.clone(), score: 0, bid: None, extra: false, passed: false, worst_gap: 0, ready_ms: 0 })
            .collect();
        let mut s = ToeState {
            seats,
            before: stacks.clone(),
            stacks,
            problem: Problem { floors: MIN_FLOORS, target: 1, best: 1, plan: Vec::new() },
            phase: Phase::Bid,
            round: 0,
            time_left_ms: 0,
            elapsed_ms: 0,
            builder: None,
            moves_used: 0,
            safe: Vec::new(),
            overtime: Vec::new(),
            last: None,
            rng,
            moments: Moments::default(),
        };
        s.start_round();
        Ok(s)
    }

    fn apply_move(s: &mut ToeState, player: &str, mv: ToeMove) -> Result<(), String> {
        let i = s.seat(player).ok_or("Not at this table")?;
        match mv {
            ToeMove::Bid { moves } => {
                if !matches!(s.phase, Phase::Bid | Phase::Extra) {
                    return Err("Not bidding now".into());
                }
                if !s.active(i) {
                    return Err("You are not playing this round".into());
                }
                if s.acted(i) {
                    return Err("You have already bid".into());
                }
                if !(1..=MAX_BID).contains(&moves) {
                    return Err(format!("Bid 1 to {MAX_BID} moves"));
                }
                if let Some((_, low)) = s.lowest()
                    && moves >= low
                {
                    return Err("Name a lower number than the lowest bid".into());
                }
                s.seats[i].bid = Some(moves);
                s.seats[i].extra = s.phase == Phase::Extra;
                if s.phase == Phase::Bid {
                    s.phase = Phase::Extra;
                    s.open_window(EXTRA_MS);
                }
                s.after_act();
            }
            ToeMove::Pass => {
                if !matches!(s.phase, Phase::Bid | Phase::Extra) || !s.active(i) || s.acted(i) {
                    return Err("Not now".into());
                }
                s.seats[i].passed = true;
                s.after_act();
            }
            ToeMove::Move { from, count, to, flip } => {
                if s.phase != Phase::Build || s.builder != Some(i) {
                    return Err("Only the builder moves blocks".into());
                }
                if s.moves_used >= s.seats[i].bid.unwrap_or(0) {
                    return Err("No moves left: submit the tower".into());
                }
                apply_shift(&mut s.stacks, Shift { from, count, to, flip })?;
                s.moves_used += 1;
            }
            ToeMove::Submit => {
                if s.phase != Phase::Build || s.builder != Some(i) {
                    return Err("Only the builder submits".into());
                }
                s.finish_build();
            }
        }
        Ok(())
    }

    fn tick(s: &mut ToeState, ms: u64) {
        if s.phase == Phase::Over {
            return;
        }
        s.time_left_ms -= ms as i64;
        s.elapsed_ms += ms as i64;
        if s.time_left_ms > 0 {
            return;
        }
        match s.phase {
            Phase::Bid | Phase::Extra => s.close_bidding(),
            Phase::Build => s.finish_build(),
            Phase::Result => s.after_result(),
            Phase::Over => {}
        }
    }

    fn view_for(s: &ToeState, _player: &str) -> ToeView {
        let results = if s.phase == Phase::Over { Self::results(s) } else { Vec::new() };
        let n = s.seats.len() as u32;
        ToeView {
            phase: s.phase,
            round: s.round,
            goal: GOAL,
            stacks: s.stacks.iter().map(|st| st.iter().map(|b| b.label()).collect()).collect(),
            values: s.stacks.iter().map(|st| value(st)).collect(),
            floors: s.problem.floors,
            target: s.problem.target,
            time_left_ms: s.time_left_ms.max(0),
            total_ms: match s.phase {
                Phase::Bid => BID_MS,
                Phase::Extra => EXTRA_MS,
                Phase::Build => BUILD_MS,
                Phase::Result => RESULT_MS,
                Phase::Over => 1,
            },
            seats: s
                .seats
                .iter()
                .enumerate()
                .map(|(i, x)| SeatView {
                    id: x.id.clone(),
                    score: x.score,
                    bid: x.bid,
                    extra: x.extra,
                    passed: x.passed,
                    active: s.phase != Phase::Over && s.active(i),
                    safe: s.safe.iter().position(|&j| j == i).map(|p| p + 1),
                    out: results.iter().any(|r| r.player_id == x.id && r.rank == n),
                })
                .collect(),
            lowest: s.lowest().map(|(_, b)| b),
            builder: s.builder.map(|b| s.seats[b].id.clone()),
            bid: s.builder.and_then(|b| s.seats[b].bid),
            moves: s.moves_used,
            overtime: !s.overtime.is_empty(),
            last: s.last.clone(),
            max_bid: MAX_BID,
        }
    }

    fn is_over(s: &ToeState) -> bool {
        s.phase == Phase::Over
    }

    /// The order of reaching 7, then points; 1000 for the first down to 100 for the last.
    fn results(s: &ToeState) -> Vec<PlayerResult> {
        let keyed: Vec<(String, i64)> = s
            .seats
            .iter()
            .enumerate()
            .map(|(i, x)| {
                let key = match s.safe.iter().position(|&j| j == i) {
                    Some(p) => 1_000_000 - p as i64 * 10_000,
                    None => x.score,
                };
                (x.id.clone(), key)
            })
            .collect();
        let n = keyed.len().max(2) as i64;
        rank_by_score(&keyed)
            .into_iter()
            .map(|r| PlayerResult { points: 100 + 900 * (n - i64::from(r.rank)) / (n - 1), ..r })
            .collect()
    }

    fn to_move(s: &ToeState) -> Vec<String> {
        match s.phase {
            Phase::Bid | Phase::Extra => (0..s.seats.len())
                .filter(|&i| s.active(i) && !s.acted(i) && s.elapsed_ms >= s.seats[i].ready_ms)
                .map(|i| s.seats[i].id.clone())
                .collect(),
            Phase::Build => s.builder.map(|b| vec![s.seats[b].id.clone()]).unwrap_or_default(),
            _ => Vec::new(),
        }
    }

    /// Knows the minimum from the solver and bids it; about one bid in ten in the first window is
    /// one move too few. In the extra window it only undercuts when the minimum is lower. As the
    /// builder it follows the solver's plan, pads with single-block flips and submits.
    fn bot_move(s: &ToeState, player: &str, seed: u64) -> ToeMove {
        let mut rng = Rng::new(seed);
        let best = s.problem.best;
        match s.phase {
            Phase::Bid => {
                let moves = if best > 1 && rng.next_f64() < 0.1 { best - 1 } else { best };
                ToeMove::Bid { moves }
            }
            Phase::Extra => match s.lowest() {
                Some((_, low)) if best < low => ToeMove::Bid { moves: best },
                _ => ToeMove::Pass,
            },
            Phase::Build => {
                let bid = s.builder.and_then(|b| s.seats[b].bid).unwrap_or(0);
                let used = s.moves_used as usize;
                if s.moves_used >= bid || s.seat(player) != s.builder {
                    return ToeMove::Submit;
                }
                if let Some(sh) = s.problem.plan.get(used) {
                    return ToeMove::Move { from: sh.from, count: sh.count, to: sh.to, flip: sh.flip };
                }
                let from = s.stacks.iter().position(|st| !st.is_empty()).unwrap_or(0);
                ToeMove::Move { from, count: 1, to: from, flip: true }
            }
            _ => ToeMove::Pass,
        }
    }

    fn moments(s: &ToeState, player: &str) -> Vec<Moment> {
        s.moments.for_seat(player)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::testing::{bot_games_with, moment_stats};

    fn ids() -> Vec<String> {
        (1..=3).map(|i| format!("p{i}")).collect()
    }

    /// "4", "+3", "-3", "x3", "/3" → a block.
    fn b(label: &str) -> Block {
        let (op, n) = match label.chars().next().unwrap() {
            '+' => (Op::Add, &label[1..]),
            '-' => (Op::Sub, &label[1..]),
            'x' => (Op::Mul, &label[1..]),
            '/' => (Op::Div, &label[1..]),
            _ => (Op::Plain, label),
        };
        Block { op, n: n.parse().unwrap() }
    }

    fn st(labels: &[&str]) -> Vec<Block> {
        labels.iter().map(|l| b(l)).collect()
    }

    /// A table with these stacks and the problem "`floors` floors equal to `target`".
    fn table(stacks: [&[&str]; 3], floors: usize, target: i64) -> ToeState {
        let mut s = Rules::setup(&ids(), 1).unwrap();
        s.stacks = [st(stacks[0]), st(stacks[1]), st(stacks[2])];
        s.problem = Problem { floors, target, best: 1, plan: Vec::new() };
        s
    }

    fn mv(s: &mut ToeState, p: &str, from: usize, count: usize, to: usize, flip: bool) -> Result<(), String> {
        Rules::apply_move(s, p, ToeMove::Move { from, count, to, flip })
    }

    #[test]
    fn formulas_read_top_down_left_to_right() {
        // Bottom first: top 4, then +3 → 7, then ×2 → 14 (no precedence).
        assert_eq!(value(&st(&["x2", "+3", "4"])), Some(14));
        assert_eq!(value(&st(&["-1", "/3", "x2", "6"])), Some(3));
        // Uneven division is not allowed.
        assert_eq!(value(&st(&["/4", "6"])), None);
        // A plain number below the top makes the formula invalid.
        assert_eq!(value(&st(&["5", "+3", "4"])), None);
        assert_eq!(value(&st(&["7"])), Some(7));
        assert_eq!(value(&[]), None);
    }

    #[test]
    fn the_top_block_must_be_plain() {
        assert_eq!(value(&st(&["4", "+3"])), None);
        assert_eq!(value(&st(&["+3", "4"])), Some(7));
        assert!(!is_built(&[st(&["4", "+3", "+1"]), vec![], vec![]], 3, 8));
        assert!(is_built(&[vec![], st(&["+1", "+3", "4"]), vec![]], 3, 8));
    }

    #[test]
    fn moves_lift_groups_and_flips_reverse_them() {
        let mut l: Layout = [st(&["+1", "+2", "3"]), st(&["x2"]), vec![]];
        apply_shift(&mut l, Shift { from: 0, count: 2, to: 1, flip: false }).unwrap();
        assert_eq!(l, [st(&["+1"]), st(&["x2", "+2", "3"]), vec![]]);
        apply_shift(&mut l, Shift { from: 1, count: 2, to: 2, flip: true }).unwrap();
        assert_eq!(l, [st(&["+1"]), st(&["x2"]), st(&["3", "+2"])]);
        // Flipped back onto its own stack: one move.
        apply_shift(&mut l, Shift { from: 2, count: 2, to: 2, flip: true }).unwrap();
        assert_eq!(l[2], st(&["+2", "3"]));
        assert!(apply_shift(&mut l, Shift { from: 2, count: 1, to: 2, flip: false }).is_err());
        assert!(apply_shift(&mut l, Shift { from: 0, count: 2, to: 1, flip: false }).is_err());
        assert!(apply_shift(&mut l, Shift { from: 0, count: 0, to: 1, flip: false }).is_err());
        assert!(apply_shift(&mut l, Shift { from: 3, count: 1, to: 1, flip: false }).is_err());
    }

    #[test]
    fn bids_open_an_extra_window_for_lower_numbers() {
        let mut s = table([&["x2", "+3", "4"], &["+5", "+1"], &["4"]], 3, 10);
        assert!(Rules::apply_move(&mut s, "p1", ToeMove::Bid { moves: 0 }).is_err());
        Rules::apply_move(&mut s, "p1", ToeMove::Bid { moves: 3 }).unwrap();
        assert_eq!(s.phase, Phase::Extra);
        assert_eq!(s.time_left_ms, EXTRA_MS);
        assert!(Rules::apply_move(&mut s, "p1", ToeMove::Bid { moves: 1 }).is_err(), "one bid each");
        assert!(Rules::apply_move(&mut s, "p2", ToeMove::Bid { moves: 3 }).is_err(), "must be lower");
        Rules::apply_move(&mut s, "p2", ToeMove::Bid { moves: 2 }).unwrap();
        assert!(Rules::apply_move(&mut s, "p3", ToeMove::Bid { moves: 2 }).is_err());
        Rules::apply_move(&mut s, "p3", ToeMove::Pass).unwrap();
        // Everyone has acted: the lowest bidder builds.
        assert_eq!(s.phase, Phase::Build);
        assert_eq!(s.builder, Some(1));
        assert!(mv(&mut s, "p1", 2, 1, 1, false).is_err(), "only the builder moves");
        // Built in one move, then a single-block flip makes it exactly two: +2.
        mv(&mut s, "p2", 2, 1, 1, false).unwrap();
        mv(&mut s, "p2", 1, 1, 1, true).unwrap();
        assert!(mv(&mut s, "p2", 1, 1, 1, true).is_err(), "no moves left");
        Rules::apply_move(&mut s, "p2", ToeMove::Submit).unwrap();
        assert_eq!(s.seats[1].score, 2);
        assert_eq!(s.phase, Phase::Result);
        assert!(s.last.as_ref().unwrap().built);
        let m = Rules::moments(&s, "p3");
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].text, "Undercut to 2 moves and built it (+2)");
        assert_eq!(m[0].by, "p2");
        Rules::tick(&mut s, RESULT_MS as u64);
        assert_eq!(s.round, 2);
        assert_eq!(s.phase, Phase::Bid);
    }

    #[test]
    fn a_first_window_bid_scores_one_and_the_extra_window_times_out() {
        let mut s = table([&["x2", "+3", "4"], &["+5", "+1"], &["4"]], 3, 10);
        Rules::apply_move(&mut s, "p3", ToeMove::Bid { moves: 1 }).unwrap();
        Rules::tick(&mut s, EXTRA_MS as u64);
        assert_eq!(s.builder, Some(2));
        mv(&mut s, "p3", 2, 1, 1, false).unwrap();
        // Time runs out after the last move: the tower still counts.
        Rules::tick(&mut s, BUILD_MS as u64);
        assert_eq!(s.seats[2].score, 1);
        assert!(Rules::moments(&s, "p1").is_empty());
    }

    #[test]
    fn a_failure_costs_points_and_restores_the_blocks() {
        let mut s = table([&["x2", "+3", "4"], &["+5", "+1"], &["4"]], 3, 10);
        let start = s.stacks.clone();
        Rules::apply_move(&mut s, "p1", ToeMove::Bid { moves: 2 }).unwrap();
        Rules::apply_move(&mut s, "p2", ToeMove::Pass).unwrap();
        Rules::apply_move(&mut s, "p3", ToeMove::Pass).unwrap();
        // The right move, but one short of the bid: exactly two were promised.
        mv(&mut s, "p1", 2, 1, 1, false).unwrap();
        Rules::apply_move(&mut s, "p1", ToeMove::Submit).unwrap();
        assert_eq!(s.seats[0].score, -1);
        assert_eq!(s.stacks, start);
        // An extra-window failure costs 2.
        let mut s = table([&["x2", "+3", "4"], &["+5", "+1"], &["4"]], 3, 10);
        Rules::apply_move(&mut s, "p1", ToeMove::Bid { moves: 3 }).unwrap();
        Rules::apply_move(&mut s, "p2", ToeMove::Bid { moves: 1 }).unwrap();
        Rules::apply_move(&mut s, "p3", ToeMove::Pass).unwrap();
        mv(&mut s, "p2", 1, 1, 0, false).unwrap();
        Rules::tick(&mut s, BUILD_MS as u64);
        assert_eq!(s.seats[1].score, -2);
        assert_eq!(s.stacks, start);
        assert_eq!(Rules::moments(&s, "p1")[0].text, "Undercut to 1 move and fell short (-2)");
    }

    #[test]
    fn nobody_buzzing_voids_the_problem_and_keeps_the_blocks() {
        let mut s = Rules::setup(&ids(), 5).unwrap();
        let start = s.stacks.clone();
        Rules::tick(&mut s, BID_MS as u64);
        assert_eq!(s.phase, Phase::Result);
        assert!(s.last.as_ref().unwrap().builder.is_none());
        Rules::tick(&mut s, RESULT_MS as u64);
        assert_eq!((s.phase, s.round), (Phase::Bid, 2));
        assert_eq!(s.stacks, start);
        assert!(s.seats.iter().all(|x| x.score == 0));
    }

    #[test]
    fn reaching_seven_from_behind_is_a_moment_and_a_tie_for_lowest_plays_on() {
        let mut s = table([&["x2", "+3", "4"], &["+5", "+1"], &["4"]], 3, 10);
        s.seats[0].score = 6;
        s.seats[0].worst_gap = 4;
        s.seats[1].score = 3;
        s.seats[2].score = 3;
        Rules::apply_move(&mut s, "p1", ToeMove::Bid { moves: 1 }).unwrap();
        Rules::apply_move(&mut s, "p2", ToeMove::Pass).unwrap();
        Rules::apply_move(&mut s, "p3", ToeMove::Pass).unwrap();
        mv(&mut s, "p1", 2, 1, 1, false).unwrap();
        Rules::apply_move(&mut s, "p1", ToeMove::Submit).unwrap();
        assert_eq!(s.safe, vec![0]);
        assert_eq!(Rules::moments(&s, "p2")[0].text, "Reached 7 after trailing by 4");
        Rules::tick(&mut s, RESULT_MS as u64);
        // p2 and p3 are tied for lowest: overtime between them, p1 sits out.
        assert_eq!(s.overtime, vec![1, 2]);
        assert!(!Rules::is_over(&s));
        assert!(Rules::apply_move(&mut s, "p1", ToeMove::Bid { moves: 3 }).is_err());
        s.seats[1].score = 6;
        let best = s.problem.best;
        Rules::apply_move(&mut s, "p2", ToeMove::Bid { moves: best }).unwrap();
        Rules::apply_move(&mut s, "p3", ToeMove::Pass).unwrap();
        while s.phase == Phase::Build {
            let m = Rules::bot_move(&s, "p2", 1);
            Rules::apply_move(&mut s, "p2", m).unwrap();
        }
        assert_eq!(s.seats[1].score, 7);
        Rules::tick(&mut s, RESULT_MS as u64);
        assert!(Rules::is_over(&s));
        let r = Rules::results(&s);
        assert_eq!(r.iter().map(|x| (x.rank, x.points)).collect::<Vec<_>>(), [(1, 1000), (2, 550), (3, 100)]);
        assert!(Rules::view_for(&s, "p1").seats[2].out);
    }

    #[test]
    fn the_first_to_seven_ends_the_game_when_the_lowest_is_clear() {
        let mut s = table([&["x2", "+3", "4"], &["+5", "+1"], &["4"]], 3, 10);
        s.seats[2].score = 6;
        s.seats[0].score = 2;
        Rules::apply_move(&mut s, "p3", ToeMove::Bid { moves: 1 }).unwrap();
        Rules::tick(&mut s, EXTRA_MS as u64);
        mv(&mut s, "p3", 2, 1, 1, false).unwrap();
        Rules::apply_move(&mut s, "p3", ToeMove::Submit).unwrap();
        Rules::tick(&mut s, RESULT_MS as u64);
        assert!(Rules::is_over(&s));
        let r = Rules::results(&s);
        assert_eq!((r[2].rank, r[0].rank, r[1].rank), (1, 2, 3));
    }

    /// The fewest moves that build the problem, by a plain breadth-first search over whole layouts.
    fn brute_minimum(start: &Layout, floors: usize, target: i64, limit: usize) -> Option<usize> {
        let mut level = vec![start.clone()];
        for depth in 0..=limit {
            if level.iter().any(|l| is_built(l, floors, target)) {
                return Some(depth);
            }
            level = level.iter().flat_map(|l| shifts(l).into_iter().map(move |m| after(l, m))).collect();
        }
        None
    }

    #[test]
    fn generated_problems_are_solvable_in_their_exact_minimum() {
        let mut depths = [0; 4];
        for seed in 1..=40 {
            let s = Rules::setup(&ids(), seed).unwrap();
            let p = &s.problem;
            assert!((1..=3).contains(&p.best) && p.plan.len() == p.best as usize);
            assert!((MIN_FLOORS..=MAX_FLOORS).contains(&p.floors) && (1..=MAX_TARGET).contains(&p.target));
            assert_eq!(s.stacks.iter().map(Vec::len).sum::<usize>(), 15);
            let mut l = s.stacks.clone();
            for &m in &p.plan {
                apply_shift(&mut l, m).unwrap();
            }
            assert!(is_built(&l, p.floors, p.target), "seed {seed}: the plan builds it");
            // Not reachable in fewer moves (checked up to 2 moves).
            assert_eq!(brute_minimum(&s.stacks, p.floors, p.target, (p.best as usize - 1).min(2)), None, "seed {seed}: fewer moves");
            depths[p.best as usize] += 1;
        }
        assert!(depths[1] > 0 && depths[2] > 0 && depths[3] > 0, "a mix of depths: {depths:?}");
    }

    #[test]
    fn bots_bid_the_minimum_and_build_it() {
        let mut wins = 0;
        for seed in 1..=30 {
            let mut s = Rules::setup(&ids(), seed).unwrap();
            let m = Rules::bot_move(&s, "p2", seed);
            let ToeMove::Bid { moves } = m else { panic!("a bid") };
            assert!(moves == s.problem.best || moves + 1 == s.problem.best);
            Rules::apply_move(&mut s, "p2", ToeMove::Bid { moves }).unwrap();
            for p in ["p1", "p3"] {
                let m = Rules::bot_move(&s, p, 1);
                Rules::apply_move(&mut s, p, m).unwrap();
            }
            assert_eq!(s.phase, Phase::Build, "the others pass");
            while s.phase == Phase::Build {
                let m = Rules::bot_move(&s, "p2", 3);
                Rules::apply_move(&mut s, "p2", m).unwrap();
            }
            wins += i32::from(s.seats[1].score == 1);
            assert_eq!(s.seats[1].score == 1, moves == s.problem.best);
        }
        assert!(wins >= 20);
    }

    #[test]
    fn thousand_bot_games() {
        bot_games_with::<Rules>(1000, 3, 20_000);
    }

    #[test]
    fn replay_moments_stay_rare() {
        let stats = moment_stats::<Rules>(300, 3, 20_000);
        // At most one comeback per game, and undercuts only when someone misjudges.
        assert!(stats.most <= 2, "too many in one game: {stats:?}");
        assert!(stats.with_any * 4 >= stats.games, "too rare: {stats:?}");
        assert!(stats.total <= stats.games as usize, "too common: {stats:?}");
    }
}
