# Wicked Plan — brief for the coding agent

Wicked Plan is a **puzzle and party-game web page** in the genre of The Devil's Plan: one page lists
every game (`docs/games.md`); pick one and play it. Solo puzzles are played alone; games for several
players are played against **bots** in the browser. Rooms with friends and a server may come later.

The page is for **both desktop and phone**: a desktop browser with mouse and keyboard, and a portrait
phone held in one hand. Every action works by click/touch; the keyboard adds shortcuts (never the only
way), and hover only adds highlights.

**The repo is English** (docs, code, commits); **the page is English and Hungarian** (an EN / HU
switch; `apps/web/src/i18n.ts`, translations in `apps/web/src/locales/hu/`). The game names stay
the show's English names in both.
Chat with the user in Hungarian.

## Source documents

- **`docs/design.md`: the main plan**: decisions, milestones, open questions.
- **`docs/games.md`: the game catalogue** (60 games, by type).
- `docs/games/<game-id>.md`: one rules page per game; the page is the spec, write it first.
- `docs/show/<id>.md`: how each game went on the show (60 games, 3 seasons), shown on the page under
  Rules (every one of the 60 games has a version here).
  `docs/show/hu/<id>.md` is its Hungarian version (same links); change both together.
- `docs/dev.md`: dev tools (tunnel, pre-commit, Biome, agents).

When a rule or number changes, change it in the docs first, then the code.

## Stack (versions are pinned; don't bump without a reason)

| Layer | Tool |
|---|---|
| Page | React 19 + TypeScript 7, Vite 8, single page (`apps/web`) |
| Rules | Rust 2024 crate `crates/rules` |
| Server | Rust crate `crates/server` (axum 0.8, tokio): runs every game, one WebSocket per tab (`/ws`) |
| Tests | `cargo test` (rules and server) |
| Lint / format | Biome 2 (TS), rustfmt + clippy (Rust) |
| JS runtime | Bun 1.4: packages (`bun.lock`), workspaces, scripts; runs Vite, tsc and Biome (no Node needed) |

## Layout

```
apps/web/src/
  play.ts               the game being played: WebSocket to the server, start(), move(), replays
  App.tsx               landing (hero, How it works, catalogue with filters), game view, result panel
  Emblem.tsx            the Observer (the user's art in assets/: hood.webp, face.webp), the peeking face, the SVG crown mark
  GameIcon.tsx          each game's neon icon (the user's art, assets/icons/<game-id>.webp)
  TopBar.tsx            the top bar of the picker and the Rules view (brand, links, Rules, EN / HU)
  Rules.tsx, Markdown.tsx, route.ts   the Rules view (#/rules/<id>): docs/show/<id>.md (hu/ in Hungarian) read on the page, with a search; Rules.css
  Search.tsx, Filters.tsx   the search field and the filters (Filter, matches, dropdowns, category chips), shared by the picker and the Rules list
  styles.css            theme tokens (:root) and shared styles; see "Visual identity" in docs/design.md
  games/registry.tsx    game id → screen component (every game is already listed)
  games/<Name>.tsx      one screen per game (default export, props: ScreenProps)
  games/common.tsx      shared UI: Play layout, TimerBar, GameTop, RoundDots, NumberPad, useKeys, KeyHint, nameOf, move
  games/QuizGames.tsx, BoardGames.tsx   the six first games
  dev/                  Pandemonium, the developer pages (dev server only; the ∞ in the top bar): Puppeteer (Lab.tsx, test tables), Book of Souls (Atlas.tsx, every game's files)
crates/
  rules/src/game.rs     the Game contract, Session, bots (with_bots), rank_by_score, test helpers
  rules/src/lib.rs      registry!(…) of every game module, new_table (you + bots)
  rules/src/games/      one module per game: rules, bot, tests. Pure: no clock, no I/O.
  server/src/lab.rs     the Puppeteer's test tables (/api/dev; refused through the tunnel)
  server/src/main.rs    the game server: catalogue, card previews, /ws (the protocol is its top comment); serves apps/web/dist
docs/                   README.md is the index (one row per page; add a row with every new page)
scripts/                launcher = Summoning Circle (bun go: servers, tunnel, checks, Trial by Fire = tests by game), dev.mjs, pre-commit.mjs, project-context.mjs, repomap.mjs
rikalog/                The Scheme, the task board (bun rikalog; the board is in the Summoning Circle)
```

## Commands (run from the repo root)

```
bun install            # packages (once after a clone, and after a dependency change)
bun run dev            # the server on 8787 and the page on 5173 together (restart after a Rust change)
bun run server         # the server alone (it also serves a built page from apps/web/dist)
bun run test           # cargo test: rules and server (not `bun test`)
bun run typecheck      # the page
bun run lint           # Biome lint (format: bun run format; the pre-commit formats staged files)
bun run build          # production build of the page (static files, with offline.json for a page without a server)
bun run tunnel         # public HTTPS link to the dev server (phone off the Wi-Fi, friends)
bun go                 # the Summoning Circle (launcher) on 2020: start/stop the servers and the tunnel, checks, tests by game, task board
bun rikalog --help     # the task board's CLI
bun run map <folder>   # one line per file with its exports; cheaper than opening files
bun run hooks          # turn on the pre-commit checks once per clone
```

## How to work

- **Think first.** Say the assumption you build on in one line. If a request reads two ways and the
  readings give different results, ask when it is gameplay, rules or player experience; for a
  technical choice pick one and say which.
- **Keep it simple.** The least code that solves the request: no speculative options or
  abstractions for a single use.
- **Change surgically.** Every changed line traces back to the request; match the style around it.
- **Work to a check.** A bug gets a failing test first where the area has tests; a screen change
  gets a look in the preview at desktop and phone size. Done means the check passes.
- **Never skip the pre-commit hook** (`--no-verify`); fix what it reports.

## Golden rules

1. **Secrets stay in the state.** Hidden cards, roles and secret numbers live only in the rules'
   `State`; a seat gets only its `view_for`. The server (`crates/server`) sends each player only
   their own view, so nothing secret ever reaches a browser.
2. **Every game implements `Game`** (`crates/rules/src/game.rs`) as `pub struct Rules` (or
   `pub type Rules`) in its own module. The page and bots only talk to that contract.
3. **Rules are pure and seeded.** Use `Rng::new(seed)`; no clock, no other randomness. Time arrives
   through `tick`. Same seed = same game.
4. **Every rules module ships with tests and a bot**, including the "1,000 random bot games:
   nothing crashes, every game ends" test (`testing::bot_games` for solo, `testing::bot_games_with`
   for several seats). Puzzle games get a generator + solver first. Bots play sensibly, not randomly.
5. **The show's game names, our own everything else.** Each game carries the show's official English
   name (as Netflix uses it; the English Wikipedia article on the show lists them). Art, texts, rules
   wording and look are our own: no logos, music, footage or copied text from TV shows or other
   games, and no real contestant names (examples from the show say Player A, B …). The credit line
   under the picker title ("Inspired by the Netflix show …") and the same credit in `README.md` and
   the GitHub description stay.

## Changing or adding a game

A game lives in its own files; a change to one game touches only these:

1. `docs/games/<id>.md` — the rules page: first a `## How to play` section for players (a **Goal:** line
   and short bullets; only paragraphs, `- ` bullets and `**bold**`), shown in the game by `HowTo.tsx`;
   then `## Rules in detail`, the spec: seats, rounds, timers, scoring, moves, view, bot, and a
   **Replay moments** line (the game's big moments, rare, never revealing a secret). The How to play
   of a complex game for several players ends with an `**On the show:**` paragraph: one round as it
   went on the show, in our own words, the contestants called Player A, B …. A timer only
   where the game's line in `docs/games.md` gives a time limit or a race; otherwise a phase ends
   when everyone has moved.
2. `crates/rules/src/games/<id_snake>.rs` — the rules: `pub struct Rules;` implementing `Game`.
   Several seats: implement `to_move`
   (whose move it is; for secret simultaneous bids, everyone who has not bid yet); results via
   `rank_by_score`. `GameInfo` also needs a `difficulty` and 1-3 `tags` (docs/games.md,
   Categories). Replay moments: a `moments: Moments` in the state, pushed where they happen, and
   `fn moments` (see `minus_one.rs`), with a test that one fires and a `moment_stats` test that
   they stay rare. Tests in the same file.
3. `apps/web/src/games/<PascalName>.tsx` — the screen (default export, `ScreenProps`); cast
   `view` to a view type declared in the same file. Use `Play`/`GameTop`/`TimerBar` and `move()`
   from `common.tsx`, `nameOf(id)` for seat names ("you", "bot-1"…). Game-specific CSS goes in
   `apps/web/src/games/<PascalName>.css`, imported by the screen, class names prefixed with the id.
   Every visible English string goes through `t()` (`apps/web/src/i18n.ts`), and so does every
   line the rules write that the screen shows (logs, labels).
4. Hungarian: `apps/web/src/locales/hu/<id>.ts` (the Hungarian name and short, the screen's strings,
   patterns for the rules' lines and moments) and `apps/web/src/locales/hu/howto/<id>.md` (the How
   to play in Hungarian). A rule change in `docs/games/<id>.md` changes the Hungarian page too.
5. `bun run test`, `bun run typecheck`, `bun run lint`; play it in the preview,
   in both languages.

A new game also needs its module in `registry!(…)` (`crates/rules/src/lib.rs`), its screen in
`apps/web/src/games/registry.tsx`, its icon `apps/web/src/assets/icons/<id>.webp`, a row in
`docs/games.md` (and its name in the Categories table there) and a row in `docs/README.md`.

Seats on the page: `GameInfo::seats()` (the minimum, or 4 when allowed, never above the maximum);
seat 0 is `"you"`, the rest are bots that move by themselves when `to_move` lists them.

## Page rules

- Desktop from 720 px (wider page, board beside the controls via `Play` in `games/common.tsx`) and
  phone from 360 px are both checked in the preview.
- Desktop keys go through `useKeys`; show them with `KeyHint` (visible only with a real mouse and keyboard).
- Touch targets ≥ 48 css px. Main actions in the lower half on a phone.
- Everything ships with the page: fonts and art are bundled (or drawn in SVG/CSS), no CDN at runtime.

## Working agreement

- "Done" means the check in the milestone table, verified.
- Run the tests yourself before saying a game works.
- Commit only when the user asks.

## Known gotchas

- `bun test` is Bun's own test runner, not the `test` script: the Rust tests run with `bun run test`.
- Windows PowerShell 5.1 reads UTF-8 files without a BOM as the ANSI code page (1250 here) and
  `Set-Content -Encoding utf8` adds a BOM: never rewrite source files with Get-Content/Set-Content;
  use the Edit tool or a Bun script.
