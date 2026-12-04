//! Hit, Stay (main match, 3–5 seats). Rules page: docs/games/hit-stay.md
//!
//! Every round a die sets a limit (5–12). Three number cards face down, one of
//! them shown, a betting round, hit or stay (hits face up), a second betting
//! round, then the total closest to the limit without going over wins the pot.
//! The last player with chips wins the game.

use serde::{Deserialize, Serialize};

use crate::game::{Game, GameInfo, Moment, Moments, PlayerResult, rank_by_score};
use crate::rng::Rng;

pub const START_CHIPS: i64 = 30;
pub const ROUNDS: usize = 30;
pub const MAX_RAISES: u32 = 3;
pub const MAX_CARDS: usize = 8;
/// A raise of this much or more is a "big bet" the bots remember.
pub const BIG_RAISE: i64 = 3;

/// A card is its value, -1 to 7.
pub type Card = i8;

/// The 35-card deck: one 7, two 6, … seven 1, and seven -1.
pub fn deck() -> Vec<Card> {
    let mut d = Vec::with_capacity(35);
    for v in 1..=7i8 {
        d.extend(std::iter::repeat_n(v, (8 - v) as usize));
    }
    d.extend(std::iter::repeat_n(-1, 7));
    d
}

/// The ante of a round (1-based): 1, rising by 1 every 10 rounds.
pub fn ante(round: usize) -> i64 {
    1 + (round.max(1) as i64 - 1) / 10
}

fn sum(cards: &[Card]) -> i64 {
    cards.iter().map(|&c| i64::from(c)).sum()
}

/// How good a final hand is, bigger is better: within the limit beats over it, then the
/// closer total, then more cards. Equal keys are a draw.
fn hand_key(total: i64, cards: usize, limit: i64) -> (bool, i64, usize) {
    if total > limit { (false, 0, 0) } else { (true, total - limit, cards) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Show,
    Bet1,
    Hit,
    Bet2,
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Ante,
    Check,
    Call,
    Raise,
    Fold,
    Hit,
    Stay,
}

/// What a seat's big bets turned out to be at showdowns (public: every hand there is shown).
#[derive(Clone, Copy, Debug, Default)]
pub struct Read {
    pub big: u32,
    pub strong: u32,
}

#[derive(Clone, Debug)]
pub struct Seat {
    pub id: String,
    pub chips: i64,
    /// The three dealt cards (face down), then the hits (face up).
    pub cards: Vec<Card>,
    /// Which of the three dealt cards is shown.
    pub shown: Option<usize>,
    pub in_hand: bool,
    /// Chips put in this round, both betting rounds together.
    pub bet: i64,
    pub acted: bool,
    pub stayed: bool,
    pub last: Option<Action>,
    /// Made a big raise this round.
    pub big_bet: bool,
    /// Ordering key of the exit (earlier exits are smaller); None while still in the game.
    pub exit: Option<usize>,
    pub read: Read,
}

impl Seat {
    fn alive(&self) -> bool {
        self.exit.is_none()
    }

    /// The face-up cards: the shown one, then the hits.
    fn open(&self) -> Vec<Card> {
        let mut out: Vec<Card> = self.shown.map(|i| self.cards[i]).into_iter().collect();
        out.extend(self.cards.iter().skip(3));
        out
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShownHand {
    pub id: String,
    pub cards: Vec<Card>,
    pub total: i64,
    pub over: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundLog {
    pub round: usize,
    pub limit: i64,
    pub pot: i64,
    pub winners: Vec<String>,
    /// Empty when everyone else folded (no showdown).
    pub shown: Vec<ShownHand>,
    /// Seats that went out at the end of this round.
    pub out: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct HsState {
    pub seats: Vec<Seat>,
    pub rng: Rng,
    pub phase: Phase,
    pub round: usize,
    pub first: usize,
    pub actor: usize,
    pub limit: i64,
    pub deck: Vec<Card>,
    pub pot: i64,
    pub raises: u32,
    pub log: Vec<RoundLog>,
    /// Replay moments: a winning bluff (only the bluffer sees it), an exact hit on the
    /// limit for a pot of 30 or more, all in and over the limit.
    pub moments: Moments,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum HsMove {
    Call,
    Raise {
        amount: i64,
    },
    Fold,
    Hit,
    Stay,
    /// `card`: which of your three dealt cards (0–2) to show.
    Show {
        card: usize,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeatView {
    pub id: String,
    pub chips: i64,
    pub bet: i64,
    pub in_hand: bool,
    pub out: bool,
    pub last: Option<Action>,
    pub first: bool,
    pub to_act: bool,
    /// The shown card, once chosen.
    pub shown: Option<Card>,
    /// Hits, face up.
    pub hits: Vec<Card>,
    /// Sum of the face-up cards.
    pub open_sum: i64,
    /// Cards still face down.
    pub hidden: usize,
    pub stayed: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HsView {
    pub phase: Phase,
    pub round: usize,
    pub rounds: usize,
    pub limit: i64,
    pub ante: i64,
    pub pot: i64,
    pub to_call: i64,
    /// The largest raise allowed now (0: no raise).
    pub max_raise: i64,
    pub my_turn: bool,
    /// Your cards: the three dealt, then your hits.
    pub cards: Vec<Card>,
    pub my_shown: Option<usize>,
    pub my_total: i64,
    pub deck_left: usize,
    pub seats: Vec<SeatView>,
    pub last: Option<RoundLog>,
}

impl HsState {
    fn seat(&self, id: &str) -> Option<usize> {
        self.seats.iter().position(|s| s.id == id)
    }

    fn in_hand(&self) -> Vec<usize> {
        (0..self.seats.len()).filter(|&i| self.seats[i].in_hand).collect()
    }

    fn alive(&self) -> usize {
        self.seats.iter().filter(|s| s.alive()).count()
    }

    fn current_bet(&self) -> i64 {
        self.seats.iter().filter(|s| s.in_hand).map(|s| s.bet).max().unwrap_or(0)
    }

    /// Nobody may bet more than the poorest player still in the hand has (no side pots).
    fn cap(&self) -> i64 {
        self.seats.iter().filter(|s| s.in_hand).map(|s| s.chips + s.bet).min().unwrap_or(0)
    }

    fn to_call(&self, i: usize) -> i64 {
        self.current_bet() - self.seats[i].bet
    }

    fn max_raise(&self) -> i64 {
        if self.raises >= MAX_RAISES { 0 } else { (self.cap() - self.current_bet()).max(0) }
    }

    /// Seats clockwise from the first player.
    fn order(&self) -> Vec<usize> {
        let n = self.seats.len();
        (0..n).map(|k| (self.first + k) % n).collect()
    }

    fn next_where(&self, from: usize, ok: impl Fn(&Seat) -> bool) -> Option<usize> {
        let n = self.seats.len();
        (1..=n).map(|k| (from + k) % n).find(|&i| ok(&self.seats[i]))
    }

    fn start_round(&mut self) {
        if self.round >= ROUNDS || self.alive() <= 1 {
            self.phase = Phase::Over;
            return;
        }
        self.round += 1;
        let ante = ante(self.round);
        for s in &mut self.seats {
            if s.alive() && s.chips < ante {
                s.exit = Some(self.round * 2);
            }
        }
        if self.alive() <= 1 {
            self.phase = Phase::Over;
            return;
        }
        // The first player moves one seat each round (round 1 keeps the one drawn by lot).
        if self.round > 1 {
            self.first = self.next_where(self.first, Seat::alive).unwrap_or(self.first);
        }
        self.limit = self.rng.int(5, 12);
        let mut deck = deck();
        self.rng.shuffle(&mut deck);
        self.pot = 0;
        self.raises = 0;
        for s in &mut self.seats {
            s.cards.clear();
            s.shown = None;
            s.bet = 0;
            s.acted = false;
            s.stayed = false;
            s.big_bet = false;
            s.in_hand = s.alive();
            s.last = None;
            if s.in_hand {
                s.chips -= ante;
                self.pot += ante;
                s.cards = (0..3).map(|_| deck.pop().expect("deck")).collect();
                s.last = Some(Action::Ante);
            }
        }
        self.deck = deck;
        self.phase = Phase::Show;
    }

    fn start_betting(&mut self, phase: Phase) {
        self.phase = phase;
        self.raises = 0;
        for s in &mut self.seats {
            s.acted = false;
        }
        self.actor = self.first_in_hand(|s| s.in_hand);
    }

    fn first_in_hand(&self, ok: impl Fn(&Seat) -> bool) -> usize {
        self.order().into_iter().find(|&i| ok(&self.seats[i])).unwrap_or(self.first)
    }

    fn can_hit(s: &Seat) -> bool {
        s.in_hand && !s.stayed && s.cards.len() < MAX_CARDS
    }

    fn start_hits(&mut self) {
        self.phase = Phase::Hit;
        for s in &mut self.seats {
            s.last = if s.in_hand { None } else { s.last };
        }
        if self.deck.is_empty() || !self.seats.iter().any(Self::can_hit) {
            self.start_betting(Phase::Bet2);
        } else {
            self.actor = self.first_in_hand(Self::can_hit);
        }
    }

    fn bet(&mut self, i: usize, mv: &HsMove) -> Result<(), String> {
        let to_call = self.to_call(i);
        match *mv {
            HsMove::Call => {
                let seat = &mut self.seats[i];
                seat.chips -= to_call;
                seat.bet += to_call;
                self.pot += to_call;
                seat.last = Some(if to_call == 0 { Action::Check } else { Action::Call });
            }
            HsMove::Raise { amount } => {
                let max = self.max_raise();
                if max < 1 {
                    return Err("No more raises now".into());
                }
                if !(1..=max).contains(&amount) {
                    return Err(format!("Raise 1 to {max}"));
                }
                let add = to_call + amount;
                let seat = &mut self.seats[i];
                seat.chips -= add;
                seat.bet += add;
                seat.last = Some(Action::Raise);
                seat.big_bet |= amount >= BIG_RAISE;
                self.pot += add;
                self.raises += 1;
                for (j, s) in self.seats.iter_mut().enumerate() {
                    if j != i {
                        s.acted = false;
                    }
                }
            }
            HsMove::Fold => {
                self.seats[i].in_hand = false;
                self.seats[i].last = Some(Action::Fold);
            }
            _ => return Err("Bet, call or fold".into()),
        }
        self.seats[i].acted = true;
        let left = self.in_hand();
        if left.len() == 1 {
            self.fold_win(left[0]);
            return Ok(());
        }
        let bet = self.current_bet();
        if left.iter().all(|&j| self.seats[j].acted && self.seats[j].bet == bet) {
            if self.phase == Phase::Bet1 {
                self.start_hits();
            } else {
                self.showdown();
            }
        } else {
            self.actor = self.next_where(i, |s| s.in_hand).unwrap_or(i);
        }
        Ok(())
    }

    fn hit_or_stay(&mut self, i: usize, hit: bool) {
        let seat = &mut self.seats[i];
        if hit {
            seat.cards.push(self.deck.pop().expect("deck"));
            seat.last = Some(Action::Hit);
            if seat.cards.len() >= MAX_CARDS {
                seat.stayed = true;
            }
        } else {
            seat.stayed = true;
            seat.last = Some(Action::Stay);
        }
        match self.next_where(i, Self::can_hit) {
            Some(next) if !self.deck.is_empty() => self.actor = next,
            _ => self.start_betting(Phase::Bet2),
        }
    }

    /// Everyone else folded: the last player takes the pot, no cards shown.
    fn fold_win(&mut self, w: usize) {
        let pot = self.pot;
        // A replay moment only the bluffer sees: a raise with a weak hand took the pot.
        let me = &self.seats[w];
        let total = sum(&me.cards);
        let weak = total > self.limit || self.phase == Phase::Bet2 && self.limit - total >= 3;
        if pot >= 10 && me.last == Some(Action::Raise) && weak {
            let id = me.id.clone();
            self.moments.push_for(&id, format!("Bluff takes the pot of {pot}"), &[&id]);
        }
        self.seats[w].chips += pot;
        self.end_round(vec![w], Vec::new());
    }

    fn showdown(&mut self) {
        let left = self.in_hand();
        let keys: Vec<(usize, (bool, i64, usize))> =
            left.iter().map(|&i| (i, hand_key(sum(&self.seats[i].cards), self.seats[i].cards.len(), self.limit))).collect();
        let best = keys.iter().map(|k| k.1).max().expect("players");
        // Everyone over: a draw among them all.
        let mut winners: Vec<usize> = if best.0 { keys.iter().filter(|k| k.1 == best).map(|k| k.0).collect() } else { left.clone() };
        let order = self.order();
        winners.sort_by_key(|w| order.iter().position(|o| o == w));
        let pot = self.pot;
        let n = winners.len() as i64;
        let shown: Vec<ShownHand> = left
            .iter()
            .map(|&i| {
                let s = &self.seats[i];
                let total = sum(&s.cards);
                ShownHand { id: s.id.clone(), cards: s.cards.clone(), total, over: total > self.limit }
            })
            .collect();
        for &i in &left {
            let s = &self.seats[i];
            let total = sum(&s.cards);
            // Replay moments (every hand here is shown).
            if s.chips == 0 && s.bet > 0 && total > self.limit {
                let id = s.id.clone();
                self.moments.push(&id, format!("All in and over: {total} on a limit of {}", self.limit));
            }
            if pot >= 30 && winners.contains(&i) && total == self.limit {
                let id = s.id.clone();
                self.moments.push(&id, format!("Exactly {total} takes the pot of {pot}"));
            }
            // What a big bet meant, for the bots' reads.
            if s.big_bet {
                let strong = winners.contains(&i) && best.0 || (total <= self.limit && self.limit - total <= 1);
                let r = &mut self.seats[i].read;
                r.big += 1;
                r.strong += u32::from(strong);
            }
        }
        for (k, &w) in winners.iter().enumerate() {
            self.seats[w].chips += pot / n + if k == 0 { pot % n } else { 0 };
        }
        self.end_round(winners, shown);
    }

    fn end_round(&mut self, winners: Vec<usize>, shown: Vec<ShownHand>) {
        let mut out = Vec::new();
        for s in &mut self.seats {
            if s.alive() && s.chips == 0 {
                s.exit = Some(self.round * 2 + 1);
                out.push(s.id.clone());
            }
        }
        self.log.push(RoundLog {
            round: self.round,
            limit: self.limit,
            pot: self.pot,
            winners: winners.iter().map(|&w| self.seats[w].id.clone()).collect(),
            shown,
            out,
        });
        self.pot = 0;
        self.start_round();
    }
}

pub struct Rules;

impl Game for Rules {
    type State = HsState;
    type Move = HsMove;
    type View = HsView;

    fn info() -> GameInfo {
        GameInfo {
            id: "hit-stay",
            kind: "main",
            difficulty: "hard",
            tags: &["bluff-deduction", "speed-risk"],
            min_players: 3,
            max_players: 5,
            name: "Hit, Stay",
            short: "Bet, hit or stay, and get closest to a dice-set limit without going over; be the last with chips.",
        }
    }

    fn setup(players: &[String], seed: u64) -> Result<HsState, String> {
        if !(3..=5).contains(&players.len()) {
            return Err("Hit, Stay needs 3–5 players".into());
        }
        let mut rng = Rng::new(seed);
        let first = rng.index(players.len());
        let seats = players
            .iter()
            .map(|id| Seat {
                id: id.clone(),
                chips: START_CHIPS,
                cards: Vec::new(),
                shown: None,
                in_hand: false,
                bet: 0,
                acted: false,
                stayed: false,
                last: None,
                big_bet: false,
                exit: None,
                read: Read::default(),
            })
            .collect();
        let mut s = HsState {
            seats,
            rng,
            phase: Phase::Show,
            round: 0,
            first,
            actor: first,
            limit: 0,
            deck: Vec::new(),
            pot: 0,
            raises: 0,
            log: Vec::new(),
            moments: Moments::default(),
        };
        s.start_round();
        Ok(s)
    }

    fn apply_move(s: &mut HsState, player: &str, mv: HsMove) -> Result<(), String> {
        let i = s.seat(player).ok_or("Not at this table")?;
        if !s.seats[i].in_hand || s.phase == Phase::Over {
            return Err("You are not in this hand".into());
        }
        match s.phase {
            Phase::Show => {
                let HsMove::Show { card } = mv else { return Err("Show one of your cards".into()) };
                if s.seats[i].shown.is_some() {
                    return Err("You have already shown a card".into());
                }
                if card >= 3 {
                    return Err("Pick one of your three cards".into());
                }
                s.seats[i].shown = Some(card);
                if s.in_hand().iter().all(|&j| s.seats[j].shown.is_some()) {
                    s.start_betting(Phase::Bet1);
                }
                Ok(())
            }
            Phase::Bet1 | Phase::Bet2 => {
                if i != s.actor {
                    return Err("Not your turn".into());
                }
                s.bet(i, &mv)
            }
            Phase::Hit => {
                if i != s.actor {
                    return Err("Not your turn".into());
                }
                match mv {
                    HsMove::Hit => s.hit_or_stay(i, true),
                    HsMove::Stay => s.hit_or_stay(i, false),
                    _ => return Err("Hit or stay".into()),
                }
                Ok(())
            }
            Phase::Over => Err("Game is over".into()),
        }
    }

    fn view_for(s: &HsState, player: &str) -> HsView {
        let me = s.seat(player);
        let mine = me.map(|i| &s.seats[i]);
        let betting = matches!(s.phase, Phase::Bet1 | Phase::Bet2);
        let cards = mine.map(|m| m.cards.clone()).unwrap_or_default();
        HsView {
            phase: s.phase,
            round: s.round,
            rounds: ROUNDS,
            limit: s.limit,
            ante: ante(s.round),
            pot: s.pot,
            to_call: me.filter(|_| betting).map_or(0, |i| s.to_call(i)),
            max_raise: if betting { s.max_raise() } else { 0 },
            my_turn: me.is_some_and(|i| Self::to_move(s).contains(&s.seats[i].id)),
            my_total: sum(&cards),
            cards,
            my_shown: mine.and_then(|m| m.shown),
            deck_left: s.deck.len(),
            seats: s
                .seats
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    let open = x.open();
                    SeatView {
                        id: x.id.clone(),
                        chips: x.chips,
                        bet: x.bet,
                        in_hand: x.in_hand,
                        out: !x.alive(),
                        last: x.last,
                        first: i == s.first,
                        to_act: (betting || s.phase == Phase::Hit) && i == s.actor,
                        shown: x.shown.map(|k| x.cards[k]),
                        hits: x.cards.iter().skip(3).copied().collect(),
                        open_sum: sum(&open),
                        hidden: x.cards.len() - open.len(),
                        stayed: x.stayed,
                    }
                })
                .collect(),
            last: s.log.last().cloned(),
        }
    }

    fn is_over(s: &HsState) -> bool {
        s.phase == Phase::Over
    }

    fn results(s: &HsState) -> Vec<PlayerResult> {
        // Later exits rank higher; players still in rank above them all, by chips.
        let keyed: Vec<(String, i64)> = s.seats.iter().map(|x| (x.id.clone(), x.exit.map_or(1_000_000 + x.chips, |e| e as i64))).collect();
        let n = keyed.len().max(2) as i64;
        rank_by_score(&keyed).into_iter().map(|r| PlayerResult { points: 100 + 900 * (n - i64::from(r.rank)) / (n - 1), ..r }).collect()
    }

    fn to_move(s: &HsState) -> Vec<String> {
        match s.phase {
            Phase::Show => s.seats.iter().filter(|x| x.in_hand && x.shown.is_none()).map(|x| x.id.clone()).collect(),
            Phase::Bet1 | Phase::Bet2 | Phase::Hit => vec![s.seats[s.actor].id.clone()],
            Phase::Over => Vec::new(),
        }
    }

    fn moments(s: &HsState, player: &str) -> Vec<Moment> {
        s.moments.for_seat(player)
    }

    fn bot_move(s: &HsState, player: &str, seed: u64) -> HsMove {
        let mut rng = Rng::new(seed);
        let Some(i) = s.seat(player) else { return HsMove::Fold };
        let me = &s.seats[i];
        match s.phase {
            Phase::Show => {
                // Show the card that tells least: the one nearest the deck's average.
                let card = (0..3.min(me.cards.len())).min_by_key(|&k| (i64::from(me.cards[k]) * 10 - 29).abs()).unwrap_or(0);
                HsMove::Show { card }
            }
            Phase::Hit => {
                let pool = unseen(s, i);
                if wants_hit(sum(&me.cards), s.limit, &pool) { HsMove::Hit } else { HsMove::Stay }
            }
            Phase::Bet1 | Phase::Bet2 | Phase::Over => {
                let mut win = win_chance(s, i, &mut rng, 60);
                // Reads: a big bet from someone whose big bets were mostly strong is a warning.
                for (j, o) in s.seats.iter().enumerate() {
                    if j != i && o.in_hand && o.big_bet {
                        let strong = (f64::from(o.read.strong) + 1.2) / (f64::from(o.read.big) + 2.0);
                        win *= 1.0 - 0.5 * strong;
                    }
                }
                let to_call = s.to_call(i);
                let max = s.max_raise();
                // A fair share of the pot: what an average hand at this table would win.
                let fair = 1.0 / s.in_hand().len() as f64;
                let bluff = win < fair && s.raises == 0 && rng.next_f64() < 0.1;
                // Raise a strong hand; once raised, re-raise only a very strong one.
                let strong = win > 0.6 && (s.raises == 0 || win > 0.8);
                if max >= 1 && (strong || bluff) {
                    let size = if bluff { 0.6 } else { win };
                    let amount = ((size * 6.0).round() as i64).clamp(1, max);
                    HsMove::Raise { amount }
                } else if to_call == 0 || win >= (fair * 0.7).max(to_call as f64 / (s.pot + to_call) as f64) {
                    HsMove::Call
                } else {
                    HsMove::Fold
                }
            }
        }
    }
}

/// The cards seat `me` cannot see: the full deck less its own cards and every face-up card.
fn unseen(s: &HsState, me: usize) -> Vec<Card> {
    let mut pool = deck();
    let seen = s.seats.iter().enumerate().flat_map(|(j, x)| if j == me { x.cards.clone() } else { x.open() });
    for c in seen {
        if let Some(k) = pool.iter().position(|&p| p == c) {
            pool.swap_remove(k);
        }
    }
    pool
}

/// Hit when the chance of getting closer beats the chance of going over.
fn wants_hit(total: i64, limit: i64, pool: &[Card]) -> bool {
    if pool.is_empty() || total == limit {
        return false;
    }
    let n = pool.len() as f64;
    if total > limit {
        // Over already: only a -1 can help.
        return pool.contains(&-1);
    }
    let better = pool.iter().filter(|&&c| c > 0 && total + i64::from(c) <= limit).count() as f64 / n;
    let bust = pool.iter().filter(|&&c| total + i64::from(c) > limit).count() as f64 / n;
    better > bust
}

/// Plays out a hand with the bots' hit rule, drawing from `pool`.
fn play_out(cards: &mut Vec<Card>, limit: i64, pool: &mut Vec<Card>, rng: &mut Rng) {
    while cards.len() < MAX_CARDS && wants_hit(sum(cards), limit, pool) {
        let k = rng.index(pool.len());
        cards.push(pool.swap_remove(k));
    }
}

/// The chance that seat `me` wins the showdown (a draw counts as a share), by dealing the
/// unseen cards to the others `n` times; before the hits everyone's hits are played out too.
fn win_chance(s: &HsState, me: usize, rng: &mut Rng, n: usize) -> f64 {
    let base = unseen(s, me);
    let before_hits = s.phase == Phase::Bet1;
    let mut total = 0.0;
    for _ in 0..n {
        let mut pool = base.clone();
        let mut hands: Vec<(usize, Vec<Card>)> = Vec::new();
        for (j, x) in s.seats.iter().enumerate() {
            if !x.in_hand {
                continue;
            }
            let cards = if j == me {
                x.cards.clone()
            } else {
                let mut c = x.open();
                while c.len() < x.cards.len() && !pool.is_empty() {
                    let k = rng.index(pool.len());
                    c.push(pool.swap_remove(k));
                }
                c
            };
            hands.push((j, cards));
        }
        if before_hits {
            for (_, c) in &mut hands {
                play_out(c, s.limit, &mut pool, rng);
            }
        }
        let keys: Vec<(usize, (bool, i64, usize))> = hands.iter().map(|(j, c)| (*j, hand_key(sum(c), c.len(), s.limit))).collect();
        let best = keys.iter().map(|k| k.1).max().unwrap_or((false, 0, 0));
        let mine = keys.iter().find(|k| k.0 == me).map(|k| k.1);
        if mine == Some(best) {
            let tied = if best.0 { keys.iter().filter(|k| k.1 == best).count() } else { keys.len() };
            total += 1.0 / tied as f64;
        }
    }
    total / n.max(1) as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::testing::{bot_games_with, moment_stats};

    fn ids(n: usize) -> Vec<String> {
        (1..=n).map(|i| format!("p{i}")).collect()
    }

    /// A game where every seat has shown its first card, at the first betting round.
    fn dealt(n: usize, seed: u64, hands: &[&[Card]], limit: i64) -> HsState {
        let mut s = Rules::setup(&ids(n), seed).unwrap();
        s.first = 0;
        s.limit = limit;
        for (seat, h) in s.seats.iter_mut().zip(hands) {
            seat.cards = h.to_vec();
        }
        for id in ids(n) {
            Rules::apply_move(&mut s, &id, HsMove::Show { card: 0 }).unwrap();
        }
        assert_eq!(s.phase, Phase::Bet1);
        s
    }

    fn act(s: &mut HsState, mv: HsMove) {
        let actor = s.seats[s.actor].id.clone();
        Rules::apply_move(s, &actor, mv).unwrap();
    }

    /// Everyone checks the betting rounds and stays.
    fn check_through(s: &mut HsState) {
        while s.phase == Phase::Bet1 {
            act(s, HsMove::Call);
        }
        while s.phase == Phase::Hit {
            act(s, HsMove::Stay);
        }
        while s.phase == Phase::Bet2 {
            act(s, HsMove::Call);
        }
    }

    #[test]
    fn the_deck_has_35_cards() {
        let d = deck();
        assert_eq!(d.len(), 35);
        assert_eq!(d.iter().filter(|&&c| c == -1).count(), 7);
        assert_eq!(d.iter().filter(|&&c| c == 7).count(), 1);
        assert_eq!(d.iter().filter(|&&c| c == 1).count(), 7);
        assert_eq!(d.iter().filter(|&&c| c == 4).count(), 4);
    }

    #[test]
    fn ante_rises_every_ten_rounds() {
        assert_eq!((ante(1), ante(10), ante(11), ante(20), ante(21), ante(30)), (1, 1, 2, 2, 3, 3));
        let mut s = Rules::setup(&ids(3), 1).unwrap();
        assert_eq!(s.pot, 3);
        assert!(s.seats.iter().all(|x| x.chips == START_CHIPS - 1 && x.cards.len() == 3));
        assert!((5..=12).contains(&s.limit));
        s.round = 10;
        let chips: Vec<i64> = s.seats.iter().map(|x| x.chips).collect();
        s.start_round();
        assert_eq!(s.round, 11);
        assert_eq!(s.pot, 6);
        assert!(s.seats.iter().zip(chips).all(|(x, c)| x.chips == c - 2));
    }

    #[test]
    fn closest_to_the_limit_wins_and_over_ranks_last() {
        // Limit 9: p1 10 (over), p2 8, p3 7.
        let mut s = dealt(3, 2, &[&[4, 3, 3], &[4, 2, 2], &[3, 3, 1]], 9);
        check_through(&mut s);
        let log = &s.log[0];
        assert_eq!(log.winners, vec!["p2".to_string()]);
        assert_eq!(log.pot, 3);
        assert!(log.shown[0].over);
        assert_eq!(s.seats[1].chips, START_CHIPS - 1 + 3 - 1);
    }

    #[test]
    fn equal_totals_go_to_more_cards_then_split() {
        // Limit 8: p1 8 with three cards, p2 8 with four (after a hit), p3 5.
        let mut s = dealt(3, 3, &[&[4, 3, 1], &[4, 2, 1], &[2, 2, 1]], 8);
        while s.phase == Phase::Bet1 {
            act(&mut s, HsMove::Call);
        }
        s.deck.push(1);
        act(&mut s, HsMove::Stay);
        act(&mut s, HsMove::Hit);
        act(&mut s, HsMove::Stay);
        act(&mut s, HsMove::Stay);
        assert_eq!(s.phase, Phase::Bet2);
        while s.phase == Phase::Bet2 {
            act(&mut s, HsMove::Call);
        }
        assert_eq!(s.log[0].winners, vec!["p2".to_string()]);

        // Same total and card count: a draw; the odd chip goes to the one nearest the first player.
        let mut s = dealt(3, 4, &[&[4, 3, 1], &[2, 2, 1], &[5, 2, 1]], 8);
        s.first = 2;
        s.actor = 2;
        s.pot = 5;
        check_through(&mut s);
        assert_eq!(s.log[0].winners, vec!["p3".to_string(), "p1".to_string()]);
        assert_eq!(s.seats[2].chips, START_CHIPS - 1 + 3 - 1);
        assert_eq!(s.seats[0].chips, START_CHIPS - 1 + 2 - 1);
    }

    #[test]
    fn everyone_over_is_a_draw() {
        let mut s = dealt(3, 5, &[&[7, 6, 5], &[6, 5, 5], &[6, 4, 4]], 6);
        check_through(&mut s);
        assert_eq!(s.log[0].winners.len(), 3);
        assert!(s.seats.iter().all(|x| x.chips == START_CHIPS - 1 + 1 - 1));
    }

    #[test]
    fn bets_are_capped_by_the_poorest_player() {
        let mut s = dealt(3, 6, &[&[1, 1, 1], &[1, 1, 1], &[1, 1, 1]], 9);
        s.seats[2].chips = 4;
        assert_eq!(s.max_raise(), 4);
        assert!(Rules::apply_move(&mut s, "p1", HsMove::Raise { amount: 5 }).is_err());
        assert!(Rules::apply_move(&mut s, "p1", HsMove::Raise { amount: 0 }).is_err());
        Rules::apply_move(&mut s, "p1", HsMove::Raise { amount: 3 }).unwrap();
        assert_eq!(Rules::view_for(&s, "p2").to_call, 3);
        assert_eq!(Rules::view_for(&s, "p2").max_raise, 1);
        Rules::apply_move(&mut s, "p2", HsMove::Raise { amount: 1 }).unwrap();
        assert_eq!(s.max_raise(), 0);
        assert!(Rules::apply_move(&mut s, "p3", HsMove::Raise { amount: 1 }).is_err());
        Rules::apply_move(&mut s, "p3", HsMove::Call).unwrap();
        assert_eq!(s.seats[2].chips, 0);
        Rules::apply_move(&mut s, "p1", HsMove::Call).unwrap();
        assert_eq!(s.phase, Phase::Hit);
        assert!(s.seats.iter().all(|x| x.chips >= 0));
    }

    #[test]
    fn at_most_three_raises_per_betting_round() {
        let mut s = dealt(3, 7, &[&[1, 1, 1], &[1, 1, 1], &[1, 1, 1]], 9);
        for _ in 0..3 {
            act(&mut s, HsMove::Raise { amount: 1 });
        }
        assert_eq!(s.max_raise(), 0);
        let actor = s.seats[s.actor].id.clone();
        assert!(Rules::apply_move(&mut s, &actor, HsMove::Raise { amount: 1 }).is_err());
    }

    #[test]
    fn folds_end_the_round_without_a_showdown() {
        let mut s = dealt(3, 8, &[&[1, 1, 1], &[1, 1, 1], &[1, 1, 1]], 9);
        act(&mut s, HsMove::Raise { amount: 2 });
        act(&mut s, HsMove::Fold);
        act(&mut s, HsMove::Fold);
        assert_eq!(s.log[0].winners, vec!["p1".to_string()]);
        assert!(s.log[0].shown.is_empty());
        assert_eq!(s.seats[0].chips, START_CHIPS - 1 - 2 + 5 - 1);
        // The next round has started, with the next first player.
        assert_eq!((s.round, s.first, s.phase), (2, 1, Phase::Show));
    }

    #[test]
    fn players_out_of_chips_leave_and_the_last_one_wins() {
        let mut s = dealt(3, 9, &[&[4, 3, 1], &[1, 1, 1], &[1, 1, 1]], 8);
        s.seats[1].chips = 0;
        check_through(&mut s);
        // p2 lost with 0 chips: out first, ranked last.
        assert_eq!(s.log[0].out, vec!["p2".to_string()]);
        assert!(s.seats[1].exit.is_some());
        assert!(!s.seats[1].in_hand);
        assert!(Rules::apply_move(&mut s, "p2", HsMove::Show { card: 0 }).is_err());
        // p3 cannot pay the next ante.
        s.seats[2].chips = 0;
        s.start_round();
        assert_eq!(s.phase, Phase::Over);
        let r = Rules::results(&s);
        assert_eq!((r[0].rank, r[0].points), (1, 1000));
        assert_eq!((r[2].rank, r[2].points), (2, 550));
        assert_eq!((r[1].rank, r[1].points), (3, 100));
    }

    #[test]
    fn the_round_cap_ends_the_game_by_chips() {
        let mut s = Rules::setup(&ids(3), 10).unwrap();
        s.round = ROUNDS;
        s.seats[0].chips = 5;
        s.seats[1].chips = 40;
        s.start_round();
        assert!(Rules::is_over(&s));
        let r = Rules::results(&s);
        assert_eq!((r[1].rank, r[2].rank, r[0].rank), (1, 2, 3));
    }

    #[test]
    fn hidden_cards_stay_hidden() {
        let mut s = dealt(3, 11, &[&[5, 6, 7], &[-1, 2, 3], &[4, 4, 4]], 9);
        let v = Rules::view_for(&s, "p2");
        assert_eq!(v.cards, vec![-1, 2, 3]);
        assert_eq!(v.seats[0].shown, Some(5));
        assert_eq!(v.seats[0].hidden, 2);
        assert_eq!(v.seats[0].open_sum, 5);
        // Another seat's face-down cards are never in the view.
        let seat = serde_json::to_value(&v.seats[0]).unwrap();
        assert!(seat.get("cards").is_none() && !seat.to_string().contains("[5,6,7]"));
        while s.phase == Phase::Bet1 {
            act(&mut s, HsMove::Call);
        }
        s.deck.push(2);
        act(&mut s, HsMove::Hit);
        let v = Rules::view_for(&s, "p3");
        assert_eq!(v.seats[0].hits, vec![2]);
        assert_eq!(v.seats[0].open_sum, 7);
        assert_eq!(v.seats[0].hidden, 2);
        assert_eq!(v.my_total, 12);
    }

    #[test]
    fn showing_waits_for_everyone_and_bots_hit_sensibly() {
        let mut s = Rules::setup(&ids(3), 12).unwrap();
        Rules::apply_move(&mut s, "p1", HsMove::Show { card: 1 }).unwrap();
        assert!(Rules::apply_move(&mut s, "p1", HsMove::Show { card: 0 }).is_err());
        assert_eq!(Rules::to_move(&s), vec!["p2".to_string(), "p3".to_string()]);
        let pool = deck();
        assert!(wants_hit(2, 12, &pool));
        assert!(!wants_hit(11, 12, &pool));
        assert!(!wants_hit(9, 9, &pool));
        assert!(wants_hit(10, 9, &pool));
    }

    #[test]
    fn thousand_bot_games() {
        bot_games_with::<Rules>(600, 4, 20_000);
        bot_games_with::<Rules>(200, 3, 20_000);
        bot_games_with::<Rules>(200, 5, 20_000);
    }

    #[test]
    fn replay_moments_fire() {
        // An exact hit on the limit for a pot of 30 or more.
        let mut s = dealt(3, 13, &[&[4, 3, 1], &[1, 1, 1], &[2, 2, 1]], 8);
        s.pot = 30;
        check_through(&mut s);
        let m = Rules::moments(&s, "p2");
        assert_eq!(m.len(), 1);
        assert_eq!((m[0].by.as_str(), m[0].text.as_str()), ("p1", "Exactly 8 takes the pot of 30"));

        // All in and over the limit.
        let mut s = dealt(3, 14, &[&[4, 3, 1], &[6, 5, 4], &[2, 2, 1]], 8);
        s.seats[1].chips = 3;
        act(&mut s, HsMove::Raise { amount: 3 });
        act(&mut s, HsMove::Call);
        act(&mut s, HsMove::Call);
        check_through(&mut s);
        let m = Rules::moments(&s, "p3");
        assert_eq!(m[0].text, "All in and over: 15 on a limit of 8");

        // A bluff (here over the limit already) that wins when everyone folds: only the bluffer sees it.
        let mut s = dealt(3, 15, &[&[7, 6, 5], &[4, 3, 1], &[2, 2, 1]], 8);
        s.pot = 10;
        act(&mut s, HsMove::Raise { amount: 3 });
        act(&mut s, HsMove::Fold);
        act(&mut s, HsMove::Fold);
        assert_eq!(Rules::moments(&s, "p1")[0].text, "Bluff takes the pot of 13");
        assert!(Rules::moments(&s, "p2").is_empty());
    }

    #[test]
    fn replay_moments_are_rare_but_happen() {
        let stats = moment_stats::<Rules>(300, 4, 20_000);
        assert!(stats.with_any * 5 >= stats.games, "too rare: {stats:?}");
        assert!(stats.with_any * 10 <= stats.games * 8, "too common: {stats:?}");
        // Up to 30 rounds a game: about one moment in twenty rounds.
        assert!(stats.most <= 6, "too many in one game: {stats:?}");
    }
}
