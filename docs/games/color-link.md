# Color Link

Final duel for 2 players (you and one bot). Code: `crates/rules/src/games/color_link.rs`,
screen: `apps/web/src/games/ColorLink.tsx`.

## How to play

**Goal:** place coloured pieces so that every colour can still be joined by a long path, and catch the other player when they make that impossible.

- The board has 14 colours with two pieces each. Some squares are already blocked.
- Players take turns placing pieces on empty squares. The first player places 1 piece in the round; after that every turn places 2 pieces of different colours.
- The two pieces of a colour must be joinable by a path of at least 6 squares (both end squares count). Paths go square to square across a side, and no two paths may overlap or cross.
- You do not draw paths while placing. You only must keep it possible.
- After the other player's turn, if you think no way to join everything is left, tap **Impossible**. The player who just placed then has 5 minutes to show a full set of paths for every colour on the board.
- If they succeed, they get 1 point. If they fail, you get 1 point.
- Every placement has 3 minutes; running out of time loses the round. First to 3 points wins, over up to 5 rounds.
- **Tip:** do not place a piece so that you cannot prove it yourself. A tight board is dangerous for the one who has to prove it.

**On the show:** The two finalists played Color Link as the second of three final games, on a new board each round. After a coin toss for the first move, they placed pieces two at a time, each trying to leave the board just barely solvable. Player A had lost the first final game and won this one, so the finalists stood at one game each.

## Rules in detail

Two seats: you (seat 0) and one bot. Public: the whole board is open, no hidden information.

- **Pieces:** 28 pieces in 14 colours (A to N), 2 per colour. The source gives the count and colours.
- **Board (ours):** a new board each round, seeded: 11×11 squares, with 6 to 10 blocked squares chosen so
  that a full solution exists (checked by the generator; the source gives no sizes or layouts).
- **Blocked squares:** black (X) and white (Y) pieces are placed before the round (in the source, "may be
  placed beforehand"). Ours: both only block a square (nothing can be placed or crossed there); some pre-placed X or
  Y squares sit at the board's edge or form walls. What they do in the source is not stated.
- **Order:** a coin toss (seeded) decides in round 1; later the loser of the previous round chooses who goes
  first (3 minutes; default: the other player goes first).
- **Placement:** the first player places 1 piece; every turn after that places 2 pieces of different colours,
  within **3 minutes**. A colour already placed twice cannot be used. Running out of time loses the round. If
  fewer than 2 colours can be placed, place what is possible (ours).
- **Condition:** each colour's two pieces must be joinable by a path of at least **6 squares** counting both
  ends; paths of all colours together must not overlap or cross.
- **Declaring impossibility:** after the opponent has placed, the next player may declare the condition can no
  longer be met. The player who just placed must show within **5 minutes** a set of paths joining every colour
  on the board without overlap; for a colour with only one piece on the board, the partner is placed too (any
  empty square) and joined. Proof is drawn path by path on the board and checked by the rules.
  - Successful proof: **1 point** to the prover. Failed proof (wrong or out of time): 1 point to the declarer.
- **When no more can be placed (ours):** if all pieces are placed or no legal placement exists for the player
  to move, the rules decide at once: if a full solution exists the last placer gets the point, otherwise the other
  player.
- **Rounds:** up to 5; the first to **3 points** wins.
- **Moves:** `{type:"place", pieces:[{colour,x,y}, …]}` (1 or 2 pieces), `{type:"declare"}`,
  `{type:"proof", paths:[[cells…], …]}`, `{type:"order", first:bool}`.
- **View:** the board (colours, blocked squares), the pieces left, whose turn, the clock, the score. At the
  declaration, the proof drawn by the prover.
- **Bot:** before each placement it searches (with a node limit) for a placement that keeps a full solution
  possible and, among those, leaves as few solutions as it can. It declares when its search proves no solution
  is left (or when the search finds none within its limit and the position is tight, with a small mistake
  chance on higher difficulty). Proofs come from the same search.
- **Replay moments:** a declaration that fails ("Proof made it"), a declaration that wins a round, and a proof
  that uses all squares but one, each only in the round that decides the game (almost every round ends
  with a declaration, so this keeps them rare).
- **Difficulty:** 4. **Tags:** `logic-puzzles`, `strategy-territory`.
