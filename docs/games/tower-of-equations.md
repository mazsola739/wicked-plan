# Tower of Equations

Prison match, 3 seats (you + 2 bots). Code: `crates/rules/src/games/tower_of_equations.rs`,
screen: `apps/web/src/games/TowerOfEquations.tsx`.

## How to play

**Goal:** reach 7 points by solving tower problems in the number of moves you promised.

- Each round shows a **target number** and a **number of floors**: build a tower of that many blocks whose formula equals the target.
- The formula is read from the top floor downwards. The top block must be a plain number without an operator.
- **A move:** lift any number of blocks off the top of a stack as one group and put them on any stack. You may flip the group on the way.
- **Bid:** buzz and name how many moves you need. The first buzz starts a short extra window in which others may name a lower number. Each player bids once.
- The lowest bidder builds, in exactly that many moves, in time. Success scores, failure costs: +1 or -1 for a first-window bid, +2 or -2 for an extra-window bid.
- If nobody buzzes, the round is void. The blocks stay where they were.
- The first to 7 points is safe. The lowest score at the end is out.
- **On the show:** Player A, B and C all lost points early by forgetting that the top block must be plain. Later A solved two problems in a row to reach 7 first. B and C went to overtime: C buzzed in a hurry and failed, while B worked through the moves one by one and solved it.

## Rules in detail

- **Seats:** 3, each for themselves. Seat 0 is you.
- **Blocks and stacks (ours):** the table has **3 stacks** of 5 blocks (15 blocks). A block is a **plain number** (1–9) or an **operator block** `+n`, `−n`, `×n` (n 1–9; `÷n` only when it divides evenly). The first stack built from them is always a seeded random mix with every problem solvable (see below).
- **Formula:** floors are read top to bottom, left to right; the top block must be plain; each other block applies its operator to the running value. **Evaluated left to right with no precedence (ours).** A plain number below the top makes the formula invalid. Intermediate results must be whole numbers (**ours**).
- **Tower (ours):** the problem asks for a stack of exactly the given number of floors whose value is the target; building it means one stack, picked by the player, ends up with exactly that number of blocks and that value. Other blocks may sit in the other stacks.
- **Move:** take the top k blocks (k ≥ 1) of one stack as a group and put the group on top of any stack. The group may be **flipped** (its order reversed) during the move; flipping it and putting it back on the same stack counts as one move. (**Ours:** the group is placed on top; a stack can hold up to 15 blocks.)
- **Problems (ours):** a seeded generator picks the target and floor count (3–6 floors, target 1–60) and checks with a solver (breadth-first search over block layouts) that it can be built within 1 to 6 moves from the current layout. The blocks stay as the last builder left them (source).
- **Round and bidding:**
  1. The problem appears. Players have **5 minutes** to buzz and name a number of moves.
  2. The first buzz ends the 5 minutes and gives the others **2 more minutes** to name a **lower** number. Each player may bid only once.
  3. If nobody buzzes, the problem is void and the next round starts.
  4. Only the lowest bidder builds, within **2 minutes**, in **exactly** the number of moves named.
  (**Ours:** the page shortens the times to 90 s, 30 s and 60 s so a game fits a short play; on the show they are 5, 2 and 2 minutes.)
- **Scoring (source):** the player who bid in the first window scores +1 for success and -1 for failure; a player who bid in the extra window scores +2 or -2. Other players score nothing. A failure also returns the blocks to how they were before the attempt (**ours**).
- **End:** when someone reaches **7 points**. The lowest score is eliminated; a tie for lowest goes to overtime, where play continues until one of the tied players reaches 7 (**ours:** the rest of the field keeps their score).
- **Ranking:** the order of reaching 7, then points. Points by rank: 1000 for the first, 100 for the last, evenly between.
- **Moves:** `{type:"bid", moves}`, `{type:"move", from, count, to, flip}`, `{type:"submit"}`.
- **View:** all three stacks with every block, the target, the floor count, the timers, every bid, the scores. There is no hidden information; a seat only gets the same view.
- **Bot:** solves each problem with the solver and bids the true minimum with a delay of 10 to 60 percent of the window; a careful bot waits for others, a greedy one bids early. A bot sometimes (about 10%) bids one move too few, which then fails, so a human can profit from patience.
- **Difficulty:** 4 (hard). **Tags:** `logic-puzzles`, `speed-risk`.
- **Replay moments:** a successful extra-window bid worth +2; a failed hasty bid worth -2; reaching 7 with a winning bid after trailing by 4 or more. Public: all bids and stacks are visible.
