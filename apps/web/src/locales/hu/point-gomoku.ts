// Hungarian for Point Gomoku (i18n.ts). The English text is the key.

import type { Locale } from '../../i18n';

const hu: Locale = {
  name: 'Pontgyűjtő amőba',
  short: 'A 3, 4 és 5 hosszú sor 1, 3 és 6 pontot ér: aki előbb eléri a 15-öt, nyer.',
  strings: {
    '{name} won.': '{name} nyert.',
    'The board is full and the points are equal: a draw.': 'Megtelt a tábla, és egyenlő a pontszám: döntetlen.',
    'Tap again (or Place) to put your stone here.': 'Koppints rá újra (vagy a Lerakásra), hogy ide tedd a kövedet.',
    'Your turn: tap an empty square.': 'Te lépsz: koppints egy üres mezőre.',
    '{name} is thinking…': '{name} gondolkodik…',
    'Your stone scored +{n}.': 'A köved +{n} pontot szerzett.',
    '{name} scored +{n}.': '{name} +{n} pontot szerzett.',
    'First to {n} points': 'Aki előbb eléri a(z) {n} pontot',
    'Square {n}: {state}': '{n}. mező: {state}',
    empty: 'üres',
    yours: 'tiéd',
    Place: 'Lerakás',
    'A line of 3 scores 1, of 4 scores 3, of 5 or more scores 6.': 'A 3 hosszú sor 1 pontot ér, a 4 hosszú 3-at, az 5 vagy hosszabb 6-ot.',
    'Keys: arrows move, Enter places.': 'Billentyűk: a nyilak mozgatnak, az Enter lerak.',
  },
  // Replay moments written by the rules (crates/rules/src/games/point_gomoku.rs).
  patterns: [
    ['(\\d+) points with one stone', '$1 pont egyetlen kővel'],
    ['Comeback win from (\\d+) points behind', 'Győzelem $1 pontos hátrányból'],
  ],
};

export default hu;
