# Equation Traffic Light

Final duel for 2 players (you and one bot). Code: `crates/rules/src/games/equation_traffic_light.rs`,
screen: `apps/web/src/games/EquationTrafficLight.tsx`.

## How to play

**Goal:** find the other player's secret equation before they find yours.

- Each player secretly builds a true equation of 9 cells. Cells hold the digits 0 to 9 and the signs + - × ÷ = ^. Use at least one =.
- No two signs next to each other, no number starting with 0, and the equation must be true.
- Each turn both players enter a guess of 9 cells. A guess does not have to be a true equation.
- Each cell of your guess turns a colour against the opponent's secret: **green** is the right cell, **yellow** is in the secret but somewhere else, **red** is not in it, or used more times than it appears there.
- Use the colours to narrow down which symbols are in the secret and where.
- You have 5 minutes per turn. If you do not guess in time, you get no colours that turn.
- All 9 cells green wins. If both players do it on the same turn, they play again.
- **Tip:** a first guess with many different digits and signs tells you the most.

**On the show:** The two finalists played this as the deciding third game, one game each. Both secretly built an equation, then guessed again and again. Player A opened with a line that could not be a true equation just to try many signs at once. Player B quickly learned that none of the digits 3 to 8 were in the secret. After four turns Player A had every cell green and won, and so took the whole final.

## Rules in detail

Two seats: you (seat 0) and one bot. Secrets stay in the state; each seat sees only its own secret, both
guesses and the colours.

- **Secret:** 9 cells, built within 5 minutes and handed in privately. Digits 0–9 and + - × ÷ = ^, a symbol may
  be used more than once. It must be true and contain at least one =. Not allowed: symbols next to each other,
  numbers starting with 0 (a lone 0 is fine), implied multiplication.
- **Evaluation (ours; the source says an order of operations applies):** ^ first (right to left), then × ÷, then
  + -, left to right. Digits next to each other form one number. Every step must give a whole number; no division by
  zero and no negative exponent. With several = signs, all parts must be equal. A leading or trailing sign is not
  allowed.
- **Guess:** 9 cells of any of these digits and symbols, within **5 minutes**. It need not follow the secret's
  rules. No guess in time: no colours that turn.
- **Turns (ours):** both players guess at the same time and the colours of both are shown together after both
  have entered (the source does not say who guessed first).
- **Colours**, per cell, against the opponent's secret:
  - Green: the right symbol in the right place.
  - Yellow: the symbol is in the secret but at another place.
  - Red: it is not in the secret.
  - Counting as in Mastermind: exact matches are marked green first; each remaining cell is yellow only while
    the secret has unmatched copies of that symbol left; beyond that it is red.
- **Win:** all 9 cells green. If both do it on the same turn, a rematch with new secrets, until one wins alone.
- **Turn limit (ours):** 12 turns; if neither has won, it counts like a same-turn win and the game is replayed.
- **Moves:** `{type:"secret", cells:[…9]}`, `{type:"guess", cells:[…9]}`.
- **View:** your own secret, your own guesses with colours, the opponent's guesses with colours, the turn
  number and the clock. The opponent's secret is never in the view; the colours are the only thing that shows it.
- **Scoring:** 1 point per won game; the player who solves first wins, ties are replayed (`rank_by_score`).
- **Bot:** builds its secret from a generated list of all true equations (a random one). It keeps the set of
  equations consistent with all the colours so far and guesses one that splits the set best; the first guess
  is a fixed wide line (for example `0×+−÷12^3`).
- **Replay moments:** solved on turn 3 or earlier ("Three turns"), and a guess that turns all cells green
  except one. Rare.
- **Difficulty:** 4. **Tags:** `logic-puzzles`, `bluff-deduction`.
