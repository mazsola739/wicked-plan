# Hidden Word

Word-guessing game for several players, 4 to 6 seats (you and bots). Code: `crates/rules/src/games/hidden_word.rs`,
screen: `apps/web/src/games/HiddenWord.tsx`.
Show page: [Hidden Word on the show](../show/hidden-word.md). Parts marked **(ours)** are our own
proposals where the show source leaves a gap.

## How to play

**Goal:** get your hints guessed, guess other players' words, and finish with the most points.

- You get a hand of **five common nouns**. Each round you pick one of them as your hidden word. Round 2 uses a different one.
- Each player takes a turn as the questioner. As questioner you offer **hint words**, one after another. After each, the game shows a **similarity score** (0 to 100%) between your hint and the hidden word.
- Everyone else sees the hints and scores, but not the word. When the hints are in, every other player writes **one guess**. All guesses are revealed together.
- A hint of **95% or more** ends the hint phase at once. After at most 10 hints the phase ends anyway.
- A correct guess scores 1 point for the guesser, and the next player becomes questioner. If nobody guesses, you score and a new hint phase begins, up to **three phases**.
- You may spend a **piece** to write one extra guess.
- Round 2 doubles all points. Highest total wins.
- **Tip:** a hint that is too close lets everybody guess it; one that is too far only gets you points when nobody finds the word, and wastes a phase.

**On the show:** Six players each held a word list and took turns as the questioner. In a practice turn the hints for "tree" ran from "osmotic pressure" (48.5) up to "pine tree" (96.5), which ended the phase, and one player wrote "tree" while another wrote "pine cone". In the real game Player B led from early on, partly by reading faces to find out which words the others wanted to keep hidden. Player C sat at the bottom from the start. Player D and Player F fought for the second place, and F took it by one point.

## Rules in detail

- **Seats:** 4 to 6 (min 4; the show had 6). Round 1 and round 2: each seat is the questioner once per round, in an order drawn by the seed (source).
- **Hands:** each seat gets five common nouns (source). **(ours)** The lexicon is 300 common nouns in our own list; the seed deals 5 to each seat, no word twice in a game. The words stay English in both page languages. The round-1 word is chosen by the seat from its 5, round 2 from the 4 left (source).
- **Similarity (ours):** the show used a language model. We use a fixed table: every lexicon word has weighted topic tags (meaning, use, place, group), and similarity = tag overlap (cosine of tag vectors) scaled to 0 to 100%, shown with one decimal. Identical meaning clusters can reach 95%+. Same input = same score, so the rules stay pure and seeded.
- **Legal hints:** a lexicon noun that is not the hidden word and not one containing it or contained in it (ours). Hints already given in the turn cannot be repeated.
- **Hint phase:** up to **10 hint words in 15 minutes** (source). A hint at **95% or more** ends the phase at once (source). If the 10 hints end without 95%, the best-scoring hint is marked as the best hint and the phase ends (ours, the source is unclear).
- **Guessing:** within **5 minutes** every other seat writes one word (source). All are revealed together. A seat may pay **1 piece** for one extra written word, at most one extra per guess round (source: one piece per word). **(ours)** every seat starts with **2 pieces**; the guess is any lexicon noun.
- **Scoring (ours where the source is garbled):**
  - A seat that guesses the word scores **1 point**; several correct guessers each score 1. The questioner scores **1 point** too if at least one guesses. The next player becomes questioner.
  - If nobody guesses, the questioner scores the number of the hint phase (**1, 2, 3**) and a new phase starts on the same word with up to 10 new hints (earlier hints stay visible). After the third phase without a guess the word ends and the next player is questioner.
  - All points are **doubled in round 2** (source).
- **Ranking:** by total points via `rank_by_score`; ties share the rank.
- **Moves:** `{type:"pick", word}` (choose the hidden word), `{type:"hint", word}`, `{type:"guess", word}`, `{type:"extra", word}` (costs a piece).
- **View:** your hand and chosen word (only for the seat that is questioner, never for others), the hints and scores of the turn, whose turn, the clocks, points and pieces of every seat. Guesses stay hidden until all are in. The hidden word is revealed at the end of the turn.
- **Bot:** as questioner picks the word with a rich tag set, then offers hints that rise in similarity in steps (about 40 to 80%, ours), keeping them under 90% for the first phase and going over 95% only in phase 3; as guesser scores every lexicon word against the hints it has seen and writes the best one, spending a piece when the best candidate is above 60% sure and a piece is left.
- **Difficulty:** 3. **Tags:** `bluff-deduction`, `speed-risk`.
- **Replay moments:** a word guessed by every other seat, a phase ended by a hint of 95%+ at once, and a word that survives all three phases. Public: hints, scores and guesses after reveal; the hidden word stays secret until the turn ends.
