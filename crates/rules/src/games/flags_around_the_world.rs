//! Flags Around the World (exile game, 2–4 players). Rules page: docs/games/flags-around-the-world.md
//!
//! Ten flags flash by, one a second; then every seat marks the ones it saw in a grid of 25
//! that hides look-alikes among them. Each correct mark is a point; a tie at the top after
//! three rounds goes to overtime rounds with two more flags each time.

use serde::{Deserialize, Serialize};

use crate::game::{Game, GameInfo, Moment, Moments, PlayerResult, rank_by_score};
use crate::rng::Rng;

/// Flag ids are 0..FLAGS; the rules know only the ids and the look-alike groups.
pub const FLAGS: usize = 40;
/// The look-alike groups: same colours in another order or direction. The drawings of the
/// same ids, group by group, are `FLAGS` in apps/web/src/games/FlagsAroundTheWorld.tsx:
/// keep the two in step.
pub const GROUPS: [&[u8]; 14] = [
    &[0, 1, 2],
    &[3, 4, 5],
    &[6, 7, 8],
    &[9, 10, 11],
    &[12, 13, 14],
    &[15, 16, 17],
    &[18, 19, 20],
    &[21, 22],
    &[23, 24, 25],
    &[26, 27, 28],
    &[29, 30, 31],
    &[32, 33],
    &[34, 35, 36],
    &[37, 38, 39],
];
pub const ROUNDS: usize = 3;
/// Flags shown in a regular round; overtime adds `OVERTIME_STEP` each time.
pub const SHOWN: usize = 10;
pub const OVERTIME_STEP: usize = 2;
/// Overtime grows no further than this (a grid of 35 of the 40 flags).
pub const MAX_SHOWN: usize = 20;
/// Decoys in the grid besides the shown flags.
pub const DECOYS: usize = 15;
/// Decoys taken from the shown flags' look-alike groups, when there are that many (at least 8).
pub const LOOK_ALIKES: usize = 12;
pub const FLAG_MS: i64 = 1_000;
pub const MARK_MS: i64 = 30_000;

/// The look-alike group of `flag` (itself included).
pub fn group_of(flag: u8) -> &'static [u8] {
    GROUPS.iter().find(|g| g.contains(&flag)).copied().unwrap_or(&[])
}

/// Flags shown in a round: 10, then 12, 14 … in overtime.
pub fn shown_count(overtime: u32) -> usize {
    (SHOWN + OVERTIME_STEP * overtime as usize).min(MAX_SHOWN)
}

/// Deals a round: `n` flags to show (from different groups while there are groups left) and the
/// grid of `n + DECOYS` flags, with look-alikes of the shown flags among the decoys.
pub fn deal(rng: &mut Rng, n: usize) -> (Vec<u8>, Vec<u8>) {
    let mut groups: Vec<Vec<u8>> = GROUPS
        .iter()
        .map(|g| {
            let mut v = g.to_vec();
            rng.shuffle(&mut v);
            v
        })
        .collect();
    rng.shuffle(&mut groups);
    let mut shown = Vec::new();
    let mut depth = 0;
    while shown.len() < n {
        for g in &groups {
            if shown.len() < n && depth < g.len() {
                shown.push(g[depth]);
            }
        }
        depth += 1;
    }
    rng.shuffle(&mut shown);
    let mut alikes: Vec<u8> = shown.iter().flat_map(|&f| group_of(f).iter().copied()).filter(|f| !shown.contains(f)).collect();
    alikes.sort_unstable();
    alikes.dedup();
    rng.shuffle(&mut alikes);
    let mut grid = shown.clone();
    grid.extend(alikes.into_iter().take(LOOK_ALIKES));
    let mut rest: Vec<u8> = (0..FLAGS as u8).filter(|f| !grid.contains(f)).collect();
    rng.shuffle(&mut rest);
    let need = n + DECOYS - grid.len();
    grid.extend(rest.into_iter().take(need));
    rng.shuffle(&mut grid);
    (shown, grid)
}

/// How likely a bot remembers the flag at `index` of `n`: about 0.8 for the first, falling to
/// about 0.4 in the middle, rising to 0.6 for the last.
pub fn recall(index: usize, n: usize) -> f64 {
    let x = if n > 1 { index as f64 / (n - 1) as f64 } else { 0.0 };
    0.8 - 1.4 * x + 1.2 * x * x
}

/// A bot's marks for a round: the flags it remembers, then look-alikes of those, then at random.
fn bot_plan(rng: &mut Rng, shown: &[u8], grid: &[u8]) -> Vec<u8> {
    let n = shown.len();
    let mut plan = Vec::new();
    for (i, &f) in shown.iter().enumerate() {
        if rng.next_f64() < recall(i, n) {
            plan.push(f);
        }
    }
    let mut alikes: Vec<u8> =
        grid.iter().copied().filter(|f| !plan.contains(f) && plan.iter().any(|&p| group_of(p).contains(f))).collect();
    rng.shuffle(&mut alikes);
    let mut rest: Vec<u8> = grid.iter().copied().filter(|f| !plan.contains(f) && !alikes.contains(f)).collect();
    rng.shuffle(&mut rest);
    plan.extend(alikes.into_iter().chain(rest).take(n - plan.len()));
    plan
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    /// Between rounds (and before the first): the last round's answers; every seat says next.
    Ready,
    Show,
    Mark,
    Over,
}

#[derive(Clone, Debug)]
pub struct Seat {
    pub id: String,
    pub total: i64,
    /// Marks this round (secret until the round ends).
    pub marks: Vec<u8>,
    pub confirmed: bool,
    /// Plays this round (overtime: only the seats tied at the top).
    pub playing: bool,
    pub ready: bool,
    /// Correct marks in the last round, if the seat played it.
    pub last: Option<u32>,
    /// A bot's marks for this round, made when marking starts (never in a view).
    pub plan: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct State {
    pub seats: Vec<Seat>,
    pub rng: Rng,
    pub phase: Phase,
    /// Rounds started so far, overtime included.
    pub round: usize,
    /// Overtime rounds started so far.
    pub overtime: u32,
    pub shown: Vec<u8>,
    pub grid: Vec<u8>,
    pub elapsed_ms: i64,
    pub left_ms: i64,
    /// Replay moments: a perfect round, an overtime won by one flag.
    pub moments: Moments,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Move {
    Mark { flag: u8 },
    Confirm,
    Next,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeatView {
    pub id: String,
    pub total: i64,
    pub confirmed: bool,
    pub playing: bool,
    pub ready: bool,
    pub last: Option<u32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub seats: Vec<SeatView>,
    pub you: usize,
    pub phase: Phase,
    pub round: usize,
    pub rounds: usize,
    pub overtime: u32,
    /// In the ready phase: the round to come is overtime.
    pub next_overtime: bool,
    /// Flags shown this round (in the ready phase: in the round to come).
    pub count: usize,
    /// The flag showing now, only during the show.
    pub flag: Option<u8>,
    /// 1-based number of the flag showing now.
    pub number: usize,
    pub flag_left_ms: i64,
    pub show_left_ms: i64,
    /// The grid while marking, and with the answers after a round.
    pub grid: Option<Vec<u8>>,
    /// Your marks.
    pub marks: Vec<u8>,
    pub left_ms: i64,
    /// The shown flags, only once the round is over.
    pub answers: Option<Vec<u8>>,
}

impl State {
    fn seat(&self, player: &str) -> Option<usize> {
        self.seats.iter().position(|x| x.id == player)
    }

    fn score(&self, seat: usize) -> u32 {
        self.seats[seat].marks.iter().filter(|f| self.shown.contains(f)).count() as u32
    }

    fn start_show(&mut self) {
        self.round += 1;
        if self.round > ROUNDS {
            self.overtime += 1;
        }
        let (shown, grid) = deal(&mut self.rng, shown_count(self.overtime));
        self.shown = shown;
        self.grid = grid;
        for seat in &mut self.seats {
            seat.marks.clear();
            seat.confirmed = false;
            seat.plan.clear();
        }
        self.elapsed_ms = 0;
        self.phase = Phase::Show;
    }

    fn start_mark(&mut self) {
        self.phase = Phase::Mark;
        self.left_ms = MARK_MS;
        for i in 0..self.seats.len() {
            if self.seats[i].playing {
                self.seats[i].plan = bot_plan(&mut self.rng, &self.shown, &self.grid);
            }
        }
    }

    fn end_round(&mut self) {
        let n = self.shown.len() as u32;
        for i in 0..self.seats.len() {
            let score = self.seats[i].playing.then(|| self.score(i));
            self.seats[i].last = score;
            self.seats[i].total += i64::from(score.unwrap_or(0));
            if score == Some(n) {
                // Public: every seat's count shows at round end.
                self.moments.push(&self.seats[i].id.clone(), format!("All {n} flags right"));
            }
        }
        if self.round < ROUNDS {
            self.ready_for_next();
            return;
        }
        let top = self.seats.iter().map(|x| x.total).max().unwrap_or(0);
        let tied: Vec<bool> = self.seats.iter().map(|x| x.total == top).collect();
        if tied.iter().filter(|&&t| t).count() >= 2 {
            for (seat, t) in self.seats.iter_mut().zip(tied) {
                seat.playing = t;
            }
            self.ready_for_next();
            return;
        }
        if self.overtime > 0 {
            // The overtime seats were level before this round, so the totals differ by this round's counts.
            let mut played: Vec<&Seat> = self.seats.iter().filter(|x| x.playing).collect();
            played.sort_by_key(|x| -x.total);
            if let [first, second, ..] = played[..]
                && first.total - second.total == 1
            {
                let by = first.id.clone();
                self.moments.push(&by, "Overtime won by one flag");
            }
        }
        self.phase = Phase::Over;
    }

    fn ready_for_next(&mut self) {
        for seat in &mut self.seats {
            seat.ready = false;
        }
        self.phase = Phase::Ready;
    }
}

pub struct FlagsAroundTheWorld;

impl Game for FlagsAroundTheWorld {
    type State = State;
    type Move = Move;
    type View = View;

    fn info() -> GameInfo {
        GameInfo {
            id: "flags-around-the-world",
            kind: "exile",
            difficulty: "normal",
            tags: &["memory-observation", "speed-risk"],
            min_players: 2,
            max_players: 4,
            name: "Flags Around the World",
            short: "Watch 10 flags flash by, one a second, then pick them out of a grid of 25 full of look-alikes.",
        }
    }

    fn setup(players: &[String], seed: u64) -> Result<State, String> {
        if !(2..=4).contains(&players.len()) {
            return Err("Flags Around the World is for 2–4 players".into());
        }
        let seats = players
            .iter()
            .map(|id| Seat {
                id: id.clone(),
                total: 0,
                marks: Vec::new(),
                confirmed: false,
                playing: true,
                ready: false,
                last: None,
                plan: Vec::new(),
            })
            .collect();
        Ok(State {
            seats,
            rng: Rng::new(seed),
            phase: Phase::Ready,
            round: 0,
            overtime: 0,
            shown: Vec::new(),
            grid: Vec::new(),
            elapsed_ms: 0,
            left_ms: 0,
            moments: Moments::default(),
        })
    }

    fn apply_move(s: &mut State, player: &str, mv: Move) -> Result<(), String> {
        let i = s.seat(player).ok_or("Not in this game")?;
        match (s.phase, mv) {
            (Phase::Over, _) => Err("Game is over".into()),
            (Phase::Ready, Move::Next) => {
                if s.seats[i].ready {
                    return Err("Already ready".into());
                }
                s.seats[i].ready = true;
                if s.seats.iter().all(|x| x.ready) {
                    s.start_show();
                }
                Ok(())
            }
            (Phase::Mark, Move::Mark { flag }) => {
                let seat = &s.seats[i];
                if !seat.playing {
                    return Err("You sit this round out".into());
                }
                if seat.confirmed {
                    return Err("Your marks are locked".into());
                }
                if !s.grid.contains(&flag) {
                    return Err("No such flag in the grid".into());
                }
                let n = s.shown.len();
                let seat = &mut s.seats[i];
                if let Some(k) = seat.marks.iter().position(|&f| f == flag) {
                    seat.marks.remove(k);
                } else if seat.marks.len() >= n {
                    return Err(format!("{n} marks already: take one off first"));
                } else {
                    seat.marks.push(flag);
                }
                Ok(())
            }
            (Phase::Mark, Move::Confirm) => {
                let n = s.shown.len();
                let seat = &mut s.seats[i];
                if !seat.playing || seat.confirmed {
                    return Err("Not now".into());
                }
                if seat.marks.len() != n {
                    return Err(format!("Mark exactly {n} flags"));
                }
                seat.confirmed = true;
                if s.seats.iter().all(|x| !x.playing || x.confirmed) {
                    s.end_round();
                }
                Ok(())
            }
            _ => Err("Not now".into()),
        }
    }

    fn tick(s: &mut State, ms: u64) {
        match s.phase {
            Phase::Show => {
                s.elapsed_ms += ms as i64;
                if s.elapsed_ms >= s.shown.len() as i64 * FLAG_MS {
                    s.start_mark();
                }
            }
            Phase::Mark => {
                s.left_ms -= ms as i64;
                if s.left_ms <= 0 {
                    s.left_ms = 0;
                    s.end_round();
                }
            }
            Phase::Ready | Phase::Over => {}
        }
    }

    fn view_for(s: &State, player: &str) -> View {
        let me = s.seat(player).unwrap_or(0);
        let showing = s.phase == Phase::Show;
        let index = ((s.elapsed_ms / FLAG_MS) as usize).min(s.shown.len().saturating_sub(1));
        let after = matches!(s.phase, Phase::Ready | Phase::Over) && s.round > 0;
        let next_overtime = s.phase == Phase::Ready && s.round >= ROUNDS;
        let total_show = s.shown.len() as i64 * FLAG_MS;
        View {
            seats: s
                .seats
                .iter()
                .map(|x| SeatView {
                    id: x.id.clone(),
                    total: x.total,
                    confirmed: x.confirmed,
                    playing: x.playing,
                    ready: x.ready,
                    last: x.last,
                })
                .collect(),
            you: me,
            phase: s.phase,
            round: s.round,
            rounds: ROUNDS,
            overtime: s.overtime,
            next_overtime,
            count: if s.phase == Phase::Ready { shown_count(s.overtime + u32::from(next_overtime)) } else { s.shown.len() },
            flag: showing.then(|| s.shown[index]),
            number: if showing { index + 1 } else { 0 },
            flag_left_ms: if showing { FLAG_MS - s.elapsed_ms % FLAG_MS } else { 0 },
            show_left_ms: if showing { (total_show - s.elapsed_ms).max(0) } else { 0 },
            grid: (s.phase == Phase::Mark || after).then(|| s.grid.clone()),
            marks: if s.phase == Phase::Show { Vec::new() } else { s.seats[me].marks.clone() },
            left_ms: if s.phase == Phase::Mark { s.left_ms.max(0) } else { 0 },
            answers: after.then(|| s.shown.clone()),
        }
    }

    fn is_over(s: &State) -> bool {
        s.phase == Phase::Over
    }

    fn results(s: &State) -> Vec<PlayerResult> {
        rank_by_score(&s.seats.iter().map(|x| (x.id.clone(), x.total)).collect::<Vec<_>>())
    }

    fn to_move(s: &State) -> Vec<String> {
        let waiting = |x: &&Seat| match s.phase {
            Phase::Ready => !x.ready,
            Phase::Mark => x.playing && !x.confirmed,
            Phase::Show | Phase::Over => false,
        };
        s.seats.iter().filter(waiting).map(|x| x.id.clone()).collect()
    }

    /// Marks the flags of its plan (remembered ones, then look-alikes, then random), one per
    /// move, then confirms; says next between rounds.
    fn bot_move(s: &State, player: &str, _seed: u64) -> Move {
        let Some(i) = s.seat(player) else { return Move::Next };
        if s.phase != Phase::Mark {
            return Move::Next;
        }
        let seat = &s.seats[i];
        if let Some(&flag) = seat.marks.iter().find(|f| !seat.plan.contains(f)) {
            return Move::Mark { flag };
        }
        match seat.plan.iter().find(|f| !seat.marks.contains(f)) {
            Some(&flag) => Move::Mark { flag },
            None => Move::Confirm,
        }
    }

    fn moments(s: &State, player: &str) -> Vec<Moment> {
        s.moments.for_seat(player)
    }
}

pub type Rules = FlagsAroundTheWorld;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::testing::{bot_games_with, moment_stats};

    type G = FlagsAroundTheWorld;

    fn seats(n: usize) -> Vec<String> {
        (1..=n).map(|i| format!("p{i}")).collect()
    }

    fn all_next(s: &mut State) {
        for p in seats(s.seats.len()) {
            if !s.seats[s.seat(&p).unwrap()].ready {
                G::apply_move(s, &p, Move::Next).unwrap();
            }
        }
    }

    /// Ready, then the whole show: marking starts.
    fn to_marking(s: &mut State) {
        all_next(s);
        assert_eq!(s.phase, Phase::Show);
        G::tick(s, s.shown.len() as u64 * 1_000);
        assert_eq!(s.phase, Phase::Mark);
    }

    /// `player` marks `right` shown flags and fills up with decoys, then confirms.
    fn mark(s: &mut State, player: &str, right: usize) {
        let n = s.shown.len();
        let decoys: Vec<u8> = s.grid.iter().copied().filter(|f| !s.shown.contains(f)).collect();
        let flags: Vec<u8> = s.shown.iter().take(right).chain(decoys.iter().take(n - right)).copied().collect();
        for flag in flags {
            G::apply_move(s, player, Move::Mark { flag }).unwrap();
        }
        G::apply_move(s, player, Move::Confirm).unwrap();
    }

    #[test]
    fn groups_cover_every_flag_once() {
        let mut all: Vec<u8> = GROUPS.iter().flat_map(|g| g.iter().copied()).collect();
        assert!(GROUPS.iter().all(|g| (2..=3).contains(&g.len())));
        all.sort_unstable();
        assert_eq!(all, (0..FLAGS as u8).collect::<Vec<_>>());
    }

    #[test]
    fn a_deal_hides_the_shown_flags_among_look_alikes() {
        for seed in 0..300 {
            let mut rng = Rng::new(seed);
            for ot in 0..6 {
                let n = shown_count(ot);
                let (shown, grid) = deal(&mut rng, n);
                assert_eq!(shown.len(), n);
                assert_eq!(grid.len(), n + DECOYS);
                let mut g = grid.clone();
                g.sort_unstable();
                g.dedup();
                assert_eq!(g.len(), grid.len(), "no flag twice");
                assert!(shown.iter().all(|f| grid.contains(f)));
                let alikes = grid
                    .iter()
                    .filter(|f| !shown.contains(f) && shown.iter().any(|&s| group_of(s).contains(f)))
                    .count();
                assert!(alikes >= 8, "seed {seed}: only {alikes} look-alikes");
            }
        }
        assert_eq!((shown_count(0), shown_count(1), shown_count(2), shown_count(9)), (10, 12, 14, 20));
    }

    #[test]
    fn the_show_lasts_one_second_a_flag_and_hides_past_flags() {
        let mut s = G::setup(&seats(2), 5).unwrap();
        assert!(G::view_for(&s, "p1").grid.is_none());
        all_next(&mut s);
        let first = s.shown[0];
        let v = G::view_for(&s, "p1");
        assert_eq!((v.flag, v.number, v.count), (Some(first), 1, 10));
        assert!(v.grid.is_none() && v.answers.is_none());
        G::tick(&mut s, 1_000);
        let v = G::view_for(&s, "p1");
        assert_eq!((v.flag, v.number), (Some(s.shown[1]), 2));
        let json = serde_json::to_string(&v).unwrap();
        assert!(!json.contains("\"answers\":["), "no list of shown flags during the show");
        G::tick(&mut s, 9_000);
        assert_eq!(s.phase, Phase::Mark);
        let v = G::view_for(&s, "p1");
        assert!(v.flag.is_none() && v.answers.is_none());
        assert_eq!(v.grid.as_ref().map(Vec::len), Some(25));
        assert_eq!(v.left_ms, 30_000);
    }

    #[test]
    fn marks_toggle_cap_at_the_count_and_stay_secret() {
        let mut s = G::setup(&seats(2), 7).unwrap();
        to_marking(&mut s);
        let grid = s.grid.clone();
        G::apply_move(&mut s, "p1", Move::Mark { flag: grid[0] }).unwrap();
        G::apply_move(&mut s, "p1", Move::Mark { flag: grid[0] }).unwrap();
        assert!(s.seats[0].marks.is_empty(), "a second tap takes the mark off");
        assert!(G::apply_move(&mut s, "p1", Move::Mark { flag: 99 }).is_err());
        assert!(G::apply_move(&mut s, "p1", Move::Confirm).is_err(), "needs exactly 10");
        for &f in &grid[..10] {
            G::apply_move(&mut s, "p1", Move::Mark { flag: f }).unwrap();
        }
        assert!(G::apply_move(&mut s, "p1", Move::Mark { flag: grid[10] }).is_err());
        // p2 sees that p1 has marks nowhere, only its own (empty) ones.
        let v = G::view_for(&s, "p2");
        assert!(v.marks.is_empty());
        assert_eq!(G::view_for(&s, "p1").marks.len(), 10);
        G::apply_move(&mut s, "p1", Move::Confirm).unwrap();
        assert!(G::view_for(&s, "p2").seats[0].confirmed);
        assert!(G::apply_move(&mut s, "p1", Move::Mark { flag: grid[0] }).is_err(), "locked");
        assert_eq!(G::to_move(&s), vec!["p2".to_string()]);
    }

    #[test]
    fn time_up_locks_marks_as_they_stand() {
        let mut s = G::setup(&seats(2), 8).unwrap();
        to_marking(&mut s);
        let right = s.shown[0];
        G::apply_move(&mut s, "p1", Move::Mark { flag: right }).unwrap();
        G::tick(&mut s, 30_000);
        assert_eq!(s.phase, Phase::Ready);
        assert_eq!((s.seats[0].last, s.seats[1].last), (Some(1), Some(0)));
        let v = G::view_for(&s, "p2");
        assert_eq!(v.answers.as_deref(), Some(&s.shown[..]));
        assert_eq!(v.grid.map(|g| g.len()), Some(25));
    }

    #[test]
    fn three_rounds_then_the_best_total_wins() {
        let mut s = G::setup(&seats(3), 11).unwrap();
        for right in [7, 8, 9] {
            to_marking(&mut s);
            mark(&mut s, "p1", right);
            mark(&mut s, "p2", 5);
            mark(&mut s, "p3", 6);
        }
        assert!(G::is_over(&s));
        let r = G::results(&s);
        assert_eq!((r[0].points, r[0].rank), (24, 1));
        assert_eq!((r[1].points, r[1].rank), (15, 3));
        assert_eq!((r[2].points, r[2].rank), (18, 2));
    }

    #[test]
    fn a_tie_at_the_top_goes_to_overtime_with_two_more_flags() {
        let mut s = G::setup(&seats(3), 12).unwrap();
        for _ in 0..ROUNDS {
            to_marking(&mut s);
            mark(&mut s, "p1", 6);
            mark(&mut s, "p2", 6);
            mark(&mut s, "p3", 2);
        }
        assert_eq!(s.phase, Phase::Ready);
        let v = G::view_for(&s, "p3");
        assert!(v.next_overtime);
        assert_eq!(v.count, 12);
        assert!(!s.seats[2].playing, "only the tied seats play");
        to_marking(&mut s);
        assert_eq!((s.shown.len(), s.grid.len()), (12, 27));
        let flag = s.grid[0];
        assert!(G::apply_move(&mut s, "p3", Move::Mark { flag }).is_err());
        mark(&mut s, "p1", 9);
        mark(&mut s, "p2", 9);
        // Still level: another overtime, 14 flags.
        to_marking(&mut s);
        assert_eq!(s.shown.len(), 14);
        assert!(G::moments(&s, "p3").is_empty());
        mark(&mut s, "p1", 10);
        mark(&mut s, "p2", 11);
        assert!(G::is_over(&s));
        let r = G::results(&s);
        assert_eq!((r[1].rank, r[0].rank, r[2].rank), (1, 2, 3));
        let m = G::moments(&s, "p3");
        assert_eq!(m.len(), 1);
        assert_eq!((m[0].by.as_str(), m[0].text.as_str()), ("p2", "Overtime won by one flag"));
    }

    #[test]
    fn a_perfect_round_is_a_replay_moment() {
        let mut s = G::setup(&seats(2), 13).unwrap();
        to_marking(&mut s);
        mark(&mut s, "p1", 9);
        mark(&mut s, "p2", 10);
        let m = G::moments(&s, "p1");
        assert_eq!(m.len(), 1);
        assert_eq!((m[0].by.as_str(), m[0].text.as_str()), ("p2", "All 10 flags right"));
    }

    #[test]
    fn bots_remember_the_first_flags_best() {
        assert!((recall(0, 10) - 0.8).abs() < 1e-9);
        assert!(recall(5, 10) < 0.45 && recall(9, 10) > recall(5, 10));
        let mut total = 0;
        for seed in 0..200 {
            let mut rng = Rng::new(seed);
            let (shown, grid) = deal(&mut rng, 10);
            let plan = bot_plan(&mut rng, &shown, &grid);
            assert_eq!(plan.len(), 10);
            assert!(plan.iter().all(|f| grid.contains(f)));
            total += plan.iter().filter(|f| shown.contains(f)).count();
        }
        let mean = total as f64 / 200.0;
        assert!((4.0..7.0).contains(&mean), "bots score about half: {mean}");
    }

    #[test]
    fn thousand_bot_games() {
        for n in 2..=4 {
            bot_games_with::<G>(1000, n, 5_000);
        }
    }

    #[test]
    fn replay_moments_are_rare_but_happen() {
        let stats = moment_stats::<G>(500, 4, 5_000);
        assert!(stats.with_any > 0, "never: {stats:?}");
        assert!(stats.with_any * 4 <= stats.games, "too common: {stats:?}");
        assert!(stats.most <= 2, "too many in one game: {stats:?}");
    }
}
