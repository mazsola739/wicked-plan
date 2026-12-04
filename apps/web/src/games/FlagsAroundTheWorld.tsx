// Flags Around the World: watch flags flash by, then pick them out of a grid of look-alikes.
// Rules page: docs/games/flags-around-the-world.md

import { useState } from 'react';
import { t } from '../i18n';
import { GameTop, KeyHint, move, nameOf, Play, type ScreenProps, TimerBar, useKeys } from './common';
import './FlagsAroundTheWorld.css';

interface SeatView {
  id: string;
  total: number;
  confirmed: boolean;
  playing: boolean;
  ready: boolean;
  last: number | null;
}

interface FlagsView {
  seats: SeatView[];
  you: number;
  phase: 'ready' | 'show' | 'mark' | 'over';
  round: number;
  rounds: number;
  overtime: number;
  nextOvertime: boolean;
  count: number;
  flag: number | null;
  number: number;
  flagLeftMs: number;
  showLeftMs: number;
  grid: number[] | null;
  marks: number[];
  leftMs: number;
  answers: number[] | null;
}

/** Flat flag colours. */
const C = {
  r: '#d7263d',
  w: '#f2f2ee',
  b: '#1f4fa8',
  y: '#f5c518',
  g: '#14894a',
  o: '#f08a24',
  k: '#1c1c1c',
} as const;
type Colour = keyof typeof C;

/**
 * A flag on a 30 × 20 field: bands across (h) or down (v), with optional weights, then at most one
 * figure on top: a Nordic cross (one colour, or an outer and an inner one), a centred cross, a plus,
 * or a disc (colour, centre x, radius).
 */
interface Art {
  dir: 'h' | 'v';
  bands: Colour[];
  weights?: number[];
  nordic?: Colour[];
  cross?: Colour;
  plus?: Colour;
  disc?: [Colour, number, number];
}

/**
 * The 40 flags by id, in their look-alike groups (same colours, another order or direction). The
 * rules know only the ids and the groups: GROUPS in crates/rules/src/games/flags_around_the_world.rs;
 * keep the two in step. Real designs, drawn flat by us; some are our own variants.
 */
const FLAGS: Art[] = [
  // 0-2 red, white and blue tricolours
  { dir: 'h', bands: ['r', 'w', 'b'] },
  { dir: 'h', bands: ['w', 'b', 'r'] },
  { dir: 'v', bands: ['b', 'w', 'r'] },
  // 3-5 black, red and gold
  { dir: 'h', bands: ['k', 'r', 'y'] },
  { dir: 'v', bands: ['k', 'y', 'r'] },
  { dir: 'v', bands: ['k', 'r', 'y'] },
  // 6-8 green, white and red
  { dir: 'v', bands: ['g', 'w', 'r'] },
  { dir: 'h', bands: ['r', 'w', 'g'] },
  { dir: 'h', bands: ['w', 'g', 'r'] },
  // 9-11 green, white and orange
  { dir: 'v', bands: ['g', 'w', 'o'] },
  { dir: 'v', bands: ['o', 'w', 'g'] },
  { dir: 'h', bands: ['o', 'w', 'g'], disc: ['o', 15, 2.6] },
  // 12-14 red, yellow and green
  { dir: 'v', bands: ['r', 'y', 'g'] },
  { dir: 'v', bands: ['g', 'y', 'r'] },
  { dir: 'h', bands: ['r', 'y', 'g'] },
  // 15-17 red, yellow and green, other orders
  { dir: 'h', bands: ['y', 'g', 'r'] },
  { dir: 'h', bands: ['g', 'y', 'r'] },
  { dir: 'v', bands: ['g', 'r', 'y'] },
  // 18-20 red and white crosses
  { dir: 'h', bands: ['r'], nordic: ['w'] },
  { dir: 'h', bands: ['w'], cross: 'r' },
  { dir: 'h', bands: ['r'], plus: 'w' },
  // 21-22 bordered Nordic crosses
  { dir: 'h', bands: ['r'], nordic: ['w', 'b'] },
  { dir: 'h', bands: ['b'], nordic: ['w', 'r'] },
  // 23-25 white and red halves
  { dir: 'h', bands: ['w', 'r'] },
  { dir: 'h', bands: ['r', 'w'] },
  { dir: 'v', bands: ['w', 'r'] },
  // 26-28 red, white, red
  { dir: 'h', bands: ['r', 'w', 'r'] },
  { dir: 'v', bands: ['r', 'w', 'r'] },
  { dir: 'v', bands: ['r', 'w', 'r'], weights: [1, 2, 1] },
  // 29-31 blue, yellow and red
  { dir: 'v', bands: ['b', 'y', 'r'] },
  { dir: 'h', bands: ['y', 'b', 'r'], weights: [2, 1, 1] },
  { dir: 'h', bands: ['y', 'b', 'r'] },
  // 32-33 five stripes
  { dir: 'h', bands: ['r', 'w', 'b', 'w', 'r'], weights: [1, 1, 2, 1, 1] },
  { dir: 'h', bands: ['b', 'w', 'r', 'w', 'b'], weights: [1, 1, 2, 1, 1] },
  // 34-36 discs
  { dir: 'h', bands: ['w'], disc: ['r', 15, 6] },
  { dir: 'h', bands: ['r'], disc: ['w', 15, 6] },
  { dir: 'h', bands: ['w'], disc: ['r', 12, 6] },
  // 37-39 blue and yellow
  { dir: 'h', bands: ['b', 'y'] },
  { dir: 'h', bands: ['b'], nordic: ['y'] },
  { dir: 'h', bands: ['y', 'b'] },
];

const W = 30;
const H = 20;

function Bands({ art }: { art: Art }) {
  const weights = art.weights ?? art.bands.map(() => 1);
  const sum = weights.reduce((a, b) => a + b, 0);
  const size = art.dir === 'h' ? H : W;
  let at = 0;
  return (
    <>
      {art.bands.map((c, i) => {
        const len = (size * (weights[i] ?? 1)) / sum;
        const from = at;
        at += len;
        return art.dir === 'h' ? (
          // biome-ignore lint/suspicious/noArrayIndexKey: fixed bands of one flag
          <rect key={i} x={0} y={from} width={W} height={len + 0.05} fill={C[c]} />
        ) : (
          // biome-ignore lint/suspicious/noArrayIndexKey: fixed bands of one flag
          <rect key={i} x={from} y={0} width={len + 0.05} height={H} fill={C[c]} />
        );
      })}
    </>
  );
}

/** A cross of width `w` centred on (cx, cy), across the whole flag. */
function Cross({ cx, cy, w, colour }: { cx: number; cy: number; w: number; colour: Colour }) {
  return (
    <>
      <rect x={cx - w / 2} y={0} width={w} height={H} fill={C[colour]} />
      <rect x={0} y={cy - w / 2} width={W} height={w} fill={C[colour]} />
    </>
  );
}

function FlagArt({ id, className }: { id: number; className?: string }) {
  const art = FLAGS[id] ?? FLAGS[0];
  if (!art) return null;
  const [outer, inner] = art.nordic ?? [];
  return (
    <svg className={`faw-flag ${className ?? ''}`} viewBox={`0 0 ${W} ${H}`} role="img" aria-label={t('Flag')}>
      <Bands art={art} />
      {outer && <Cross cx={11} cy={10} w={inner ? 5 : 3.4} colour={outer} />}
      {inner && <Cross cx={11} cy={10} w={2.4} colour={inner} />}
      {art.cross && <Cross cx={15} cy={10} w={3.4} colour={art.cross} />}
      {art.plus && (
        <>
          <rect x={10.5} y={8.4} width={9} height={3.2} fill={C[art.plus]} />
          <rect x={13.4} y={5.5} width={3.2} height={9} fill={C[art.plus]} />
        </>
      )}
      {art.disc && <circle cx={art.disc[1]} cy={10} r={art.disc[2]} fill={C[art.disc[0]]} />}
    </svg>
  );
}

/** A grid of flags: tappable while marking; after the round it shows hits, misses and wrong marks. */
function Grid({ view, cursor }: { view: FlagsView; cursor: number | null }) {
  const grid = view.grid ?? [];
  const marking = view.phase === 'mark' && (view.seats[view.you]?.playing ?? false) && !view.seats[view.you]?.confirmed;
  const cols = Math.ceil(Math.sqrt(grid.length));
  return (
    <div className="faw-grid" style={{ gridTemplateColumns: `repeat(${cols}, 1fr)` }}>
      {grid.map((f, i) => {
        const marked = view.marks.includes(f);
        const answer = view.answers?.includes(f);
        const state = view.answers ? (marked ? (answer ? 'hit' : 'wrong') : answer ? 'missed' : '') : marked ? 'marked' : '';
        return (
          <button
            key={f}
            type="button"
            className={`faw-cell ${state}${cursor === i ? ' cursor' : ''}`}
            disabled={!marking}
            aria-pressed={marked}
            onClick={() => move({ type: 'mark', flag: f })}
          >
            <FlagArt id={f} />
          </button>
        );
      })}
    </div>
  );
}

export default function FlagsAroundTheWorld({ view: raw }: ScreenProps) {
  const view = raw as FlagsView;
  const me = view.seats[view.you];
  const grid = view.grid ?? [];
  const marking = view.phase === 'mark' && (me?.playing ?? false) && !me?.confirmed;
  const [cursor, setCursor] = useState<number | null>(null);
  const cols = Math.ceil(Math.sqrt(grid.length)) || 1;
  const next = () => view.phase === 'ready' && !me?.ready && move({ type: 'next' });
  const confirm = () => marking && view.marks.length === view.count && move({ type: 'confirm' });
  useKeys((key) => {
    const steps: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -cols, ArrowDown: cols };
    const step = steps[key];
    if (marking && step !== undefined) setCursor((c) => Math.max(0, Math.min(grid.length - 1, (c ?? 0) + (c === null ? 0 : step))));
    else if (marking && key === ' ' && cursor !== null && grid[cursor] !== undefined) move({ type: 'mark', flag: grid[cursor] });
    else if (key === 'Enter') {
      if (view.phase === 'ready') next();
      else confirm();
    } else return false;
    return true;
  });

  const step =
    view.phase === 'ready'
      ? view.nextOvertime
        ? t('Next: overtime')
        : t('Next: round {n} of {total}', { n: view.round + 1, total: view.rounds })
      : view.overtime > 0
        ? t('Overtime {n}', { n: view.overtime })
        : t('Round {n} of {total}', { n: view.round, total: view.rounds });

  const seats = (
    <ul className="list faw-seats">
      {view.seats.map((s, i) => {
        const status =
          view.phase === 'mark'
            ? s.playing
              ? s.confirmed
                ? t('done')
                : t('marking…')
              : t('waits')
            : view.phase === 'ready'
              ? s.ready
                ? t('ready')
                : ''
              : view.phase === 'show' && !s.playing
                ? t('waits')
                : '';
        return (
          <li key={s.id} className={i === view.you ? 'me' : ''}>
            <span>{nameOf(s.id)}</span>
            <span className="small muted">{status}</span>
            {view.answers && s.last !== null && <span className="small faw-last">{t('+{n}', { n: s.last })}</span>}
            <span className="score">{s.total}</span>
          </li>
        );
      })}
    </ul>
  );

  let stage: React.ReactNode;
  if (view.phase === 'show' && view.flag !== null) {
    stage = (
      <div className="faw-show">
        <FlagArt key={view.number} id={view.flag} className="big flash" />
        <p className="faw-caption muted">{t('Flag {n} of {total}', { n: view.number, total: view.count })}</p>
      </div>
    );
  } else if (grid.length > 0) {
    stage = <Grid view={view} cursor={marking ? cursor : null} />;
  } else {
    stage = (
      <div className="faw-show">
        <div className="faw-flag big faw-blank">?</div>
        <p className="faw-caption muted">{t('{n} flags, one second each. Watch closely.', { n: view.count })}</p>
      </div>
    );
  }

  let controls: React.ReactNode;
  if (view.phase === 'show') {
    controls = (
      <>
        <p className="ask">
          {me?.playing ? t('Remember the colours and which way they run.') : t('You sit this overtime out; watch along.')}
        </p>
        {seats}
      </>
    );
  } else if (view.phase === 'mark') {
    controls = (
      <>
        <p className="ask">
          {!me?.playing
            ? t('You sit this overtime out.')
            : me.confirmed
              ? t('Locked in. Waiting for the others…')
              : t('Tap the {n} flags you saw.', { n: view.count })}
        </p>
        {me?.playing && (
          <button type="button" className="btn primary" disabled={!marking || view.marks.length !== view.count} onClick={confirm}>
            {t('Confirm ({n} of {total})', { n: view.marks.length, total: view.count })}
          </button>
        )}
        {seats}
        <KeyHint>{t('Keys: arrows move, Space marks, Enter confirms.')}</KeyHint>
      </>
    );
  } else {
    const last = me?.last;
    controls = (
      <>
        {view.answers && (
          <p className={`last ${last === view.answers.length ? 'ok' : ''}`}>
            {last === null || last === undefined
              ? t('You sat that round out.')
              : t('You got {n} of {total} right.', { n: last, total: view.answers.length })}
          </p>
        )}
        {view.answers && <p className="muted small center">{t('Green: right. Red: wrong mark. Gold: a flag you missed.')}</p>}
        {view.phase === 'ready' && (
          <>
            {view.nextOvertime && (
              <p className="ask">
                {me?.playing
                  ? t('A tie at the top: overtime with {n} flags.', { n: view.count })
                  : t('A tie at the top: the tied players play overtime with {n} flags.', { n: view.count })}
              </p>
            )}
            <button type="button" className="btn primary" disabled={me?.ready} onClick={next}>
              {me?.ready ? t('Waiting for the others…') : view.round === 0 ? t('Start') : t('Next round')}
            </button>
          </>
        )}
        {seats}
        {view.phase === 'ready' && <KeyHint>{t('Keys: Enter goes on.')}</KeyHint>}
      </>
    );
  }

  return (
    <Play
      top={
        <>
          <GameTop title="Flags Around the World" step={step} score={me?.total ?? 0} />
          {view.phase === 'show' && <TimerBar leftMs={view.showLeftMs} totalMs={view.count * 1000} />}
          {view.phase === 'mark' && <TimerBar leftMs={view.leftMs} totalMs={30_000} />}
        </>
      }
      stage={stage}
      controls={controls}
    />
  );
}
