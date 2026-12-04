# Flags Around the World

Memory game for several players, 2 to 4 seats (you and bots). Code: `crates/rules/src/games/flags_around_the_world.rs`,
screen: `apps/web/src/games/FlagsAroundTheWorld.tsx`.
Show page: [Flags Around the World on the show](../show/flags-around-the-world.md). Parts marked **(ours)**
are our own proposals where the show source leaves a gap.

## How to play

**Goal:** remember the flags that flashed by, and pick them out of a crowd of look-alikes.

- Every round a row of flags is shown one after another, **1 second each**. Watch closely.
- Then a grid of flags appears. It holds all the flags you saw and look-alikes mixed in, such as flags with the same colours in a different order.
- Tap the flags you think you saw. You must mark exactly as many as were shown. You do not need to know the countries: remembering the colour pattern is enough.
- Each correct flag is 1 point; a wrong one is 0. The most points after the rounds wins.
- A tie after the last round goes to an overtime round with more flags.
- **Tip:** do not try to learn names. Lock in the order of the colour bands and which way they run.

**On the show:** Three players, one of them fresh from the main match, faced the flags in an elimination match. Player A got everything right so quickly that A was safe first. Player B and Player C were level after three rounds, so they went to overtime. B won it and C left the show.

## Rules in detail

- **Seats:** 2 to 4 (min 2). The page uses you plus bots. Public game: every seat sees the same flags.
- **Flag set (ours):** 40 flags drawn in our own SVG, flat colours only. They form look-alike groups of 2 to 3 (same colours, different order or direction), which is what the decoys are taken from.
- **Round:** (ours) **10 flags** are shown one by one, **1 s each** (source: 1 per second, 10 flags). Then the grid of **25 flags** (10 shown + 15 decoys, at least 8 of the decoys look-alikes of a shown flag) is placed in an order dealt by the seed (ours).
- **Marking:** within **30 seconds** (source mentions 30 s) every seat marks exactly 10 flags in the grid (ours: the source's "5 correct among 10" does not fit; we count correct among all 10 marks). Marks can be changed until time is up or the seat confirms. Seats that do not confirm in time have their marks locked as they stand; unmarked slots stay empty.
- **Rounds and scoring (ours):** 3 rounds; score per round = number of correct marks (0 to 10). Highest total wins.
- **Overtime:** tied seats at the top play extra rounds of the same kind with **+2 flags each time** (12 shown, 27 in the grid, …) until the tie breaks. Only the tied seats play; the rest wait.
- **Ranking:** by total points via `rank_by_score`.
- **Timers:** the show timings only: 1 s per flag and 30 s to mark. The seat stays on screen as "done" when it has confirmed.
- **Moves:** `{type:"mark", flag}` (toggle), `{type:"confirm"}`. Shown flags are never part of the view after their second, only what the seat has seen.
- **View:** the flag showing now (during the show phase), the grid after it, your marks, who has confirmed, the clock, totals and, at round end, the answers and every seat's count. A seat's marks stay hidden until the round ends.
- **Bot:** forgets realistically: each shown flag is remembered with a probability by difficulty (about 0.8 for the first flags, falling for the middle ones, rising a little for the last, ours); marks the remembered flags, then fills the rest from the look-alikes of remembered flags, then at random, ties by the seed.
- **Difficulty:** 2. **Tags:** `memory-observation`, `speed-risk`.
- **Replay moments:** a perfect round of 10 out of 10, and an overtime that is won by one flag. Public: all flags and counts are shown at round end, never marks before.
