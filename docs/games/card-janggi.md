# Card Janggi

Final duel for 2 players (you and one bot). Code: `crates/rules/src/games/card_janggi.rs`, screen:
`apps/web/src/games/CardJanggi.tsx`.

## How to play

**Goal:** capture the other player's large piece, or walk your own large piece onto the square where theirs started. Win 2 rounds out of 3.

- Each player has 1 large piece and 3 small pieces, and the same 5 movement cards. Each card moves a piece in its own way.
- Before the round, lay your 5 cards face down in the order you will use them. Then both players turn up their first card at the same time.
- On your turn, move one piece of yours as the open card says, then turn up your next card. You must move within 90 seconds, or the opponent moves one of your pieces for you.
- Moving onto an enemy piece removes it. You cannot land on your own piece.
- Cards: Rat (1 square up, down, left or right), Horse (2 squares straight, then 1 sideways), Monkey (1 square in any of 8 directions), Elephant (1 or 2 squares along one diagonal), Giraffe (2 squares up, down, left or right).
- When your last card is used, lay out all 5 again within 3 minutes. The order you chose is hidden until each card is turned up, so guess what the other player will do.
- **Tip:** your cards are fixed in advance. Keep your large piece safe for the cards you know are coming, and try to read your opponent's order from their moves.

**On the show:** Two finalists played this as the first of three final games. Each began with one large piece and three small ones on fixed squares, and a coin toss decided who moved first. They laid their five cards face down, turned the first one over together and then took turns moving. Player A won this game and the next one went to Player B's side, so the title came down to the last game.

## Rules in detail

Two seats, a duel: you (seat 0) and one bot. Public game apart from the face-down card orders.

- **Board (ours):** 5×5 squares, columns 0–4, rows 0–4 from your side. Your large piece starts on (2,0) and
  your small pieces on (0,0), (4,0) and (2,1). The opponent mirrors this: large on (2,4), small on (0,4), (4,4),
  (2,3). The large piece's start square is the **target square** for the other side. The source gives no board
  or start squares, so these are ours.
- **Cards:** each player has the five cards Rat, Horse, Monkey, Elephant and Giraffe (the movement of each as in
  How to play). The source gives the five moves; that each player holds one of each is ours. Horse: 2 squares
  straight, then 1 square sideways (8 destinations). Elephant: 1 or 2 squares diagonally.
- **Jumping (ours):** pieces and cards jump freely over other pieces; only the landing square matters. A
  piece may not leave the board or land on a friendly piece.
- **Laying:** each player lays all 5 cards face down in a chosen order (3 minutes). In the first laying of the
  game the second player lays only 4; the fifth is the card left over and is used last (ours). Both players
  then turn up their first card at the same time.
- **Turn:** the player to move moves one piece as the open card says, within **90 seconds**, then turns up
  their next card. If time runs out, the opponent moves one of the player's pieces, as they like, following that
  card. If the card has no legal move for any piece, the turn is passed and the card is used (ours).
- **First to move:** a coin toss (seeded) in round 1; later rounds alternate.
- **Capture:** moving onto an opponent's piece removes it.
- **Win a round:** capture the opponent's large piece, or put your own large piece on the target square. Up to
  3 rounds; the first to win **2** wins the game. Each round starts again from the start squares.
- **Round limit (ours):** if no one has won after 40 moves in total, the player with more pieces wins the
  round; on a tie, the large piece nearer to the target square (fewer squares in a king's walk) wins; if that
  is a tie too, the round is replayed.
- **Scoring:** 1 point per round won; the game result is win or loss (`rank_by_score`).
- **Moves:** `{type:"lay", order:[card…]}`, `{type:"move", from, to}` (squares as column and row).
- **View:** the board, your own pieces and cards with the order you laid, which cards the opponent has used
  (turned up) and how many they still hold face down, never their hidden order; the open cards; whose turn;
  the clock; the round score. A secret order lives only in the state until each card is turned up.
- **Bot:** lays its cards in an order chosen by a short search against all orders the opponent could still
  have; each turn picks the move that wins now, avoids losing its large piece to any card the opponent may
  still hold, and otherwise gains material and advances the large piece.
- **Replay moments:** a round won by capturing the large piece with a Horse jump ("Horse takes the leader"),
  a round won by reaching the target square, and winning a round with fewer pieces than the opponent. Rare.
- **Difficulty:** 3. **Tags:** `strategy-territory`, `bluff-deduction`.
