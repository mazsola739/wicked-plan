# Rikalog

Rikalog is the project's own task tool: a small store, a CLI and a board, so that tasks cost little CPU and few tokens. Everything it is made of lives in this folder.

| File                       | What it is                                                                                                              |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `open.json`                | The tasks on the board (To Do, In Progress, Done), one JSON array.                                                      |
| `archive.jsonl`            | Archived tasks, one JSON object per line. Archived ids stay taken; an archived task is read-only until it is restored. |
| `config.json`              | The definition of done every new task gets.                                                                             |
| `docs/`                    | Design notes (`doc-001-<name>.md` …), plain Markdown.                                                                   |
| `store.mjs`                | Reading and writing the files above; a file is replaced atomically.                                                     |
| `cli.mjs`                  | The CLI, `bun rikalog`.                                                                                                 |
| `routes.mjs`, `board.html` | The board, served by the launcher.                                                                                      |

Nothing runs in the background: the CLI reads the files when called, and the board asks the launcher every 4 seconds whether `open.json` changed (its modification time) and reloads only then. Never edit `open.json` or `archive.jsonl` by hand; the CLI and the board own them.

## CLI

`bun rikalog --help` lists the commands (`list` takes `--status`, `--label` and `--priority high|medium|low`): `list`, `view`, `add`, `edit`, `start`, `done`, `archive`, `archive-done`, `restore`, `search`, `docs`, `doc`. They print one line per task, so an agent spends few tokens on them. `doc ID` lists the sections of a design doc with their sizes, `doc ID --section 2` (a number, `[n]` or words of the title) prints one, `--all` the whole doc.

## Board

The board (`http://localhost:2020/rikalog`, the **Task board** link of the launcher, `bun go`) has three tabs:

- **Board.** The three status columns; the buttons beside the filter (All, High, Medium, Low) show only one priority's cards, together with the filter's text, and on the Archive view too. Drag a card to change its status; click it to edit the title, status, priority, labels, description, acceptance criteria, plan, notes, summary and definition of done. **Archive all** in the Done column archives the finished cards.
- **Archive.** The newest archived tasks; the filter searches all of them, and an archived task can be restored.
- **Docs.** The files of `docs/`.

A save made over a newer version (the CLI or a second tab changed the task) is refused with a reload hint. Writes need the `x-rikalog` header, so no other web page can change tasks through the browser.

## Outside this folder

- `package.json`: the `rikalog` script (`bun rikalog/cli.mjs`).
- `scripts/launcher.mjs` serves the board.
