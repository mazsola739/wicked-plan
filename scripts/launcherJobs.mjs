// The launcher's one-shot checks: each runs to the end, its output and exit code are shown on the page.
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');

/** The bun that runs the launcher: cmd.exe cannot start the WinGet link to bun on the PATH */
const BUN = process.versions.bun ? process.execPath : 'bun';

/** Every `bun` at the start of a command (or after `&&`) runs that bun */
export const shell = (cmd) => cmd.replace(/(^|&&\s*)bun /g, `$1"${BUN}" `);

export const JOBS = {
  test: { label: 'Tests (rules + server)', cmd: 'bun run test' },
  typecheck: { label: 'Typecheck', cmd: 'bun run typecheck' },
  lint: { label: 'Lint (Biome)', cmd: 'bun run lint' },
  clippy: { label: 'Clippy', cmd: 'cargo clippy --manifest-path crates/Cargo.toml --all-targets' },
  build: { label: 'Build the page', cmd: 'bun run build' },
};
