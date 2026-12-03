// The Rules view: how each game was played on the show, one page per game and per season. The pages
// are docs/show/<id>.md, loaded one at a time when opened, so the docs stay the one source. The
// list on the left is the picker's sidebar list; a phone shows the list first, then the page.

import { useEffect, useMemo, useState } from 'react';
import { GameIcon } from './GameIcon';
import { huName, t, useLang } from './i18n';
import { type Links, Markdown, splitTitle } from './Markdown';
import { start } from './play';
import { markLeftRules, rulesHref } from './route';
import { TopBar } from './TopBar';
import type { GameInfo } from './types';
import './Rules.css';

const RECORDS = import.meta.glob<string>(['../../../docs/show/*.md', '!../../../docs/show/README.md'], {
  query: '?raw',
  import: 'default',
});

/** A page in the list: a game (with its icon, when it is one of ours) or a season. */
type Entry = { id: string; name: string; kind?: string; art: boolean };

const SEASONS: Entry[] = [
  { id: 'season-1', name: 'Season 1', art: false },
  { id: 'season-2', name: 'Season 2: Death Room', art: false },
  { id: 'season-3', name: 'Season 3: Dead Again', art: false },
];

/** Games of the show that have no version here yet; they have a record page but no icon. */
const NOT_YET: Entry[] = [
  { id: 'card-janggi', name: 'Card Janggi', kind: 'final-duel', art: false },
  { id: 'color-link', name: 'Color Link', kind: 'final-duel', art: false },
  { id: 'equation-traffic-light', name: 'Equation Traffic Light', kind: 'final-duel', art: false },
  { id: 'flags-around-the-world', name: 'Flags Around the World', kind: 'exile', art: false },
  { id: 'gradation', name: 'Gradation', kind: 'prison', art: false },
  { id: 'hidden-word', name: 'Hidden Word', kind: 'main', art: false },
  { id: 'hit-stay', name: 'Hit, Stay', kind: 'main', art: false },
  { id: 'point-gomoku', name: 'Point Gomoku', kind: 'exile', art: false },
  { id: 'tower-of-equations', name: 'Tower of Equations', kind: 'prison', art: false },
];

/** A game keeps its English name; the overview and the seasons are named by the page. */
const label = (e: Entry) => (e.id === '' || e.id.startsWith('season-') ? t(e.name) : e.name);

export function RulesView({ page, games }: { page: string; games: GameInfo[] }) {
  useLang();
  const entries = useMemo(
    () =>
      [...games.map((g): Entry => ({ id: g.id, name: g.name, kind: g.kind, art: true })), ...NOT_YET].sort((a, b) =>
        a.name.localeCompare(b.name, 'en'),
      ),
    [games],
  );
  const entry = [...SEASONS, ...entries].find((e) => e.id === page);
  // Each page opens at the top, and the list shows where you are.
  // biome-ignore lint/correctness/useExhaustiveDependencies: runs on purpose whenever the page changes
  useEffect(() => {
    window.scrollTo(0, 0);
    document.querySelector('.rules-nav [aria-current="page"]')?.scrollIntoView({ block: 'nearest' });
  }, [page]);
  useEffect(() => markLeftRules, []);
  const links: Links = {
    page: rulesHref,
    play: start,
    playable: (id) => games.some((g) => g.id === id),
  };
  return (
    <div className="screen rules" data-open={page ? 'yes' : 'no'}>
      <TopBar rules />
      <div className="rules-body">
        <aside className="rules-nav" aria-label={t('Rules pages')}>
          <List page={page} entries={[{ id: '', name: 'Overview', art: false }]} />
          <p className="label rules-group">{t('Seasons')}</p>
          <List page={page} entries={SEASONS} />
          <p className="label rules-group">{t('Games')}</p>
          <List page={page} entries={entries} />
        </aside>
        <article className="rules-article">{!page ? <Overview /> : entry ? <Record entry={entry} links={links} /> : <Missing />}</article>
      </div>
    </div>
  );
}

function List({ page, entries }: { page: string; entries: Entry[] }) {
  return (
    <ul className="side-list rules-list">
      {entries.map((e) => (
        <li key={e.id || 'overview'}>
          <button
            type="button"
            className={e.kind ? `kind-${e.kind}` : undefined}
            aria-current={page === e.id ? 'page' : undefined}
            onClick={() => {
              window.location.hash = rulesHref(e.id);
            }}
          >
            {e.art ? <GameIcon id={e.id} /> : <span className="rules-noicon" aria-hidden="true" />}
            <span>{label(e)}</span>
          </button>
        </li>
      ))}
    </ul>
  );
}

function Overview() {
  return (
    <section className="card rules-intro">
      <div className="label">{t('On the show')}</div>
      <h2>{t('Rules')}</h2>
      <p>{t("How each game was played on The Devil's Plan, game by game, and how each season went, day by day. Pick a page.")}</p>
      <p className="muted">
        {t(
          'The records are written in our own words from fan-wiki episode guides, in English. A detail can be wrong or missing: each page lists its gaps.',
        )}
      </p>
    </section>
  );
}

function Missing() {
  return (
    <section className="card rules-intro">
      <h2>{t('No such page.')}</h2>
      <a className="btn ghost small" href={rulesHref()}>
        {t('Overview')}
      </a>
    </section>
  );
}

function Record({ entry, links }: { entry: Entry; links: Links }) {
  const [loaded, setLoaded] = useState<{ id: string; text: string | null } | null>(null);
  useEffect(() => {
    let live = true;
    const load = RECORDS[`../../../docs/show/${entry.id}.md`];
    const done = (text: string | null) => live && setLoaded({ id: entry.id, text });
    if (load) load().then(done, () => done(null));
    else done(null);
    return () => {
      live = false;
    };
  }, [entry.id]);
  const ready = loaded?.id === entry.id;
  const page = ready && loaded.text ? splitTitle(loaded.text) : null;
  const ours = links.playable(entry.id);
  return (
    <section className="card rules-record">
      <a className="rules-back" href={rulesHref()}>
        ← {t('All rules')}
      </a>
      <div className="label">{t('On the show')}</div>
      <h2>
        {label(entry)}
        {huName(entry.id) && <span className="name-hu">({huName(entry.id)})</span>}
      </h2>
      {ours && (
        <button type="button" className="btn primary small rules-play" onClick={() => links.play(entry.id)}>
          {t('Play our version')}
        </button>
      )}
      <p className="muted small">{t('The records are in English.')}</p>
      <div className="md">
        {!ready && <p className="muted">{t('Loading…')}</p>}
        {ready && !page && <p className="muted">{t('This page could not be loaded.')}</p>}
        {page && <Markdown text={page.body} links={links} />}
      </div>
    </section>
  );
}
