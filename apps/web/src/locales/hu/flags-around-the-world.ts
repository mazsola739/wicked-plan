// Hungarian for Flags Around the World (i18n.ts). The English text is the key.

import type { Locale } from '../../i18n';

const hu: Locale = {
  name: 'Zászlók a világ körül',
  short: '10 zászló villan fel, másodpercenként egy; aztán válaszd ki őket egy 25-ös rácsból, tele hasonmásokkal.',
  strings: {
    Flag: 'Zászló',
    'Next: overtime': 'Következik: hosszabbítás',
    'Next: round {n} of {total}': 'Következik: {n}. kör / {total}',
    'Overtime {n}': '{n}. hosszabbítás',
    'Round {n} of {total}': '{n}. kör / {total}',
    done: 'kész',
    'marking…': 'jelöl…',
    waits: 'vár',
    ready: 'kész',
    '+{n}': '+{n}',
    'Flag {n} of {total}': '{n}. zászló / {total}',
    '{n} flags, one second each. Watch closely.': '{n} zászló, mindegyik egy másodpercig. Figyelj jól!',
    'Remember the colours and which way they run.': 'Jegyezd meg a színeket, és hogy merre futnak a sávok.',
    'You sit this overtime out; watch along.': 'Ebből a hosszabbításból kimaradsz; nézd te is.',
    'You sit this overtime out.': 'Ebből a hosszabbításból kimaradsz.',
    'Locked in. Waiting for the others…': 'Rögzítve. Várakozás a többiekre…',
    'Tap the {n} flags you saw.': 'Koppints arra a {n} zászlóra, amelyet láttál.',
    'Confirm ({n} of {total})': 'Kész ({n} / {total})',
    'Keys: arrows move, Space marks, Enter confirms.': 'Billentyűk: a nyilak mozgatnak, a Szóköz jelöl, az Enter véglegesít.',
    'You sat that round out.': 'Abból a körből kimaradtál.',
    'You got {n} of {total} right.': '{total}-ből {n} jó.',
    'Green: right. Red: wrong mark. Gold: a flag you missed.': 'Zöld: jó. Piros: rossz jelölés. Arany: kihagyott zászló.',
    'A tie at the top: overtime with {n} flags.': 'Holtverseny az élen: hosszabbítás {n} zászlóval.',
    'A tie at the top: the tied players play overtime with {n} flags.':
      'Holtverseny az élen: az egyenlő állású játékosok hosszabbítást játszanak {n} zászlóval.',
    'Waiting for the others…': 'Várakozás a többiekre…',
    Start: 'Indulás',
    'Next round': 'Következő kör',
    'Keys: Enter goes on.': 'Billentyűk: az Enter továbblép.',
    // Replay moment written by the rules (crates/rules/src/games/flags_around_the_world.rs).
    'Overtime won by one flag': 'Hosszabbítás megnyerve egyetlen zászlóval',
  },
  patterns: [
    // Replay moment and a refused mark, written by the rules (flags_around_the_world.rs).
    ['All (\\d+) flags right', 'Mind a(z) $1 zászló jó'],
    ['(\\d+) marks already: take one off first', 'Már $1 jelölésed van: előbb vegyél le egyet'],
  ],
};

export default hu;
