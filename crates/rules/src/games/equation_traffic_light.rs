//! Equation Traffic Light (final duel, 2 players). Rules page: docs/games/equation-traffic-light.md
//!
//! Both players secretly build a true 9-cell equation, then guess the other's
//! one cell by cell: green right place, yellow elsewhere in it, red not in it
//! (or used more often than it appears). All nine green wins.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::game::{Game, GameInfo, Moment, Moments, PlayerResult, rank_by_score};
use crate::rng::Rng;

pub const LEN: usize = 9;
pub const SECRET_MS: i64 = 300_000;
pub const TURN_MS: i64 = 300_000;
pub const MAX_TURNS: usize = 12;

/// The cells' symbols; a code holds their indexes. `-` is minus.
pub const SYMBOLS: [char; 16] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '+', '-', '×', '÷', '=', '^'];
const PLUS: u8 = 10;
const MINUS: u8 = 11;
const TIMES: u8 = 12;
const DIV: u8 = 13;
const EQ: u8 = 14;
const POW: u8 = 15;
const DIGITS: u16 = 0x03ff;
const ALL: u16 = 0xffff;

pub type Code = [u8; LEN];

fn is_digit(c: u8) -> bool {
    c < 10
}

/// Why a line of cells is not a true equation (the page shows the same reasons).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    NoEquals,
    Adjacent,
    Edge,
    LeadingZero,
    DivZero,
    NotWhole,
    ZeroPowZero,
    TooBig,
    NotEqual,
}

impl Why {
    pub fn text(self) -> &'static str {
        match self {
            Why::NoEquals => "Use at least one =",
            Why::Adjacent => "Two signs next to each other",
            Why::Edge => "A side begins or ends with a sign",
            Why::LeadingZero => "A number starts with 0",
            Why::DivZero => "Division by zero",
            Why::NotWhole => "A step is not a whole number",
            Why::ZeroPowZero => "0^0 is not allowed",
            Why::TooBig => "A number is too big",
            Why::NotEqual => "Not true: the sides differ",
        }
    }
}

/// One side (no `=`): ^ first (right to left), then × ÷, then + −, left to right.
/// The syntax is checked by `check`; this only computes.
fn eval_part(cells: &[u8]) -> Result<i64, Why> {
    // At most 5 numbers in 9 cells; fixed arrays keep the bot's search free of allocations.
    let mut nums = [0i64; LEN];
    let mut ops = [0u8; LEN];
    let mut len = 1;
    for &c in cells {
        if is_digit(c) {
            nums[len - 1] = nums[len - 1] * 10 + i64::from(c);
        } else {
            ops[len - 1] = c;
            len += 1;
        }
    }
    // Folds ops[i] into nums[i], dropping nums[i + 1] and ops[i].
    let fold = |nums: &mut [i64; LEN], ops: &mut [u8; LEN], len: &mut usize, i: usize, v: i64| {
        nums[i] = v;
        nums.copy_within(i + 2..*len, i + 1);
        ops.copy_within(i + 1..*len - 1, i);
        *len -= 1;
    };
    // Powers, right to left within each chain.
    let mut i = len - 1;
    while i > 0 {
        i -= 1;
        if ops[i] == POW {
            let (base, exp) = (nums[i], nums[i + 1]);
            let v = if base == 0 && exp == 0 {
                return Err(Why::ZeroPowZero);
            } else if base <= 1 || exp == 0 {
                if exp == 0 { 1 } else { base }
            } else {
                u32::try_from(exp).ok().and_then(|e| base.checked_pow(e)).ok_or(Why::TooBig)?
            };
            fold(&mut nums, &mut ops, &mut len, i, v);
        }
    }
    // × ÷, left to right.
    let mut i = 0;
    while i + 1 < len {
        if ops[i] == TIMES || ops[i] == DIV {
            let (a, b) = (nums[i], nums[i + 1]);
            let v = if ops[i] == TIMES {
                a.checked_mul(b).ok_or(Why::TooBig)?
            } else if b == 0 {
                return Err(Why::DivZero);
            } else if a % b != 0 {
                return Err(Why::NotWhole);
            } else {
                a / b
            };
            fold(&mut nums, &mut ops, &mut len, i, v);
        } else {
            i += 1;
        }
    }
    let mut v = nums[0];
    for i in 1..len {
        v = if ops[i - 1] == PLUS { v.checked_add(nums[i]) } else { v.checked_sub(nums[i]) }.ok_or(Why::TooBig)?;
    }
    Ok(v)
}

/// Ok with the value of every side when the cells are a true equation.
pub fn check(code: &Code) -> Result<i64, Why> {
    if !is_digit(code[0]) || !is_digit(code[LEN - 1]) {
        return Err(Why::Edge);
    }
    for i in 1..LEN {
        if !is_digit(code[i]) && !is_digit(code[i - 1]) {
            return Err(Why::Adjacent);
        }
        // A 0 that starts a number may not be followed by another digit.
        if is_digit(code[i]) && code[i - 1] == 0 && (i == 1 || !is_digit(code[i - 2])) {
            return Err(Why::LeadingZero);
        }
    }
    if !code.contains(&EQ) {
        return Err(Why::NoEquals);
    }
    let mut value = None;
    for part in code.split(|&c| c == EQ) {
        let v = eval_part(part)?;
        if value.is_some_and(|x| x != v) {
            return Err(Why::NotEqual);
        }
        value = Some(v);
    }
    Ok(value.unwrap_or(0))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Colour {
    Red,
    Yellow,
    Green,
}

/// Mastermind counting: greens first, then each other cell is yellow while the
/// secret has unmatched copies of its symbol left, else red.
pub fn colours(secret: &Code, guess: &Code) -> [Colour; LEN] {
    let mut out = [Colour::Red; LEN];
    let mut left = [0u8; 16];
    for i in 0..LEN {
        if secret[i] == guess[i] {
            out[i] = Colour::Green;
        } else {
            left[secret[i] as usize] += 1;
        }
    }
    for i in 0..LEN {
        if out[i] != Colour::Green && left[guess[i] as usize] > 0 {
            left[guess[i] as usize] -= 1;
            out[i] = Colour::Yellow;
        }
    }
    out
}

/// The colours as one number, for the bot's buckets.
fn pattern(secret: &Code, guess: &Code) -> usize {
    colours(secret, guess).iter().rev().fold(0, |acc, c| acc * 3 + *c as usize)
}

fn to_code(cells: &[char; LEN]) -> Result<Code, String> {
    let mut code = [0u8; LEN];
    for (c, ch) in code.iter_mut().zip(cells) {
        *c = SYMBOLS.iter().position(|s| s == ch).ok_or_else(|| format!("Unknown symbol {ch}"))? as u8;
    }
    Ok(code)
}

fn to_cells(code: &Code) -> [char; LEN] {
    code.map(|c| SYMBOLS[c as usize])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Secret,
    Guess,
    Over,
}

/// Why the last game was replayed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Replay {
    /// Both solved on the same turn.
    BothSolved,
    /// Nobody solved in the turn limit.
    TurnLimit,
}

#[derive(Clone, Debug)]
struct Guess {
    turn: usize,
    /// None: no guess in time, no colours.
    code: Option<Code>,
    colours: Option<[Colour; LEN]>,
}

#[derive(Clone, Debug)]
pub struct State {
    players: [String; 2],
    phase: Phase,
    /// 1 for the first game, 2+ for rematches.
    game: usize,
    turn: usize,
    time_left_ms: i64,
    secrets: [Option<Code>; 2],
    /// Each seat's guesses at the other's secret.
    guesses: [Vec<Guess>; 2],
    pending: [Option<Code>; 2],
    replay: Option<Replay>,
    winner: Option<usize>,
    /// The near miss moment fires once per seat.
    near_miss: [bool; 2],
    rng: Rng,
    /// Replay moments: a win by turn 3, and a guess with all cells green but one.
    pub moments: Moments,
}

impl State {
    fn seat(&self, player: &str) -> Option<usize> {
        self.players.iter().position(|p| p == player)
    }

    fn start_game(&mut self) {
        self.phase = Phase::Secret;
        self.turn = 1;
        self.time_left_ms = SECRET_MS;
        self.secrets = [None, None];
        self.guesses = [Vec::new(), Vec::new()];
        self.pending = [None, None];
    }

    fn start_guessing(&mut self) {
        self.phase = Phase::Guess;
        self.time_left_ms = TURN_MS;
    }

    /// Both have guessed or the time is up: colours for both, then a win, a replay or the next turn.
    fn resolve_turn(&mut self) {
        let mut solved = [false, false];
        for (i, done) in solved.iter_mut().enumerate() {
            let code = self.pending[i].take();
            let secret = self.secrets[1 - i].unwrap_or([0; LEN]);
            let colours = code.map(|g| colours(&secret, &g));
            if let Some(c) = colours {
                let greens = c.iter().filter(|&&x| x == Colour::Green).count();
                *done = greens == LEN;
                // Replay moment (only colours are told, never a symbol of the secret).
                if greens == LEN - 1 && !self.near_miss[i] {
                    self.near_miss[i] = true;
                    self.moments.push(&self.players[i].clone(), "All green but one cell");
                }
            }
            self.guesses[i].push(Guess { turn: self.turn, code, colours });
        }
        // Replay moment: the winning solve came by turn 3.
        if solved[0] != solved[1] && self.turn <= 3 {
            let w = usize::from(solved[1]);
            self.moments.push(&self.players[w].clone(), format!("Equation cracked on turn {}", self.turn));
        }
        match solved {
            [true, false] | [false, true] => {
                self.winner = Some(usize::from(solved[1]));
                self.phase = Phase::Over;
                self.time_left_ms = 0;
            }
            [true, true] => {
                self.replay = Some(Replay::BothSolved);
                self.game += 1;
                self.start_game();
            }
            _ if self.turn >= MAX_TURNS => {
                self.replay = Some(Replay::TurnLimit);
                self.game += 1;
                self.start_game();
            }
            _ => {
                self.turn += 1;
                self.time_left_ms = TURN_MS;
            }
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Move {
    Secret { cells: [char; LEN] },
    Guess { cells: [char; LEN] },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GuessView {
    pub turn: usize,
    pub cells: Option<[char; LEN]>,
    pub colours: Option<[Colour; LEN]>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub phase: Phase,
    pub game: usize,
    pub turn: usize,
    pub turns: usize,
    pub time_left_ms: i64,
    pub phase_ms: i64,
    pub opponent: String,
    /// Your own secret, once handed in.
    pub secret: Option<[char; LEN]>,
    pub they_have_secret: bool,
    /// Your guess this turn, waiting for the other.
    pub pending: Option<[char; LEN]>,
    pub they_guessed: bool,
    /// Your guesses at their secret.
    pub mine: Vec<GuessView>,
    /// Their guesses at your secret.
    pub theirs: Vec<GuessView>,
    pub replay: Option<Replay>,
    pub winner: Option<String>,
    /// Their secret, only after the game.
    pub their_secret: Option<[char; LEN]>,
    pub over: bool,
}

fn guess_views(list: &[Guess]) -> Vec<GuessView> {
    list.iter().map(|g| GuessView { turn: g.turn, cells: g.code.as_ref().map(to_cells), colours: g.colours }).collect()
}

pub struct EquationTrafficLight;

impl Game for EquationTrafficLight {
    type State = State;
    type Move = Move;
    type View = View;

    fn info() -> GameInfo {
        GameInfo {
            id: "equation-traffic-light",
            kind: "final-duel",
            difficulty: "hard",
            tags: &["logic-puzzles", "bluff-deduction"],
            min_players: 2,
            max_players: 2,
            name: "Equation Traffic Light",
            short: "Hide a true 9-cell equation and find your opponent's: green, yellow and red cells guide every guess.",
        }
    }

    fn setup(players: &[String], seed: u64) -> Result<State, String> {
        let [a, b] = players else { return Err("Equation Traffic Light is for 2 players".into()) };
        let mut s = State {
            players: [a.clone(), b.clone()],
            phase: Phase::Secret,
            game: 1,
            turn: 1,
            time_left_ms: SECRET_MS,
            secrets: [None, None],
            guesses: [Vec::new(), Vec::new()],
            pending: [None, None],
            replay: None,
            winner: None,
            near_miss: [false, false],
            rng: Rng::new(seed),
            moments: Moments::default(),
        };
        s.start_game();
        Ok(s)
    }

    fn apply_move(s: &mut State, player: &str, mv: Move) -> Result<(), String> {
        let i = s.seat(player).ok_or("Not in this game")?;
        match (mv, s.phase) {
            (Move::Secret { cells }, Phase::Secret) => {
                if s.secrets[i].is_some() {
                    return Err("You have already handed in your equation".into());
                }
                let code = to_code(&cells)?;
                check(&code).map_err(|w| w.text().to_string())?;
                s.secrets[i] = Some(code);
                if s.secrets.iter().all(Option::is_some) {
                    s.start_guessing();
                }
            }
            (Move::Guess { cells }, Phase::Guess) => {
                if s.pending[i].is_some() {
                    return Err("You have already guessed this turn".into());
                }
                s.pending[i] = Some(to_code(&cells)?);
                if s.pending.iter().all(Option::is_some) {
                    s.resolve_turn();
                }
            }
            (_, Phase::Over) => return Err("Game is over".into()),
            _ => return Err("Not now".into()),
        }
        Ok(())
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
            Phase::Secret => {
                // Ours: a seat with no equation in time gets a random true one.
                for i in 0..2 {
                    if s.secrets[i].is_none() {
                        s.secrets[i] = Some(random_equation(&mut s.rng));
                    }
                }
                s.start_guessing();
            }
            Phase::Guess => s.resolve_turn(),
            Phase::Over => {}
        }
    }

    fn view_for(s: &State, player: &str) -> View {
        let i = s.seat(player).unwrap_or(0);
        let o = 1 - i;
        let over = s.phase == Phase::Over;
        View {
            phase: s.phase,
            game: s.game,
            turn: s.turn,
            turns: MAX_TURNS,
            time_left_ms: s.time_left_ms.max(0),
            phase_ms: if s.phase == Phase::Secret { SECRET_MS } else { TURN_MS },
            opponent: s.players[o].clone(),
            secret: s.secrets[i].as_ref().map(to_cells),
            they_have_secret: s.secrets[o].is_some(),
            pending: s.pending[i].as_ref().map(to_cells),
            they_guessed: s.pending[o].is_some(),
            mine: guess_views(&s.guesses[i]),
            theirs: guess_views(&s.guesses[o]),
            replay: s.replay,
            winner: s.winner.map(|w| s.players[w].clone()),
            their_secret: if over { s.secrets[o].as_ref().map(to_cells) } else { None },
            over,
        }
    }

    fn is_over(s: &State) -> bool {
        s.phase == Phase::Over
    }

    fn results(s: &State) -> Vec<PlayerResult> {
        let scores: Vec<(String, i64)> = (0..2).map(|i| (s.players[i].clone(), i64::from(s.winner == Some(i)))).collect();
        rank_by_score(&scores)
    }

    fn to_move(s: &State) -> Vec<String> {
        let waiting: [bool; 2] = match s.phase {
            Phase::Secret => [s.secrets[0].is_none(), s.secrets[1].is_none()],
            Phase::Guess => [s.pending[0].is_none(), s.pending[1].is_none()],
            Phase::Over => [false, false],
        };
        (0..2).filter(|&i| waiting[i]).map(|i| s.players[i].clone()).collect()
    }

    fn bot_move(s: &State, player: &str, seed: u64) -> Move {
        let mut rng = Rng::new(seed);
        let i = s.seat(player).unwrap_or(0);
        if s.phase == Phase::Secret {
            return Move::Secret { cells: to_cells(&random_equation(&mut rng)) };
        }
        let history: Vec<(Code, [Colour; LEN])> =
            s.guesses[i].iter().filter_map(|g| Some((g.code?, g.colours?))).collect();
        Move::Guess { cells: to_cells(&bot_guess(&history, &mut rng)) }
    }

    fn moments(s: &State, player: &str) -> Vec<Moment> {
        s.moments.for_seat(player)
    }
}

pub type Rules = EquationTrafficLight;

// ---------------------------------------------------------------------------
// The bot.
//
// The true 9-cell equations are far too many to list in a browser, so the bot
// never holds them all. It turns the colours so far into limits per cell and
// per symbol count. Once those limits leave few lines, it walks every line that
// fits them (with a node budget); before that it samples true equations that
// fit: it fills one side at random and writes the other side as the number it
// must equal. From at most `POOL` candidates it guesses the one that splits them
// into the most even colour groups.

/// The wide first guess: nine different symbols.
pub const FIRST_GUESS: Code = [0, TIMES, PLUS, MINUS, DIV, 1, 2, POW, 3];
const POOL: usize = 40;
/// The full walk runs once the cells allow at most this many lines (before syntax, counts and truth).
const WALK_LINES: f64 = 150_000.0;
const WALK_BUDGET: usize = 300_000;
const SAMPLE_TRIES: usize = 2_500;

/// What the colours so far allow: symbols per cell and how often each symbol may appear.
#[derive(Clone)]
struct Know {
    allowed: [u16; LEN],
    min: [u8; 16],
    max: [u8; 16],
}

impl Know {
    fn new(history: &[(Code, [Colour; LEN])]) -> Know {
        let mut k = Know { allowed: [ALL; LEN], min: [0; 16], max: [LEN as u8; 16] };
        k.allowed[0] = DIGITS;
        k.allowed[LEN - 1] = DIGITS;
        k.min[EQ as usize] = 1;
        for (code, cols) in history {
            let mut seen = [0u8; 16];
            let mut red = [false; 16];
            for i in 0..LEN {
                let s = code[i] as usize;
                match cols[i] {
                    Colour::Green => {
                        k.allowed[i] = 1 << s;
                        seen[s] += 1;
                    }
                    Colour::Yellow => {
                        k.allowed[i] &= !(1 << s);
                        seen[s] += 1;
                    }
                    Colour::Red => {
                        k.allowed[i] &= !(1 << s);
                        red[s] = true;
                    }
                }
            }
            for s in 0..16 {
                k.min[s] = k.min[s].max(seen[s]);
                if red[s] {
                    k.max[s] = k.max[s].min(seen[s]);
                }
            }
        }
        // A symbol with no copies left is allowed nowhere.
        for s in 0..16 {
            if k.max[s] == 0 {
                for a in &mut k.allowed {
                    *a &= !(1 << s);
                }
            }
        }
        k
    }

    /// How many lines the cells allow, before syntax, counts and truth.
    fn lines(&self) -> f64 {
        self.allowed.iter().map(|a| f64::from(a.count_ones())).product()
    }
}

fn fits(code: &Code, history: &[(Code, [Colour; LEN])]) -> bool {
    history.iter().all(|(g, c)| colours(code, g) == *c)
}

/// A random symbol from a non-empty mask.
fn pick_bit(mask: u16, rng: &mut Rng) -> u8 {
    let mut k = rng.index(mask.count_ones() as usize);
    let mut m = mask;
    loop {
        let s = m.trailing_zeros() as u8;
        if k == 0 {
            return s;
        }
        k -= 1;
        m &= m - 1;
    }
}

/// Every line that fits the limits, depth first; stops after `WALK_BUDGET` nodes.
struct Walk<'a> {
    k: &'a Know,
    history: &'a [(Code, [Colour; LEN])],
    cells: Code,
    counts: [u8; 16],
    nodes: usize,
    out: Vec<Code>,
}

impl Walk<'_> {
    /// False when it ran out of budget. `need`: copies the counts still ask for.
    fn go(&mut self, pos: usize, need: usize) -> bool {
        if pos == LEN {
            if check(&self.cells).is_ok() && fits(&self.cells, self.history) {
                self.out.push(self.cells);
            }
            return true;
        }
        let mut mask = self.k.allowed[pos];
        while mask != 0 {
            let s = mask.trailing_zeros() as u8;
            mask &= mask - 1;
            self.nodes += 1;
            if self.nodes > WALK_BUDGET {
                return false;
            }
            let su = s as usize;
            if self.counts[su] >= self.k.max[su] {
                continue;
            }
            if pos > 0 {
                let prev = self.cells[pos - 1];
                if !is_digit(s) && (pos == LEN - 1 || !is_digit(prev)) {
                    continue;
                }
                if is_digit(s) && prev == 0 && (pos == 1 || !is_digit(self.cells[pos - 2])) {
                    continue;
                }
            }
            let need_after = if self.counts[su] < self.k.min[su] { need - 1 } else { need };
            if need_after > LEN - pos - 1 {
                continue;
            }
            self.cells[pos] = s;
            self.counts[su] += 1;
            let done = self.go(pos + 1, need_after);
            self.counts[su] -= 1;
            if !done {
                return false;
            }
        }
        true
    }
}

/// A random expression without `=` in `cells[a..b]`, within the allowed symbols.
fn random_side(k: &Know, cells: &mut Code, a: usize, b: usize, rng: &mut Rng) -> bool {
    let mut counts = [0u8; 16];
    for &c in &cells[..a] {
        counts[c as usize] += 1;
    }
    let mut num_len = 0;
    for p in a..b {
        let last = p + 1 == b;
        let lone_zero = num_len == 1 && cells[p - 1] == 0;
        let digits = k.allowed[p] & DIGITS;
        let ops = if num_len == 0 || last { 0 } else { k.allowed[p] & !DIGITS & !(1 << EQ) };
        let use_op = ops != 0 && (lone_zero || digits == 0 || rng.next_f64() < 0.4);
        let mut mask = if use_op {
            ops
        } else if lone_zero {
            0
        } else {
            digits
        };
        // A 0 starting a longer number forces a sign next: mostly avoid it.
        if !use_op && num_len == 0 && !last && mask & !1 != 0 && rng.next_f64() < 0.85 {
            mask &= !1;
        }
        if mask == 0 {
            return false;
        }
        // Lean towards symbols the colours say are still missing.
        let want: u16 = (0..16).filter(|&s| counts[s] < k.min[s]).fold(0, |m, s| m | (1 << s));
        if mask & want != 0 && rng.next_f64() < 0.5 {
            mask &= want;
        }
        let s = pick_bit(mask, rng);
        cells[p] = s;
        counts[s as usize] += 1;
        num_len = if is_digit(s) { num_len + 1 } else { 0 };
    }
    true
}

/// Writes `v` as a plain number in `cells[a..b]` if it fits there exactly.
fn write_number(k: &Know, cells: &mut Code, a: usize, b: usize, v: i64) -> bool {
    let text = v.to_string();
    if v < 0 || text.len() != b - a {
        return false;
    }
    for (p, ch) in (a..b).zip(text.bytes()) {
        let d = ch - b'0';
        if k.allowed[p] & (1 << d) == 0 {
            return false;
        }
        cells[p] = d;
    }
    true
}

/// A way to place the `=` signs: their cells, the sides between them, and how often to pick it.
struct Shape {
    eqs: Vec<usize>,
    sides: Vec<(usize, usize)>,
    weight: u32,
}

/// The ways to place the `=` signs that the limits allow. One `=` is the most common.
fn shapes(k: &Know) -> Vec<Shape> {
    let mut out = Vec::new();
    for mask in 1u16..(1 << (LEN - 2)) {
        let eqs: Vec<usize> = (0..LEN - 2).filter(|b| mask & (1 << b) != 0).map(|b| b + 1).collect();
        let n = eqs.len();
        if eqs.windows(2).any(|w| w[1] == w[0] + 1) || n < k.min[EQ as usize] as usize || n > k.max[EQ as usize] as usize {
            continue;
        }
        let ok = (1..LEN - 1).all(|p| {
            let here = k.allowed[p];
            if eqs.contains(&p) { here & (1 << EQ) != 0 } else { here & !(1 << EQ) != 0 }
        });
        if ok {
            let mut sides = Vec::new();
            let mut a = 0;
            for &e in &eqs {
                sides.push((a, e));
                a = e + 1;
            }
            sides.push((a, LEN));
            out.push(Shape { eqs, sides, weight: if n == 1 { 12 } else if n == 2 { 3 } else { 1 } });
        }
    }
    out
}

/// Random true equations that fit the limits and the colours, added to `out` up to `cap`.
fn sample(k: &Know, history: &[(Code, [Colour; LEN])], rng: &mut Rng, tries: usize, cap: usize, out: &mut Vec<Code>) {
    let shapes = shapes(k);
    let total: u32 = shapes.iter().map(|s| s.weight).sum();
    if total == 0 {
        return;
    }
    let mut seen: HashSet<Code> = out.iter().copied().collect();
    for _ in 0..tries {
        if out.len() >= cap {
            return;
        }
        let mut r = rng.int(0, i64::from(total) - 1) as u32;
        let shape = shapes
            .iter()
            .find(|s| {
                let hit = r < s.weight;
                r = r.saturating_sub(s.weight);
                hit
            })
            .unwrap_or(&shapes[0]);
        let mut cells = [0u8; LEN];
        for &e in &shape.eqs {
            cells[e] = EQ;
        }
        let free = rng.index(shape.sides.len());
        let (a, b) = shape.sides[free];
        if !random_side(k, &mut cells, a, b, rng) {
            continue;
        }
        let Ok(v) = eval_part(&cells[a..b]) else { continue };
        let ok = shape.sides.iter().enumerate().all(|(j, &(a, b))| {
            j == free || (rng.next_f64() < 0.75 && write_number(k, &mut cells, a, b, v)) || random_side(k, &mut cells, a, b, rng)
        });
        if ok && check(&cells).is_ok() && fits(&cells, history) && seen.insert(cells) {
            out.push(cells);
        }
    }
}

/// A random true equation (the bot's secret, or a seat's that ran out of time); one with an
/// arithmetic sign when it finds one, since lines like 1234=1234 are a tiny share of them all.
pub fn random_equation(rng: &mut Rng) -> Code {
    let mut out = Vec::new();
    sample(&Know::new(&[]), &[], rng, 20_000, 6, &mut out);
    // 12×3+4=40
    let fallback = [1, 2, TIMES, 3, PLUS, 4, EQ, 4, 0];
    out.iter().find(|c| c.iter().any(|&x| !is_digit(x) && x != EQ)).or(out.first()).copied().unwrap_or(fallback)
}

/// True equations that fit the colours: all of them once few are left, else a sample; at most `POOL`.
fn candidates(history: &[(Code, [Colour; LEN])], rng: &mut Rng) -> Vec<Code> {
    let k = Know::new(history);
    let mut found = Vec::new();
    let mut complete = false;
    if k.lines() <= WALK_LINES {
        let mut walk = Walk { k: &k, history, cells: [0; LEN], counts: [0; 16], nodes: 0, out: Vec::new() };
        let need = k.min.iter().map(|&m| m as usize).sum();
        complete = walk.go(0, need);
        found = walk.out;
    }
    if !complete {
        sample(&k, history, rng, SAMPLE_TRIES, POOL, &mut found);
    }
    rng.shuffle(&mut found);
    found.truncate(POOL);
    found
}

fn bot_guess(history: &[(Code, [Colour; LEN])], rng: &mut Rng) -> Code {
    if history.is_empty() {
        return FIRST_GUESS;
    }
    let pool = candidates(history, rng);
    if pool.is_empty() {
        // Nothing found: keep the greens and fill the rest with symbols still allowed there.
        let k = Know::new(history);
        return std::array::from_fn(|p| if k.allowed[p] == 0 { 0 } else { pick_bit(k.allowed[p], rng) });
    }
    let mut buckets = vec![0u32; 3usize.pow(LEN as u32)];
    let mut best = (u64::MAX, pool[0]);
    for g in &pool {
        let mut score = 0u64;
        for c in &pool {
            let p = pattern(c, g);
            score += 2 * u64::from(buckets[p]) + 1;
            buckets[p] += 1;
        }
        for c in &pool {
            buckets[pattern(c, g)] = 0;
        }
        if score < best.0 {
            best = (score, *g);
        }
    }
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::testing::{bot_games_with, moment_stats};

    fn code(text: &str) -> Code {
        let chars: Vec<char> = text.chars().collect();
        to_code(&chars.try_into().expect("9 cells")).expect("symbols")
    }

    fn cells(text: &str) -> [char; LEN] {
        let chars: Vec<char> = text.chars().collect();
        chars.try_into().expect("9 cells")
    }

    fn new() -> State {
        EquationTrafficLight::setup(&["a".into(), "b".into()], 5).unwrap()
    }

    fn colour_text(c: &[Colour; LEN]) -> String {
        c.iter()
            .map(|x| match x {
                Colour::Green => 'G',
                Colour::Yellow => 'Y',
                Colour::Red => 'R',
            })
            .collect()
    }

    #[test]
    fn evaluation_follows_the_order_of_operations() {
        assert_eq!(check(&code("12×3+4=40")), Ok(40));
        assert_eq!(check(&code("2+3×4=2×7")), Ok(14));
        assert_eq!(check(&code("2^3^2=512")), Ok(512));
        assert_eq!(check(&code("2×3^2=6+9")), Err(Why::NotEqual));
        assert_eq!(check(&code("2×3^2=9+9")), Ok(18));
        assert_eq!(check(&code("1-5=2-6=0")), Err(Why::NotEqual));
        assert_eq!(check(&code("1-5=20-24")), Ok(-4));
        assert_eq!(check(&code("1=1=1=1=1")), Ok(1));
        assert_eq!(check(&code("8÷4÷2=1+0")), Ok(1));
        assert_eq!(check(&code("7÷2×2=7+0")), Err(Why::NotWhole));
        assert_eq!(check(&code("5÷0=5-0+0")), Err(Why::DivZero));
        assert_eq!(check(&code("0^0=1+0+0")), Err(Why::ZeroPowZero));
        assert_eq!(check(&code("1234=1234")), Ok(1234));
        assert_eq!(check(&code("1234+5678")), Err(Why::NoEquals));
        assert_eq!(check(&code("12+-3=9+0")), Err(Why::Adjacent));
        assert_eq!(check(&code("=12=12=12")), Err(Why::Edge));
        assert_eq!(check(&code("07+1=8+00")), Err(Why::LeadingZero));
        assert_eq!(check(&code("0+7+1=8+0")), Ok(8));
        assert_eq!(check(&code("9^99=9^99")), Err(Why::TooBig));
        assert_eq!(check(&code("1^99=10-9")), Ok(1));
    }

    #[test]
    fn colours_count_repeated_symbols_like_mastermind() {
        let secret = code("12×3+4=40");
        assert_eq!(colour_text(&colours(&secret, &secret)), "GGGGGGGGG");
        // Two 4s in the secret: the green one is matched first, one yellow left.
        // Both 4s green: the other 4s are red.
        assert_eq!(colour_text(&colours(&secret, &code("4444=4444"))), "RRRRYGRGR");
        // Nine 1s against one 1: one green, the rest red.
        assert_eq!(colour_text(&colours(&secret, &code("111111111"))), "GRRRRRRRR");
        assert_eq!(colour_text(&colours(&secret, &FIRST_GUESS)), "YYYRRYYRY");
        // One unmatched 1 left after the green: the first extra 1 yellow, the rest red.
        assert_eq!(colour_text(&colours(&code("1234=1234"), &code("2111=1111"))), "YYRRGGRRR");
    }

    #[test]
    fn a_false_secret_is_refused_and_secrets_stay_hidden() {
        let mut s = new();
        let err = EquationTrafficLight::apply_move(&mut s, "a", Move::Secret { cells: cells("12×3+4=41") }).unwrap_err();
        assert_eq!(err, "Not true: the sides differ");
        EquationTrafficLight::apply_move(&mut s, "a", Move::Secret { cells: cells("12×3+4=40") }).unwrap();
        assert!(EquationTrafficLight::apply_move(&mut s, "a", Move::Secret { cells: cells("1234=1234") }).is_err());
        assert_eq!(EquationTrafficLight::to_move(&s), vec!["b".to_string()]);
        let text = serde_json::to_string(&EquationTrafficLight::view_for(&s, "b")).unwrap();
        assert!(!text.contains('×'), "a's secret leaked: {text}");
        assert!(EquationTrafficLight::view_for(&s, "b").they_have_secret);
        EquationTrafficLight::apply_move(&mut s, "b", Move::Secret { cells: cells("1234=1234") }).unwrap();
        assert_eq!(s.phase, Phase::Guess);
        assert!(EquationTrafficLight::view_for(&s, "a").their_secret.is_none());
    }

    fn both_secrets(s: &mut State) {
        EquationTrafficLight::apply_move(s, "a", Move::Secret { cells: cells("12×3+4=40") }).unwrap();
        EquationTrafficLight::apply_move(s, "b", Move::Secret { cells: cells("1234=1234") }).unwrap();
    }

    #[test]
    fn colours_come_after_both_guessed_and_a_lone_solve_wins() {
        let mut s = new();
        both_secrets(&mut s);
        EquationTrafficLight::apply_move(&mut s, "a", Move::Guess { cells: cells("1234=1234") }).unwrap();
        assert!(EquationTrafficLight::view_for(&s, "a").mine.is_empty());
        assert!(EquationTrafficLight::view_for(&s, "b").they_guessed);
        EquationTrafficLight::apply_move(&mut s, "b", Move::Guess { cells: cells("0×+-÷12^3") }).unwrap();
        assert!(EquationTrafficLight::is_over(&s));
        let r = EquationTrafficLight::results(&s);
        assert_eq!((r[0].rank, r[1].rank), (1, 2));
        let v = EquationTrafficLight::view_for(&s, "b");
        assert_eq!(v.their_secret, Some(cells("12×3+4=40")));
        assert_eq!(v.theirs.len(), 1);
        assert_eq!(v.winner.as_deref(), Some("a"));
    }

    #[test]
    fn a_same_turn_solve_and_the_turn_limit_replay_the_game() {
        let mut s = new();
        both_secrets(&mut s);
        EquationTrafficLight::apply_move(&mut s, "a", Move::Guess { cells: cells("1234=1234") }).unwrap();
        EquationTrafficLight::apply_move(&mut s, "b", Move::Guess { cells: cells("12×3+4=40") }).unwrap();
        assert_eq!((s.phase, s.game, s.replay), (Phase::Secret, 2, Some(Replay::BothSolved)));
        assert!(EquationTrafficLight::view_for(&s, "a").mine.is_empty());
        both_secrets(&mut s);
        for _ in 0..MAX_TURNS {
            EquationTrafficLight::tick(&mut s, TURN_MS as u64);
        }
        assert_eq!((s.phase, s.game, s.replay), (Phase::Secret, 3, Some(Replay::TurnLimit)));
    }

    #[test]
    fn no_guess_in_time_gives_no_colours() {
        let mut s = new();
        EquationTrafficLight::tick(&mut s, SECRET_MS as u64);
        // Ours: no equation in time gets a random true one.
        assert!(s.secrets.iter().all(|x| x.is_some_and(|c| check(&c).is_ok())));
        EquationTrafficLight::apply_move(&mut s, "a", Move::Guess { cells: cells("0×+-÷12^3") }).unwrap();
        EquationTrafficLight::tick(&mut s, TURN_MS as u64);
        let v = EquationTrafficLight::view_for(&s, "b");
        assert_eq!(v.mine.len(), 1);
        assert!(v.mine[0].cells.is_none() && v.mine[0].colours.is_none());
        assert!(v.theirs[0].colours.is_some());
        assert_eq!(v.turn, 2);
    }

    #[test]
    fn generated_equations_are_true_and_varied() {
        let mut rng = Rng::new(3);
        let all: HashSet<Code> = (0..200).map(|_| random_equation(&mut rng)).collect();
        assert!(all.iter().all(|c| check(c).is_ok()));
        assert!(all.len() > 150);
    }

    #[test]
    fn the_bot_finds_most_secrets_in_the_turn_limit() {
        let mut rng = Rng::new(11);
        let mut turns = Vec::new();
        for _ in 0..30 {
            let secret = random_equation(&mut rng);
            let mut history = Vec::new();
            let mut n = 0;
            while n < MAX_TURNS {
                n += 1;
                let g = bot_guess(&history, &mut rng);
                if g == secret {
                    break;
                }
                history.push((g, colours(&secret, &g)));
            }
            turns.push(n);
        }
        let solved = turns.iter().filter(|&&n| n < MAX_TURNS).count();
        assert!(solved >= 24, "turns: {turns:?}");
    }

    #[test]
    fn thousand_bot_games() {
        bot_games_with::<EquationTrafficLight>(1000, 2, 2000);
    }

    #[test]
    fn a_fast_crack_and_a_near_miss_are_replay_moments() {
        let mut s = new();
        both_secrets(&mut s);
        // a misses one cell, twice: a near miss for a, once.
        EquationTrafficLight::apply_move(&mut s, "a", Move::Guess { cells: cells("1234=1235") }).unwrap();
        EquationTrafficLight::apply_move(&mut s, "b", Move::Guess { cells: cells("0×+-÷12^3") }).unwrap();
        EquationTrafficLight::apply_move(&mut s, "a", Move::Guess { cells: cells("1234=1236") }).unwrap();
        EquationTrafficLight::apply_move(&mut s, "b", Move::Guess { cells: cells("0×+-÷12^3") }).unwrap();
        let m = EquationTrafficLight::moments(&s, "b");
        assert_eq!(m.len(), 1);
        assert_eq!((m[0].by.as_str(), m[0].text.as_str()), ("a", "All green but one cell"));
        // Turn 3: a solves alone.
        EquationTrafficLight::apply_move(&mut s, "a", Move::Guess { cells: cells("1234=1234") }).unwrap();
        EquationTrafficLight::apply_move(&mut s, "b", Move::Guess { cells: cells("0×+-÷12^3") }).unwrap();
        let m = EquationTrafficLight::moments(&s, "b");
        assert_eq!(m.len(), 2);
        assert_eq!((m[1].by.as_str(), m[1].text.as_str()), ("a", "Equation cracked on turn 3"));
    }

    #[test]
    fn replay_moments_are_rare_but_happen() {
        let stats = moment_stats::<EquationTrafficLight>(200, 2, 2000);
        assert!(stats.with_any * 4 >= stats.games, "too rare: {stats:?}");
        assert!(stats.most <= 4, "too many in one game: {stats:?}");
    }
}
