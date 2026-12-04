//! Card Janggi (final duel, 2 players). Rules page: docs/games/card-janggi.md
//!
//! A 5×5 board, one large and three small pieces each. Each player lays the five
//! movement cards face down in a secret order and moves with them one by one; a
//! round is won by taking the other large piece or walking your own large piece
//! onto its start square. First to win 2 rounds.

use serde::{Deserialize, Serialize};

use crate::game::{Game, GameInfo, Moment, Moments, PlayerResult, rank_by_score};
use crate::rng::Rng;

pub const SIZE: usize = 5;
pub const CELLS: usize = SIZE * SIZE;
pub const TURN_MS: i64 = 90_000;
pub const LAY_MS: i64 = 180_000;
/// Card uses (moves and passes) in a round before the round limit decides it.
pub const MAX_MOVES: u32 = 40;
pub const WINS_NEEDED: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Card {
    Rat,
    Horse,
    Monkey,
    Elephant,
    Giraffe,
}

pub const ALL_CARDS: [Card; 5] = [Card::Rat, Card::Horse, Card::Monkey, Card::Elephant, Card::Giraffe];

impl Card {
    /// Where the card takes a piece, as (column, row) steps; pieces jump freely.
    pub fn steps(self) -> &'static [(i32, i32)] {
        match self {
            Card::Rat => &[(1, 0), (-1, 0), (0, 1), (0, -1)],
            Card::Horse => &[(1, 2), (-1, 2), (1, -2), (-1, -2), (2, 1), (-2, 1), (2, -1), (-2, -1)],
            Card::Monkey => &[(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)],
            Card::Elephant => &[(1, 1), (1, -1), (-1, 1), (-1, -1), (2, 2), (2, -2), (-2, 2), (-2, -2)],
            Card::Giraffe => &[(2, 0), (-2, 0), (0, 2), (0, -2)],
        }
    }
}

fn xy(i: usize) -> (i32, i32) {
    ((i % SIZE) as i32, (i / SIZE) as i32)
}

fn at(x: i32, y: i32) -> Option<usize> {
    (x >= 0 && y >= 0 && x < SIZE as i32 && y < SIZE as i32).then(|| y as usize * SIZE + x as usize)
}

/// Squares between two cells in a king's walk.
fn walk(a: usize, b: usize) -> i32 {
    let ((ax, ay), (bx, by)) = (xy(a), xy(b));
    (ax - bx).abs().max((ay - by).abs())
}

/// The start square of `seat`'s large piece: the other seat's target.
fn large_start(seat: usize) -> usize {
    if seat == 0 { 2 } else { 22 }
}

/// The square `seat` wins on by reaching it with its large piece.
pub fn target(seat: usize) -> usize {
    large_start(1 - seat)
}

/// A piece: its owner and whether it is the large one. The board is `[Option<Piece>; 25]`, row by row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub seat: usize,
    pub large: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Board {
    pub cells: [Option<Piece>; CELLS],
}

impl Board {
    pub fn start() -> Board {
        let mut cells = [None; CELLS];
        for (seat, large, small) in [(0, 2, [0, 4, 7]), (1, 22, [20, 24, 17])] {
            cells[large] = Some(Piece { seat, large: true });
            for s in small {
                cells[s] = Some(Piece { seat, large: false });
            }
        }
        Board { cells }
    }

    fn large(&self, seat: usize) -> Option<usize> {
        (0..CELLS).find(|&i| self.cells[i] == Some(Piece { seat, large: true }))
    }

    fn count(&self, seat: usize) -> i32 {
        self.cells.iter().filter(|c| c.is_some_and(|p| p.seat == seat)).count() as i32
    }

    /// The legal moves of `seat` with `card`, as (from, to).
    pub fn moves(&self, seat: usize, card: Card) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for from in 0..CELLS {
            if !self.cells[from].is_some_and(|p| p.seat == seat) {
                continue;
            }
            let (x, y) = xy(from);
            for &(dx, dy) in card.steps() {
                if let Some(to) = at(x + dx, y + dy)
                    && !self.cells[to].is_some_and(|p| p.seat == seat)
                {
                    out.push((from, to));
                }
            }
        }
        out
    }

    /// Plays a legal move; returns the piece it took.
    fn play(&mut self, from: usize, to: usize) -> Option<Piece> {
        let taken = self.cells[to];
        self.cells[to] = self.cells[from].take();
        taken
    }

    /// Pieces per seat and where each large piece stands, in one pass.
    fn scan(&self) -> ([i32; 2], [Option<usize>; 2]) {
        let (mut counts, mut larges) = ([0; 2], [None; 2]);
        for (i, c) in self.cells.iter().enumerate() {
            if let Some(p) = c {
                counts[p.seat] += 1;
                if p.large {
                    larges[p.seat] = Some(i);
                }
            }
        }
        (counts, larges)
    }

    /// The seat that has won the round on this board, if any.
    pub fn winner(&self) -> Option<usize> {
        won(self.scan().1)
    }

    /// Whether `seat` can win at once with `card`.
    fn can_win(&self, seat: usize, card: Card) -> bool {
        let Some(their) = self.large(1 - seat) else { return true };
        let goal = target(seat);
        (0..CELLS).any(|from| {
            let Some(p) = self.cells[from].filter(|p| p.seat == seat) else { return false };
            let (x, y) = xy(from);
            card.steps().iter().any(|&(dx, dy)| at(x + dx, y + dy).is_some_and(|to| to == their || (p.large && to == goal)))
        })
    }

    /// How good the board is for `seat`: wins, material, then how near each large piece is to its target.
    fn eval(&self, seat: usize) -> i32 {
        let (counts, larges) = self.scan();
        match won(larges) {
            Some(w) if w == seat => return 100_000,
            Some(_) => return -100_000,
            None => {}
        }
        let near = |s: usize| larges[s].map_or(0, |l| 4 - walk(l, target(s)));
        100 * (counts[seat] - counts[1 - seat]) + 12 * near(seat) - 12 * near(1 - seat)
    }
}

/// The winner, from where the large pieces stand.
fn won(larges: [Option<usize>; 2]) -> Option<usize> {
    (0..2).find(|&s| larges[1 - s].is_none() || larges[s] == Some(target(s)))
}

/// How a round was decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum How {
    /// The large piece was taken.
    Capture,
    /// A large piece reached its target square.
    Target,
    /// Round limit: more pieces.
    Pieces,
    /// Round limit, same pieces: the large piece nearer its target.
    Closer,
    /// Round limit, a full tie: the round is played again.
    Replay,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundLog {
    pub winner: Option<String>,
    pub how: How,
    pub moves: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Lay,
    Play,
    Over,
}

/// The last card used: a move (maybe forced by the clock) or a pass.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LastMove {
    pub by: String,
    pub card: Card,
    /// [column, row] of the start and end square; none for a pass.
    pub from: Option<[usize; 2]>,
    pub to: Option<[usize; 2]>,
    pub took: bool,
    pub took_large: bool,
    /// The clock ran out and the opponent chose this move.
    pub forced: bool,
}

#[derive(Clone, Debug)]
pub struct CjState {
    players: [String; 2],
    pub board: Board,
    pub phase: Phase,
    /// Each seat's secret order (empty until laid); `used[s]` cards of it are spent.
    pub orders: [Vec<Card>; 2],
    pub used: [usize; 2],
    pub turn: usize,
    /// Who moves first in the current round.
    pub first: usize,
    /// Card uses in this round.
    pub moves: u32,
    pub wins: [u32; 2],
    pub clock_ms: i64,
    /// The game's first laying: the second player lays only 4 cards.
    first_laying: bool,
    pub last: Option<LastMove>,
    pub log: Vec<RoundLog>,
    rng: Rng,
    /// Replay moments, for the round that wins the duel: a Horse jump takes the large piece; the
    /// target square reached; won with fewer pieces.
    pub moments: Moments,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum CjMove {
    Lay { order: Vec<Card> },
    Move { from: [usize; 2], to: [usize; 2] },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CjView {
    pub phase: Phase,
    /// 0 or 1: seat 0 starts on rows 0–1, seat 1 on rows 3–4.
    pub seat: usize,
    pub opponent: String,
    /// Row by row: 0 empty, 1 your small piece, 2 your large, −1 and −2 the opponent's.
    pub cells: Vec<i8>,
    /// [column, row] of the square your large piece wins on, and theirs.
    pub your_target: [usize; 2],
    pub their_target: [usize; 2],
    pub your_turn: bool,
    pub first: String,
    /// Your laid order (empty while you lay) and how many of it are used.
    pub your_order: Vec<Card>,
    pub your_used: usize,
    pub your_open: Option<Card>,
    /// The opponent's turned-up cards in order, their open card and how many are still face down.
    pub their_used: Vec<Card>,
    pub their_open: Option<Card>,
    pub their_hidden: usize,
    /// Lay phase: whether you and they have laid, and how many cards you lay (4 or 5).
    pub you_laid: bool,
    pub they_laid: bool,
    pub lay_count: usize,
    /// Your legal moves now as [[col, row], [col, row]].
    pub moves: Vec<[[usize; 2]; 2]>,
    pub last: Option<LastMove>,
    pub moves_made: u32,
    pub max_moves: u32,
    pub time_left_ms: i64,
    pub total_ms: i64,
    pub your_wins: u32,
    pub their_wins: u32,
    pub rounds: Vec<RoundLog>,
    pub over: bool,
}

fn cr(i: usize) -> [usize; 2] {
    [i % SIZE, i / SIZE]
}

fn idx([c, r]: [usize; 2]) -> Option<usize> {
    (c < SIZE && r < SIZE).then_some(r * SIZE + c)
}

impl CjState {
    fn seat(&self, player: &str) -> Option<usize> {
        self.players.iter().position(|p| p == player)
    }

    fn open(&self, seat: usize) -> Option<Card> {
        self.orders[seat].get(self.used[seat]).copied()
    }

    fn lay_count(&self, seat: usize) -> usize {
        if self.first_laying && seat != self.first { 4 } else { 5 }
    }

    fn start_lay(&mut self) {
        self.phase = Phase::Lay;
        self.orders = [Vec::new(), Vec::new()];
        self.used = [0, 0];
        self.clock_ms = LAY_MS;
    }

    /// Both have laid: turn up the first cards and start the turn of `self.turn`.
    fn start_play(&mut self) {
        self.first_laying = false;
        self.phase = Phase::Play;
        self.start_turn();
    }

    fn start_turn(&mut self) {
        self.clock_ms = TURN_MS;
        let card = self.open(self.turn).expect("an open card");
        if self.board.moves(self.turn, card).is_empty() {
            // No legal move: the turn is passed and the card used.
            self.last = Some(LastMove {
                by: self.players[self.turn].clone(),
                card,
                from: None,
                to: None,
                took: false,
                took_large: false,
                forced: false,
            });
            self.after_card();
        }
    }

    /// Plays a legal move of the seat to move with its open card.
    fn play(&mut self, from: usize, to: usize, forced: bool) {
        let seat = self.turn;
        let card = self.open(seat).expect("an open card");
        let taken = self.board.play(from, to);
        self.last = Some(LastMove {
            by: self.players[seat].clone(),
            card,
            from: Some(cr(from)),
            to: Some(cr(to)),
            took: taken.is_some(),
            took_large: taken.is_some_and(|p| p.large),
            forced,
        });
        if let Some(w) = self.board.winner() {
            let how = if taken.is_some_and(|p| p.large) { How::Capture } else { How::Target };
            let (mine, theirs) = (self.board.count(w), self.board.count(1 - w));
            let moment = match how {
                How::Capture if card == Card::Horse => Some("Horse takes the leader: duel won".to_string()),
                How::Target => Some("Duel won on the target square".to_string()),
                _ if mine < theirs => Some(format!("Duel won with fewer pieces ({mine} against {theirs})")),
                _ => None,
            };
            self.used[seat] += 1;
            self.moves += 1;
            self.end_round(Some(w), how);
            // A replay moment (the board is public), only for the round that wins the duel: target
            // wins alone come in about a third of all rounds.
            if let Some(text) = moment.filter(|_| self.phase == Phase::Over) {
                self.moments.push(&self.players[w].clone(), text);
            }
            return;
        }
        self.after_card();
    }

    /// The seat to move has used its open card.
    fn after_card(&mut self) {
        self.used[self.turn] += 1;
        self.moves += 1;
        if self.moves >= MAX_MOVES {
            let (a, b) = (self.board.count(0), self.board.count(1));
            let dist = |s: usize| self.board.large(s).map_or(9, |l| walk(l, target(s)));
            let (w, how) = if a != b {
                (Some(if a > b { 0 } else { 1 }), How::Pieces)
            } else if dist(0) != dist(1) {
                (Some(if dist(0) < dist(1) { 0 } else { 1 }), How::Closer)
            } else {
                (None, How::Replay)
            };
            self.end_round(w, how);
            return;
        }
        self.turn = 1 - self.turn;
        if self.used == [5, 5] {
            self.start_lay();
        } else {
            self.start_turn();
        }
    }

    fn end_round(&mut self, winner: Option<usize>, how: How) {
        self.log.push(RoundLog { winner: winner.map(|w| self.players[w].clone()), how, moves: self.moves });
        if let Some(w) = winner {
            self.wins[w] += 1;
            if self.wins[w] >= WINS_NEEDED {
                self.phase = Phase::Over;
                self.clock_ms = 0;
                return;
            }
            // Later rounds alternate who moves first; a replayed round keeps it.
            self.first = 1 - self.first;
        }
        self.board = Board::start();
        self.turn = self.first;
        self.moves = 0;
        self.start_lay();
    }

    /// Lays `order` for `seat` (4 cards when allowed: the fifth, left over, goes last).
    fn lay(&mut self, seat: usize, mut order: Vec<Card>) -> Result<(), String> {
        if order.len() == 4 && self.lay_count(seat) == 4 {
            let rest = ALL_CARDS.iter().copied().find(|c| !order.contains(c));
            order.extend(rest);
        }
        if order.len() != 5 || ALL_CARDS.iter().any(|c| !order.contains(c)) {
            return Err("Lay each of the five cards once".into());
        }
        self.orders[seat] = order;
        if self.orders.iter().all(|o| !o.is_empty()) {
            self.start_play();
        }
        Ok(())
    }
}

/// The cards the opponent of `seat` may use next and those still face down beyond it,
/// from what `seat` can see (their used and open cards only).
fn their_cards(s: &CjState, seat: usize) -> (Vec<Card>, Vec<Card>) {
    let o = 1 - seat;
    match s.open(o) {
        Some(open) if s.phase == Phase::Play => {
            let seen = &s.orders[o][..=s.used[o]];
            (vec![open], ALL_CARDS.iter().copied().filter(|c| !seen.contains(c)).collect())
        }
        // Spent (or not yet laid): any card may come first after the next laying.
        _ => (ALL_CARDS.to_vec(), Vec::new()),
    }
}

/// The bot's move for `seat` with `card`: a win now; otherwise the move whose worst reply (with
/// any card the opponent may use next) leaves the best board, counting it worse for every card
/// still face down that could then win.
pub fn best_move(b: &Board, seat: usize, card: Card, next: &[Card], later: &[Card], rng: &mut Rng) -> Option<(usize, usize)> {
    let score = |b: &Board| {
        let e = b.eval(seat);
        if b.winner().is_some() {
            return e;
        }
        e - 150 * later.iter().filter(|&&c| b.can_win(1 - seat, c)).count() as i32
    };
    let mut options = b.moves(seat, card);
    rng.shuffle(&mut options);
    options.into_iter().max_by_key(|&(f, t)| {
        let mut b2 = *b;
        b2.play(f, t);
        if b2.winner() == Some(seat) {
            return i32::MAX;
        }
        next.iter()
            .map(|&c| {
                let replies = b2.moves(1 - seat, c);
                let after = replies.iter().map(|&(rf, rt)| {
                    let mut b3 = b2;
                    b3.play(rf, rt);
                    score(&b3)
                });
                after.min().unwrap_or_else(|| score(&b2))
            })
            .min()
            .unwrap_or_else(|| score(&b2))
    })
}

/// A cheap move for the laying search: a win now, else the best board that the opponent's
/// next card cannot win from.
fn quick_move(b: &Board, seat: usize, card: Card, their_next: Option<Card>) -> Option<(usize, usize)> {
    b.moves(seat, card).into_iter().max_by_key(|&(f, t)| {
        let mut b2 = *b;
        b2.play(f, t);
        let lost = their_next.is_some_and(|c| b2.winner().is_none() && b2.can_win(1 - seat, c));
        b2.eval(seat) - if lost { 50_000 } else { 0 }
    })
}

/// How a cycle goes for `seat` with `mine` against `theirs` (each seat's cards from now on),
/// `turn` moving first, both playing `quick_move`; at most `plies` card uses.
fn simulate(b: &Board, seat: usize, turn: usize, mine: &[Card], theirs: &[Card], plies: usize) -> i32 {
    let mut b = *b;
    let (mut n, mut t) = ([0usize; 2], turn);
    let cards = |s: usize| if s == seat { mine } else { theirs };
    for _ in 0..plies {
        let Some(&card) = cards(t).get(n[t]) else { break };
        let next = cards(1 - t).get(n[1 - t]).copied();
        if let Some((f, to)) = quick_move(&b, t, card, next) {
            b.play(f, to);
            if b.winner().is_some() {
                break;
            }
        }
        n[t] += 1;
        t = 1 - t;
    }
    b.eval(seat)
}

/// Every order of the five cards.
fn all_orders() -> Vec<Vec<Card>> {
    let mut out = Vec::new();
    let mut idx: Vec<usize> = (0..5).collect();
    fn permute(k: usize, idx: &mut Vec<usize>, out: &mut Vec<Vec<Card>>) {
        if k == idx.len() {
            out.push(idx.iter().map(|&i| ALL_CARDS[i]).collect());
            return;
        }
        for i in k..idx.len() {
            idx.swap(k, i);
            permute(k + 1, idx, out);
            idx.swap(k, i);
        }
    }
    permute(0, &mut idx, &mut out);
    out
}

/// The bot's laying: a short search of some orders against sampled orders the opponent could have.
pub fn best_order(b: &Board, seat: usize, turn: usize, rng: &mut Rng) -> Vec<Card> {
    let mut orders = all_orders();
    rng.shuffle(&mut orders);
    let theirs: Vec<Vec<Card>> = orders.iter().rev().take(6).cloned().collect();
    orders
        .iter()
        .take(24)
        .max_by_key(|mine| theirs.iter().map(|t| simulate(b, seat, turn, mine, t, 6)).sum::<i32>())
        .cloned()
        .unwrap_or_else(|| ALL_CARDS.to_vec())
}

pub struct CardJanggi;

impl Game for CardJanggi {
    type State = CjState;
    type Move = CjMove;
    type View = CjView;

    fn info() -> GameInfo {
        GameInfo {
            id: "card-janggi",
            kind: "final-duel",
            difficulty: "medium",
            tags: &["strategy-territory", "bluff-deduction"],
            min_players: 2,
            max_players: 2,
            name: "Card Janggi",
            short: "Lay your five move cards face down, then race to capture the large piece or reach its start square. First to win 2 of 3 rounds.",
        }
    }

    fn setup(players: &[String], seed: u64) -> Result<CjState, String> {
        let [a, b] = players else { return Err("Card Janggi is for 2 players".into()) };
        let mut rng = Rng::new(seed);
        let first = rng.index(2);
        let mut s = CjState {
            players: [a.clone(), b.clone()],
            board: Board::start(),
            phase: Phase::Lay,
            orders: [Vec::new(), Vec::new()],
            used: [0, 0],
            turn: first,
            first,
            moves: 0,
            wins: [0, 0],
            clock_ms: LAY_MS,
            first_laying: true,
            last: None,
            log: Vec::new(),
            rng,
            moments: Moments::default(),
        };
        s.start_lay();
        Ok(s)
    }

    fn apply_move(s: &mut CjState, player: &str, mv: CjMove) -> Result<(), String> {
        let seat = s.seat(player).ok_or("Not in this game")?;
        match (mv, s.phase) {
            (CjMove::Lay { order }, Phase::Lay) => {
                if !s.orders[seat].is_empty() {
                    return Err("You have already laid your cards".into());
                }
                s.lay(seat, order)
            }
            (CjMove::Move { from, to }, Phase::Play) => {
                if s.turn != seat {
                    return Err("Not your turn".into());
                }
                let card = s.open(seat).ok_or("No open card")?;
                let (Some(f), Some(t)) = (idx(from), idx(to)) else { return Err("Off the board".into()) };
                if !s.board.moves(seat, card).contains(&(f, t)) {
                    return Err("That move is not on your card".into());
                }
                s.play(f, t, false);
                Ok(())
            }
            _ => Err("Not now".into()),
        }
    }

    fn tick(s: &mut CjState, ms: u64) {
        if s.phase == Phase::Over {
            return;
        }
        s.clock_ms -= ms as i64;
        if s.clock_ms > 0 {
            return;
        }
        match s.phase {
            Phase::Lay => {
                for seat in 0..2 {
                    if s.orders[seat].is_empty() {
                        let mut order = ALL_CARDS.to_vec();
                        s.rng.shuffle(&mut order);
                        s.orders[seat] = order;
                    }
                }
                s.start_play();
            }
            Phase::Play => {
                // Time is up: the opponent moves one of the mover's pieces, as they like (the
                // move whose best reply with their open card is best for them).
                let seat = s.turn;
                let card = s.open(seat).expect("an open card");
                let theirs = s.open(1 - seat).map_or(ALL_CARDS.to_vec(), |c| vec![c]);
                let mut options = s.board.moves(seat, card);
                s.rng.shuffle(&mut options);
                let pick = options.into_iter().max_by_key(|&(f, t)| {
                    let mut b2 = s.board;
                    b2.play(f, t);
                    if b2.winner().is_some() {
                        return b2.eval(1 - seat);
                    }
                    theirs
                        .iter()
                        .flat_map(|&c| b2.moves(1 - seat, c))
                        .map(|(rf, rt)| {
                            let mut b3 = b2;
                            b3.play(rf, rt);
                            b3.eval(1 - seat)
                        })
                        .max()
                        .unwrap_or_else(|| b2.eval(1 - seat))
                });
                if let Some((f, t)) = pick {
                    s.play(f, t, true);
                }
            }
            Phase::Over => {}
        }
    }

    fn view_for(s: &CjState, player: &str) -> CjView {
        let me = s.seat(player).unwrap_or(0);
        let them = 1 - me;
        let cells = s
            .board
            .cells
            .iter()
            .map(|c| match c {
                None => 0,
                Some(p) => (if p.large { 2 } else { 1 }) * if p.seat == me { 1 } else { -1 },
            })
            .collect();
        let playing = s.phase == Phase::Play;
        let your_turn = playing && s.turn == me;
        let their_open = if playing { s.open(them) } else { None };
        let their_used = s.orders[them][..s.used[them].min(s.orders[them].len())].to_vec();
        CjView {
            phase: s.phase,
            seat: me,
            opponent: s.players[them].clone(),
            cells,
            your_target: cr(target(me)),
            their_target: cr(target(them)),
            your_turn,
            first: s.players[s.first].clone(),
            your_order: s.orders[me].clone(),
            your_used: s.used[me],
            your_open: if playing { s.open(me) } else { None },
            their_hidden: s.orders[them].len().saturating_sub(s.used[them] + usize::from(their_open.is_some())),
            their_used,
            their_open,
            you_laid: !s.orders[me].is_empty(),
            they_laid: !s.orders[them].is_empty(),
            lay_count: s.lay_count(me),
            moves: match s.open(me) {
                Some(card) if your_turn => s.board.moves(me, card).into_iter().map(|(f, t)| [cr(f), cr(t)]).collect(),
                _ => Vec::new(),
            },
            last: s.last.clone(),
            moves_made: s.moves,
            max_moves: MAX_MOVES,
            time_left_ms: s.clock_ms.max(0),
            total_ms: if s.phase == Phase::Lay { LAY_MS } else { TURN_MS },
            your_wins: s.wins[me],
            their_wins: s.wins[them],
            rounds: s.log.clone(),
            over: s.phase == Phase::Over,
        }
    }

    fn is_over(s: &CjState) -> bool {
        s.phase == Phase::Over
    }

    fn results(s: &CjState) -> Vec<PlayerResult> {
        let scores: Vec<(String, i64)> = (0..2).map(|p| (s.players[p].clone(), i64::from(s.wins[p]))).collect();
        rank_by_score(&scores)
    }

    fn to_move(s: &CjState) -> Vec<String> {
        match s.phase {
            Phase::Lay => (0..2).filter(|&p| s.orders[p].is_empty()).map(|p| s.players[p].clone()).collect(),
            Phase::Play => vec![s.players[s.turn].clone()],
            Phase::Over => Vec::new(),
        }
    }

    fn bot_move(s: &CjState, player: &str, seed: u64) -> CjMove {
        let seat = s.seat(player).unwrap_or(0);
        let mut rng = Rng::new(seed);
        if s.phase != Phase::Play {
            return CjMove::Lay { order: best_order(&s.board, seat, s.turn, &mut rng) };
        }
        let card = s.open(seat).unwrap_or(Card::Rat);
        let (next, later) = their_cards(s, seat);
        match best_move(&s.board, seat, card, &next, &later, &mut rng) {
            Some((f, t)) => CjMove::Move { from: cr(f), to: cr(t) },
            None => CjMove::Move { from: [0, 0], to: [0, 0] },
        }
    }

    fn moments(s: &CjState, player: &str) -> Vec<Moment> {
        s.moments.for_seat(player)
    }
}

pub type Rules = CardJanggi;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::testing::{bot_games_with, moment_stats};

    fn new() -> CjState {
        CardJanggi::setup(&["a".into(), "b".into()], 1).unwrap()
    }

    fn sq(c: usize, r: usize) -> usize {
        r * SIZE + c
    }

    /// A state in play with both orders laid as given, `turn` to move.
    fn playing(turn: usize, a: [Card; 5], b: [Card; 5]) -> CjState {
        let mut s = new();
        s.first = turn;
        s.turn = turn;
        s.first_laying = false;
        s.orders = [a.to_vec(), b.to_vec()];
        s.start_play();
        s
    }

    const ORDER: [Card; 5] = [Card::Rat, Card::Horse, Card::Monkey, Card::Elephant, Card::Giraffe];

    #[test]
    fn cards_move_as_described() {
        let mut b = Board { cells: [None; CELLS] };
        b.cells[sq(2, 2)] = Some(Piece { seat: 0, large: true });
        let dests = |b: &Board, card| {
            let mut v: Vec<usize> = b.moves(0, card).into_iter().filter(|&(f, _)| f == sq(2, 2)).map(|(_, t)| t).collect();
            v.sort();
            v
        };
        assert_eq!(dests(&b, Card::Rat).len(), 4);
        assert_eq!(dests(&b, Card::Horse).len(), 8);
        assert_eq!(dests(&b, Card::Monkey).len(), 8);
        assert_eq!(dests(&b, Card::Elephant).len(), 8);
        assert_eq!(dests(&b, Card::Giraffe), vec![sq(2, 0), sq(0, 2), sq(4, 2), sq(2, 4)]);
        // Pieces jump; only the landing square matters, and a friendly piece blocks it.
        b.cells[sq(2, 3)] = Some(Piece { seat: 1, large: false });
        b.cells[sq(2, 4)] = Some(Piece { seat: 0, large: false });
        assert!(!dests(&b, Card::Giraffe).contains(&sq(2, 4)));
        b.cells[sq(2, 4)] = Some(Piece { seat: 1, large: false });
        assert!(dests(&b, Card::Giraffe).contains(&sq(2, 4)));
    }

    #[test]
    fn both_lay_then_the_first_player_moves() {
        let mut s = new();
        let (f, o) = (s.first, 1 - s.first);
        let ids = ["a", "b"];
        assert_eq!(CardJanggi::to_move(&s).len(), 2);
        // The second player lays only 4 in the first laying; the left-over card goes last.
        assert!(CardJanggi::apply_move(&mut s, ids[f], CjMove::Lay { order: ORDER[..4].to_vec() }).is_err());
        CardJanggi::apply_move(&mut s, ids[f], CjMove::Lay { order: ORDER.to_vec() }).unwrap();
        assert_eq!(s.phase, Phase::Lay);
        let four = vec![Card::Giraffe, Card::Rat, Card::Horse, Card::Monkey];
        CardJanggi::apply_move(&mut s, ids[o], CjMove::Lay { order: four }).unwrap();
        assert_eq!(s.orders[o][4], Card::Elephant);
        assert_eq!(s.phase, Phase::Play);
        assert_eq!(CardJanggi::to_move(&s), vec![ids[f].to_string()]);
        // The opponent sees only the open card, never the rest of the order.
        let v = CardJanggi::view_for(&s, ids[f]);
        assert_eq!(v.their_open, Some(Card::Giraffe));
        assert!(v.their_used.is_empty());
        assert_eq!(v.their_hidden, 4);
        assert_eq!(v.your_order, ORDER.to_vec());
    }

    #[test]
    fn a_wrong_order_or_move_is_refused() {
        let mut s = new();
        assert!(CardJanggi::apply_move(&mut s, "a", CjMove::Lay { order: vec![Card::Rat; 5] }).is_err());
        let mut s = playing(0, ORDER, ORDER);
        // Rat: one square straight; (2,1) → (2,3) is two.
        assert!(CardJanggi::apply_move(&mut s, "a", CjMove::Move { from: [2, 1], to: [2, 3] }).is_err());
        assert!(CardJanggi::apply_move(&mut s, "b", CjMove::Move { from: [2, 3], to: [2, 2] }).is_err());
        CardJanggi::apply_move(&mut s, "a", CjMove::Move { from: [2, 1], to: [2, 2] }).unwrap();
        assert_eq!(s.turn, 1);
        assert_eq!(CardJanggi::view_for(&s, "b").their_used, vec![Card::Rat]);
    }

    #[test]
    fn taking_the_large_piece_or_reaching_the_target_wins_the_round() {
        let mut s = playing(0, ORDER, ORDER);
        s.board.cells[sq(2, 3)] = Some(Piece { seat: 0, large: false });
        // The Rat takes the large piece? No: (2,3) → (2,4) is one square up, onto it.
        CardJanggi::apply_move(&mut s, "a", CjMove::Move { from: [2, 3], to: [2, 4] }).unwrap();
        assert_eq!(s.wins, [1, 0]);
        assert_eq!(s.log[0].how, How::Capture);
        assert_eq!(s.phase, Phase::Lay);
        assert_eq!(s.first, 1, "the next round starts with the other player");
        assert_eq!(s.board, Board::start());
        // Target square: b's large walks onto (2,0).
        let mut s = playing(1, ORDER, ORDER);
        s.board.cells[sq(2, 0)] = None;
        s.board.cells[sq(2, 4)] = None;
        s.board.cells[sq(2, 1)] = Some(Piece { seat: 1, large: true });
        CardJanggi::apply_move(&mut s, "b", CjMove::Move { from: [2, 1], to: [2, 0] }).unwrap();
        assert_eq!(s.wins, [0, 1]);
        assert_eq!(s.log[0].how, How::Target);
    }

    #[test]
    fn spent_cards_are_laid_again() {
        let mut s = playing(0, ORDER, ORDER);
        // Both are on their last card (the Giraffe): a small piece moves each time.
        s.used = [4, 4];
        s.moves = 8;
        for (id, from, to) in [("a", [0, 0], [0, 2]), ("b", [4, 4], [4, 2])] {
            assert_eq!(s.phase, Phase::Play);
            CardJanggi::apply_move(&mut s, id, CjMove::Move { from, to }).unwrap_or_else(|e| panic!("{id}: {e}"));
        }
        assert!(s.log.is_empty());
        assert_eq!(s.phase, Phase::Lay);
        assert_eq!(s.moves, 10);
        assert_eq!(s.turn, 0);
        assert_eq!(s.lay_count(1), 5, "only the game's first laying is short");
        assert!(CardJanggi::view_for(&s, "a").their_open.is_none());
    }

    #[test]
    fn a_card_with_no_move_is_passed() {
        let mut s = playing(1, ORDER, ORDER);
        s.orders[0] = vec![Card::Giraffe, Card::Rat, Card::Horse, Card::Monkey, Card::Elephant];
        // a fills every square two steps apart, so each Giraffe jump lands on its own piece.
        s.board = Board { cells: [None; CELLS] };
        for c in [0, 2, 4] {
            for r in [0, 2, 4] {
                s.board.cells[sq(c, r)] = Some(Piece { seat: 0, large: (c, r) == (0, 0) });
            }
        }
        s.board.cells[sq(1, 1)] = Some(Piece { seat: 1, large: true });
        s.board.cells[sq(3, 3)] = Some(Piece { seat: 1, large: false });
        assert!(s.board.moves(0, Card::Giraffe).is_empty());
        CardJanggi::apply_move(&mut s, "b", CjMove::Move { from: [3, 3], to: [3, 2] }).unwrap();
        assert_eq!(s.used[0], 1, "the Giraffe was used without a move");
        assert_eq!(s.turn, 1);
        assert!(s.last.as_ref().is_some_and(|l| l.from.is_none() && l.card == Card::Giraffe));
    }

    #[test]
    fn the_round_limit_counts_pieces_then_distance_then_replays() {
        let mut s = playing(0, ORDER, ORDER);
        s.board.cells[sq(0, 4)] = None;
        s.moves = MAX_MOVES - 1;
        s.after_card();
        assert_eq!(s.log[0].how, How::Pieces);
        assert_eq!(s.wins, [1, 0]);
        let mut s = playing(0, ORDER, ORDER);
        s.board.cells[sq(2, 0)] = None;
        s.board.cells[sq(2, 2)] = Some(Piece { seat: 0, large: true });
        s.moves = MAX_MOVES - 1;
        s.after_card();
        assert_eq!(s.log[0].how, How::Closer);
        assert_eq!(s.wins, [1, 0]);
        let mut s = playing(0, ORDER, ORDER);
        let first = s.first;
        s.moves = MAX_MOVES - 1;
        s.after_card();
        assert_eq!(s.log[0].how, How::Replay);
        assert_eq!(s.wins, [0, 0]);
        assert_eq!(s.first, first, "a replayed round keeps the first player");
    }

    #[test]
    fn two_round_wins_end_the_game() {
        let mut s = playing(0, ORDER, ORDER);
        s.wins = [1, 0];
        s.board.cells[sq(2, 3)] = Some(Piece { seat: 0, large: false });
        CardJanggi::apply_move(&mut s, "a", CjMove::Move { from: [2, 3], to: [2, 4] }).unwrap();
        assert!(CardJanggi::is_over(&s));
        let r = CardJanggi::results(&s);
        assert_eq!((r[0].rank, r[0].points, r[1].rank, r[1].points), (1, 2, 2, 0));
    }

    #[test]
    fn the_clocks_lay_and_move_for_a_late_player() {
        let mut s = new();
        CardJanggi::tick(&mut s, LAY_MS as u64);
        assert_eq!(s.phase, Phase::Play);
        assert!(s.orders.iter().all(|o| o.len() == 5));
        let before = s.used[s.turn];
        let seat = s.turn;
        CardJanggi::tick(&mut s, TURN_MS as u64);
        assert_eq!(s.used[seat], before + 1);
        assert!(s.last.as_ref().is_some_and(|l| l.forced || l.from.is_none()));
    }

    #[test]
    fn the_bot_wins_when_it_can_and_keeps_its_large_piece_safe() {
        let mut s = playing(0, ORDER, ORDER);
        s.board.cells[sq(2, 3)] = Some(Piece { seat: 0, large: false });
        let m = CardJanggi::bot_move(&s, "a", 5);
        assert!(matches!(m, CjMove::Move { from: [2, 3], to: [2, 4] }));
        // b's open card is the Rat; a's large on (2,2) must not stay next to b's piece on (2,3).
        let mut b = Board { cells: [None; CELLS] };
        b.cells[sq(2, 2)] = Some(Piece { seat: 0, large: true });
        b.cells[sq(2, 3)] = Some(Piece { seat: 1, large: false });
        b.cells[sq(4, 4)] = Some(Piece { seat: 1, large: true });
        b.cells[sq(0, 0)] = Some(Piece { seat: 0, large: false });
        for seed in 0..20 {
            let (f, t) = best_move(&b, 0, Card::Elephant, &[Card::Rat], &[], &mut Rng::new(seed)).unwrap();
            let mut b2 = b;
            b2.play(f, t);
            assert!(!b2.can_win(1, Card::Rat), "seed {seed}: left the large piece open");
        }
    }

    #[test]
    fn the_bot_lays_a_full_order() {
        let s = new();
        let CjMove::Lay { order } = CardJanggi::bot_move(&s, "a", 9) else { panic!("a lay") };
        let mut sorted = order.clone();
        sorted.sort_by_key(|c| ALL_CARDS.iter().position(|x| x == c));
        assert_eq!(sorted, ALL_CARDS.to_vec());
    }

    #[test]
    fn thousand_bot_games() {
        bot_games_with::<CardJanggi>(1000, 2, 3000);
    }

    #[test]
    fn horse_capture_target_and_fewer_pieces_are_replay_moments_of_the_deciding_round() {
        let horse_first = [Card::Horse, Card::Rat, Card::Monkey, Card::Elephant, Card::Giraffe];
        // A Horse jump takes the large piece in round 1: a round win, but not the duel yet.
        let mut s = playing(0, horse_first, ORDER);
        s.board.cells[sq(1, 2)] = Some(Piece { seat: 0, large: false });
        CardJanggi::apply_move(&mut s, "a", CjMove::Move { from: [1, 2], to: [2, 4] }).unwrap();
        assert_eq!(s.wins, [1, 0]);
        assert!(s.moments.is_empty());
        // The same jump in the deciding round.
        let mut s = playing(0, horse_first, ORDER);
        s.wins = [1, 1];
        s.board.cells[sq(1, 2)] = Some(Piece { seat: 0, large: false });
        CardJanggi::apply_move(&mut s, "a", CjMove::Move { from: [1, 2], to: [2, 4] }).unwrap();
        let m = CardJanggi::moments(&s, "b");
        assert_eq!(m.len(), 1);
        assert_eq!((m[0].by.as_str(), m[0].text.as_str()), ("a", "Horse takes the leader: duel won"));
        // Target square: b's large walks onto (2,0) for its second round.
        let mut s = playing(1, ORDER, ORDER);
        s.wins = [0, 1];
        s.board.cells[sq(2, 0)] = None;
        s.board.cells[sq(2, 4)] = None;
        s.board.cells[sq(2, 1)] = Some(Piece { seat: 1, large: true });
        CardJanggi::apply_move(&mut s, "b", CjMove::Move { from: [2, 1], to: [2, 0] }).unwrap();
        assert_eq!(CardJanggi::moments(&s, "a")[0].text, "Duel won on the target square");
        // Fewer pieces: a has only its large piece left and takes b's with the Rat.
        let mut s = playing(0, ORDER, ORDER);
        s.wins = [1, 0];
        for c in [sq(0, 0), sq(4, 0), sq(2, 1), sq(2, 0)] {
            s.board.cells[c] = None;
        }
        s.board.cells[sq(2, 3)] = Some(Piece { seat: 0, large: true });
        CardJanggi::apply_move(&mut s, "a", CjMove::Move { from: [2, 3], to: [2, 4] }).unwrap();
        assert_eq!(CardJanggi::moments(&s, "a")[0].text, "Duel won with fewer pieces (1 against 2)");
        // An ordinary capture with more pieces is no moment.
        let mut s = playing(0, ORDER, ORDER);
        s.wins = [1, 0];
        s.board.cells[sq(2, 3)] = Some(Piece { seat: 0, large: false });
        CardJanggi::apply_move(&mut s, "a", CjMove::Move { from: [2, 3], to: [2, 4] }).unwrap();
        assert!(CardJanggi::is_over(&s));
        assert!(s.moments.is_empty());
    }

    #[test]
    fn replay_moments_are_rare_but_happen() {
        let stats = moment_stats::<CardJanggi>(300, 2, 3_000);
        assert!(stats.with_any * 4 >= stats.games, "too rare: {stats:?}");
        assert!(stats.with_any * 5 <= stats.games * 4, "too common: {stats:?}");
        assert_eq!(stats.most, 1, "one at most, for the deciding round: {stats:?}");
    }
}
