// The Book of Souls (Atlas.tsx; docs/dev.md, Developer pages): every game in one table, read from the repo's files at
// build time of the dev page: the rules page (How to play, Rules in detail, Goal, Replay moments),
// the Hungarian How to play and texts, the show pages, the icon, the tests and the bot test. The
// Hungarian check looks at every t('…') in the game's screen file and says which have no
// translation in the game's locale file or common.ts.

import { Fragment, useMemo, useState } from 'react';
import type { Locale } from '../i18n';
import type { GameInfo } from '../types';

const RULES = import.meta.glob<string>('../../../../docs/games/*.md', { query: '?raw', import: 'default', eager: true });
const RUST = import.meta.glob<string>('../../../../crates/rules/src/games/*.rs', { query: '?raw', import: 'default', eager: true });
const SCREEN_FILES = import.meta.glob<string>('../games/*.tsx', { query: '?raw', import: 'default', eager: true });
const REGISTRY = SCREEN_FILES['../games/registry.tsx'] ?? '';
const LOCALES = import.meta.glob<Locale>('../locales/hu/*.ts', { import: 'default', eager: true });
// Only whether these exist: the lazy globs' keys, nothing is loaded.
const HOWTO_HU = Object.keys(import.meta.glob('../locales/hu/howto/*.md'));
const SHOW = Object.keys(import.meta.glob('../../../../docs/show/*.md'));
const SHOW_HU = Object.keys(import.meta.glob('../../../../docs/show/hu/*.md'));
const ICONS = Object.keys(import.meta.glob('../assets/icons/*.webp'));

const has = (list: string[], end: string) => list.some((k) => k.endsWith(end));
const snake = (id: string) => id.replaceAll('-', '_');

/** The screen file of each game, from registry.tsx ("'id': screen(() => import('./Name'))"). */
function screenFile(id: string): string | undefined {
  const quoted = id.includes('-') ? `'${id}'` : id;
  const line = REGISTRY.split('\n').find((l) => l.trimStart().startsWith(`${quoted}:`));
  const name = line?.match(/import\('\.\/(\w+)'\)/)?.[1];
  return name ? `../games/${name}.tsx` : undefined;
}

/** The plain strings a file passes to t('…') (a template with ${} is skipped). */
function tStrings(source: string): string[] {
  const out = new Set<string>();
  for (const m of source.matchAll(/\bt\(\s*(['"])((?:\\.|(?!\1).)*)\1/g)) out.add((m[2] ?? '').replace(/\\(['"])/g, '$1'));
  for (const m of source.matchAll(/\bt\(\s*`([^`$]*)`/g)) out.add(m[1] ?? '');
  return [...out].filter(Boolean);
}

interface Row {
  info: GameInfo;
  how: boolean;
  detail: boolean;
  goal: boolean;
  replay: boolean;
  lines: number;
  howHu: boolean;
  locale: boolean;
  missing: string[];
  show: boolean;
  showHu: boolean;
  icon: boolean;
  tests: number;
  botTest: boolean;
}

function check(info: GameInfo, common: Set<string>): Row {
  const id = info.id;
  const rules = RULES[`../../../../docs/games/${id}.md`] ?? '';
  const rust = RUST[`../../../../crates/rules/src/games/${snake(id)}.rs`] ?? '';
  const file = screenFile(id);
  // Games that share a screen file share its strings; a string is fine if any of them has it.
  const siblings = file ? Object.keys(LOCALES).filter((k) => screenFile(k.slice(k.lastIndexOf('/') + 1, -3)) === file) : [];
  const known = new Set(common);
  for (const k of [`../locales/hu/${id}.ts`, ...siblings]) for (const s of Object.keys(LOCALES[k]?.strings ?? {})) known.add(s);
  const used = file ? tStrings(SCREEN_FILES[file] ?? '') : [];
  return {
    info,
    how: /^## How to play\s*$/m.test(rules),
    detail: /^## Rules in detail\s*$/m.test(rules),
    goal: /^\*\*Goal:\*\*/m.test(rules),
    replay: rules.includes('Replay moments'),
    lines: rules ? rules.split('\n').length : 0,
    howHu: has(HOWTO_HU, `/${id}.md`),
    locale: `../locales/hu/${id}.ts` in LOCALES,
    missing: used.filter((s) => !known.has(s)),
    show: has(SHOW, `/show/${id}.md`),
    showHu: has(SHOW_HU, `/hu/${id}.md`),
    icon: has(ICONS, `/${id}.webp`),
    tests: (rust.match(/#\[test\]/g) ?? []).length,
    botTest: /bot_games/.test(rust),
  };
}

const problems = (r: Row) =>
  [
    !r.how && 'no How to play',
    !r.detail && 'no Rules in detail',
    !r.goal && 'no Goal line',
    !r.replay && 'no Replay moments',
    !r.howHu && 'no Hungarian How to play',
    !r.locale && 'no Hungarian texts',
    r.missing.length > 0 && `${r.missing.length} untranslated`,
    !r.show && 'no show page',
    !r.showHu && 'no Hungarian show page',
    !r.icon && 'no icon',
    r.tests === 0 && 'no tests',
    !r.botTest && 'no bot-games test',
  ].filter((p): p is string => Boolean(p));

const Mark = ({ ok }: { ok: boolean }) => <span className={ok ? 'ok' : 'bad'}>{ok ? '✓' : '✗'}</span>;

export default function Atlas({ games }: { games: GameInfo[] }) {
  const [filter, setFilter] = useState('');
  const [onlyProblems, setOnlyProblems] = useState(false);
  const [open, setOpen] = useState<string | null>(null);
  const rows = useMemo(() => {
    const common = new Set(Object.keys(LOCALES['../locales/hu/common.ts']?.strings ?? {}));
    return [...games].sort((a, b) => a.name.localeCompare(b.name)).map((g) => check(g, common));
  }, [games]);
  const q = filter.trim().toLowerCase();
  const shown = rows.filter(
    (r) => (!q || r.info.name.toLowerCase().includes(q) || r.info.id.includes(q)) && (!onlyProblems || problems(r).length > 0),
  );
  const withProblems = rows.filter((r) => problems(r).length > 0).length;
  const tests = rows.reduce((n, r) => n + r.tests, 0);

  return (
    <section className="atlas">
      <header className="atlas-head">
        <h1>Book of Souls</h1>
        <p className="muted">
          {rows.length} games · {tests} rules tests · {withProblems === 0 ? 'nothing missing' : `${withProblems} with something missing`}
        </p>
        <input placeholder="Filter games" value={filter} onChange={(e) => setFilter(e.target.value)} />
        <label>
          <input type="checkbox" checked={onlyProblems} onChange={(e) => setOnlyProblems(e.target.checked)} /> Only with something missing
        </label>
      </header>
      <div className="atlas-scroll">
        <table>
          <thead>
            <tr>
              <th>Game</th>
              <th>Kind</th>
              <th>Level</th>
              <th>Seats</th>
              <th title="How to play · Rules in detail · Goal · Replay moments">Rules page</th>
              <th>HU how to</th>
              <th>HU texts</th>
              <th>Show EN / HU</th>
              <th>Icon</th>
              <th>Tests</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {shown.map((r) => {
              const p = problems(r);
              const id = r.info.id;
              return (
                <Fragment key={id}>
                  <tr className={p.length ? 'has-problems' : undefined}>
                    <td>
                      <button type="button" className="link" onClick={() => setOpen(open === id ? null : id)}>
                        {r.info.name}
                      </button>
                      <div className="muted small">{id}</div>
                    </td>
                    <td>{r.info.kind}</td>
                    <td>{r.info.difficulty}</td>
                    <td>{r.info.minPlayers === r.info.maxPlayers ? r.info.minPlayers : `${r.info.minPlayers}–${r.info.maxPlayers}`}</td>
                    <td>
                      <Mark ok={r.how} />
                      <Mark ok={r.detail} />
                      <Mark ok={r.goal} />
                      <Mark ok={r.replay} /> <span className="muted small">{r.lines} lines</span>
                    </td>
                    <td>
                      <Mark ok={r.howHu} />
                    </td>
                    <td>
                      <Mark ok={r.locale && r.missing.length === 0} />
                      {r.missing.length > 0 && <span className="bad small"> {r.missing.length} missing</span>}
                    </td>
                    <td>
                      <Mark ok={r.show} /> <Mark ok={r.showHu} />
                    </td>
                    <td>
                      <Mark ok={r.icon} />
                    </td>
                    <td>
                      {r.tests} {!r.botTest && <span className="bad small">no bot test</span>}
                    </td>
                    <td className="atlas-links">
                      <a href={`#/dev/puppeteer?game=${id}`}>Puppeteer</a> <a href={`#/rules/${id}`}>Show</a>
                    </td>
                  </tr>
                  {open === id && (
                    <tr className="atlas-more">
                      <td colSpan={11}>
                        <p>{p.length ? `Missing: ${p.join(', ')}.` : 'Nothing missing.'}</p>
                        {r.missing.length > 0 && (
                          <>
                            <p className="muted">
                              Strings the screen passes to t() with no Hungarian (add them to apps/web/src/locales/hu/{id}.ts):
                            </p>
                            <ul>
                              {r.missing.map((s) => (
                                <li key={s}>
                                  <code>{s}</code>
                                </li>
                              ))}
                            </ul>
                          </>
                        )}
                        <p className="muted small">
                          Files: docs/games/{id}.md · crates/rules/src/games/{snake(id)}.rs · {screenFile(id)?.slice(3) ?? 'no screen'} ·
                          locales/hu/{id}.ts · locales/hu/howto/{id}.md
                        </p>
                      </td>
                    </tr>
                  )}
                </Fragment>
              );
            })}
          </tbody>
        </table>
      </div>
    </section>
  );
}
