// Pandemonium, the developer pages (docs/dev.md, Developer pages): tools for the owner, only on the
// dev server (App.tsx loads them only when import.meta.env.DEV, so the built page has none of this).
// The ∞ in the top bar opens them in a window of their own. The address is "#/dev" (the index),
// "#/dev/puppeteer" (Lab.tsx) or "#/dev/book-of-souls" (Atlas.tsx); "?game=<id>" opens a game.

import type { GameInfo } from '../types';
import Atlas from './Atlas';
import Lab from './Lab';
import './dev.css';

const PAGES = [
  {
    id: 'puppeteer',
    name: 'Puppeteer',
    line: 'Pull every seat’s strings: any game, any seed and seat count, every seat’s view at once, a move for any seat, the clock by hand, a step back, and a bug report to copy.',
  },
  {
    id: 'book-of-souls',
    name: 'Book of Souls',
    line: 'Every game’s record in one table: rules page, Hungarian texts, show pages, icon and tests, with what is missing.',
  },
];

const CIRCLE = 'http://localhost:2020';

export default function Dev({ page, games }: { page: string; games: GameInfo[] }) {
  const [name, query] = page.split('?');
  const params = new URLSearchParams(query ?? '');
  return (
    <div className="dev">
      <nav className="dev-nav">
        <a href="#/dev" className="dev-brand" aria-current={!name ? 'page' : undefined}>
          ∞ Pandemonium
        </a>
        {PAGES.map((p) => (
          <a key={p.id} href={`#/dev/${p.id}`} aria-current={name === p.id ? 'page' : undefined}>
            {p.name}
          </a>
        ))}
        <a href={CIRCLE} target="_blank" rel="noreferrer">
          Summoning Circle ↗
        </a>
      </nav>
      {name === 'puppeteer' ? (
        <Lab games={games} initialGame={params.get('game')} />
      ) : name === 'book-of-souls' ? (
        <Atlas games={games} />
      ) : (
        <section className="dev-index">
          <h1>Pandemonium</h1>
          <p className="muted">
            Where the plan is pulled together. For the owner, on this machine only: the Puppeteer refuses requests that come through the
            tunnel.
          </p>
          <ul>
            {PAGES.map((p) => (
              <li key={p.id}>
                <a href={`#/dev/${p.id}`}>{p.name}</a>
                <span>{p.line}</span>
              </li>
            ))}
            <li>
              <a href={CIRCLE} target="_blank" rel="noreferrer">
                Summoning Circle ↗
              </a>
              <span>
                Summon and dismiss the server and the tunnel, run the checks; Trial by Fire (the tests by game) and The Scheme (the task
                board) are there too. Needs `bun go`.
              </span>
            </li>
          </ul>
        </section>
      )}
    </div>
  );
}
