//! Hidden Word (main game, 4–6 players). Rules page: docs/games/hidden-word.md
//!
//! Every seat holds five nouns of a 300-word lexicon. Each seat is the questioner once per
//! round: it hides one of its nouns and offers hint words, each scored by its similarity to the
//! hidden word (the cosine of weighted topic tags); then every other seat writes one guess.
//! Two rounds; round 2 scores double.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::game::{Game, GameInfo, Moment, Moments, PlayerResult, rank_by_score};
use crate::rng::Rng;

pub const HAND: usize = 5;
pub const ROUNDS: u32 = 2;
pub const PHASES: u32 = 3;
pub const HINTS: usize = 10;
pub const PIECES: u32 = 2;
pub const HINT_MS: i64 = 15 * 60_000;
pub const GUESS_MS: i64 = 5 * 60_000;
/// A hint this similar (tenths of a percent) ends the hint phase at once.
pub const CLOSE: u16 = 950;
/// After a hint the questioner waits this long before the next (bots move only after it), so the
/// table can read it.
pub const HINT_GAP_MS: i64 = 2_500;
/// How long revealed guesses stay up before play goes on.
pub const REVEAL_MS: i64 = 6_000;

/// Our own 300 common nouns, each with weighted topic tags (meaning, use, place, group) and its
/// group's broad tag (weight 3). Similarity is the cosine of these tag vectors.
const LEXICON: &str = r"
tree|       plant3 tree3 wood2 forest2 green1 nature3
oak|        plant3 tree3 wood2 forest2 green1 big1 nature3
pine tree|  plant3 tree3 wood2 forest2 green1 winter1 nature3
forest|     plant2 tree3 forest3 wild2 green1 nature3
woods|      plant2 tree3 forest3 wild2 green1 wood1 nature3
leaf|       plant3 tree2 green3 autumn1 nature3
branch|     plant2 tree3 wood2 nature3
flower|     plant3 flower3 garden2 colour1 spring1 nature3
rose|       plant2 flower3 garden2 love2 red1 nature3
grass|      plant3 green3 garden2 field2 nature3
seed|       plant3 farm2 garden2 small1 nature3
dog|        animal3 pet3 canine3 creature3
puppy|      animal3 pet3 canine3 young1 creature3
cat|        animal3 pet3 feline3 creature3
kitten|     animal3 pet3 feline3 young1 creature3
rabbit|     animal3 pet2 burrow2 small1 creature3
bunny|      animal3 pet2 burrow2 small1 young1 creature3
parrot|     animal2 pet2 bird3 colour2 creature3
cow|        animal3 farm3 milk2 big1 creature3
horse|      animal3 farm2 ride3 big1 creature3
pony|       animal3 farm2 ride3 small1 creature3
pig|        animal3 farm3 mud2 meat1 creature3
sheep|      animal3 farm3 wool2 creature3
chicken|    animal2 farm3 bird2 egg2 meat1 creature3
duck|       animal2 farm2 bird3 water2 creature3
lion|       animal3 wild3 feline2 hunter2 king1 creature3
tiger|      animal3 wild3 feline2 hunter2 stripes1 creature3
wolf|       animal3 wild3 canine2 hunter2 forest1 creature3
fox|        animal3 wild3 canine2 forest1 clever1 creature3
bear|       animal3 wild3 forest2 big2 creature3
elephant|   animal3 wild3 big3 jungle1 creature3
monkey|     animal3 wild3 jungle3 tree1 creature3
snake|      animal3 wild2 danger2 reptile3 creature3
fish|       animal2 sea3 water2 swim3 creature3
shark|      animal2 sea3 swim2 danger3 hunter1 creature3
whale|      animal2 sea3 swim2 big3 creature3
dolphin|    animal2 sea3 swim2 clever2 creature3
sea|        sea3 water3 blue2 wave2 big1 nature3
ocean|      sea3 water3 blue2 wave2 big2 nature3
beach|      sea2 beach3 sand3 summer2 holiday1 nature3
sand|       beach2 sand3 desert2 small1 land2 nature3
island|     sea2 beach2 land3 holiday1 nature3
bird|       animal2 bird3 fly3 feather2 creature3
eagle|      animal2 bird3 fly3 hunter2 big1 creature3
owl|        animal2 bird3 fly2 night3 clever1 creature3
feather|    bird3 feather3 light1 soft1 creature3
egg|        bird2 egg3 food2 farm1 creature3
bee|        animal1 insect3 fly2 honey3 flower1 creature3
ant|        animal1 insect3 small3 soil1 creature3
butterfly|  animal1 insect3 fly2 colour2 flower2 creature3
honey|      honey3 sweet3 food2 insect1 creature3
sun|        sky3 light3 hot3 day2 summer1 nature3
moon|       sky3 light2 night3 space2 nature3
star|       sky3 light2 night3 space3 nature3
cloud|      sky3 weather3 rain2 white1 nature3
rain|       weather3 rain3 water2 sky1 nature3
storm|      weather3 rain2 wind2 danger1 thunder2 nature3
thunder|    weather3 thunder3 sound2 rain1 nature3
wind|       weather3 wind3 air2 nature3
snow|       weather3 cold3 winter3 white2 nature3
ice|        cold3 winter2 water2 hard1 nature3
sky|        sky3 blue2 air2 nature3
space|      space3 sky2 dark1 nature3
mountain|   land3 mountain3 high2 rock1 nature3
hill|       land3 mountain3 high1 green1 nature3
river|      water3 river3 land2 fish1 nature3
lake|       water3 river2 land1 swim1 nature3
desert|     land3 desert3 hot2 sand2 nature3
cave|       land2 rock3 dark2 mountain1 nature3
rock|       rock3 stone3 hard2 land2 nature3
stone|      rock3 stone3 hard2 land2 small1 nature3
volcano|    mountain3 fire3 danger2 land1 hot1 nature3
field|      land3 farm2 field3 green1 nature3
apple|      food2 fruit3 sweet1 tree1 red1 meal3
banana|     food2 fruit3 sweet1 yellow2 jungle1 meal3
orange|     food2 fruit3 sweet1 juice1 citrus2 meal3
lemon|      food2 fruit3 sour2 citrus2 yellow1 meal3
grape|      food2 fruit3 sweet1 wine2 meal3
cherry|     food2 fruit3 sweet2 red2 small1 meal3
strawberry| food2 fruit3 sweet2 red2 garden1 meal3
pear|       food2 fruit3 sweet1 tree1 green1 meal3
potato|     food2 vegetable3 soil2 farm1 meal3
carrot|     food2 vegetable3 soil2 colour1 meal3
onion|      food2 vegetable3 cook2 meal3
tomato|     food2 vegetable3 red2 garden1 meal3
corn|       food2 vegetable2 farm3 yellow1 meal3
bread|      food3 bake3 flour2 breakfast1 meal3
cake|       food3 bake3 sweet3 party2 meal3
cookie|     food3 bake3 sweet3 small1 meal3
cheese|     food3 milk3 farm1 meal3
milk|       drink3 milk3 white2 farm1 meal3
soup|       food3 cook3 hot2 bowl1 meal3
pizza|      food3 bake2 restaurant1 party1 meal3
rice|       food3 cook2 grain3 meal3
meat|       food3 cook2 farm1 animal1 meal3
sugar|      food2 sweet3 white1 cook1 meal3
salt|       food2 cook2 white1 sea1 meal3
chocolate|  food2 sweet3 party1 gift1 meal3
water|      drink2 water3 meal3
coffee|     drink3 hot2 morning2 cup2 meal3
tea|        drink3 hot2 cup2 leaf1 meal3
juice|      drink3 fruit2 sweet1 meal3
wine|       drink3 alcohol3 party1 fruit1 meal3
beer|       drink3 alcohol3 grain2 meal3
cup|        drink2 cup3 kitchen2 meal3
mug|        drink2 cup3 kitchen2 hot1 meal3
kitchen|    home3 kitchen3 cook3 household3
knife|      kitchen2 sharp3 metal2 cook1 household3
spoon|      kitchen3 metal1 eat2 soup1 household3
plate|      kitchen3 eat2 round1 household3
pan|        kitchen3 cook3 metal1 hot1 household3
pot|        kitchen3 cook3 metal1 hot1 soup1 household3
oven|       kitchen3 cook3 hot3 bake2 household3
fridge|     kitchen3 cold3 food1 machine1 household3
house|      home3 building3 family1 household3
home|       home3 building3 family2 household3
room|       home3 room3 household3
door|       home2 door3 wood1 lock1 household3
window|     home2 window3 glass2 light1 household3
roof|       home2 building2 top2 rain1 household3
wall|       home2 building2 stone1 household3
bedroom|    home3 room3 sleep3 household3
garden|     home2 garden3 plant2 green1 household3
chair|      furniture3 sit3 wood1 household3
table|      furniture3 wood2 eat1 household3
sofa|       furniture3 sit3 soft2 home1 household3
couch|      furniture3 sit3 soft2 home1 film1 household3
bed|        furniture3 sleep3 soft2 night1 household3
desk|       furniture3 work2 wood1 school1 household3
lamp|       light3 furniture2 night1 electric1 household3
mirror|     glass2 face2 furniture1 household3
carpet|     furniture1 soft2 home2 carpet3 household3
rug|        furniture1 soft2 home2 carpet3 small1 household3
pillow|     sleep3 soft3 bed1 household3
shirt|      clothes3 top2 cotton1 belongings3
dress|      clothes3 party1 fashion2 belongings3
coat|       clothes3 warm2 winter2 outside1 belongings3
jacket|     clothes3 warm2 winter1 outside1 belongings3
hat|        clothes2 head3 sun1 belongings3
cap|        clothes2 head3 sport1 belongings3
shoe|       clothes2 foot3 walk2 belongings3
boot|       clothes2 foot3 walk2 winter1 belongings3
glove|      clothes2 hand3 winter2 warm1 belongings3
scarf|      clothes2 winter3 warm2 neck2 belongings3
bag|        bag3 carry2 clothes1 belongings3
ring|       jewel3 gold2 wedding2 round1 belongings3
crown|      jewel2 gold2 royal3 head1 belongings3
gold|       gold3 metal2 money2 jewel1 yellow1 belongings3
diamond|    jewel3 stone2 money1 hard1 belongings3
coin|       money3 metal2 round2 belongings3
money|      money3 bank2 belongings3
wallet|     money3 bag2 pocket1 belongings3
purse|      money3 bag2 pocket1 fashion1 belongings3
bank|       money3 bank3 building2 belongings3
treasure|   money2 gold3 jewel2 pirate2 belongings3
hand|       body3 hand3 person3
finger|     body3 hand2 small1 person3
foot|       body3 foot3 walk1 person3
arm|        body3 hand1 strong1 person3
head|       body3 head3 brain1 person3
face|       body3 face3 head1 person3
eye|        body3 face2 see3 person3
nose|       body3 face2 smell3 person3
mouth|      body3 face2 eat2 person3
tooth|      body3 eat2 white1 hard1 person3
hair|       body3 head2 person3
heart|      body3 love3 blood2 person3
mother|     family3 parent3 woman2 person3
mom|        family3 parent3 woman2 home1 person3
father|     family3 parent3 man2 person3
dad|        family3 parent3 man2 home1 person3
baby|       family2 young3 child2 small1 person3
child|      family1 young3 child3 school1 person3
kid|        family1 young3 child3 play1 person3
brother|    family3 sibling3 man1 person3
sister|     family3 sibling3 woman1 person3
friend|     friend3 people2 family1 love1 person3
king|       royal3 man2 power2 castle1 person3
queen|      royal3 woman2 power2 castle1 person3
prince|     royal3 man1 young2 person3
princess|   royal3 woman1 young2 person3
soldier|    war3 army3 man1 person3
knight|     war2 royal1 sword2 armour2 person3
doctor|     job2 health3 hospital2 person3
nurse|      job2 health3 hospital2 care1 person3
teacher|    job2 school3 book1 person3
farmer|     job2 farm3 field1 person3
pilot|      job2 plane3 fly2 person3
police|     job2 law3 city1 person3
cook|       job2 cook3 kitchen2 food1 person3
chef|       job2 cook3 kitchen2 food1 restaurant1 person3
singer|     job2 music3 sound1 person3
pirate|     pirate2 sea2 ship2 gold1 war1 job1 person3
school|     building2 school3 child2 book1 town3
hospital|   building2 health3 town3
church|     building2 religion3 bell1 town3
castle|     building2 royal3 stone2 war1 town3
palace|     building2 royal3 gold1 town3
prison|     building2 law3 lock2 town3
shop|       building2 buy3 city1 town3
store|      building2 buy3 city1 big1 town3
library|    building2 book3 quiet1 town3
restaurant| building2 food2 restaurant3 eat1 town3
hotel|      building2 sleep2 travel3 town3
office|     building2 work3 desk1 town3
bridge|     river2 road2 building1 town3
road|       road3 travel2 car2 town3
street|     road3 travel1 car2 city1 town3
city|       city3 building2 people1 town3
town|       city3 building2 people1 small1 town3
car|        vehicle3 road2 drive3 town3
bus|        vehicle3 road2 drive1 city1 people1 town3
train|      vehicle3 rail3 travel1 town3
plane|      vehicle3 fly3 travel2 town3
ship|       vehicle3 sea2 water1 big1 town3
boat|       vehicle3 sea2 water1 town3
bicycle|    vehicle2 wheel2 ride2 sport1 town3
truck|      vehicle3 road2 drive2 big1 town3
rocket|     vehicle2 space3 fly2 town3
wheel|      wheel3 round2 vehicle1 town3
station|    building1 travel2 rail3 town3
ticket|     travel3 paper1 buy1 town3
hammer|     tool3 metal1 nail2 object3
nail|       tool2 metal2 nail3 sharp1 object3
saw|        tool3 wood2 cut2 object3
axe|        tool2 wood2 cut2 sharp1 object3
ladder|     tool2 high2 object3
rope|       tool1 tie3 ship1 object3
key|        lock3 door2 metal1 small1 object3
lock|       lock3 door2 metal1 object3
book|       book3 paper2 read3 object3
pen|        write3 paper1 school1 object3
pencil|     write3 paper1 school1 wood1 object3
paper|      paper3 write1 white1 object3
letter|     paper2 write2 post3 object3
map|        paper1 travel2 map3 object3
notebook|   paper2 write2 school2 object3
clock|      time3 round1 wall1 object3
phone|      machine1 talk3 electric2 object3
computer|   machine3 electric2 screen2 work1 object3
television| screen3 electric2 film1 home1 object3
radio|      sound2 electric2 music2 talk1 object3
camera|     photo3 machine1 picture2 object3
robot|      machine3 metal1 future2 object3
light bulb| light3 electric2 glass1 object3
piano|      music3 instrument3 keys2 leisure3
guitar|     music3 instrument3 string2 leisure3
violin|     music3 instrument3 string2 classical2 leisure3
drum|       music3 instrument3 loud2 leisure3
song|       music3 sound2 leisure3
music|      music3 sound2 art1 leisure3
painting|   art3 picture2 colour2 leisure3
picture|    picture3 art2 photo1 leisure3
photo|      picture3 photo3 leisure3
theatre|    art2 building2 show3 leisure3
film|       film3 show2 screen1 leisure3
movie|      film3 show2 screen2 leisure3
dance|      music2 party2 sport1 leisure3
ball|       sport3 round3 play2 leisure3
football|   sport3 round2 team2 play1 leisure3
game|       play3 team1 leisure3
team|       team3 sport2 people1 leisure3
trophy|     win3 sport2 gold1 cup1 leisure3
chess|      play2 clever2 royal1 leisure3
card|       play2 paper2 leisure3
dice|       play2 luck3 leisure3
toy|        play3 child3 leisure3
doll|       play3 child3 small1 leisure3
fire|       fire3 hot3 danger1 light1 nature3
flame|      fire3 hot2 light2 nature3
candle|     fire2 light3 night1 nature3
smoke|      fire2 smoke3 air1 nature3
torch|      fire2 light3 hand1 nature3
lantern|    light3 fire1 night1 nature3
day|        time2 day3 light1 leisure3
night|      time2 night3 dark2 leisure3
winter|     season3 cold3 winter3 weather2 nature3
summer|     season3 hot3 summer3 holiday1 weather1 nature3
birthday|   party3 cake2 gift2 leisure3
holiday|    travel2 holiday3 summer1 leisure3
dream|      night2 sleep3 leisure3
gift|       gift3 party2 surprise1 leisure3
party|      party3 people1 leisure3
wedding|    party3 love2 wedding2 leisure3
sword|      war3 sharp3 metal2 conflict3
blade|      sharp3 metal2 war2 cut1 conflict3
shield|     war3 armour3 conflict3
gun|        war3 danger3 conflict3
bomb|       war2 danger3 fire2 conflict3
army|       war3 army3 team1 conflict3
war|        war3 danger2 army2 conflict3
dragon|     fantasy3 fire2 danger2 fly1 conflict3
ghost|      fantasy3 night2 scary2 danger1 conflict3
monster|    fantasy3 scary3 danger1 conflict3
witch|      fantasy3 magic2 woman1 scary1 danger1 conflict3
wood|       wood3 tree2 material3 object3
iron|       metal3 material3 hard1 object3
steel|      metal3 material3 hard2 object3
glass|      glass3 material2 window1 object3
wool|       material2 wool3 soft2 warm1 object3
";

/// The nouns and every pair's similarity, made once.
pub struct Lexicon {
    pub words: Vec<&'static str>,
    /// `sim[a * n + b]`, in tenths of a percent (0–1000).
    sim: Vec<u16>,
}

impl Lexicon {
    /// Similarity of two nouns in tenths of a percent: 965 is 96.5%.
    pub fn sim(&self, a: usize, b: usize) -> u16 {
        self.sim[a * self.words.len() + b]
    }

    pub fn index(&self, word: &str) -> Option<usize> {
        self.words.iter().position(|w| *w == word)
    }
}

pub fn lexicon() -> &'static Lexicon {
    static LEX: OnceLock<Lexicon> = OnceLock::new();
    LEX.get_or_init(|| {
        let mut words = Vec::new();
        let mut tags: Vec<&str> = Vec::new();
        let mut vectors: Vec<Vec<(usize, f64)>> = Vec::new();
        for line in LEXICON.lines().filter(|l| !l.trim().is_empty()) {
            let (word, list) = line.split_once('|').expect("word|tags");
            words.push(word.trim());
            let mut v = Vec::new();
            for tag in list.split_whitespace() {
                let (name, weight) = tag.split_at(tag.len() - 1);
                let id = tags.iter().position(|t| *t == name).unwrap_or_else(|| {
                    tags.push(name);
                    tags.len() - 1
                });
                v.push((id, f64::from(weight.parse::<u8>().expect("tag weight"))));
            }
            let norm = v.iter().map(|(_, w)| w * w).sum::<f64>().sqrt();
            vectors.push(v.into_iter().map(|(t, w)| (t, w / norm)).collect());
        }
        let n = words.len();
        let mut sim = vec![0u16; n * n];
        for a in 0..n {
            for b in 0..n {
                let dot: f64 = vectors[a].iter().filter_map(|(t, w)| vectors[b].iter().find(|(u, _)| u == t).map(|(_, x)| w * x)).sum();
                sim[a * n + b] = (dot * 1000.0).round().min(1000.0) as u16;
            }
        }
        Lexicon { words, sim }
    })
}

/// True when one noun contains the other ("pine tree" and "tree"): such a hint is not allowed.
pub fn overlaps(a: &str, b: &str) -> bool {
    a.contains(b) || b.contains(a)
}

/// "96.5%"
fn percent(score: u16) -> String {
    format!("{}.{}%", score / 10, score % 10)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The questioner picks the hidden word from its hand.
    Pick,
    Hint,
    Guess,
    /// The guesses are shown for a moment.
    Reveal,
    Over,
}

#[derive(Clone, Debug)]
pub struct Seat {
    pub id: String,
    pub hand: Vec<usize>,
    /// Hand words already hidden (one per round).
    pub used: Vec<usize>,
    pub points: i64,
    pub pieces: u32,
    pub guess: Option<usize>,
    pub extra: Option<usize>,
    /// Has written its guess this guess round.
    pub done: bool,
}

#[derive(Clone, Debug)]
pub struct Hint {
    pub word: usize,
    pub score: u16,
    pub phase: u32,
    /// The best hint of a phase that ran out of hints without reaching 95%.
    pub best: bool,
}

#[derive(Clone, Debug)]
pub struct HwState {
    pub seats: Vec<Seat>,
    pub round: u32,
    /// Questioner order of this round (seat indices).
    pub order: Vec<usize>,
    pub turn: usize,
    pub phase: Phase,
    /// Hint phase of this turn: 1, 2, 3.
    pub hint_phase: u32,
    /// The hidden word: secret to everyone but the questioner until the turn ends.
    pub word: Option<usize>,
    pub hints: Vec<Hint>,
    /// Wrong guesses of earlier phases of this turn (public once revealed).
    pub wrong: Vec<usize>,
    pub found: bool,
    pub turn_over: bool,
    pub time_left_ms: i64,
    pub gap_ms: i64,
    /// Turns started so far.
    pub turns: u64,
    pub seed: u64,
    pub rng: Rng,
    /// Replay moments: a word every other seat guesses, a first hint of 95%+, a word that
    /// survives all three phases.
    pub moments: Moments,
}

impl HwState {
    fn seat(&self, player: &str) -> Option<usize> {
        self.seats.iter().position(|s| s.id == player)
    }

    pub fn questioner(&self) -> usize {
        self.order[self.turn]
    }

    fn phase_hints(&self) -> usize {
        self.hints.iter().filter(|h| h.phase == self.hint_phase).count()
    }

    /// Whether `hint` may be offered now for the hidden word.
    pub fn legal_hint(&self, hint: usize) -> Result<(), &'static str> {
        let lex = lexicon();
        let word = self.word.ok_or("No hidden word yet")?;
        if hint == word || overlaps(lex.words[hint], lex.words[word]) {
            return Err("That hint is or contains the hidden word");
        }
        if self.hints.iter().any(|h| h.word == hint) {
            return Err("That hint was already given");
        }
        Ok(())
    }

    fn start_turn(&mut self) {
        self.phase = Phase::Pick;
        self.word = None;
        self.hints.clear();
        self.wrong.clear();
        self.hint_phase = 1;
        self.found = false;
        self.turn_over = false;
        self.time_left_ms = 0;
        self.gap_ms = 0;
        self.turns += 1;
        for s in &mut self.seats {
            (s.guess, s.extra, s.done) = (None, None, false);
        }
    }

    fn start_hint_phase(&mut self) {
        self.phase = Phase::Hint;
        self.time_left_ms = HINT_MS;
        self.gap_ms = 0;
        for s in &mut self.seats {
            (s.guess, s.extra, s.done) = (None, None, false);
        }
    }

    fn end_hint_phase(&mut self) {
        self.phase = Phase::Guess;
        self.time_left_ms = GUESS_MS;
    }

    fn reveal(&mut self) {
        let word = self.word.expect("a hidden word");
        let mult = i64::from(self.round);
        let q = self.questioner();
        let others: Vec<usize> = (0..self.seats.len()).filter(|&k| k != q).collect();
        let right: Vec<usize> =
            others.iter().copied().filter(|&k| self.seats[k].guess == Some(word) || self.seats[k].extra == Some(word)).collect();
        for &k in &right {
            self.seats[k].points += mult;
        }
        let by = self.seats[q].id.clone();
        if right.is_empty() {
            self.seats[q].points += i64::from(self.hint_phase) * mult;
            for k in others {
                for w in [self.seats[k].guess, self.seats[k].extra].into_iter().flatten() {
                    if !self.wrong.contains(&w) {
                        self.wrong.push(w);
                    }
                }
            }
            self.turn_over = self.hint_phase >= PHASES;
            if self.turn_over {
                self.moments.push(&by, "The word survives all three hint phases");
            }
        } else {
            self.seats[q].points += mult;
            self.found = true;
            self.turn_over = true;
            if right.len() == others.len() {
                self.moments.push(&by, "Every other player guesses the word");
            }
        }
        self.phase = Phase::Reveal;
        self.time_left_ms = REVEAL_MS;
    }

    fn after_reveal(&mut self) {
        if !self.turn_over {
            self.hint_phase += 1;
            self.start_hint_phase();
            return;
        }
        self.turn += 1;
        if self.turn >= self.order.len() {
            self.round += 1;
            if self.round > ROUNDS {
                (self.round, self.turn) = (ROUNDS, self.order.len() - 1);
                self.phase = Phase::Over;
                self.time_left_ms = 0;
                return;
            }
            self.rng.shuffle(&mut self.order);
            self.turn = 0;
        }
        self.start_turn();
    }
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum HwMove {
    /// The questioner hides one of its hand words.
    Pick {
        word: String,
    },
    Hint {
        word: String,
    },
    Guess {
        word: String,
    },
    /// One more written word for a piece, before the guess.
    Extra {
        word: String,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HandWord {
    pub word: &'static str,
    pub used: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HintView {
    pub word: &'static str,
    /// Tenths of a percent.
    pub score: u16,
    pub phase: u32,
    pub best: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeatView {
    pub id: String,
    pub points: i64,
    pub pieces: u32,
    pub done: bool,
    /// Your own always; the others' once revealed.
    pub guess: Option<&'static str>,
    pub extra: Option<&'static str>,
    pub correct: Option<bool>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HwView {
    pub phase: &'static str,
    pub round: u32,
    pub rounds: u32,
    pub turn: usize,
    pub turns: usize,
    pub questioner: String,
    pub you_ask: bool,
    pub hand: Vec<HandWord>,
    /// The hidden word: for the questioner, and for everyone once the turn ends.
    pub word: Option<&'static str>,
    pub hint_phase: u32,
    pub phases: u32,
    pub hints_left: usize,
    pub hints: Vec<HintView>,
    pub wrong: Vec<&'static str>,
    pub found: bool,
    pub turn_over: bool,
    pub time_left_ms: i64,
    pub total_ms: i64,
    pub seats: Vec<SeatView>,
    pub pieces: u32,
    pub my_guess: Option<&'static str>,
    pub my_extra: Option<&'static str>,
    pub done: bool,
    pub score: i64,
    /// Every noun, for the word list.
    pub words: &'static [&'static str],
}

/// How many nouns could serve as a mid-range hint (40–90%) for `word`.
fn richness(word: usize) -> usize {
    let lex = lexicon();
    (0..lex.words.len()).filter(|&b| !overlaps(lex.words[b], lex.words[word]) && (400..900).contains(&lex.sim(word, b))).count()
}

/// A bot's hint: rising in steps through a phase from about 40% to about 80% (88% from phase 2),
/// always under 90% in phase 1 and under 95% in phase 2; in phase 3, after three hints, the
/// closest it has.
fn bot_hint(s: &HwState, rng: &mut Rng) -> usize {
    let lex = lexicon();
    let word = s.word.expect("a hidden word");
    let sim = |b: usize| i64::from(lex.sim(word, b));
    let k = s.phase_hints() as i64;
    // (under this, aiming up to this)
    let (cap, aim) = match s.hint_phase {
        1 => (900, 800),
        _ if s.hint_phase >= PHASES && k >= 3 => (1001, 1000),
        _ => (i64::from(CLOSE), 880),
    };
    let legal: Vec<usize> = (0..lex.words.len()).filter(|&b| s.legal_hint(b).is_ok()).collect();
    let under: Vec<usize> = legal.iter().copied().filter(|&b| sim(b) < cap).collect();
    let pool = if under.is_empty() { &legal } else { &under };
    let aimed: Vec<usize> = pool.iter().copied().filter(|&b| sim(b) <= aim).collect();
    let pool = if aimed.is_empty() { pool } else { &aimed };
    let top = pool.iter().map(|&b| sim(b)).max().unwrap_or(0);
    // Each hint a step above the last of this phase, spread over the hints still to come.
    let last = s.hints.iter().rev().find(|h| h.phase == s.hint_phase).map(|h| i64::from(h.score));
    let target = match last {
        _ if aim >= 1000 => top,
        None => 400,
        Some(last) => last + (top - last).max(0) / (HINTS as i64 - k),
    };
    let higher: Vec<usize> = pool.iter().copied().filter(|&b| last.is_none_or(|l| sim(b) > l)).collect();
    let pool = if higher.is_empty() { pool } else { &higher };
    pool.iter().copied().min_by_key(|&b| (sim(b) - target).abs() + rng.int(0, 30)).unwrap_or(0)
}

/// How far a bot's feel for one candidate word strays from the table, in percent: one slant per
/// word for the whole turn, plus a little per hint.
pub const BOT_SLANT: f64 = 25.0;
pub const BOT_NOISE: f64 = 8.0;
/// How sharply a bot trusts its feel.
const BOT_SIGMA: f64 = 15.0;

/// A seeded number in [-1, 1).
fn wobble(key: u64) -> f64 {
    Rng::new(key ^ (key >> 29).wrapping_mul(0x9e37_79b9)).next_f64() * 2.0 - 1.0
}

/// The words a bot guesser considers, likeliest first, each with how sure it is (0–1). Bots
/// feel similarity with some noise, the same for the whole turn, and each bot its own.
fn bot_candidates(s: &HwState, i: usize) -> Vec<(usize, f64)> {
    let lex = lexicon();
    let n = lex.words.len();
    let cands: Vec<usize> =
        (0..n).filter(|c| !s.hints.iter().any(|h| h.word == *c) && !s.seats[i].hand.contains(c) && !s.wrong.contains(c)).collect();
    let base = s.seed.wrapping_mul(31) ^ (i as u64 * 1_000_003) ^ (s.turns << 40);
    let errors: Vec<f64> = cands
        .iter()
        .map(|&c| {
            let slant = wobble(base ^ (c as u64 * 7_919)) * BOT_SLANT;
            s.hints
                .iter()
                .map(|h| {
                    let noise = wobble(base ^ (c as u64 * 7_919 + h.word as u64 * 104_729 + 1)) * BOT_NOISE;
                    let felt = f64::from(lex.sim(c, h.word)) / 10.0 + slant + noise;
                    (felt - f64::from(h.score) / 10.0).powi(2)
                })
                .sum()
        })
        .collect();
    let least = errors.iter().copied().fold(f64::INFINITY, f64::min);
    let weights: Vec<f64> = errors.iter().map(|e| (-(e - least) / (2.0 * BOT_SIGMA * BOT_SIGMA)).exp()).collect();
    let total: f64 = weights.iter().sum();
    let mut out: Vec<(usize, f64)> = cands.into_iter().zip(weights).map(|(c, w)| (c, w / total)).collect();
    out.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}

pub struct Rules;

impl Game for Rules {
    type State = HwState;
    type Move = HwMove;
    type View = HwView;

    fn info() -> GameInfo {
        GameInfo {
            id: "hidden-word",
            kind: "main",
            difficulty: "medium",
            tags: &["bluff-deduction", "speed-risk"],
            min_players: 4,
            max_players: 6,
            name: "Hidden Word",
            short: "Give hint words that score their similarity to your secret noun, while everyone else tries to guess it.",
        }
    }

    fn setup(players: &[String], seed: u64) -> Result<HwState, String> {
        if players.len() < 4 || players.len() > 6 {
            return Err("Hidden Word needs 4 to 6 players".into());
        }
        let mut rng = Rng::new(seed);
        let mut deck: Vec<usize> = (0..lexicon().words.len()).collect();
        rng.shuffle(&mut deck);
        let seats = players
            .iter()
            .enumerate()
            .map(|(k, id)| Seat {
                id: id.clone(),
                hand: deck[k * HAND..(k + 1) * HAND].to_vec(),
                used: Vec::new(),
                points: 0,
                pieces: PIECES,
                guess: None,
                extra: None,
                done: false,
            })
            .collect();
        let mut order: Vec<usize> = (0..players.len()).collect();
        rng.shuffle(&mut order);
        let mut s = HwState {
            seats,
            round: 1,
            order,
            turn: 0,
            phase: Phase::Pick,
            hint_phase: 1,
            word: None,
            hints: Vec::new(),
            wrong: Vec::new(),
            found: false,
            turn_over: false,
            time_left_ms: 0,
            gap_ms: 0,
            turns: 0,
            seed,
            rng,
            moments: Moments::default(),
        };
        s.start_turn();
        Ok(s)
    }

    fn apply_move(s: &mut HwState, player: &str, mv: HwMove) -> Result<(), String> {
        let i = s.seat(player).ok_or("Not in this game")?;
        let lex = lexicon();
        let q = s.questioner();
        let find = |w: &str| lex.index(w).ok_or_else(|| "That word is not in the list".to_string());
        match mv {
            HwMove::Pick { word } => {
                if s.phase != Phase::Pick || i != q {
                    return Err("Only the questioner picks, before the hints".into());
                }
                let w = find(&word)?;
                let me = &mut s.seats[i];
                if !me.hand.contains(&w) || me.used.contains(&w) {
                    return Err("Pick an unused word from your hand".into());
                }
                me.used.push(w);
                s.word = Some(w);
                s.start_hint_phase();
            }
            HwMove::Hint { word } => {
                if s.phase != Phase::Hint || i != q {
                    return Err("Only the questioner gives hints, in the hint phase".into());
                }
                let w = find(&word)?;
                s.legal_hint(w)?;
                let hidden = s.word.expect("a hidden word");
                let score = lex.sim(w, hidden);
                let first = s.phase_hints() == 0;
                s.hints.push(Hint { word: w, score, phase: s.hint_phase, best: false });
                s.gap_ms = HINT_GAP_MS;
                if score >= CLOSE {
                    if first {
                        let by = s.seats[q].id.clone();
                        s.moments.push(&by, format!("A first hint of {} ends the phase", percent(score)));
                    }
                    s.end_hint_phase();
                } else if s.phase_hints() >= HINTS {
                    let phase = s.hint_phase;
                    if let Some(best) = s.hints.iter_mut().filter(|h| h.phase == phase).max_by_key(|h| h.score) {
                        best.best = true;
                    }
                    s.end_hint_phase();
                }
            }
            HwMove::Guess { .. } | HwMove::Extra { .. } if s.phase != Phase::Guess || i == q || s.seats[i].done => {
                return Err("You cannot write a guess now".into());
            }
            HwMove::Guess { word } => {
                let w = find(&word)?;
                s.seats[i].guess = Some(w);
                s.seats[i].done = true;
                if s.seats.iter().enumerate().all(|(k, seat)| k == q || seat.done) {
                    s.reveal();
                }
            }
            HwMove::Extra { word } => {
                let w = find(&word)?;
                let me = &mut s.seats[i];
                if me.extra.is_some() {
                    return Err("One extra word per guess round".into());
                }
                if me.pieces == 0 {
                    return Err("No pieces left".into());
                }
                me.pieces -= 1;
                me.extra = Some(w);
            }
        }
        Ok(())
    }

    fn tick(s: &mut HwState, ms: u64) {
        let ms = ms as i64;
        match s.phase {
            Phase::Hint => {
                s.gap_ms = (s.gap_ms - ms).max(0);
                s.time_left_ms -= ms;
                if s.time_left_ms <= 0 {
                    s.end_hint_phase();
                }
            }
            Phase::Guess => {
                s.time_left_ms -= ms;
                if s.time_left_ms <= 0 {
                    s.reveal();
                }
            }
            Phase::Reveal => {
                s.time_left_ms -= ms;
                if s.time_left_ms <= 0 {
                    s.after_reveal();
                }
            }
            Phase::Pick | Phase::Over => {}
        }
    }

    fn view_for(s: &HwState, player: &str) -> HwView {
        let lex = lexicon();
        let i = s.seat(player).unwrap_or(0);
        let q = s.questioner();
        let me = &s.seats[i];
        let shown = matches!(s.phase, Phase::Reveal | Phase::Over);
        let word_of = |w: Option<usize>| w.map(|w| lex.words[w]);
        let seats = s
            .seats
            .iter()
            .enumerate()
            .map(|(k, seat)| {
                let open = k == i || shown;
                let wrote = seat.guess.is_some() || seat.extra.is_some();
                let correct = (shown && k != q && wrote).then(|| seat.guess == s.word || seat.extra == s.word);
                SeatView {
                    id: seat.id.clone(),
                    points: seat.points,
                    pieces: seat.pieces,
                    done: seat.done,
                    guess: if open { word_of(seat.guess) } else { None },
                    extra: if open { word_of(seat.extra) } else { None },
                    correct,
                }
            })
            .collect();
        let word_open = i == q || (shown && s.turn_over);
        HwView {
            phase: match s.phase {
                Phase::Pick => "pick",
                Phase::Hint => "hint",
                Phase::Guess => "guess",
                Phase::Reveal => "reveal",
                Phase::Over => "over",
            },
            round: s.round,
            rounds: ROUNDS,
            turn: s.turn + 1,
            turns: s.order.len(),
            questioner: s.seats[q].id.clone(),
            you_ask: i == q,
            hand: me.hand.iter().map(|&w| HandWord { word: lex.words[w], used: me.used.contains(&w) }).collect(),
            word: if word_open { word_of(s.word) } else { None },
            hint_phase: s.hint_phase,
            phases: PHASES,
            hints_left: HINTS - s.phase_hints(),
            hints: s.hints.iter().map(|h| HintView { word: lex.words[h.word], score: h.score, phase: h.phase, best: h.best }).collect(),
            wrong: s.wrong.iter().map(|&w| lex.words[w]).collect(),
            found: s.found,
            turn_over: s.turn_over,
            time_left_ms: s.time_left_ms.max(0),
            total_ms: match s.phase {
                Phase::Hint => HINT_MS,
                Phase::Guess => GUESS_MS,
                Phase::Reveal => REVEAL_MS,
                Phase::Pick | Phase::Over => 0,
            },
            seats,
            pieces: me.pieces,
            my_guess: word_of(me.guess),
            my_extra: word_of(me.extra),
            done: me.done,
            score: me.points,
            words: words(),
        }
    }

    fn is_over(s: &HwState) -> bool {
        s.phase == Phase::Over
    }

    fn results(s: &HwState) -> Vec<PlayerResult> {
        let scores: Vec<(String, i64)> = s.seats.iter().map(|seat| (seat.id.clone(), seat.points)).collect();
        rank_by_score(&scores)
    }

    fn to_move(s: &HwState) -> Vec<String> {
        let q = s.questioner();
        match s.phase {
            Phase::Pick => vec![s.seats[q].id.clone()],
            Phase::Hint if s.gap_ms <= 0 => vec![s.seats[q].id.clone()],
            Phase::Guess => s.seats.iter().enumerate().filter(|(k, seat)| *k != q && !seat.done).map(|(_, seat)| seat.id.clone()).collect(),
            _ => Vec::new(),
        }
    }

    fn moments(s: &HwState, player: &str) -> Vec<Moment> {
        s.moments.for_seat(player)
    }

    fn bot_move(s: &HwState, player: &str, seed: u64) -> HwMove {
        let lex = lexicon();
        let mut rng = Rng::new(seed);
        let i = s.seat(player).unwrap_or(0);
        let word = |w: usize| lex.words[w].to_string();
        match s.phase {
            Phase::Pick => {
                let me = &s.seats[i];
                let free: Vec<usize> = me.hand.iter().copied().filter(|w| !me.used.contains(w)).collect();
                let pick = free.iter().copied().max_by_key(|&w| richness(w) * 100 + rng.index(100)).unwrap_or(me.hand[0]);
                HwMove::Pick { word: word(pick) }
            }
            Phase::Hint if s.word.is_some() => HwMove::Hint { word: word(bot_hint(s, &mut rng)) },
            _ => {
                let ranked = bot_candidates(s, i);
                let me = &s.seats[i];
                match ranked.as_slice() {
                    [(_, sure), (second, _), ..] if *sure > 0.6 && me.pieces > 0 && me.extra.is_none() => {
                        HwMove::Extra { word: word(*second) }
                    }
                    [(best, _), ..] => HwMove::Guess { word: word(*best) },
                    [] => HwMove::Guess { word: word(rng.index(lex.words.len())) },
                }
            }
        }
    }
}

/// Every noun, in lexicon order.
fn words() -> &'static [&'static str] {
    &lexicon().words
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::testing::{bot_games_with, moment_stats};

    fn ix(w: &str) -> usize {
        lexicon().index(w).unwrap_or_else(|| panic!("{w} is not in the lexicon"))
    }

    fn mv(s: &mut HwState, p: &str, m: HwMove) -> Result<(), String> {
        Rules::apply_move(s, p, m)
    }

    fn hint(w: &str) -> HwMove {
        HwMove::Hint { word: w.into() }
    }

    fn guess(w: &str) -> HwMove {
        HwMove::Guess { word: w.into() }
    }

    /// Four seats, "p1" asks first and holds tree; the others hold no word used below.
    fn table() -> HwState {
        let ids: Vec<String> = (1..=4).map(|i| format!("p{i}")).collect();
        let mut s = Rules::setup(&ids, 5).unwrap();
        s.order = vec![0, 1, 2, 3];
        s.turn = 0;
        let hands = [
            ["tree", "dog", "piano", "castle", "soup"],
            ["cat", "rain", "king", "boat", "cake"],
            ["sun", "hat", "ring", "bread", "lion"],
            ["sword", "book", "clock", "milk", "bee"],
        ];
        for (seat, hand) in s.seats.iter_mut().zip(hands) {
            seat.hand = hand.iter().map(|w| ix(w)).collect();
        }
        s
    }

    fn pick_tree() -> HwState {
        let mut s = table();
        mv(&mut s, "p1", HwMove::Pick { word: "tree".into() }).unwrap();
        s
    }

    #[test]
    fn the_lexicon_has_300_distinct_nouns_and_near_synonyms() {
        let lex = lexicon();
        assert_eq!(lex.words.len(), 300);
        let mut sorted = lex.words.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 300, "no noun twice");
        let n = lex.words.len();
        for a in 0..n {
            assert_eq!(lex.sim(a, a), 1000);
            for b in 0..n {
                assert_eq!(lex.sim(a, b), lex.sim(b, a));
            }
        }
        let close = (0..n).filter(|&a| (0..n).any(|b| b != a && lex.sim(a, b) >= CLOSE)).count();
        assert!(close >= 60, "near-synonym clusters reach 95%: {close} nouns have one");
        // Every noun has mid-range hints for a questioner to climb with.
        assert!((0..n).all(|w| richness(w) >= 5), "every noun has hints between 40% and 90%");
    }

    #[test]
    fn similarity_is_the_cosine_of_tags() {
        let lex = lexicon();
        assert!(lex.sim(ix("tree"), ix("oak")) >= CLOSE);
        assert!(lex.sim(ix("sofa"), ix("couch")) >= CLOSE);
        let leaf = lex.sim(ix("tree"), ix("leaf"));
        assert!((400..900).contains(&leaf), "a related noun is in the middle: {leaf}");
        assert!(lex.sim(ix("tree"), ix("piano")) < 200);
        assert_eq!(percent(965), "96.5%");
        assert_eq!(percent(1000), "100.0%");
    }

    #[test]
    fn legal_hints() {
        let s = pick_tree();
        assert_eq!(s.word, Some(ix("tree")));
        assert!(s.legal_hint(ix("tree")).is_err(), "not the word itself");
        assert!(s.legal_hint(ix("pine tree")).is_err(), "not a noun containing it");
        assert!(s.legal_hint(ix("oak")).is_ok());
        let mut s = s;
        mv(&mut s, "p1", hint("leaf")).unwrap();
        assert!(mv(&mut s, "p1", hint("leaf")).is_err(), "no repeat");
        assert!(mv(&mut s, "p2", hint("grass")).is_err(), "only the questioner");
        assert!(mv(&mut s, "p1", hint("spaceship")).is_err(), "only lexicon nouns");
        assert!(mv(&mut s, "p1", HwMove::Pick { word: "dog".into() }).is_err());
        // A noun inside the hidden word is out too.
        let mut t = table();
        t.seats[0].hand[0] = ix("bedroom");
        mv(&mut t, "p1", HwMove::Pick { word: "bedroom".into() }).unwrap();
        assert!(t.legal_hint(ix("bed")).is_err() && t.legal_hint(ix("room")).is_err());
    }

    #[test]
    fn a_hint_of_95_ends_the_phase_and_right_guesses_score() {
        let mut s = pick_tree();
        mv(&mut s, "p1", hint("leaf")).unwrap();
        assert_eq!(s.phase, Phase::Hint);
        mv(&mut s, "p1", hint("oak")).unwrap();
        assert_eq!(s.phase, Phase::Guess);
        assert_eq!(Rules::to_move(&s), ["p2", "p3", "p4"]);
        mv(&mut s, "p2", guess("tree")).unwrap();
        assert!(mv(&mut s, "p2", guess("oak")).is_err(), "one guess");
        assert!(mv(&mut s, "p1", guess("tree")).is_err(), "the questioner does not guess");
        // Hidden until all are in.
        let v = serde_json::to_value(Rules::view_for(&s, "p3")).unwrap();
        assert!(v["seats"][1]["guess"].is_null() && v["word"].is_null());
        mv(&mut s, "p3", guess("tree")).unwrap();
        mv(&mut s, "p4", guess("forest")).unwrap();
        assert_eq!(s.phase, Phase::Reveal);
        let points: Vec<i64> = s.seats.iter().map(|x| x.points).collect();
        assert_eq!(points, [1, 1, 1, 0]);
        let v = serde_json::to_value(Rules::view_for(&s, "p4")).unwrap();
        assert_eq!(v["word"], "tree");
        assert_eq!(v["seats"][1]["guess"], "tree");
        assert_eq!(v["seats"][3]["correct"], false);
        Rules::tick(&mut s, REVEAL_MS as u64);
        assert_eq!((s.phase, s.questioner()), (Phase::Pick, 1));
    }

    #[test]
    fn ten_hints_mark_the_best_and_nobody_guessing_pays_the_phase() {
        let mut s = pick_tree();
        for w in ["leaf", "branch", "grass", "flower", "rose", "seed", "dog", "cat", "piano", "rain"] {
            mv(&mut s, "p1", hint(w)).unwrap();
        }
        assert_eq!(s.phase, Phase::Guess);
        let best = s.hints.iter().find(|h| h.best).unwrap();
        assert_eq!(lexicon().words[best.word], "branch");
        for p in ["p2", "p3", "p4"] {
            mv(&mut s, p, guess("forest")).unwrap();
        }
        assert_eq!(s.seats[0].points, 1, "phase 1 pays 1");
        Rules::tick(&mut s, REVEAL_MS as u64);
        assert_eq!((s.phase, s.hint_phase), (Phase::Hint, 2));
        assert!(s.legal_hint(ix("leaf")).is_err(), "earlier hints stay and do not repeat");
        // Phase 2 ends by the clock: no hint, no guess.
        Rules::tick(&mut s, HINT_MS as u64);
        Rules::tick(&mut s, GUESS_MS as u64);
        assert_eq!(s.seats[0].points, 3, "phase 2 pays 2 more");
        assert_eq!(s.wrong, [ix("forest")]);
        Rules::tick(&mut s, REVEAL_MS as u64);
        Rules::tick(&mut s, HINT_MS as u64);
        Rules::tick(&mut s, GUESS_MS as u64);
        assert_eq!(s.seats[0].points, 6, "phase 3 pays 3 more");
        assert!(s.turn_over && !s.found);
        let m = Rules::moments(&s, "p2");
        assert_eq!((m[0].by.as_str(), m[0].text.as_str()), ("p1", "The word survives all three hint phases"));
        Rules::tick(&mut s, REVEAL_MS as u64);
        assert_eq!(s.questioner(), 1);
    }

    #[test]
    fn round_two_doubles_every_point() {
        let mut s = pick_tree();
        s.round = 2;
        mv(&mut s, "p1", hint("oak")).unwrap();
        mv(&mut s, "p2", guess("tree")).unwrap();
        mv(&mut s, "p3", guess("dog")).unwrap();
        mv(&mut s, "p4", guess("dog")).unwrap();
        let points: Vec<i64> = s.seats.iter().map(|x| x.points).collect();
        assert_eq!(points, [2, 2, 0, 0]);
        let mut s = pick_tree();
        s.round = 2;
        Rules::tick(&mut s, HINT_MS as u64);
        Rules::tick(&mut s, GUESS_MS as u64);
        assert_eq!(s.seats[0].points, 2, "nobody guessing in phase 1 pays 1 × 2");
    }

    #[test]
    fn an_extra_word_costs_a_piece_and_can_win() {
        let mut s = pick_tree();
        mv(&mut s, "p1", hint("oak")).unwrap();
        mv(&mut s, "p2", HwMove::Extra { word: "tree".into() }).unwrap();
        assert!(mv(&mut s, "p2", HwMove::Extra { word: "forest".into() }).is_err(), "one extra per round");
        assert_eq!(s.seats[1].pieces, PIECES - 1);
        mv(&mut s, "p2", guess("forest")).unwrap();
        assert!(mv(&mut s, "p2", HwMove::Extra { word: "leaf".into() }).is_err(), "not after the guess");
        s.seats[2].pieces = 0;
        assert!(mv(&mut s, "p3", HwMove::Extra { word: "tree".into() }).is_err(), "no pieces");
        mv(&mut s, "p3", guess("leaf")).unwrap();
        mv(&mut s, "p4", guess("leaf")).unwrap();
        assert_eq!(s.seats[1].points, 1, "the extra word was right");
        assert_eq!(s.seats[0].points, 1);
    }

    #[test]
    fn views_keep_hands_and_the_word_secret() {
        let s = pick_tree();
        let mine = serde_json::to_value(Rules::view_for(&s, "p1")).unwrap();
        assert_eq!(mine["word"], "tree");
        assert_eq!(mine["youAsk"], true);
        assert_eq!(mine["hand"][0]["used"], true);
        let theirs = serde_json::to_value(Rules::view_for(&s, "p2")).unwrap();
        assert!(theirs["word"].is_null());
        assert_eq!(theirs["hand"][0]["word"], "cat");
        let text = theirs.to_string();
        for w in ["\"tree\"", "\"dog\"", "\"piano\""] {
            // Only the full word list may name them.
            assert_eq!(text.matches(w).count(), 1, "{w} leaks");
        }
        assert_eq!(theirs["words"].as_array().unwrap().len(), 300);
    }

    #[test]
    fn bots_pace_their_hints_and_climb() {
        let mut s = pick_tree();
        assert_eq!(Rules::to_move(&s), ["p1"]);
        let m = Rules::bot_move(&s, "p1", 1);
        mv(&mut s, "p1", m).unwrap();
        assert!(Rules::to_move(&s).is_empty(), "the table reads the hint first");
        Rules::tick(&mut s, HINT_GAP_MS as u64);
        assert_eq!(Rules::to_move(&s), ["p1"]);
        while s.phase == Phase::Hint {
            let m = Rules::bot_move(&s, "p1", s.hints.len() as u64);
            mv(&mut s, "p1", m).unwrap();
        }
        assert_eq!(s.hints.len(), HINTS);
        assert!(s.hints.iter().all(|h| h.score < 900), "under 90% in phase 1");
        // Tree has few hints between 40% and 90%: they climb while they last.
        let scores: Vec<u16> = s.hints.iter().map(|h| h.score).collect();
        assert!(scores[..5].windows(2).all(|w| w[0] < w[1]), "rising: {scores:?}");
        assert!(scores[0] + 300 < scores[4], "from low to high: {scores:?}");
    }

    #[test]
    fn bot_guessers_read_the_hints() {
        let (mut right, mut total) = (0, 0);
        for seed in 0..40 {
            let ids: Vec<String> = (1..=4).map(|i| format!("p{i}")).collect();
            let mut s = Rules::setup(&ids, seed).unwrap();
            let q = s.seats[s.questioner()].id.clone();
            let m = Rules::bot_move(&s, &q, seed);
            mv(&mut s, &q, m).unwrap();
            while s.phase == Phase::Hint {
                let m = Rules::bot_move(&s, &q, seed + s.hints.len() as u64);
                mv(&mut s, &q, m).unwrap();
            }
            let word = s.word.unwrap();
            for k in 0..4 {
                if s.seats[k].id != q {
                    total += 1;
                    right += usize::from(bot_candidates(&s, k)[0].0 == word);
                }
            }
        }
        // Good, not perfect after one phase of hints.
        assert!(right * 5 >= total, "bots find words: {right}/{total}");
        assert!(right * 10 <= total * 9, "bots miss some: {right}/{total}");
    }

    #[test]
    fn a_first_hint_of_95_is_a_replay_moment() {
        let mut s = pick_tree();
        mv(&mut s, "p1", hint("oak")).unwrap();
        let m = Rules::moments(&s, "p3");
        assert_eq!(m.len(), 1);
        let pct = percent(lexicon().sim(ix("tree"), ix("oak")));
        assert_eq!((m[0].by.as_str(), m[0].text.clone()), ("p1", format!("A first hint of {pct} ends the phase")));
        for p in ["p2", "p3", "p4"] {
            mv(&mut s, p, guess("tree")).unwrap();
        }
        let m = Rules::moments(&s, "p2");
        assert_eq!(m[1].text, "Every other player guesses the word");
    }

    #[test]
    fn thousand_bot_games() {
        bot_games_with::<Rules>(1000, 4, 5_000);
        bot_games_with::<Rules>(50, 6, 8_000);
    }

    #[test]
    fn replay_moments_are_rare_but_happen() {
        let stats = moment_stats::<Rules>(300, 4, 5_000);
        assert!(stats.with_any * 4 >= stats.games, "too rare: {stats:?}");
        assert!(stats.with_any * 5 <= stats.games * 4, "too common: {stats:?}");
        assert!(stats.most <= 5, "too many in one game: {stats:?}");
    }
}
