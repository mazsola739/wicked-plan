// The filters of the game picker and of the Rules list: the Filter shape, what matches it, and the
// controls (season and day dropdowns, category chips).

import { type CSSProperties } from 'react';
import { seasonOf, stageOf } from './aired';
import { Dropdown } from './Dropdown';
import { gameShort, huName, t } from './i18n';
import type { GameInfo } from './types';

export const KINDS: [string, string][] = [
  ['main', 'Main games'],
  ['mini-solo', 'Mini games'],
  ['mini-team', 'Team games'],
  ['prison', 'Prison games'],
  ['hidden', 'Hidden games'],
  ['exile', 'Exile games'],
  ['final-duel', 'Final duels'],
];

/** The five difficulty levels (docs/games.md); a game's level n of 5 is the n-th key. */
export const LEVELS = { easy: 'Easy', normal: 'Normal', medium: 'Medium', hard: 'Hard', expert: 'Expert' };

/** The categories (docs/games.md, Categories), in the order the filter shows them: id, full name
    (searched, and the chip's tooltip), one-word chip label. */
export const CATEGORIES: [string, string, string][] = [
  ['logic-puzzles', 'Logic & Puzzles', 'Logic'],
  ['strategy-territory', 'Strategy & Territory', 'Strategy'],
  ['bluff-deduction', 'Bluff & Deduction', 'Bluff'],
  ['social-alliances', 'Social & Alliances', 'Social'],
  ['auction-economy', 'Auction & Economy', 'Auction'],
  ['memory-observation', 'Memory & Observation', 'Memory'],
  ['speed-risk', 'Speed & Risk', 'Speed'],
];
export const CATEGORY_NAME: Record<string, string> = Object.fromEntries(CATEGORIES.map(([id, name]) => [id, name]));

export type Filter = { tag: string; level: string; seats: string; season: string; stage: string; query: string };
export const ANY: Filter = { tag: 'all', level: 'all', seats: 'all', season: 'all', stage: 'all', query: '' };

export function matches(g: GameInfo, f: Filter): boolean {
  const solo = g.maxPlayers === 1;
  const words = f.query.toLowerCase().split(/\s+/).filter(Boolean);
  const text =
    `${g.name} ${huName(g.id) ?? ''} ${gameShort(g.id, g.short)} ${g.tags.map((c) => t(CATEGORY_NAME[c] ?? '')).join(' ')}`.toLowerCase();
  return (
    (f.tag === 'all' || g.tags.includes(f.tag)) &&
    (f.level === 'all' || g.difficulty === f.level) &&
    (f.seats === 'all' || (f.seats === 'solo') === solo) &&
    (f.season === 'all' || seasonOf(g.id) === f.season) &&
    (f.stage === 'all' || stageOf(g.id) === f.stage) &&
    words.every((w) => text.includes(w))
  );
}

// Where the game was on the show (aired.ts): two dropdowns side by side. Final, Exile and Hidden
// are types (the jump buttons under the title), so Day lists only the days.
export const SHOW_PICKS: { key: 'season' | 'stage'; label: string; options: [string, string][] }[] = [
  {
    key: 'season',
    label: 'Season',
    options: [
      ['all', 'Any'],
      ['1', 'Season 1'],
      ['2', 'Season 2'],
      ['3', 'Season 3'],
    ],
  },
  {
    key: 'stage',
    label: 'Day',
    options: [['all', 'Any'], ...[1, 2, 3, 4, 5, 6].map((d): [string, string] => [`d${d}`, `Day ${d}`])],
  },
];

/** The tint class of a season (season-1 …) or a day (day-1 … day-6); none for "any". */
export const tint = (key: 'season' | 'stage', value: string) =>
  value === 'all' ? '' : key === 'season' ? `season-${value}` : `day-${value.slice(1)}`;

// No "All" chip: a filter is off until a chip is picked, and picking the pressed chip again turns
// it off.
export const FILTERS: { key: keyof Filter; label: string; options: [string, string][] }[] = [
  { key: 'tag', label: 'Category', options: CATEGORIES.map(([id, , short]): [string, string] => [id, short]) },
];

/** How many of the filters are set. */
export const activeCount = (filter: Filter): number =>
  [...FILTERS.map((x) => x.key), ...SHOW_PICKS.map((p) => p.key)].filter((k) => filter[k] !== 'all').length;

/** The owner's line icons for the filters (assets/ui-icons, one SVG each). */
export const UI_ICONS = import.meta.glob<string>('./assets/ui-icons/*.svg', { eager: true, import: 'default' });
export const uiIcon = (name: string) => UI_ICONS[`./assets/ui-icons/${name}.svg`];

/** The owner’s metal badges for the seasons and days (assets/metal: season-1 …, day-1 …), shown as they are. */
const METAL = import.meta.glob<string>('./assets/metal/*.webp', { eager: true, import: 'default' });
export const metalIcon = (name: string) => METAL[`./assets/metal/${name}.webp`];

/** A UI icon drawn in its button's colour: the art is the mask, the colour comes from CSS. */
export function UiIcon({ name, className }: { name: string; className?: string }) {
  return <span className={className} aria-hidden="true" style={{ '--icon': `url("${uiIcon(name)}")` } as CSSProperties} />;
}

export function Filters({ open, filter, onChange }: { open: boolean; filter: Filter; onChange: (f: Filter) => void }) {
  return (
    <div id="filters" className={`filters${open ? ' open' : ''}`}>
      <div className="show-picks">
        {SHOW_PICKS.map((p, i) => (
          <Dropdown
            key={p.key}
            label={t(p.label)}
            value={filter[p.key]}
            align={i === 0 ? 'left' : 'right'}
            options={p.options.map(([value, label]) => ({
              value,
              label: t(label),
              tint: tint(p.key, value),
              icon: value === 'all' ? undefined : metalIcon(tint(p.key, value)),
            }))}
            onChange={(value) => onChange({ ...filter, [p.key]: value })}
          />
        ))}
      </div>
      {FILTERS.map((f) => (
        <fieldset key={f.key} className={`filter filter-${f.key}`}>
          <legend className="label">{t(f.label)}</legend>
          <div className="chips">
            {f.options.map(([value, label]) => (
              <button
                key={value}
                type="button"
                className={`chip cat-${value}`}
                title={f.key === 'tag' ? t(CATEGORY_NAME[value] ?? '') : undefined}
                aria-pressed={filter[f.key] === value}
                onClick={() => onChange({ ...filter, [f.key]: filter[f.key] === value ? 'all' : value })}
              >
                {f.key === 'tag' && <UiIcon className="chip-icon" name={`category-${value}`} />}
                <span className="chip-label">{t(label)}</span>
              </button>
            ))}
          </div>
        </fieldset>
      ))}
    </div>
  );
}
