// Hungarian for Equation Traffic Light (i18n.ts). The English text is the key.

import type { Locale } from '../../i18n';

const hu: Locale = {
  name: 'Egyenletlámpa',
  short: 'Rejts el egy igaz, 9 cellás egyenletet, és fejtsd meg az ellenfeledét: zöld, sárga és piros cellák vezetnek.',
  strings: {
    empty: 'üres',
    green: 'zöld',
    yellow: 'sárga',
    red: 'piros',
    'Cell {n}: {what}': '{n}. cella: {what}',
    'No guess in time': 'Nem tippelt időben',
    'Build your equation': 'Építsd meg az egyenleted',
    'Turn {n} of {total}': 'Kör: {n} / {total}',
    'Game over': 'Vége a játéknak',
    'Rematch {n}': '{n}. visszavágó',
    'Both found the equation on the same turn: a new game with new equations.':
      'Mindketten ugyanabban a körben fejtettétek meg az egyenletet: új játék, új egyenletekkel.',
    'Nobody found the equation in {n} turns: a new game with new equations.':
      'Senki sem fejtette meg az egyenletet {n} kör alatt: új játék, új egyenletekkel.',
    'You found the equation first: you win!': 'Te fejtetted meg előbb az egyenletet: nyertél!',
    '{name} found your equation first.': '{name} fejtette meg előbb az egyenletedet.',
    "{name}'s equation": '{name} egyenlete',
    "Your guesses at {name}'s equation": 'A tippjeid {name} egyenletére',
    'No guesses yet.': 'Még nincs tipp.',
    'Your equation': 'A te egyenleted',
    "{name}'s guesses at yours": '{name} tippjei a te egyenletedre',
    'right place': 'jó helyen',
    elsewhere: 'máshol van',
    'not in it (or too many)': 'nincs benne (vagy túl sok)',
    'Equation handed in. Waiting for {name}…': 'Egyenlet leadva. Várakozás: {name}…',
    'Guess entered. Waiting for {name}…': 'Tipp leadva. Várakozás: {name}…',
    'Your secret equation': 'A titkos egyenleted',
    'Your guess': 'A tipped',
    '{name} is ready': '{name} már kész',
    'Fill all 9 cells with a true equation.': 'Töltsd ki mind a 9 cellát egy igaz egyenlettel.',
    'True: every side is {v}': 'Igaz: minden oldal értéke {v}',
    'Previous cell': 'Előző cella',
    'Next cell': 'Következő cella',
    Erase: 'Törlés',
    'Keep greens': 'Zöldek megtartása',
    Clear: 'Mind törlése',
    'Hand in': 'Leadom',
    Guess: 'Tippelek',
    'Keys: type digits and + - * / = ^, ← → move, Backspace erases, Enter sends.':
      'Billentyűk: számjegyek és + - * / = ^, ← → léptet, a Backspace töröl, az Enter elküldi.',
    // Why a line is not a true equation (the screen and the rules say the same).
    'Use at least one =': 'Legalább egy = kell',
    'Two signs next to each other': 'Két jel áll egymás mellett',
    'A side begins or ends with a sign': 'Egy oldal jellel kezdődik vagy végződik',
    'A number starts with 0': 'Egy szám 0-val kezdődik',
    'Division by zero': 'Nullával osztás',
    'A step is not a whole number': 'Egy lépés eredménye nem egész szám',
    '0^0 is not allowed': 'A 0^0 nem megengedett',
    'A number is too big': 'Egy szám túl nagy',
    'Not true: the sides differ': 'Nem igaz: az oldalak különböznek',
    // Errors written by the rules (crates/rules/src/games/equation_traffic_light.rs).
    'You have already handed in your equation': 'Már leadtad az egyenletedet',
    'You have already guessed this turn': 'Ebben a körben már tippeltél',
    'Not now': 'Most nem',
    'Game is over': 'Vége a játéknak',
    // Replay moments written by the rules.
    'All green but one cell': 'Egy cella híján minden zöld',
    'Equation cracked on turn 1': 'Egyenlet megfejtve már az 1. körben',
  },
  patterns: [
    ['Equation cracked on turn (\\d+)', 'Egyenlet megfejtve a $1. körben'],
    ['Unknown symbol (.)', 'Ismeretlen jel: $1'],
  ],
};

export default hu;
