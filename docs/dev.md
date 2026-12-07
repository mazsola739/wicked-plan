# Dev tools

## Commands (from the repo root)

The JavaScript side runs on [Bun](https://bun.sh) 1.4 (packages, scripts, Vite, tsc, Biome; no Node needed).
After a clone: `bun install`, then `bun run hooks`.

| Command | What it does |
|---|---|
| `bun run dev` | the game server (port 8787) and the page (port 5173) together; on a phone open the "Network" address (same Wi-Fi). After a Rust change, stop it and start it again |
| `bun run server` | the game server alone; it also serves the built page (`apps/web/dist`) on port 8787 |
| `bun run test` | `cargo test` for the rules and the server (not `bun test`, which is bun's own test runner) |
| `bun run typecheck` | TypeScript check of the page |
| `bun run lint` | Biome lint |
| `bun run format` | Biome format and import order of the whole repo (rarely needed; the pre-commit does it for changed files) |
| `bun run build` | production build of the page; first writes `apps/web/public/offline.json` (the game list and opening screens, for the page without a server) |
| `bun run tunnel` | public HTTPS address for the dev server (see below) |
| `bun run map <folder>` | one line per file with its exports; cheaper than opening the files |
| `bun run hooks` | turns on the pre-commit check (once per clone) |

Every game runs on the server (`crates/server`): the page reaches its `/api` and `/ws` at its own address, and
Vite passes them through (`apps/web/vite.config.ts`). The first `bun run dev` compiles the server, which takes a
few minutes; later starts are quick.

## Phone test through a tunnel

When the phone is not on the same Wi-Fi, or friends should play from their own machines:

1. Install `cloudflared` once (Windows: `winget install Cloudflare.cloudflared`).
2. Two terminals in the repo root: `bun run dev` and `bun run tunnel`.
3. `bun run tunnel` prints an `https://something.trycloudflare.com` address: open it on the phone.

- The address changes on every start and lives only while both commands run.
- `allowedHosts` in `apps/web/vite.config.ts` lets `*.trycloudflare.com` through.
- The games run on your machine: the tunnel passes the WebSocket through, so whoever opens the address plays on
  your server.

## Summoning Circle (the launcher)

The developer tools carry wicked names (the owner's wish, 2026-12-07): Pandemonium (the developer pages),
Puppeteer, Book of Souls, Summoning Circle, Trial by Fire, The Scheme.

`bun go` starts the Summoning Circle, a local control panel on http://localhost:2020 (`scripts/launcher.mjs`, reachable only from this
machine; it opens the browser when started from a terminal). Stopping it stops what it started.

- **Tools**, each with Start / Stop, its state and a Log:
  - **Game server + page**: `bun run dev`. Running means ports 8787 and 5173 both answer (also when started in a
    terminal); Stop ends the process tree and whatever listens on those two ports.
  - **Tunnel**: `bun run tunnel`. Its `https://….trycloudflare.com` address is shown big at the top with Copy.
- **Checks**, one click each, with pass/fail, time and output: `bun run test`, `bun run typecheck`, `bun run lint`,
  `cargo clippy --all-targets`, `bun run build`.
- **Trial by Fire** (`/tests`), the tests by game: runs `cargo test` for `crates/` and groups the results by game (the module after
  `games::`; other tests by crate), with passed/failed/ignored counts, a filter, each failure open with its output,
  and the total time.
- Links to the page (:5173) and The Scheme.

## The Scheme (the task board)

`rikalog/` holds the project's tasks (see `rikalog/README.md`): the board at http://localhost:2020/rikalog (served by
the launcher) and the CLI `bun rikalog` (`list`, `view`, `add`, `edit`, `start`, `done`, `archive`, `search` …;
`bun rikalog --help`). Every new task gets the definition of done from `rikalog/config.json`. Change tasks only
through the board or the CLI, never by editing `open.json` / `archive.jsonl`.

## Pandemonium (the developer pages)

On the dev server only (`bun run dev`; the build leaves them out, and friends coming through the tunnel do not see
the door): the **∞** in the top bar opens them in a window of their own, at http://localhost:5173/#/dev. Code:
`apps/web/src/dev/`; the Puppeteer's server side is `crates/server/src/lab.rs`.

- **Puppeteer** (`dev/Lab.tsx`; `#/dev/puppeteer`, `#/dev/puppeteer?game=<id>`): test tables on the server. Pick a game, a seed (empty = random),
  the seat count and which seats are bots, then **New table**.
  - The seat buttons on top choose whose real screen you play on (a dot marks whose move it is); every other seat's
    screen is shown small under it, and a click on one switches to it. *View as JSON* shows the seat's raw view.
  - **Clock**: time moves only by hand (+250 ms … +30 s) or with **Auto** (a quarter second every quarter second, as
    in a game); bots move on the clock. **Bot move for …** lets the bot pick the shown seat's move.
  - **Steps**: Back 1, Back 10, Start. A table is its seed plus its log, so a step back replays the log one shorter.
  - **Copy bug report** copies the game, seed, seats, bots and log as one line of JSON: paste it to Claude, or into
    *Rebuild from report* to get the same table again.
  - The Puppeteer shows every seat's secrets, so the server refuses its requests when they come through the tunnel.
- **Book of Souls** (`dev/Atlas.tsx`; `#/dev/book-of-souls`): every game in one table: its rules page (How to play, Rules in detail, Goal, Replay
  moments), the Hungarian How to play, the Hungarian texts (every `t('…')` of its screen without a Hungarian line
  is listed), the show pages, the icon and the number of tests. A click on a name lists what is missing and the
  game's files; *Puppeteer* opens the game there.

## Pre-commit check

After `bun run hooks`, `scripts/pre-commit.mjs` runs before every commit:

1. formats the fully staged code files (`.ts`, `.tsx`, `.mjs`, `.json` …) with Biome, sorts their imports
   (the deploy workflow's `biome ci` checks both) and stages them again;
2. lints the changed code with Biome;
3. typechecks every workspace with a changed file;
4. when a Rust file under `crates/` changed: `cargo fmt --check` and `cargo test`.

A failure stops the commit. Never skip it with `--no-verify`: fix the problem.
Run it by hand with `bun run precommit`.

## Style

- TypeScript: `biome.json` — 2 spaces, single quotes, semicolons, trailing commas, 140-character lines.
- Rust: `crates/rustfmt.toml` — 140-character lines; `cargo clippy --all-targets` should stay clean.

## Claude Code helpers

- **Session-start map:** the SessionStart hook in `.claude/settings.json` runs `scripts/project-context.mjs`:
  workspaces, commands, the `docs/README.md` table, the sections of the big pages, git state.
- **Agents** (`.claude/agents/`, Haiku, cheap): `scout` searches code and docs read-only and answers with
  `path:line` references; `validator` runs typecheck, lint and tests and reports only the failures.
- **Preview:** `.claude/launch.json` has `web` (the page) and `web-build` (the production build after
  `bun run build`, served under `/wicked-plan/` like on GitHub Pages).
