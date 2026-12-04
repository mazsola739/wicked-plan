// Hungarian for Gradation (i18n.ts). The English text is the key.

import type { Locale } from '../../i18n';

const hu: Locale = {
  name: 'Színátmenet',
  short:
    'Töltsd meg titokban a 7 árnyalt tárolót növekvő számkockákkal, aztán párbajozz körről körre; aki elsőként nyer két párbajt zsinórban, győz.',
  strings: {
    dark: 'sötét',
    mid: 'középső',
    light: 'világos',
    white: 'fehér',
    '{shade}: {n}': '{shade}: {n}',
    '{shade}: {n}, tap to take out': '{shade}: {n}, koppints a kivételhez',
    vs: 'vs.',
    'Your line-up': 'A sorod',
    '{n} more cubes': 'Még {n} kocka',
    'Sum above {max}: take a cube out': 'Az összeg {max} fölött van: vegyél ki egy kockát',
    'Ready to set': 'Rögzíthető',
    'Sum {sum} / {max}': 'Összeg: {sum} / {max}',
    'Cube {n}, {left} left': '{n}-es kocka, {left} maradt',
    Clear: 'Törlés',
    'Set line-up': 'Sor rögzítése',
    'Type 0–9 to add a cube, Backspace takes the last out, Enter sets.':
      'A 0–9 billentyű kockát tesz be, a Backspace kiveszi az utolsót, az Enter rögzít.',
    'You won two duels in a row!': 'Két párbajt nyertél zsinórban!',
    '{name} won two duels in a row.': '{name} két párbajt nyert zsinórban.',
    'No one won two in a row: the most round points win.': 'Senki sem nyert kettőt zsinórban: a legtöbb körpont nyer.',
    'You sit out: {a} duels {b}.': 'Most kimaradsz: {a} és {b} párbajozik.',
    'Fill your 7 containers: small to large, sum at most {max}.': 'Töltsd meg a 7 tárolódat: kicsitől nagyig, legfeljebb {max} összegben.',
    'Waiting for {name} to fill…': 'Várakozás, amíg {name} feltölt…',
    'Your lead: tap a container to put forward.': 'Te kezdesz: koppints egy tárolóra, amelyet kiteszel.',
    '{name} is choosing a container…': '{name} tárolót választ…',
    '{name} put forward a {shade} container. Tap yours to answer.': '{name} kitett egy {shade} tárolót. Koppints a tiédre a válaszhoz.',
    'Waiting for {name} to answer…': 'Várakozás {name} válaszára…',
    'Game over': 'Vége a játéknak',
    'Duel {d} · filling': '{d}. párbaj · feltöltés',
    'Duel {d} · round {n} of {total}': '{d}. párbaj · {n}. kör / {total}',
    leads: 'kezd',
    set: 'kész',
    filling: 'tölt',
    'Containers left: {dark} dark, {mid} mid, {light} light, {white} white':
      'Maradt tárolók: {dark} sötét, {mid} középső, {light} világos, {white} fehér',
    '{name} puts forward': '{name} kiteszi:',
    'This duel': 'Ez a párbaj',
    'Last duel': 'Előző párbaj',
    '{n} in a row': '{n} zsinórban',
    '{w} duels won': '{w} megnyert párbaj',
    '{p} points': '{p} pont',
    'Duel {n}: {a} {sa}:{sb} {b}': '{n}. párbaj: {a} {sa}:{sb} {b}',
    'tied, played again': 'döntetlen, újrajátszva',
    'Your containers': 'A tárolóid',
    used: 'felhasználva',
    'Keys 1–7 pick a container from the left.': 'Az 1–7 billentyű balról választ tárolót.',
  },
  // Replay moments written by the rules (crates/rules/src/games/gradation.rs).
  patterns: [
    ['9 meets 9: the biggest numbers draw', '9 a 9 ellen: döntetlen a legnagyobbak között'],
    ["A 0 thrown to (\\{[a-z0-9-]+\\})'s 9", '0-s áldozat $1 9-ese ellen'],
    ['Deciding duel won by a single point, (\\d+):(\\d+)', 'A döntő párbaj egyetlen ponttal, $1:$2'],
    ['Duel won from 0:3 down, (\\d+):(\\d+)', 'Párbaj 0:3-ról megfordítva, $1:$2'],
  ],
};

export default hu;
