// Hungarian for Color Link (i18n.ts). The English text is the key.

import type { Locale } from '../../i18n';

const hu: Locale = {
  name: 'Színkötő',
  short:
    'Rakj le színes bábukat úgy, hogy minden szín összeköthető maradjon egy hosszú úttal, és mondd ki, hogy „lehetetlen”, ha már nem az.',
  strings: {
    'Round {n} of {total}': 'Kör: {n} / {total}',
    'first to {n}': '{n} pontig',
    '{name} ran out of time.': '{name} kifutott az időből.',
    '{name} showed every path: the proof holds.': '{name} minden utat megmutatott: a bizonyítás áll.',
    "{name}'s proof failed.": '{name} bizonyítása elbukott.',
    '{name} ran out of time for the proof.': '{name} kifutott a bizonyítás idejéből.',
    'Every piece is placed and every colour can be joined.': 'Minden bábu lent van, és minden szín összeköthető.',
    'Every piece is placed and no full set of paths was found.': 'Minden bábu lent van, és nem található teljes útkészlet.',
    'Game over.': 'Vége a játéknak.',
    'You called it impossible. {name} is drawing the proof…': 'Lehetetlennek mondtad. {name} rajzolja a bizonyítást…',
    '{name} chooses who goes first…': '{name} választja ki, ki kezd…',
    '{name} is thinking…': '{name} gondolkodik…',
    'You lost the round: choose who goes first.': 'Elvesztetted a kört: válaszd ki, ki kezd.',
    '{name} called it impossible: draw a path for every colour.': '{name} lehetetlennek mondta: rajzolj utat minden színhez.',
    'Place 1 piece: pick a colour, then tap an empty square.': 'Rakj le 1 bábut: válassz színt, aztán koppints egy üres mezőre.',
    'Place 2 pieces of different colours: pick a colour, then tap a square.':
      'Rakj le 2 különböző színű bábut: válassz színt, aztán koppints egy mezőre.',
    'Blocked square': 'Lezárt mező',
    'Piece {letter}': '{letter} bábu',
    'Empty square': 'Üres mező',
    'Round {n}:': '{n}. kör:',
    '{name} takes the point.': 'A pontot {name} kapja.',
    'Colour {letter}, {n} left': '{letter} szín, {n} maradt',
    Impossible: 'Lehetetlen',
    'Place ({n}/{need})': 'Lerakás ({n}/{need})',
    'Every colour must stay joinable by a path of {n} or more squares; paths never share a square.':
      'Minden színnek összeköthetőnek kell maradnia egy legalább {n} mezős úttal; két út nem használhatja ugyanazt a mezőt.',
    'Keys: A–N pick a colour, Enter places, X calls impossible.': 'Billentyűk: A–N színt választ, az Enter lerak, az X lehetetlent mond.',
    'Colour {letter}': '{letter} szín',
    'Tap a piece, then drag or tap square by square to its partner. A lone piece needs {n} squares and its partner goes at the end. Tap a square of a path to cut it back there.':
      'Koppints egy bábura, aztán húzd vagy koppintsd mezőről mezőre a párjáig. Egy magányos bábunak {n} mező kell, a párja az út végére kerül. Egy út mezőjére koppintva odáig visszavágod.',
    'Give up': 'Feladom',
    'Submit proof': 'Bizonyítás beküldése',
    'Drag with the mouse; Backspace takes a square back, Enter submits.':
      'Húzd az egérrel; a Backspace visszavesz egy mezőt, az Enter beküldi.',
    'I go first': 'Én kezdek',
    '{name} goes first': '{name} kezd',
    'Keys: 1 you first, 2 the other first.': 'Billentyűk: 1 te kezdesz, 2 a másik kezd.',
    // Replay moments written by the rules (crates/rules/src/games/color_link.rs).
    'Proof made it': 'A bizonyítás összejött',
    'Proof filled every square but one': 'A bizonyítás egy kivételével minden mezőt kitöltött',
    'Called impossible, and it was': 'Lehetetlent mondott, és tényleg az volt',
  },
};

export default hu;
