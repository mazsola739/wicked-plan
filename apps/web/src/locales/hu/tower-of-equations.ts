// Hungarian for Tower of Equations (i18n.ts). The English text is the key.

import type { Locale } from '../../i18n';

const hu: Locale = {
  name: 'Egyenlettorony',
  short: 'Licitálj, hány lépésből rakod a szám- és műveletkockákat a célszámot adó toronnyá; aki elsőként eléri a 7-et, nyer.',
  strings: {
    '1 move': '1 lépés',
    '{n} moves': '{n} lépés',
    'Nobody buzzed: the problem is void.': 'Senki sem jelentkezett: a feladat elmarad.',
    'You built it: {d}.': 'Megépítetted: {d}.',
    'You missed it: {d}. The blocks go back.': 'Nem sikerült: {d}. A kockák visszakerülnek.',
    '{name} built it: {d}.': '{name} megépítette: {d}.',
    '{name} missed it: {d}. The blocks go back.': '{name} elrontotta: {d}. A kockák visszakerülnek.',
    'Game over.': 'Vége a játéknak.',
    'Build it in exactly {moves}.': 'Építsd meg pontosan ennyiből: {moves}.',
    '{name} is building in {moves}…': '{name} épít, ennyiből: {moves}…',
    'You sit this round out.': 'Ezt a kört kihagyod.',
    'You bid {moves}. Waiting…': 'A licited: {moves}. Várakozás…',
    'You passed. Waiting…': 'Passzoltál. Várakozás…',
    '{name} bid {moves}. Name a lower number, or pass.': '{name} licitje: {moves}. Mondj kisebbet, vagy passzolj.',
    'Buzz: how many moves do you need?': 'Jelentkezz: hány lépésre van szükséged?',
    out: 'kiesett',
    'safe #{n}': 'biztonságban, {n}.',
    'bid {n} (late)': 'licit: {n} (pótidőben)',
    'bid {n}': 'licit: {n}',
    passed: 'passzolt',
    'sits out': 'kimarad',
    'thinking…': 'gondolkodik…',
    'Round {n} · overtime': '{n}. kör · hosszabbítás',
    'Round {n} · first to {goal}': '{n}. kör · {goal} pontig',
    Target: 'Cél',
    Floors: 'Emelet',
    empty: 'üres',
    'Stack {n}': '{n}. oszlop',
    '{n} floors': '{n} emelet',
    'Flip back': 'Vissza fordítva',
    'Drop here': 'Ide tedd',
    'Fewest moves: {moves}.': 'A legkevesebb lépés: {moves}.',
    Pass: 'Passz',
    Buzz: 'Jelentkezés',
    'Buzz {moves}': 'Jelentkezés: {moves}',
    'Keys: 1–9 pick a number, Enter buzzes, P passes.': 'Billentyűk: az 1–9 választ számot, az Enter jelentkezik, a P passzol.',
    Moves: 'Lépések',
    'Lifted from stack {n}, top first:': 'Felemelve a(z) {n}. oszlopról, felülről lefelé:',
    'Tap a block: it and every block above it lift together.': 'Koppints egy kockára: a felette lévőkkel együtt emeled fel.',
    'No moves left: submit the tower.': 'Nincs több lépésed: add be a tornyot.',
    'Flip: on': 'Fordítás: be',
    'Flip: off': 'Fordítás: ki',
    Cancel: 'Mégse',
    'Submit the tower': 'A torony beadása',
    'Keys: 1–3 lift from or drop on a stack, ↑↓ change how many, F flips, Esc cancels, Enter submits.':
      'Billentyűk: az 1–3 felemel egy oszlopról vagy lerak rá, a ↑↓ állítja, hányat, az F fordít, az Esc mégse, az Enter bead.',
  },
  // Replay moments written by the rules (crates/rules/src/games/tower_of_equations.rs).
  patterns: [
    ['Undercut to (\\d+) moves? and built it \\(\\+2\\)', 'Alálicitált $1 lépésre, és megépítette (+2)'],
    ['Undercut to (\\d+) moves? and fell short \\(-2\\)', 'Alálicitált $1 lépésre, és elbukott (-2)'],
    ['Reached 7 after trailing by (\\d+)', 'Elérte a 7-et, pedig $1 ponttal le volt maradva'],
  ],
};

export default hu;
