// Hungarian for Card Janggi (i18n.ts). The English text is the key.

import type { Locale } from '../../i18n';

const hu: Locale = {
  name: 'Kártyás janggi',
  short:
    'Tedd le képpel lefelé az öt lépéskártyádat, aztán üsd ki a nagy bábut, vagy érj el a kezdőmezőjére. Aki előbb nyer 2 kört a 3-ból, győz.',
  strings: {
    Rat: 'Patkány',
    Horse: 'Ló',
    Monkey: 'Majom',
    Elephant: 'Elefánt',
    Giraffe: 'Zsiráf',
    'large piece taken': 'leütötte a nagy bábut',
    'target square reached': 'elérte a célmezőt',
    'more pieces after 40 moves': '40 lépés után több bábuja maradt',
    'large piece nearer its target after 40 moves': '40 lépés után a nagy bábuja közelebb állt a célhoz',
    'a full tie after 40 moves: played again': '40 lépés után teljes döntetlen: újrajátszás',
    '{name}: {card} had no move and was passed.': '{name}: a(z) {card} kártyával nem volt lépés, kimaradt.',
    'Time ran out: {name} was moved with the {card}.': 'Lejárt az idő: {name} helyett az ellenfél lépett a(z) {card} kártyával.',
    '{name}: {card} took the large piece!': '{name}: a(z) {card} leütötte a nagy bábut!',
    '{name}: {card} took a piece.': '{name}: a(z) {card} leütött egy bábut.',
    '{name} moved with the {card}.': '{name} a(z) {card} kártyával lépett.',
    'Round {n}: {how}': '{n}. kör: {how}',
    'Round {n}: {name} won ({how})': '{n}. kör: {name} nyert ({how})',
    'You won the duel!': 'Megnyerted a párbajt!',
    '{name} won the duel.': '{name} nyerte a párbajt.',
    'Lay 4 cards in the order you will use them; the fifth goes last.':
      'Tegyél le 4 kártyát abban a sorrendben, ahogy használni fogod őket; az ötödik kerül a végére.',
    'Lay your 5 cards in the order you will use them.': 'Tedd le az 5 kártyádat abban a sorrendben, ahogy használni fogod őket.',
    'Waiting for {name} to lay…': 'Várakozás, amíg {name} leteszi a kártyáit…',
    'Your turn: pick a piece to move with the {card}.': 'Te lépsz: válassz egy bábut, amellyel a(z) {card} szerint lépsz.',
    'Now tap where it goes.': 'Most koppints oda, ahová lép.',
    '{name} is thinking…': '{name} gondolkodik…',
    'Round {n}': '{n}. kör',
    laying: 'lerakás',
    'move {n} of {max}': '{n}/{max}. lépés',
    empty: 'üres',
    yours: 'tiéd',
    theirs: 'ellenfélé',
    large: 'nagy',
    small: 'kicsi',
    'Square {c},{r}: {what}': '{c},{r} mező: {what}',
    You: 'Te',
    'first to 2 rounds': '2 nyert körig',
    'Your cards': 'A kártyáid',
    'Your order': 'A sorrended',
    Clear: 'Törlés',
    'Lay cards': 'Lerakom',
    'Keys: 1–5 pick a card, Backspace takes it back, Enter lays.':
      'Billentyűk: 1–5 kártyát választ, a Backspace visszavesz, az Enter lerak.',
    "{name}'s cards": '{name} kártyái',
    'face down': 'képpel lefelé',
    '{name} has laid.': '{name} már lerakott.',
    '{name} is laying…': '{name} rakja a kártyáit…',
    'Click a piece, then where it goes. Esc cancels.': 'Kattints egy bábura, aztán oda, ahová lép. Az Esc visszavon.',
    'Your large piece wins on the ringed square; theirs on the dashed one.':
      'A nagy bábud a keretes mezőn nyer, az ellenfélé a szaggatott keretesen.',
  },
  // Replay moments written by the rules (crates/rules/src/games/card_janggi.rs).
  patterns: [
    ['Horse takes the leader: duel won', 'A Ló leüti a vezért: megnyert párbaj'],
    ['Duel won on the target square', 'Párbaj megnyerve a célmezőn'],
    ['Duel won with fewer pieces \\((\\d+) against (\\d+)\\)', 'Párbaj megnyerve kevesebb bábuval ($1 a $2 ellen)'],
  ],
};

export default hu;
