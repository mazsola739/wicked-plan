//! Point Gomoku (exile match, you against a bot). Rules page: docs/games/point-gomoku.md
//!
//! Lines of 3, 4 and 5+ score 1, 3 and 6 on an 11×11 board; each stone scores the
//! growth of the runs through it. First to 15 points wins. Everything is public.

use serde::{Deserialize, Serialize};

use crate::game::{Game, GameInfo, Moment, Moments, PlayerResult, rank_by_score};
use crate::rng::Rng;

pub const SIZE: usize = 11;
pub const CELLS: usize = SIZE * SIZE;
pub const TARGET: i64 = 15;
pub const TURN_MS: i64 = 30_000;
const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (1, 1), (1, -1)];
const COLOURS: [&str; 2] = ["dark", "light"];

/// What a run of `n` stones is worth.
fn value(n: usize) -> i64 {
    match n {
        0..=2 => 0,
        3 => 1,
        4 => 3,
        _ => 6,
    }
}

fn at(x: i32, y: i32) -> Option<usize> {
    let n = SIZE as i32;
    ((0..n).contains(&x) && (0..n).contains(&y)).then(|| y as usize * SIZE + x as usize)
}

/// The cells of `seat`'s stones in a row from `cell` (not included) one way.
fn ray(board: &[Option<usize>], cell: usize, seat: usize, (dx, dy): (i32, i32)) -> Vec<usize> {
    let (x, y) = ((cell % SIZE) as i32, (cell / SIZE) as i32);
    (1..).map_while(|k| at(x + k * dx, y + k * dy).filter(|&c| board[c] == Some(seat))).collect()
}

/// What a stone of `seat` on the empty `cell` scores, and the runs that score.
fn gain(board: &[Option<usize>], cell: usize, seat: usize) -> (i64, Vec<usize>) {
    let mut total = 0;
    let mut lit = Vec::new();
    for &(dx, dy) in &DIRS {
        let a = ray(board, cell, seat, (dx, dy));
        let b = ray(board, cell, seat, (-dx, -dy));
        let g = (value(a.len() + b.len() + 1) - value(a.len()) - value(b.len())).max(0);
        if g > 0 {
            total += g;
            lit.extend(a.into_iter().chain(b).chain([cell]));
        }
    }
    lit.sort_unstable();
    lit.dedup();
    (total, lit)
}

/// Whether a stone of `seat` on `cell` makes a new run of 5 or more.
fn makes_five(board: &[Option<usize>], cell: usize, seat: usize) -> bool {
    DIRS.iter().any(|&(dx, dy)| {
        let (a, b) = (ray(board, cell, seat, (dx, dy)).len(), ray(board, cell, seat, (-dx, -dy)).len());
        a + b + 1 >= 5 && a < 5 && b < 5
    })
}

/// Room to grow: the squared run through `cell` per direction where 5 still fit.
fn shape(board: &[Option<usize>], cell: usize, seat: usize) -> i64 {
    let (x, y) = ((cell % SIZE) as i32, (cell / SIZE) as i32);
    DIRS.iter()
        .map(|&(dx, dy)| {
            let run = 1 + ray(board, cell, seat, (dx, dy)).len() + ray(board, cell, seat, (-dx, -dy)).len();
            let space = 1 + [1, -1]
                .iter()
                .map(|&s| (1..).take_while(|&k| at(x + s * k * dx, y + s * k * dy).is_some_and(|c| board[c] != Some(1 - seat))).count())
                .sum::<usize>();
            if space >= 5 { (run * run) as i64 } else { 0 }
        })
        .sum()
}

/// The empty square nearest the centre, ties by row, then column.
fn nearest_centre(board: &[Option<usize>]) -> Option<usize> {
    let mid = (SIZE / 2) as i32;
    (0..CELLS).filter(|&c| board[c].is_none()).min_by_key(|&c| {
        let (x, y) = ((c % SIZE) as i32 - mid, (c / SIZE) as i32 - mid);
        (x * x + y * y, c)
    })
}

/// Empty squares within two of a stone (the centre on an empty board).
fn candidates(board: &[Option<usize>]) -> Vec<usize> {
    let near: Vec<usize> = (0..CELLS)
        .filter(|&c| board[c].is_none())
        .filter(|&c| {
            let (x, y) = ((c % SIZE) as i32, (c / SIZE) as i32);
            (-2..=2).any(|dy| (-2..=2).any(|dx| at(x + dx, y + dy).is_some_and(|o| board[o].is_some())))
        })
        .collect();
    if near.is_empty() { nearest_centre(board).into_iter().collect() } else { near }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    Won,
    Lost,
    Draw,
}

#[derive(Clone, Debug)]
pub struct State {
    /// Seat 0 plays dark and moves first.
    pub players: [String; 2],
    pub board: Vec<Option<usize>>,
    pub scores: [i64; 2],
    pub turn: usize,
    pub left_ms: i64,
    pub last: Option<usize>,
    pub last_gain: i64,
    /// The runs the last stone scored with.
    pub lit: Vec<usize>,
    /// The most points each seat has been behind.
    pub worst: [i64; 2],
    pub over: bool,
    pub winner: Option<usize>,
    /// Replay moments: a 6+ point stone, a comeback win.
    pub moments: Moments,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Move {
    Place { cell: usize },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub size: usize,
    /// null empty, "dark" or "light".
    pub cells: Vec<Option<&'static str>>,
    /// Your colour: "dark" or "light".
    pub colour: &'static str,
    pub opponent: String,
    pub your_score: i64,
    pub their_score: i64,
    pub target: i64,
    pub your_turn: bool,
    pub turn_left_ms: i64,
    pub turn_ms: i64,
    pub last: Option<usize>,
    pub last_gain: i64,
    pub last_yours: bool,
    pub lit: Vec<usize>,
    pub stones: usize,
    pub outcome: Option<Outcome>,
    pub points: i64,
    pub over: bool,
}

impl State {
    fn seat(&self, player: &str) -> Option<usize> {
        self.players.iter().position(|p| p == player)
    }

    fn stones(&self, seat: usize) -> usize {
        self.board.iter().filter(|&&b| b == Some(seat)).count()
    }

    fn place(&mut self, cell: usize, seat: usize) {
        let (g, lit) = gain(&self.board, cell, seat);
        self.board[cell] = Some(seat);
        self.scores[seat] += g;
        self.last = Some(cell);
        self.last_gain = g;
        self.lit = lit;
        if g >= 6 {
            self.moments.push(&self.players[seat], format!("{g} points with one stone"));
        }
        for p in 0..2 {
            self.worst[p] = self.worst[p].max(self.scores[1 - p] - self.scores[p]);
        }
        if self.scores[seat] >= TARGET {
            self.finish(Some(seat));
        } else if self.board.iter().all(Option::is_some) {
            let [a, b] = self.scores;
            self.finish((a != b).then_some(usize::from(b > a)));
        } else {
            self.turn = 1 - seat;
            self.left_ms = TURN_MS;
        }
    }

    fn finish(&mut self, winner: Option<usize>) {
        self.over = true;
        self.winner = winner;
        if let Some(w) = winner.filter(|&w| self.worst[w] >= 6) {
            self.moments.push(&self.players[w], format!("Comeback win from {} points behind", self.worst[w]));
        }
    }

    fn outcome(&self, seat: usize) -> Option<Outcome> {
        self.over.then_some(match self.winner {
            None => Outcome::Draw,
            Some(w) if w == seat => Outcome::Won,
            Some(_) => Outcome::Lost,
        })
    }

    pub fn points(&self, seat: usize) -> i64 {
        match self.outcome(seat) {
            Some(Outcome::Won) => (1000 - 20 * (self.stones(seat) as i64 - 8)).max(400),
            Some(Outcome::Draw) => 250,
            Some(Outcome::Lost) => 20 * self.scores[seat],
            None => 0,
        }
    }

    /// The bot's square for `me`: win now, else block a five or a winning reply, else the best
    /// mix of points scored and denied, checked against the opponent's best reply.
    fn bot_cell(&self, me: usize, rng: &mut Rng) -> usize {
        let them = 1 - me;
        let cands = candidates(&self.board);
        let mine: Vec<i64> = cands.iter().map(|&c| gain(&self.board, c, me).0).collect();
        if let Some((_, c)) = cands.iter().zip(&mine).filter(|&(_, g)| self.scores[me] + g >= TARGET).map(|(&c, &g)| (g, c)).max() {
            return c;
        }
        let threat =
            |c: usize| makes_five(&self.board, c, them) || self.scores[them] + gain(&self.board, c, them).0 >= TARGET;
        let mut pool: Vec<(i64, usize)> = cands
            .iter()
            .zip(&mine)
            .map(|(&c, &g)| {
                let deny = gain(&self.board, c, them).0;
                let v = 10 * (g + deny) + shape(&self.board, c, me) + shape(&self.board, c, them) / 2 + rng.int(0, 2);
                (v, c)
            })
            .collect();
        if pool.iter().any(|&(_, c)| threat(c)) {
            pool.retain(|&(_, c)| threat(c));
        }
        pool.sort_unstable_by(|a, b| b.cmp(a));
        pool.truncate(10);
        let mut board = self.board.clone();
        pool.iter()
            .map(|&(v, c)| {
                let g = gain(&board, c, me).0;
                board[c] = Some(me);
                // Your best reply, and the points each side could take next.
                let (mut reply, mut pot) = (0, 0);
                for &r in cands.iter().filter(|&&r| r != c) {
                    let theirs = gain(&board, r, them).0;
                    reply = reply.max(if self.scores[them] + theirs >= TARGET { 1000 } else { theirs });
                    pot += gain(&board, r, me).0 - theirs;
                }
                board[c] = None;
                (100 * (g - reply) + 40 * pot + v, c)
            })
            .max()
            .map_or(cands[0], |(_, c)| c)
    }
}

pub struct PointGomoku;

impl Game for PointGomoku {
    type State = State;
    type Move = Move;
    type View = View;

    fn info() -> GameInfo {
        GameInfo {
            id: "point-gomoku",
            kind: "exile",
            difficulty: "normal",
            tags: &["strategy-territory"],
            min_players: 2,
            max_players: 2,
            name: "Point Gomoku",
            short: "Lines of 3, 4 and 5 score 1, 3 and 6 points: first to 15 wins.",
        }
    }

    fn setup(players: &[String], _seed: u64) -> Result<State, String> {
        let [a, b] = players else { return Err("Point Gomoku is for 2 players".into()) };
        Ok(State {
            players: [a.clone(), b.clone()],
            board: vec![None; CELLS],
            scores: [0, 0],
            turn: 0,
            left_ms: TURN_MS,
            last: None,
            last_gain: 0,
            lit: Vec::new(),
            worst: [0, 0],
            over: false,
            winner: None,
            moments: Moments::default(),
        })
    }

    fn apply_move(s: &mut State, player: &str, mv: Move) -> Result<(), String> {
        if s.over {
            return Err("Game is over".into());
        }
        let p = s.seat(player).ok_or("Not in this game")?;
        if p != s.turn {
            return Err("Not your turn".into());
        }
        let Move::Place { cell } = mv;
        if cell >= CELLS || s.board[cell].is_some() {
            return Err("That square is taken".into());
        }
        s.place(cell, p);
        Ok(())
    }

    fn tick(s: &mut State, ms: u64) {
        if s.over {
            return;
        }
        s.left_ms -= ms as i64;
        if s.left_ms <= 0
            && let Some(c) = nearest_centre(&s.board)
        {
            s.place(c, s.turn);
        }
    }

    fn view_for(s: &State, player: &str) -> View {
        let me = s.seat(player).unwrap_or(0);
        View {
            size: SIZE,
            cells: s.board.iter().map(|b| b.map(|p| COLOURS[p])).collect(),
            colour: COLOURS[me],
            opponent: s.players[1 - me].clone(),
            your_score: s.scores[me],
            their_score: s.scores[1 - me],
            target: TARGET,
            your_turn: !s.over && s.turn == me,
            turn_left_ms: s.left_ms.max(0),
            turn_ms: TURN_MS,
            last: s.last,
            last_gain: s.last_gain,
            last_yours: s.last.is_some_and(|c| s.board[c] == Some(me)),
            lit: s.lit.clone(),
            stones: s.stones(me),
            outcome: s.outcome(me),
            points: s.points(me),
            over: s.over,
        }
    }

    fn is_over(s: &State) -> bool {
        s.over
    }

    fn results(s: &State) -> Vec<PlayerResult> {
        let scores: Vec<(String, i64)> = (0..2).map(|p| (s.players[p].clone(), s.points(p))).collect();
        rank_by_score(&scores)
    }

    fn to_move(s: &State) -> Vec<String> {
        if s.over { Vec::new() } else { vec![s.players[s.turn].clone()] }
    }

    fn bot_move(s: &State, player: &str, seed: u64) -> Move {
        let me = s.seat(player).unwrap_or(s.turn);
        Move::Place { cell: s.bot_cell(me, &mut Rng::new(seed)) }
    }

    fn moments(s: &State, player: &str) -> Vec<Moment> {
        s.moments.for_seat(player)
    }
}

pub type Rules = PointGomoku;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::testing::{bot_games_with, moment_stats};

    const A: &str = "a";
    const B: &str = "b";
    const CENTRE: usize = CELLS / 2;

    fn new() -> State {
        PointGomoku::setup(&[A.into(), B.into()], 1).unwrap()
    }

    fn cell(x: usize, y: usize) -> usize {
        y * SIZE + x
    }

    /// Puts a stone of `seat` without scoring (to build a position).
    fn put(s: &mut State, seat: usize, cells: &[usize]) {
        for &c in cells {
            s.board[c] = Some(seat);
        }
    }

    #[test]
    fn a_line_scores_its_growth_from_3_to_4_to_5() {
        let mut s = new();
        let mut got = Vec::new();
        for x in 0..6 {
            s.turn = 0;
            PointGomoku::apply_move(&mut s, A, Move::Place { cell: cell(x, 5) }).unwrap();
            got.push(s.scores[0]);
        }
        // 1, 2: nothing; 3: 1; 4: +2; 5: +3; 6: nothing new.
        assert_eq!(got, [0, 0, 1, 3, 6, 6]);
        assert_eq!(s.lit, Vec::<usize>::new());
    }

    #[test]
    fn one_stone_scores_in_several_directions_and_merges_runs() {
        let mut s = new();
        put(&mut s, 0, &[cell(3, 5), cell(4, 5), cell(5, 3), cell(5, 4), cell(3, 3), cell(4, 4)]);
        // Row 3, column 3 and diagonal 3: 1 + 1 + 1.
        s.place(cell(5, 5), 0);
        assert_eq!(s.scores[0], 3);
        assert_eq!(s.lit.len(), 7);
        // Two runs of 2 joined by one stone make a 5: 6 points at once.
        let mut s = new();
        put(&mut s, 0, &[cell(0, 0), cell(1, 0), cell(3, 0), cell(4, 0)]);
        s.place(cell(2, 0), 0);
        assert_eq!(s.scores[0], 6);
        let m = PointGomoku::moments(&s, B);
        assert_eq!((m.len(), m[0].by.as_str(), m[0].text.as_str()), (1, A, "6 points with one stone"));
        // Blocked ends do not matter, and other colours break a run.
        let mut s = new();
        put(&mut s, 1, &[cell(0, 1), cell(4, 1)]);
        put(&mut s, 0, &[cell(1, 1), cell(2, 1)]);
        s.place(cell(3, 1), 0);
        assert_eq!(s.scores[0], 1);
    }

    #[test]
    fn a_timeout_places_next_to_the_centre() {
        let mut s = new();
        PointGomoku::tick(&mut s, (TURN_MS - 1) as u64);
        assert_eq!(s.last, None);
        PointGomoku::tick(&mut s, 1);
        assert_eq!(s.board[CENTRE], Some(0));
        assert_eq!((s.turn, s.left_ms), (1, TURN_MS));
        PointGomoku::tick(&mut s, TURN_MS as u64);
        // Four squares at distance 1: the top one comes first (by row).
        assert_eq!(s.board[CENTRE - SIZE], Some(1));
        PointGomoku::tick(&mut s, TURN_MS as u64);
        assert_eq!(s.board[CENTRE - 1], Some(0));
    }

    #[test]
    fn turns_and_taken_squares_are_checked() {
        let mut s = new();
        assert!(PointGomoku::apply_move(&mut s, B, Move::Place { cell: 0 }).is_err());
        PointGomoku::apply_move(&mut s, A, Move::Place { cell: 0 }).unwrap();
        assert!(PointGomoku::apply_move(&mut s, A, Move::Place { cell: 1 }).is_err());
        assert!(PointGomoku::apply_move(&mut s, B, Move::Place { cell: 0 }).is_err());
        assert!(PointGomoku::apply_move(&mut s, B, Move::Place { cell: CELLS }).is_err());
        assert_eq!(PointGomoku::to_move(&s), vec![B.to_string()]);
    }

    #[test]
    fn fifteen_points_win_and_points_follow_the_page() {
        let mut s = new();
        s.scores = [12, 4];
        put(&mut s, 0, &[cell(0, 9), cell(1, 9), cell(2, 9), cell(3, 9)]);
        put(&mut s, 0, &[cell(6, 0), cell(7, 0), cell(8, 0), cell(9, 0), cell(6, 1), cell(7, 1)]);
        s.place(cell(4, 9), 0);
        assert!(s.over);
        assert_eq!(s.scores[0], 15);
        let r = PointGomoku::results(&s);
        // 11 stones: 1000 − 20 × 3.
        assert_eq!((r[0].rank, r[0].points), (1, 940));
        assert_eq!((r[1].rank, r[1].points), (2, 80));
        assert_eq!(PointGomoku::view_for(&s, B).outcome, Some(Outcome::Lost));
    }

    #[test]
    fn a_full_board_is_decided_by_points() {
        let mut s = new();
        for c in 0..CELLS - 1 {
            s.board[c] = Some(c % 2);
        }
        s.scores = [5, 5];
        s.turn = 0;
        s.place(CELLS - 1, 1);
        assert!(s.over);
        assert_eq!(s.winner, None);
        assert_eq!(s.points(0), 250);
    }

    #[test]
    fn a_comeback_from_6_behind_is_a_moment() {
        let mut s = new();
        s.scores = [2, 8];
        s.place(cell(10, 10), 0);
        assert_eq!(s.worst[0], 6);
        s.scores = [14, 8];
        put(&mut s, 0, &[cell(0, 0), cell(1, 0)]);
        s.place(cell(2, 0), 0);
        assert!(s.over);
        let m = PointGomoku::moments(&s, B);
        assert_eq!((m.len(), m[0].text.as_str()), (1, "Comeback win from 6 points behind"));
    }

    #[test]
    fn the_bot_wins_when_it_can_and_blocks_a_four() {
        let mut s = new();
        s.scores = [0, 14];
        s.turn = 1;
        put(&mut s, 1, &[cell(0, 0), cell(1, 0)]);
        put(&mut s, 0, &[cell(4, 4), cell(5, 4), cell(6, 4), cell(7, 4)]);
        let Move::Place { cell: c } = PointGomoku::bot_move(&s, B, 3);
        assert_eq!(c, cell(2, 0));
        s.scores = [0, 0];
        for seed in 0..20 {
            let Move::Place { cell: c } = PointGomoku::bot_move(&s, B, seed);
            assert!(c == cell(3, 4) || c == cell(8, 4), "seed {seed}: {c}");
        }
    }

    #[test]
    fn the_bot_beats_a_player_who_always_times_out() {
        for seed in 1..=10 {
            let mut s = PointGomoku::setup(&[A.into(), B.into()], seed).unwrap();
            while !s.over {
                if s.turn == 0 {
                    PointGomoku::tick(&mut s, TURN_MS as u64);
                } else {
                    let mv = PointGomoku::bot_move(&s, B, seed);
                    PointGomoku::apply_move(&mut s, B, mv).unwrap();
                }
            }
            assert_eq!(s.winner, Some(1), "seed {seed}");
        }
    }

    #[test]
    fn replay_moments_are_rare_but_happen() {
        let stats = moment_stats::<PointGomoku>(300, 2, 2000);
        assert!(stats.with_any * 10 >= stats.games, "too rare: {stats:?}");
        assert!(stats.with_any * 10 <= stats.games * 8, "too common: {stats:?}");
        assert!(stats.most <= 3, "too many in one game: {stats:?}");
    }

    #[test]
    fn thousand_bot_games() {
        bot_games_with::<PointGomoku>(1000, 2, 2000);
    }
}
