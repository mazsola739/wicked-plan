//! Gradation (prison game, 3 seats). Rules page: docs/games/gradation.md
//!
//! Two seats duel while the third waits. Each duellist fills 7 shaded containers with secret,
//! ascending number cubes (sum at most 30); then 7 rounds: the leader puts one container forward,
//! the other sees only its shade and answers. The first seat to win two duels in a row wins.

use serde::{Deserialize, Serialize};

use crate::game::{Game, GameInfo, Moment, Moments, PlayerResult, rank_by_score};
use crate::rng::Rng;

pub const SLOTS: usize = 7;
pub const MAX_SUM: u32 = 30;
/// A seat owns two cubes of each number 0–9.
pub const COPIES: usize = 2;
pub const FILL_MS: i64 = 300_000;
pub const MAX_DUELS: u32 = 7;
pub const IN_A_ROW: u32 = 2;
/// Shade by depth from the nearest end: dark, mid, light, white.
pub const SHADES: [&str; 4] = ["dark", "mid", "light", "white"];

pub type Lineup = [u8; SLOTS];

/// Depth of a container from the nearest end (0 dark … 3 white).
pub fn depth(slot: usize) -> usize {
    slot.min(SLOTS - 1 - slot)
}

/// Whether a line-up is allowed: cubes 0–9, at most two of each, ascending, sum at most 30.
pub fn check_lineup(cubes: &Lineup) -> Result<(), String> {
    if cubes.iter().any(|&c| c > 9) {
        return Err("Cubes run from 0 to 9".into());
    }
    if cubes.windows(2).any(|w| w[0] > w[1]) {
        return Err("The numbers must run from small to large".into());
    }
    if cubes.iter().map(|&c| u32::from(c)).sum::<u32>() > MAX_SUM {
        return Err("The sum is above 30".into());
    }
    if (0..=9).any(|n| cubes.iter().filter(|&&c| c == n).count() > COPIES) {
        return Err("You have only two cubes of each number".into());
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Fill,
    Lead,
    Answer,
    Over,
}

#[derive(Clone, Debug)]
pub struct Seat {
    pub id: String,
    pub lineup: Option<Lineup>,
    pub used: [bool; SLOTS],
    /// Round points over all duels.
    pub points: i64,
    pub duel_wins: u32,
}

#[derive(Clone, Debug)]
pub struct Round {
    pub leader: usize,
    pub lead_slot: usize,
    pub lead_value: u8,
    pub answerer: usize,
    pub answer_slot: usize,
    pub answer_value: u8,
    pub winner: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct DuelLog {
    pub pair: [usize; 2],
    pub score: [u32; 2],
    pub winner: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct State {
    pub seats: Vec<Seat>,
    pub rng: Rng,
    pub phase: Phase,
    /// The current duel, 1-based (a tied duel played again counts as a new one).
    pub duel: u32,
    /// The two duellists; `score` follows the same order.
    pub pair: [usize; 2],
    pub score: [u32; 2],
    pub leader: usize,
    /// The container the leader put forward, waiting for the answer.
    pub pending: Option<usize>,
    pub rounds: Vec<Round>,
    pub last_rounds: Vec<Round>,
    pub duels: Vec<DuelLog>,
    pub time_left_ms: i64,
    /// The seat on a winning run and how many duels in a row it has won.
    pub streak: Option<(usize, u32)>,
    /// Whether each duellist has been 0:3 down in this duel.
    pub was_down: [bool; 2],
    pub winner: Option<usize>,
    /// Replay moments: a 0 sacrificed to a 9, a 9 meeting a 9, a duel won by one point, a duel won from 0:3.
    pub moments: Moments,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Move {
    Fill { cubes: Lineup },
    Lead { container: usize },
    Answer { container: usize },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotView {
    pub shade: &'static str,
    pub value: u8,
    pub used: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuellistView {
    pub id: String,
    pub score: u32,
    pub filled: bool,
    /// Unused containers by shade: dark, mid, light, white.
    pub left: [u8; 4],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundView {
    pub leader: String,
    pub lead_shade: &'static str,
    pub lead_value: u8,
    pub answerer: String,
    pub answer_shade: &'static str,
    pub answer_value: u8,
    pub winner: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuelView {
    pub a: String,
    pub b: String,
    pub score_a: u32,
    pub score_b: u32,
    pub winner: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeatView {
    pub id: String,
    pub points: i64,
    pub duel_wins: u32,
    /// Duels won in a row right now (only the seat on a run has more than 0).
    pub streak: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub phase: Phase,
    pub duel: u32,
    pub max_duels: u32,
    /// The round being played, 1–7.
    pub round: usize,
    pub rounds_per_duel: usize,
    pub me: String,
    /// Whether you play this duel (otherwise you watch).
    pub playing: bool,
    /// Your line-up (empty until you have filled, or when you sit out).
    pub lineup: Vec<SlotView>,
    pub duellists: Vec<DuellistView>,
    pub leader: String,
    /// The shade of the container the leader put forward, until it is answered.
    pub pending: Option<&'static str>,
    /// Your own pending container (when you lead).
    pub pending_slot: Option<usize>,
    pub turn: Vec<String>,
    pub rounds: Vec<RoundView>,
    pub last_rounds: Vec<RoundView>,
    pub duels: Vec<DuelView>,
    pub seats: Vec<SeatView>,
    pub time_left_ms: i64,
    pub fill_ms: i64,
    pub max_sum: u32,
    pub over: bool,
    pub winner: Option<String>,
}

/// A spread line-up for a bot: a few small, a few big, summing to 27–30.
fn bot_lineup(rng: &mut Rng) -> Lineup {
    for _ in 0..2_000 {
        let mut v = [0u8; SLOTS];
        for c in &mut v {
            *c = rng.int(0, 9) as u8;
        }
        v.sort_unstable();
        let sum: u32 = v.iter().map(|&c| u32::from(c)).sum();
        if sum >= 27 && v[0] <= 2 && v[SLOTS - 1] >= 7 && check_lineup(&v).is_ok() {
            return v;
        }
    }
    [0, 1, 2, 4, 6, 8, 9]
}

impl State {
    fn other(&self, seat: usize) -> usize {
        if self.pair[0] == seat { self.pair[1] } else { self.pair[0] }
    }

    fn side(&self, seat: usize) -> Option<usize> {
        self.pair.iter().position(|&p| p == seat)
    }

    fn start_duel(&mut self) {
        self.duel += 1;
        self.phase = Phase::Fill;
        self.time_left_ms = FILL_MS;
        self.score = [0, 0];
        self.pending = None;
        self.was_down = [false, false];
        if !self.rounds.is_empty() {
            self.last_rounds = std::mem::take(&mut self.rounds);
        }
        for &p in &self.pair {
            self.seats[p].lineup = None;
            self.seats[p].used = [false; SLOTS];
        }
    }

    fn fill(&mut self, seat: usize, cubes: Lineup) {
        self.seats[seat].lineup = Some(cubes);
        if self.pair.iter().all(|&p| self.seats[p].lineup.is_some()) {
            self.phase = Phase::Lead;
        }
    }

    fn value(&self, seat: usize, slot: usize) -> u8 {
        self.seats[seat].lineup.map_or(0, |l| l[slot])
    }

    fn resolve(&mut self, answer_slot: usize) {
        let Some(lead_slot) = self.pending.take() else { return };
        let leader = self.leader;
        let answerer = self.other(leader);
        let (lv, av) = (self.value(leader, lead_slot), self.value(answerer, answer_slot));
        self.seats[leader].used[lead_slot] = true;
        self.seats[answerer].used[answer_slot] = true;
        let winner = match lv.cmp(&av) {
            std::cmp::Ordering::Greater => Some(leader),
            std::cmp::Ordering::Less => Some(answerer),
            std::cmp::Ordering::Equal => None,
        };
        if let Some(w) = winner {
            let side = self.side(w).unwrap_or(0);
            self.score[side] += 1;
            self.seats[w].points += 1;
            self.leader = w;
        }
        if lv == 9 && av == 9 {
            let by = self.seats[answerer].id.clone();
            self.moments.push(&by, "9 meets 9: the biggest numbers draw");
        }
        for (zero, nine) in [(leader, answerer), (answerer, leader)] {
            if self.value(zero, if zero == leader { lead_slot } else { answer_slot }) == 0
                && self.value(nine, if nine == leader { lead_slot } else { answer_slot }) == 9
            {
                let (by, to) = (self.seats[zero].id.clone(), self.seats[nine].id.clone());
                self.moments.push(&by, format!("A 0 thrown to {{{to}}}'s 9"));
            }
        }
        for side in 0..2 {
            if self.score[side] == 0 && self.score[1 - side] >= 3 {
                self.was_down[side] = true;
            }
        }
        self.rounds.push(Round { leader, lead_slot, lead_value: lv, answerer, answer_slot, answer_value: av, winner });
        if self.rounds.len() == SLOTS {
            self.end_duel();
        } else {
            self.phase = Phase::Lead;
        }
    }

    fn end_duel(&mut self) {
        let [a, b] = self.score;
        let winner = match a.cmp(&b) {
            std::cmp::Ordering::Greater => Some(self.pair[0]),
            std::cmp::Ordering::Less => Some(self.pair[1]),
            std::cmp::Ordering::Equal => None,
        };
        self.duels.push(DuelLog { pair: self.pair, score: self.score, winner });
        if let Some(w) = winner {
            let side = self.side(w).unwrap_or(0);
            self.seats[w].duel_wins += 1;
            let run = match self.streak {
                Some((s, n)) if s == w => n + 1,
                _ => 1,
            };
            self.streak = Some((w, run));
            let id = self.seats[w].id.clone();
            let (won, lost) = (self.score[side], self.score[1 - side]);
            // Most duels are close: only a deciding duel won 4:3 (every round decided) is a moment.
            if won == lost + 1 && won + lost == SLOTS as u32 && run >= IN_A_ROW {
                self.moments.push(&id, format!("Deciding duel won by a single point, {won}:{lost}"));
            }
            if self.was_down[side] {
                self.moments.push(&id, format!("Duel won from 0:3 down, {won}:{lost}"));
            }
            if run >= IN_A_ROW {
                self.winner = Some(w);
                self.finish();
                return;
            }
        }
        if self.duel >= MAX_DUELS {
            self.finish();
            return;
        }
        if let Some(w) = winner {
            // The winner plays the seat that sat out and leads round 1.
            let sitter = (0..self.seats.len()).find(|i| !self.pair.contains(i)).unwrap_or(0);
            self.pair = [w, sitter];
            self.leader = w;
        }
        // A tied duel is played again by the same pair with the same leader.
        self.start_duel();
    }

    fn finish(&mut self) {
        self.phase = Phase::Over;
        self.pending = None;
        self.time_left_ms = 0;
    }

    fn round_view(&self, r: &Round) -> RoundView {
        RoundView {
            leader: self.seats[r.leader].id.clone(),
            lead_shade: SHADES[depth(r.lead_slot)],
            lead_value: r.lead_value,
            answerer: self.seats[r.answerer].id.clone(),
            answer_shade: SHADES[depth(r.answer_slot)],
            answer_value: r.answer_value,
            winner: r.winner.map(|w| self.seats[w].id.clone()),
        }
    }

    fn unused(&self, seat: usize) -> Vec<usize> {
        (0..SLOTS).filter(|&i| !self.seats[seat].used[i]).collect()
    }
}

pub struct Gradation;

impl Game for Gradation {
    type State = State;
    type Move = Move;
    type View = View;

    fn info() -> GameInfo {
        GameInfo {
            id: "gradation",
            kind: "prison",
            difficulty: "medium",
            tags: &["bluff-deduction", "strategy-territory"],
            min_players: 3,
            max_players: 3,
            name: "Gradation",
            short: "Fill 7 shaded containers with secret ascending number cubes, then duel round by round; first to win two duels in a row wins.",
        }
    }

    fn setup(players: &[String], seed: u64) -> Result<State, String> {
        if players.len() != 3 {
            return Err("Gradation needs 3 players".into());
        }
        let mut rng = Rng::new(seed);
        // Lots: two seats play the first duel and one of them leads.
        let mut order = [0usize, 1, 2];
        rng.shuffle(&mut order);
        let seats = players.iter().map(|id| Seat { id: id.clone(), lineup: None, used: [false; SLOTS], points: 0, duel_wins: 0 }).collect();
        let mut s = State {
            seats,
            rng,
            phase: Phase::Fill,
            duel: 0,
            pair: [order[0], order[1]],
            score: [0, 0],
            leader: order[0],
            pending: None,
            rounds: Vec::new(),
            last_rounds: Vec::new(),
            duels: Vec::new(),
            time_left_ms: FILL_MS,
            streak: None,
            was_down: [false, false],
            winner: None,
            moments: Moments::default(),
        };
        s.start_duel();
        Ok(s)
    }

    fn apply_move(s: &mut State, player: &str, mv: Move) -> Result<(), String> {
        if s.phase == Phase::Over {
            return Err("Game is over".into());
        }
        let seat = s.seats.iter().position(|x| x.id == player).ok_or("Not in this game")?;
        if s.side(seat).is_none() {
            return Err("You sit out this duel".into());
        }
        match (mv, s.phase) {
            (Move::Fill { cubes }, Phase::Fill) => {
                if s.seats[seat].lineup.is_some() {
                    return Err("Your line-up is set".into());
                }
                check_lineup(&cubes)?;
                s.fill(seat, cubes);
                Ok(())
            }
            (Move::Lead { container }, Phase::Lead) => {
                if seat != s.leader {
                    return Err("Not your lead".into());
                }
                if container >= SLOTS || s.seats[seat].used[container] {
                    return Err("That container is used".into());
                }
                s.pending = Some(container);
                s.phase = Phase::Answer;
                Ok(())
            }
            (Move::Answer { container }, Phase::Answer) => {
                if seat == s.leader {
                    return Err("Wait for the answer".into());
                }
                if container >= SLOTS || s.seats[seat].used[container] {
                    return Err("That container is used".into());
                }
                s.resolve(container);
                Ok(())
            }
            _ => Err("Not now".into()),
        }
    }

    fn tick(s: &mut State, ms: u64) {
        if s.phase != Phase::Fill {
            return;
        }
        s.time_left_ms -= ms as i64;
        if s.time_left_ms <= 0 {
            // Time is up: whoever has not filled gets a spread line-up.
            for p in s.pair {
                if s.seats[p].lineup.is_none() {
                    let l = bot_lineup(&mut s.rng);
                    s.fill(p, l);
                }
            }
        }
    }

    fn view_for(s: &State, player: &str) -> View {
        let me = s.seats.iter().position(|x| x.id == player);
        let playing = me.is_some_and(|m| s.side(m).is_some()) && s.phase != Phase::Over;
        let lineup = match me.and_then(|m| s.seats[m].lineup.map(|l| (m, l))) {
            Some((m, l)) if playing => {
                (0..SLOTS).map(|i| SlotView { shade: SHADES[depth(i)], value: l[i], used: s.seats[m].used[i] }).collect()
            }
            _ => Vec::new(),
        };
        let duellists = s
            .pair
            .iter()
            .enumerate()
            .map(|(side, &p)| {
                let mut left = [0u8; 4];
                for i in s.unused(p) {
                    left[depth(i)] += 1;
                }
                DuellistView { id: s.seats[p].id.clone(), score: s.score[side], filled: s.seats[p].lineup.is_some(), left }
            })
            .collect();
        let name = |i: usize| s.seats[i].id.clone();
        View {
            phase: s.phase,
            duel: s.duel,
            max_duels: MAX_DUELS,
            round: (s.rounds.len() + 1).min(SLOTS),
            rounds_per_duel: SLOTS,
            me: player.to_string(),
            playing,
            lineup,
            duellists,
            leader: name(s.leader),
            pending: s.pending.map(|p| SHADES[depth(p)]),
            pending_slot: s.pending.filter(|_| me == Some(s.leader)),
            turn: Self::to_move(s),
            rounds: s.rounds.iter().map(|r| s.round_view(r)).collect(),
            last_rounds: s.last_rounds.iter().map(|r| s.round_view(r)).collect(),
            duels: s
                .duels
                .iter()
                .map(|d| DuelView {
                    a: name(d.pair[0]),
                    b: name(d.pair[1]),
                    score_a: d.score[0],
                    score_b: d.score[1],
                    winner: d.winner.map(name),
                })
                .collect(),
            seats: s
                .seats
                .iter()
                .enumerate()
                .map(|(i, x)| SeatView {
                    id: x.id.clone(),
                    points: x.points,
                    duel_wins: x.duel_wins,
                    streak: s.streak.filter(|&(w, _)| w == i).map_or(0, |(_, n)| n),
                })
                .collect(),
            time_left_ms: if s.phase == Phase::Fill { s.time_left_ms.max(0) } else { 0 },
            fill_ms: FILL_MS,
            max_sum: MAX_SUM,
            over: s.phase == Phase::Over,
            winner: s.winner.map(name),
        }
    }

    fn is_over(s: &State) -> bool {
        s.phase == Phase::Over
    }

    fn results(s: &State) -> Vec<PlayerResult> {
        let all: Vec<(String, i64)> = s.seats.iter().map(|x| (x.id.clone(), x.points)).collect();
        let Some(w) = s.winner else { return rank_by_score(&all) };
        // The winner first; the other two by round points.
        let others: Vec<(String, i64)> = all.iter().enumerate().filter(|&(i, _)| i != w).map(|(_, x)| x.clone()).collect();
        let mut out = vec![PlayerResult { player_id: all[w].0.clone(), rank: 1, points: all[w].1 }];
        out.extend(rank_by_score(&others).into_iter().map(|r| PlayerResult { rank: r.rank + 1, ..r }));
        out
    }

    fn to_move(s: &State) -> Vec<String> {
        match s.phase {
            Phase::Over => Vec::new(),
            Phase::Fill => s.pair.iter().filter(|&&p| s.seats[p].lineup.is_none()).map(|&p| s.seats[p].id.clone()).collect(),
            Phase::Lead => vec![s.seats[s.leader].id.clone()],
            Phase::Answer => vec![s.seats[s.other(s.leader)].id.clone()],
        }
    }

    fn moments(s: &State, player: &str) -> Vec<Moment> {
        s.moments.for_seat(player)
    }

    fn bot_move(s: &State, player: &str, seed: u64) -> Move {
        let mut rng = Rng::new(seed);
        let Some(me) = s.seats.iter().position(|x| x.id == player) else {
            return Move::Lead { container: 0 };
        };
        if s.phase == Phase::Fill {
            return Move::Fill { cubes: bot_lineup(&mut rng) };
        }
        let Some(side) = s.side(me) else { return Move::Lead { container: 0 } };
        let opp = s.other(me);
        let mine = s.unused(me);
        if mine.is_empty() {
            return Move::Lead { container: 0 };
        }
        let val = |i: usize| s.value(me, i);
        // Mine, lowest first (equal numbers: the outer container first).
        let mut by_value = mine.clone();
        by_value.sort_by_key(|&i| (val(i), depth(i)));
        let lowest = by_value[0];
        let top = by_value[by_value.len() - 1];
        // What it knows of the opponent: the cubes it has shown this duel.
        let shown: Vec<(usize, u8)> =
            s.rounds.iter().map(|r| if r.leader == opp { (r.lead_slot, r.lead_value) } else { (r.answer_slot, r.answer_value) }).collect();
        let opp_left = s.unused(opp).len().max(1) as u32;
        let budget = MAX_SUM.saturating_sub(shown.iter().map(|&(_, v)| u32::from(v)).sum());
        let opp_max = budget.min(9) as u8;
        let average = budget as f64 / f64::from(opp_left);
        let rounds_left = (SLOTS - s.rounds.len()) as u32;
        let behind = s.score[side] < s.score[1 - side];

        if s.phase == Phase::Lead {
            // A sure win, or the opponent has few high cubes left: lead the top number.
            if val(top) > opp_max || average < 3.0 {
                return Move::Lead { container: top };
            }
            // Behind near the end: the saved 9 leads.
            if behind && rounds_left <= 3 && val(top) == 9 {
                return Move::Lead { container: top };
            }
            let pick = if rng.next_f64() < 0.6 { by_value[by_value.len() / 2] } else { lowest };
            return Move::Lead { container: pick };
        }

        // Answer: only the shade of the lead is known.
        let lead_depth = s.pending.map_or(3, depth);
        let likely_big = if lead_depth == 0 {
            let dark_shown: Vec<u8> = shown.iter().filter(|&&(slot, _)| depth(slot) == 0).map(|&(_, v)| v).collect();
            match dark_shown.as_slice() {
                // The other dark end is left: big if the shown one was the small end.
                [v] => *v < 5 && opp_max >= 7,
                // Both dark ends unseen: big unless the big numbers are probably gone.
                [] => opp_max >= 7 && shown.iter().filter(|&&(_, v)| v >= 7).count() < 2 && rng.next_f64() < 0.6,
                _ => false,
            }
        } else {
            false
        };
        if likely_big {
            // Against a likely 9: sacrifice the lowest.
            return Move::Answer { container: lowest };
        }
        let estimate = if lead_depth == 0 {
            // The small end: about the smallest number it has shown, or 2.
            shown.iter().map(|&(_, v)| v).min().unwrap_or(2).min(2)
        } else {
            average.round() as u8
        };
        let beat = by_value.iter().copied().find(|&i| val(i) > estimate);
        Move::Answer { container: beat.unwrap_or(lowest) }
    }
}

pub type Rules = Gradation;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::testing::{bot_games_with, moment_stats};

    fn players() -> Vec<String> {
        (1..=3).map(|i| format!("p{i}")).collect()
    }

    fn id(s: &State, seat: usize) -> String {
        s.seats[seat].id.clone()
    }

    /// Both duellists fill these line-ups (the first side `a`, the second `b`).
    fn fill(s: &mut State, a: Lineup, b: Lineup) {
        let (pa, pb) = (id(s, s.pair[0]), id(s, s.pair[1]));
        Gradation::apply_move(s, &pa, Move::Fill { cubes: a }).unwrap();
        Gradation::apply_move(s, &pb, Move::Fill { cubes: b }).unwrap();
    }

    /// One round: the leader puts `lead` forward, the other answers with `answer`.
    fn round(s: &mut State, lead: usize, answer: usize) {
        let l = id(s, s.leader);
        let a = id(s, s.other(s.leader));
        Gradation::apply_move(s, &l, Move::Lead { container: lead }).unwrap();
        Gradation::apply_move(s, &a, Move::Answer { container: answer }).unwrap();
    }

    #[test]
    fn shades_repeat_from_both_ends() {
        let shades: Vec<&str> = (0..SLOTS).map(|i| SHADES[depth(i)]).collect();
        assert_eq!(shades, ["dark", "mid", "light", "white", "light", "mid", "dark"]);
    }

    #[test]
    fn line_ups_are_checked() {
        assert!(check_lineup(&[0, 1, 2, 4, 6, 8, 9]).is_ok());
        assert!(check_lineup(&[0, 0, 4, 4, 5, 8, 9]).is_ok());
        assert!(check_lineup(&[0, 1, 2, 4, 6, 9, 9]).is_err(), "sum 31");
        assert!(check_lineup(&[1, 0, 2, 4, 6, 8, 9]).is_err(), "not ascending");
        assert!(check_lineup(&[1, 1, 1, 4, 6, 8, 9]).is_err(), "three 1s");
        assert!(check_lineup(&[0, 1, 2, 4, 6, 8, 10]).is_err());
        let mut s = Gradation::setup(&players(), 1).unwrap();
        let p = id(&s, s.pair[0]);
        assert!(Gradation::apply_move(&mut s, &p, Move::Fill { cubes: [3, 3, 3, 3, 3, 3, 3] }).is_err());
        assert!(s.seats[s.pair[0]].lineup.is_none());
    }

    #[test]
    fn the_third_seat_waits_and_sees_no_secret() {
        let mut s = Gradation::setup(&players(), 2).unwrap();
        let sitter = (0..3).find(|i| !s.pair.contains(i)).unwrap();
        let sid = id(&s, sitter);
        assert!(Gradation::apply_move(&mut s, &sid, Move::Fill { cubes: [0, 1, 2, 4, 6, 8, 9] }).is_err());
        assert_eq!(Gradation::to_move(&s).len(), 2);
        fill(&mut s, [0, 1, 2, 4, 6, 8, 9], [1, 2, 3, 4, 5, 6, 9]);
        assert_eq!(s.phase, Phase::Lead);
        let leader = s.leader;
        let l = id(&s, leader);
        Gradation::apply_move(&mut s, &l, Move::Lead { container: 6 }).unwrap();
        let answerer = id(&s, s.other(leader));
        let v = Gradation::view_for(&s, &answerer);
        assert_eq!(v.pending, Some("dark"));
        assert_eq!(v.pending_slot, None);
        assert_eq!(v.lineup.len(), SLOTS);
        // Neither the answerer's view nor the sitter's holds the other line-up.
        let json = serde_json::to_string(&Gradation::view_for(&s, &sid)).unwrap();
        assert!(Gradation::view_for(&s, &sid).lineup.is_empty() && !Gradation::view_for(&s, &sid).playing);
        assert!(json.contains("\"left\":[2,2,2,1]"));
        assert!(Gradation::view_for(&s, &l).pending_slot == Some(6));
    }

    #[test]
    fn rounds_score_and_the_winner_leads() {
        let mut s = Gradation::setup(&players(), 3).unwrap();
        let [a, b] = s.pair;
        s.leader = a;
        fill(&mut s, [0, 1, 2, 4, 6, 8, 9], [1, 2, 3, 4, 5, 6, 9]);
        // a leads 9, b answers 1: a scores and leads again.
        round(&mut s, 6, 0);
        assert_eq!((s.score, s.leader), ([1, 0], a));
        // a leads 4, b answers 4: a draw, a still leads.
        round(&mut s, 3, 3);
        assert_eq!((s.score, s.leader), ([1, 0], a));
        // a leads 0, b answers 2: b scores and leads.
        round(&mut s, 0, 1);
        assert_eq!((s.score, s.leader), ([1, 1], b));
        let bid = id(&s, b);
        assert!(Gradation::apply_move(&mut s, &bid, Move::Lead { container: 0 }).is_err(), "used");
        assert_eq!(s.seats[b].points, 1);
    }

    /// Plays a whole duel the first side wins 6:1.
    fn win_duel(s: &mut State) -> usize {
        let w = s.pair[0];
        s.leader = w;
        fill(s, [3, 3, 4, 4, 5, 5, 6], [0, 0, 1, 1, 2, 2, 9]);
        for (lead, answer) in [(0, 6), (0, 1), (2, 1), (3, 2), (4, 3), (5, 4), (6, 5)] {
            round(s, lead, answer);
        }
        w
    }

    #[test]
    fn two_duels_in_a_row_win_the_game() {
        let mut s = Gradation::setup(&players(), 4).unwrap();
        let sitter = (0..3).find(|i| !s.pair.contains(i)).unwrap();
        let w = win_duel(&mut s);
        assert_eq!(s.phase, Phase::Fill);
        assert_eq!(s.duel, 2);
        // The winner plays the seat that sat out and leads.
        assert_eq!((s.pair, s.leader), ([w, sitter], w));
        assert_eq!(s.streak, Some((w, 1)));
        assert_eq!(s.last_rounds.len(), SLOTS);
        let w2 = win_duel(&mut s);
        assert_eq!(w2, w);
        assert!(Gradation::is_over(&s));
        let r = Gradation::results(&s);
        assert_eq!(r[0].player_id, id(&s, w));
        assert_eq!(r[0].rank, 1);
        assert!(r.iter().skip(1).all(|x| x.rank >= 2));
    }

    #[test]
    fn a_tied_duel_is_played_again() {
        let mut s = Gradation::setup(&players(), 5).unwrap();
        let pair = s.pair;
        let leader = s.leader;
        let same = [0, 1, 2, 4, 6, 8, 9];
        fill(&mut s, same, same);
        for i in 0..SLOTS {
            round(&mut s, i, i);
        }
        assert_eq!((s.duel, s.pair, s.leader, s.phase), (2, pair, leader, Phase::Fill));
        assert_eq!(s.streak, None);
        // 9 meets 9 is a moment.
        assert!(Gradation::moments(&s, "p1").iter().any(|m| m.text == "9 meets 9: the biggest numbers draw"));
    }

    #[test]
    fn fill_clock_fills_for_whoever_is_late() {
        let mut s = Gradation::setup(&players(), 6).unwrap();
        let p = id(&s, s.pair[0]);
        Gradation::apply_move(&mut s, &p, Move::Fill { cubes: [0, 1, 2, 4, 6, 8, 9] }).unwrap();
        Gradation::tick(&mut s, (FILL_MS - 1) as u64);
        assert_eq!(s.phase, Phase::Fill);
        Gradation::tick(&mut s, 1);
        assert_eq!(s.phase, Phase::Lead);
        assert!(check_lineup(&s.seats[s.pair[1]].lineup.unwrap()).is_ok());
        assert_eq!(s.seats[s.pair[0]].lineup, Some([0, 1, 2, 4, 6, 8, 9]));
    }

    #[test]
    fn seven_duels_without_a_run_end_on_points() {
        let mut s = Gradation::setup(&players(), 7).unwrap();
        let same = [0, 1, 2, 4, 6, 8, 9];
        for _ in 0..MAX_DUELS {
            fill(&mut s, same, same);
            for i in 0..SLOTS {
                round(&mut s, i, i);
            }
        }
        assert!(Gradation::is_over(&s));
        assert!(s.winner.is_none());
        assert!(Gradation::results(&s).iter().all(|r| r.rank == 1));
    }

    #[test]
    fn bot_line_ups_are_legal_and_spread() {
        let mut rng = Rng::new(9);
        for _ in 0..500 {
            let l = bot_lineup(&mut rng);
            assert!(check_lineup(&l).is_ok());
            assert!(l.iter().map(|&c| u32::from(c)).sum::<u32>() >= 27);
        }
    }

    #[test]
    fn bot_sacrifices_against_a_likely_nine_and_leads_its_top_late() {
        let mut s = Gradation::setup(&players(), 8).unwrap();
        let [a, b] = s.pair;
        s.leader = a;
        fill(&mut s, [0, 1, 2, 4, 6, 8, 9], [1, 2, 3, 4, 5, 6, 9]);
        // a shows its small dark end (0) and loses; b leads 1, a answers 2 and leads again.
        round(&mut s, 0, 1);
        round(&mut s, 0, 2);
        assert_eq!(s.leader, a);
        // a puts its other dark container (the 9) forward: b sacrifices its lowest, the 3.
        let aid = id(&s, a);
        Gradation::apply_move(&mut s, &aid, Move::Lead { container: 6 }).unwrap();
        match Gradation::bot_move(&s, &id(&s, b), 1) {
            Move::Answer { container } => assert_eq!(container, 2),
            _ => panic!("expected an answer"),
        }

        let mut s = Gradation::setup(&players(), 9).unwrap();
        let a = s.pair[0];
        s.leader = a;
        fill(&mut s, [3, 3, 4, 4, 5, 5, 6], [1, 2, 3, 3, 4, 8, 9]);
        round(&mut s, 0, 6); // 3 v 9: b leads
        round(&mut s, 5, 1); // 8 v 3: b leads
        round(&mut s, 4, 2); // 4 v 4: draw, b leads
        round(&mut s, 3, 3); // 3 v 4: a leads
        assert_eq!(s.leader, a);
        // b has at most 6 left over three cubes: a leads its top number.
        match Gradation::bot_move(&s, &id(&s, a), 1) {
            Move::Lead { container } => assert_eq!(container, 6),
            _ => panic!("expected a lead"),
        }
    }

    #[test]
    fn a_zero_thrown_to_a_nine_is_a_moment() {
        let mut s = Gradation::setup(&players(), 10).unwrap();
        let [a, b] = s.pair;
        s.leader = a;
        fill(&mut s, [0, 1, 2, 4, 6, 8, 9], [0, 2, 3, 4, 5, 6, 9]);
        round(&mut s, 6, 0);
        let m = Gradation::moments(&s, "p1");
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].by, id(&s, b));
        assert_eq!(m[0].text, format!("A 0 thrown to {{{}}}'s 9", id(&s, a)));
    }

    #[test]
    fn a_comeback_from_zero_three_by_one_point_makes_moments() {
        let mut s = Gradation::setup(&players(), 11).unwrap();
        let [a, b] = s.pair;
        s.leader = a;
        // b has won the duel before this one.
        s.streak = Some((b, 1));
        fill(&mut s, [0, 0, 1, 1, 8, 9, 9], [0, 2, 3, 4, 5, 6, 7]);
        for (lead, answer) in [(6, 0), (5, 1), (4, 2), (0, 3), (4, 1), (5, 2), (6, 3)] {
            round(&mut s, lead, answer);
        }
        assert_eq!(s.duels[0].score, [3, 4]);
        assert_eq!(s.winner, Some(b));
        let texts: Vec<String> = Gradation::moments(&s, "p3").into_iter().filter(|m| m.by == id(&s, b)).map(|m| m.text).collect();
        assert!(texts.contains(&"Deciding duel won by a single point, 4:3".to_string()));
        assert!(texts.contains(&"Duel won from 0:3 down, 4:3".to_string()));
    }

    #[test]
    fn bot_games_end() {
        bot_games_with::<Gradation>(1_000, 3, 3_000);
    }

    #[test]
    fn replay_moments_are_rare_but_happen() {
        let stats = moment_stats::<Gradation>(300, 3, 3_000);
        assert!(stats.with_any * 4 >= stats.games, "too rare: {stats:?}");
        assert!(stats.with_any * 10 <= stats.games * 8, "too common: {stats:?}");
        assert!(stats.most <= 6, "too many in one game: {stats:?}");
    }
}
