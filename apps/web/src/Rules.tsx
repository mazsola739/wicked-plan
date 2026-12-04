// The Rules view: how each game was played on the show, one page per game and per season. The pages
// are docs/show/<id>.md, loaded one at a time when opened, so the docs stay the one source. The
// list on the left is the picker's sidebar list; a phone shows the list first, then the page.

import { useEffect, useMemo, useState } from 'react';
import { Dropdown } from './Dropdown';
import { ANY, activeCount, type Filter, Filters, KINDS, LEVELS, matches } from './Filters';
import { GameIcon } from './GameIcon';
import { huName, t, useLang } from './i18n';
import { type Links, Markdown, splitTitle } from './Markdown';
import { start } from './play';
import { markLeftRules, rulesHref } from './route';
import { Search } from './Search';
import { TopBar } from './TopBar';
import type { GameInfo } from './types';
import './Rules.css';

const RECORDS = import.meta.glob<string>(['../../../docs/show/*.md', '!../../../docs/show/README.md'], {
  query: '?raw',
  import: 'default',
});

/** Hungarian versions of the pages, where one is written: docs/show/hu/<id>.md. */
const RECORDS_HU = import.meta.glob<string>('../../../docs/show/hu/*.md', { query: '?raw', import: 'default' });

/** A page in the list: a game (with its icon, when it is one of ours) or a season. */
type Entry = { id: string; name: string; kind?: string; art: boolean };

const SEASONS: Entry[] = [
  { id: 'season-1', name: 'Season 1', art: false },
  { id: 'season-2', name: 'Season 2: Death Room', art: false },
  { id: 'season-3', name: 'Season 3: Dead Again', art: false },
];

/** Games of the show that have no version here yet: a record page, a rules page of ours and an icon,
    but no screen. Their numbers are those of their rules pages (docs/games/<id>.md). */
const NOT_YET: GameInfo[] = [
  game('card-janggi', 'Card Janggi', 'final-duel', 'medium', 2, 2, ['strategy-territory', 'bluff-deduction']),
  game('color-link', 'Color Link', 'final-duel', 'hard', 2, 2, ['logic-puzzles', 'strategy-territory']),
  game('equation-traffic-light', 'Equation Traffic Light', 'final-duel', 'hard', 2, 2, ['logic-puzzles', 'bluff-deduction']),
  game('flags-around-the-world', 'Flags Around the World', 'exile', 'normal', 2, 4, ['memory-observation', 'speed-risk']),
  game('gradation', 'Gradation', 'prison', 'medium', 3, 3, ['bluff-deduction', 'strategy-territory']),
  game('hidden-word', 'Hidden Word', 'main', 'medium', 4, 6, ['bluff-deduction', 'speed-risk']),
  game('hit-stay', 'Hit, Stay', 'main', 'hard', 3, 5, ['bluff-deduction', 'speed-risk']),
  game('point-gomoku', 'Point Gomoku', 'exile', 'normal', 2, 2, ['strategy-territory']),
  game('tower-of-equations', 'Tower of Equations', 'prison', 'hard', 3, 3, ['logic-puzzles', 'speed-risk']),
];

function game(
  id: string,
  name: string,
  kind: string,
  difficulty: GameInfo['difficulty'],
  minPlayers: number,
  maxPlayers: number,
  tags: string[],
): GameInfo {
  return { id, name, kind, difficulty, tags, minPlayers, maxPlayers, short: '' };
}

/** A game keeps its English name; the overview and the seasons are named by the page. */
const label = (e: Entry) => (e.id === '' || e.id.startsWith('season-') ? t(e.name) : e.name);

export function RulesView({ page, games }: { page: string; games: GameInfo[] }) {
  useLang();
  const [query, setQuery] = useState('');
  const [filter, setFilter] = useState<Filter>(ANY);
  const [kind, setKind] = useState('all');
  const entries = useMemo(() => [...games, ...NOT_YET].sort((a, b) => a.name.localeCompare(b.name, 'en')), [games]);
  const entry = [...SEASONS, ...entries.map(toEntry)].find((e) => e.id === page);
  // Each page opens at the top, and the list shows where you are.
  // biome-ignore lint/correctness/useExhaustiveDependencies: runs on purpose whenever the page changes
  useEffect(() => {
    window.scrollTo(0, 0);
    document.querySelector('.rules-nav [aria-current="page"]')?.scrollIntoView({ block: 'nearest' });
  }, [page]);
  useEffect(() => markLeftRules, []);
  const narrowed = query.trim() !== '' || kind !== 'all' || activeCount(filter) > 0 || filter.level !== 'all' || filter.seats !== 'all';
  const shown = entries.filter((g) => matches(g, { ...filter, query }) && (kind === 'all' || g.kind === kind)).map(toEntry);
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
          <Search value={query} onChange={setQuery} label="Search rules" />
          <Filters open filter={filter} onChange={setFilter} />
          <div className="rules-picks">
            <Dropdown label={t('Type')} value={kind} options={KIND_OPTIONS()} onChange={setKind} />
            <Dropdown
              label={t('Difficulty')}
              value={filter.level}
              align="right"
              options={LEVEL_OPTIONS()}
              onChange={(level) => setFilter({ ...filter, level })}
            />
          </div>
          <div className="rules-picks">
            <Dropdown
              label={t('Players')}
              value={filter.seats}
              options={SEAT_OPTIONS()}
              onChange={(seats) => setFilter({ ...filter, seats })}
            />
            {narrowed && (
              <button
                type="button"
                className="clear-all"
                onClick={() => {
                  setFilter(ANY);
                  setKind('all');
                  setQuery('');
                }}
              >
                {t('Clear all')}
              </button>
            )}
          </div>
          {!narrowed && (
            <>
              <List page={page} entries={[{ id: '', name: 'Overview', art: false }]} />
              <p className="label rules-group">{t('Seasons')}</p>
              <List page={page} entries={SEASONS} />
            </>
          )}
          <p className="label rules-group">{t('Games')}</p>
          {shown.length ? <List page={page} entries={shown} /> : <p className="muted small">{t('No game matches.')}</p>}
        </aside>
        <article className="rules-article">{!page ? <Overview /> : entry ? <Record entry={entry} links={links} /> : <Missing />}</article>
      </div>
    </div>
  );
}

const toEntry = (g: GameInfo): Entry => ({ id: g.id, name: g.name, kind: g.kind, art: true });

const KIND_OPTIONS = () => [
  { value: 'all', label: t('Any'), tint: '' },
  ...KINDS.map(([value, label]) => ({ value, label: t(value === 'final-duel' ? 'Finals' : label.replace(/ games$/, '')), tint: '' })),
];
const LEVEL_OPTIONS = () => [
  { value: 'all', label: t('Any level'), tint: '' },
  ...Object.entries(LEVELS).map(([value, label]) => ({ value, label: t(label), tint: '' })),
];
const SEAT_OPTIONS = () => [
  { value: 'all', label: t('All games'), tint: '' },
  { value: 'solo', label: t('Solo'), tint: '' },
  { value: 'multi', label: t('Multiplayer'), tint: '' },
];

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
  const lang = useLang();
  const [loaded, setLoaded] = useState<{ id: string; hu: boolean; text: string | null } | null>(null);
  const loadHu = lang === 'hu' ? RECORDS_HU[`../../../docs/show/hu/${entry.id}.md`] : undefined;
  const hu = !!loadHu;
  useEffect(() => {
    let live = true;
    const load = loadHu ?? RECORDS[`../../../docs/show/${entry.id}.md`];
    const done = (text: string | null) => live && setLoaded({ id: entry.id, hu, text });
    if (load) load().then(done, () => done(null));
    else done(null);
    return () => {
      live = false;
    };
  }, [entry.id, loadHu, hu]);
  const ready = loaded?.id === entry.id && loaded.hu === hu;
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
      {!hu && <p className="muted small">{t('The records are in English.')}</p>}
      <div className="md">
        {!ready && <p className="muted">{t('Loading…')}</p>}
        {ready && !page && <p className="muted">{t('This page could not be loaded.')}</p>}
        {page && <Markdown text={page.body} links={links} />}
      </div>
    </section>
  );
}
