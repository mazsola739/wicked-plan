# Point Gomoku

Exile match, 2 seats (you against a bot). Code: `crates/rules/src/games/point_gomoku.rs`,
screen: `apps/web/src/games/PointGomoku.tsx`.

The source gives no rules at all (only that the winner returned with strong moves), so everything below beyond the name, the two players and one winner is **(ours)**.

## How to play

**Goal:** score 15 points before the bot does, by building lines of your own stones.

- The board is 11×11. You play dark and move first; the bot plays light.
- Tap an empty square, then tap it again (or tap **Place**) to put a stone there. Everything is face up.
- Each stone scores for the lines it makes through it, across, down or diagonally: a line of 3 scores 1, of 4 scores 3, of 5 or more scores 6.
- Every move can score in up to four directions, so one stone can score several times.
- You have 30 seconds per move; if the time runs out a stone is placed for you next to the centre.
- First to 15 points wins. A full board: more points wins.

## Rules in detail

- **Seats:** 2. You are dark and move first (**ours**; the show gives no order).
- **Board:** 11×11 (**ours**). Take turns placing one stone on an empty square; stones never move or leave.
- **Scoring:** when a stone is placed, look at each of the four directions. In a direction, the stone's own-colour unbroken run has some length n. It scores n = 3: 1 point, n = 4: 3 points, n = 5 or more: 6 points. A run that was already worth the same before this stone scores nothing new; the stone scores the **difference** between the run's value now and its value before (so extending 3 to 4 earns 2, 4 to 5 earns 3). Blocked ends do not matter.
- **End:** the first player to **15 points** wins. A full board ends the game: the higher score wins, equal scores are a draw.
- **Timer:** 30 s per move; on timeout the rules place a stone on the empty square nearest the centre (ties by row, then column).
- **Points:** **win** max(400, 1000 − 20 × (your stones − 8)); **draw** 250; **loss** 20 × your points.
- **Moves:** `{type:"place", cell}` (0–120, row by row).
- **View:** the whole board (public: there is no hidden information), both scores, whose turn, the time left, the last stone, the result.
- **Bot:** thinks for 0.8 s. It scores every empty square by the points it would score for itself plus the points it would deny you (a square where you would score), with a one-move look-ahead at your best reply; it never misses a block of a run of 4.
- **Desktop:** arrows move the cursor, Enter or Space places.
- **Difficulty:** 2 (normal). **Tags:** `strategy-territory`.
- **Replay moments:** a stone that scores 6 or more at once; a comeback from 6 points behind. Public: the board is always visible.
