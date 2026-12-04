// Hungarian for Hit, Stay (i18n.ts). The English text is the key.

import type { Locale } from '../../i18n';

const hu: Locale = {
  name: 'Kérek, állok',
  short:
    'Licitálj, kérj lapot vagy állj meg, és kerülj a kockával dobott határhoz a legközelebb, túllépés nélkül; maradj utolsóként zsetonnal.',
  strings: {
    ante: 'beszálló',
    check: 'passz',
    call: 'megad',
    raise: 'emel',
    fold: 'bedob',
    hit: 'kér',
    stay: 'áll',
    'Game over.': 'Vége a játéknak.',
    'You are out. The bots play on…': 'Kiestél. A botok játszanak tovább…',
    'You folded. Waiting for the round to end…': 'Bedobtad. Várakozás a kör végére…',
    'Show one of your three cards.': 'Mutasd meg a három kártyád egyikét.',
    'Waiting for the others to show a card…': 'Várakozás, hogy a többiek is megmutassanak egy kártyát…',
    '{n} to call.': '{n} a megadáshoz.',
    'Your bet: check or raise.': 'Te licitálsz: passz vagy emelés.',
    'Hit or stay? Your total is {n}.': 'Kérsz vagy állsz? Az összeged {n}.',
    '{name} is thinking…': '{name} gondolkodik…',
    'Show a card': 'Mutass egy kártyát',
    'First bets': 'Első licitkör',
    'Hit or stay': 'Kérsz vagy állsz',
    'Second bets': 'Második licitkör',
    'Game over': 'Vége',
    'Round {n} of {total}': '{n}. kör / {total}',
    Limit: 'Határ',
    Pot: 'Kassza',
    'ante {n}': 'beszálló {n}',
    '{n} cards in the deck': '{n} kártya a pakliban',
    out: 'kiesett',
    'bet {n}': 'tét {n}',
    'shows {n}': 'látható {n}',
    'Round {n}: limit {limit}, pot {pot}': '{n}. kör: határ {limit}, kassza {pot}',
    'Everyone else folded: {name} takes the pot.': 'Mindenki más bedobta: {name} viszi a kasszát.',
    '{n}, over': '{n}, túl a határon',
    'Out: {names}': 'Kiesett: {names}',
    'Show {n}': '{n} megmutatása',
    'Your total: {n} of {limit}': 'Az összeged: {n} / {limit}',
    'Raise +{n}': 'Emelés +{n}',
    Fold: 'Bedobás',
    'Call {n}': 'Megadás {n}',
    Check: 'Passz',
    Stay: 'Állok',
    Hit: 'Kérek',
    '1–3 show a card · C check/call · R raise · + / − amount · F fold · H hit · S stay.':
      '1–3 kártya megmutatása · C passz/megadás · R emelés · + / − összeg · F bedobás · H kérek · S állok.',
  },
  // Replay moments written by the rules (crates/rules/src/games/hit_stay.rs).
  patterns: [
    ['Bluff takes the pot of (\\d+)', 'Blöff viszi a kasszát (+$1)'],
    ['Exactly (-?\\d+) takes the pot of (\\d+)', 'Pontosan $1 viszi a kasszát (+$2)'],
    ['All in and over: (\\d+) on a limit of (\\d+)', 'Mindent bele, de túl a határon: $1, a határ $2'],
  ],
};

export default hu;
