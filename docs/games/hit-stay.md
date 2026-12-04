# Hit, Stay

Main match, 3–5 seats (on the page: you + 3 bots). Code: `crates/rules/src/games/hit_stay.rs`,
screen: `apps/web/src/games/HitStay.tsx`.

## How to play

**Goal:** be the last player with chips, by getting close to the limit without going over it.

- Everyone starts with 30 chips. Each round everyone pays an ante of 1 chip, and a die sets this round's **limit** (5 to 12).
- You get 3 number cards face down and show one of them. The cards run from -1 to 7.
- **Bet:** call, raise or fold, over two betting rounds. Nobody can bet more than the poorest player still has.
- **Hit or stay:** take one more card face up, or stay. Your total is the sum of all your cards.
- **Showdown:** a total over the limit ranks last. Otherwise the closest total to the limit wins the pot; ties go to more cards, then are split.
- Run out of chips and you are out. Read the table: a big bet can be a bluff.
- **On the show:** In one round Player A, holding two cards on a limit of 8, bet and raised until the whole stack was in. Then A kept hitting, drew four cards and went over, while Player E stayed on exactly 8 and took the pot. A was out in the very first round.

## Rules in detail

- **Seats:** 3–5, each for themselves (the show: 5). Seat 0 is you. The first player is drawn by lot; play goes clockwise and the first player moves one seat each round.
- **Deck:** 35 number cards: one 7, two 6, three 5, four 4, five 3, six 2, seven 1, seven -1. **Reshuffled every round (ours)**, so the deck is full at each deal.
- **Chips:** 30 each (**ours**: the show adds 1 chip for every piece held; the page has no pieces).
- **Round:**
  1. **Ante:** 1 chip from everyone; it rises by 1 every 10 rounds. A player who cannot pay the ante is out.
  2. **Limit:** an 8-sided die numbered 5 to 12 (seeded) is rolled; the result is the limit for card sums this round.
  3. **Deal:** 3 cards face down to each player, who then shows one of them.
  4. **First betting round**, from the first player: call, raise or fold, until all bets are equal. No bet may exceed the chips of the poorest player (no side pots). **Raise sizes (ours):** any whole number from 1 up to that cap; at most 3 raises per betting round, then only call or fold.
  5. **Hit or stay:** players still in decide in turn from the first player. Hit: one more card from the deck, dealt **face up**. Stay: no more cards. Repeat until the cards run out or everyone stays in the same pass. (**Ours:** once you stay you cannot hit again; the page limits a hand to 8 cards.)
  6. **Second betting round**, the same way.
  7. **Showdown:** all cards shown. A sum over the limit ranks last. Among sums within the limit the closest wins the pot; equal sums: more cards wins; equal card count too: a draw. If everyone is over, a draw. If all others fold, the last player takes the pot with no showdown.
- A draw splits the pot among the tied players; leftover chips go to the tied player nearest the first player.
- **End:** a player with 0 chips is out; the first out ranks last. Play goes on until one player has chips. **Round cap (ours):** after round 30 the game ends and chips decide the rank.
- **Ranking:** order of exit (later is better); the last player standing is first. Points by rank: 1000 for the first, 100 for the last, evenly between.
- **Moves:** `{type:"call"}`, `{type:"raise", amount}`, `{type:"fold"}`, `{type:"hit"}`, `{type:"stay"}`, `{type:"show", card}`.
- **View:** your own 3 cards and hits; for others, the shown card, every face-up hit, sums of the face-up cards, chips, pot, limit, bets, who folded. Other players' two hidden cards never leave the state until the showdown. The deck order is never shown.
- **Timers:** none; a phase ends when everyone has moved.
- **Bot:** estimates its chance of landing within the limit from its known cards and the remaining deck (it knows the face-up cards only), hits when the chance of improving beats the chance of busting, and bets by its hand strength. It bluffs sometimes (a weak hand raised about 10% of the time) and tracks, per opponent, how often a big bet came with a strong hand. Difficulty is shown in the odds it computes, not in cheating.
- **Difficulty:** 4 (hard). **Tags:** `bluff-deduction`, `speed-risk`.
- **Replay moments:** a bluff that wins the pot when everyone else folds; an exact hit on the limit that wins a pot of 30 or more; a player who goes all in and goes over. Public: only shown cards and the final result; a folded hand is never revealed.
