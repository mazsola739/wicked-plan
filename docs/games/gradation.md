# Gradation

Duel game with a hidden line-up, 3 seats (you and two bots). Code: `crates/rules/src/games/gradation.rs`,
screen: `apps/web/src/games/Gradation.tsx`.
Show page: [Gradation on the show](../show/gradation.md). Parts marked **(ours)** are our own
proposals where the show source leaves a gap.

## How to play

**Goal:** be the first to win two duels in a row.

- You have 7 containers in a row, shaded **dark at both ends and light in the middle**. Each holds one number cube, 0 to 9.
- Before a duel you secretly fill them. The seven numbers add up to **at most 30** and run **from small to large, left to right** (equal neighbours are fine).
- A duel is 7 rounds. The leader puts forward one container, then the other player answers with one of their own. Both numbers are revealed. Used containers are out for the rest of the duel.
- The other player sees only the **shade** of your container, not where in the row it sits. Use it as a hint: dark ends hold the smallest and biggest numbers, the light middle holds the middle ones.
- The higher number wins the round and 1 point, and leads the next round. On a draw nobody scores and the lead stays.
- After 7 rounds the higher score wins the duel. A tied duel is played again.
- The duel winner then plays the third player and leads the first round. Win twice in a row and you are in the final.
- **Tip:** a small number in a dark end can be a cheap sacrifice or a 9 in disguise. Count which numbers are gone.

**On the show:** Three players took turns in duels. In the first duel Player A and Player B kept their big numbers at the ends and traded blows, and B won by one round. B then played Player C, who counted the numbers still unseen and won narrowly, 4 to 3. C then faced A, won easily, and so had two wins in a row. A and B left together.

## Rules in detail

- **Seats:** exactly 3 (min 3, max 3). Duels are two players at a time; the third waits.
- **Containers:** 7 in a row from left to right: dark, mid, lighter, white, lighter, mid, dark (B1 S1 G1 W G2 S2 B2). The shades repeat from both ends, so the shade tells a container's *depth* from the nearest end, never its side.
- **Cubes:** a seat has 20 cubes, two each of 0 to 9 (source). It fills the 7 containers with one cube each: sum at most **30**, non-decreasing from left to right (source). Filling happens in secret within **5 minutes** (source). Bots fill instantly.
- **Line-up (ours):** a new line-up is set before every duel; between duels a seat may change it. The line-up of a seat stays hidden for the whole game; only played cubes are revealed.
- **First duel (source):** lots decide who plays and who leads. **(ours)** the seed draws the two players and the leader.
- **Duel:** 7 rounds. The leader chooses one unused container; the other seat sees the **shade** of it only and answers with one of their own unused containers; both numbers are revealed. Higher number: round winner, **+1 point**, leads the next round. Equal: nobody scores, same leader. After 7 rounds the higher score wins; a tie replays the duel with new line-ups and the same leader.
- **What each seat sees (ours):** the shades of the unused containers of both players (their count by shade), all revealed numbers of past rounds, the score. Not the position of any container nor any unplayed number.
- **Next duel (source):** the winner plays the seat that sat out and leads round 1.
- **Game end (source):** the first seat to win **two duels in a row** wins and goes to the final. **(ours)** If 7 duels have been played without that, the seat with the most round points over all duels wins. Result: winner first; the two others are ranked by total round points via `rank_by_score`.
- **Moves:** `{type:"fill", cubes:[n;7]}` (checked: ascending, sum at most 30, cubes available), `{type:"lead", container}`, `{type:"answer", container}`.
- **View:** your own line-up and which containers are used, the opponent's unused shades, revealed rounds, the score of the duel, who leads, duel wins so far, the clock while filling.
- **Bot:** fills with a spread line-up, aiming for the 30 total in a curve (a few small, a few big, ours); leads its top number when the opponent has few high cubes left, saves a 9 for a lead round when behind, answers a dark-shade container with a middle number when the unseen big numbers are probably gone (it counts the cubes revealed so far), and sacrifices its lowest container against a likely 9.
- **Difficulty:** 3. **Tags:** `bluff-deduction`, `strategy-territory`.
- **Replay moments:** a 0 beating nothing, a 9 played into a 9 (draw of the biggest numbers), a duel won by 1 point, and winning from 0:3 down. Public: the numbers played; unplayed cubes stay hidden.
