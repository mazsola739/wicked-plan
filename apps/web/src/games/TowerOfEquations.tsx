// Tower of Equations: bid how few moves you need to stack the blocks into a tower that equals the
// target; the lowest bidder builds. Rules: docs/games/tower-of-equations.md

import { useState } from 'react';
import { t } from '../i18n';
import { GameTop, KeyHint, move, nameOf, Play, type ScreenProps, TimerBar, useKeys } from './common';
import './TowerOfEquations.css';

type Phase = 'bid' | 'extra' | 'build' | 'result' | 'over';

interface Outcome {
  round: number;
  floors: number;
  target: number;
  best: number;
  builder: string | null;
  bid: number;
  moves: number;
  extra: boolean;
  built: boolean;
  delta: number;
}

interface ToeView {
  phase: Phase;
  round: number;
  goal: number;
  stacks: string[][];
  values: (number | null)[];
  floors: number;
  target: number;
  timeLeftMs: number;
  totalMs: number;
  seats: {
    id: string;
    score: number;
    bid: number | null;
    extra: boolean;
    passed: boolean;
    active: boolean;
    safe: number | null;
    out: boolean;
  }[];
  lowest: number | null;
  builder: string | null;
  bid: number | null;
  moves: number;
  overtime: boolean;
  last: Outcome | null;
  maxBid: number;
}

const BIDS = [1, 2, 3, 4, 5, 6, 7, 8, 9];

const movesText = (n: number) => (n === 1 ? t('1 move') : t('{n} moves', { n }));

function resultText(o: Outcome): string {
  if (!o.builder) return t('Nobody buzzed: the problem is void.');
  const d = o.delta > 0 ? `+${o.delta}` : `${o.delta}`;
  if (o.builder === 'you') return o.built ? t('You built it: {d}.', { d }) : t('You missed it: {d}. The blocks go back.', { d });
  const name = nameOf(o.builder);
  return o.built ? t('{name} built it: {d}.', { name, d }) : t('{name} missed it: {d}. The blocks go back.', { name, d });
}

export default function TowerOfEquations({ view }: ScreenProps) {
  const v = view as ToeView;
  const me = v.seats.find((s) => s.id === 'you');
  const [lift, setLift] = useState<{ from: number; count: number } | null>(null);
  const [flip, setFlip] = useState(false);
  const [pick, setPick] = useState<number | null>(null);
  const stamp = `${v.round}-${v.phase}-${v.moves}`;
  const [forStamp, setForStamp] = useState(stamp);
  if (forStamp !== stamp) {
    setForStamp(stamp);
    setLift(null);
    setFlip(false);
    setPick(null);
  }

  const bidding = v.phase === 'bid' || v.phase === 'extra';
  const canBid = bidding && !!me?.active && me.bid === null && !me.passed;
  const allowed = (n: number) => canBid && (v.lowest === null || n < v.lowest);
  const building = v.phase === 'build' && v.builder === 'you';
  const movesLeft = building ? (v.bid ?? 0) - v.moves : 0;
  const canMove = building && movesLeft > 0;

  const buzz = (n: number | null) => n !== null && allowed(n) && move({ type: 'bid', moves: n });
  const grab = (from: number, count: number) => {
    if (!canMove) return;
    if (lift && lift.from === from && lift.count === count) setLift(null);
    else setLift({ from, count });
  };
  const canDrop = (to: number) => !!lift && (to !== lift.from || flip);
  const drop = (to: number) => {
    if (!lift || !canDrop(to)) return;
    move({ type: 'move', from: lift.from, count: lift.count, to, flip });
  };

  useKeys((k) => {
    if (canBid) {
      if (/^[1-9]$/.test(k) && allowed(Number(k))) setPick(Number(k));
      else if (k === 'Enter') buzz(pick);
      else if (k === 'p' || k === 'P') move({ type: 'pass' });
      else return false;
      return true;
    }
    if (!building) return false;
    if (/^[1-3]$/.test(k)) {
      const s = Number(k) - 1;
      if (lift) drop(s);
      else if ((v.stacks[s]?.length ?? 0) > 0) grab(s, 1);
    } else if (k === 'ArrowUp' && lift) setLift({ ...lift, count: Math.min(lift.count + 1, v.stacks[lift.from]?.length ?? 1) });
    else if (k === 'ArrowDown' && lift) setLift({ ...lift, count: Math.max(lift.count - 1, 1) });
    else if (k === 'f' || k === 'F') setFlip((f) => !f);
    else if (k === 'Escape') setLift(null);
    else if (k === 'Enter') move({ type: 'submit' });
    else return false;
    return true;
  });

  const group = lift ? (v.stacks[lift.from] ?? []).slice(-lift.count) : [];
  // Shown top first, as the group will sit on its new stack.
  const groupTopFirst = flip ? group : [...group].reverse();
  const lowBidder = v.seats.find((s) => s.bid !== null && s.bid === v.lowest);

  let ask = '';
  if (v.phase === 'over') ask = t('Game over.');
  else if (v.phase === 'result' && v.last) ask = resultText(v.last);
  else if (v.phase === 'build')
    ask = building
      ? t('Build it in exactly {moves}.', { moves: movesText(v.bid ?? 0) })
      : t('{name} is building in {moves}…', { name: nameOf(v.builder ?? ''), moves: movesText(v.bid ?? 0) });
  else if (!me?.active) ask = t('You sit this round out.');
  else if (me.bid !== null) ask = t('You bid {moves}. Waiting…', { moves: movesText(me.bid) });
  else if (me.passed) ask = t('You passed. Waiting…');
  else if (v.phase === 'extra' && lowBidder)
    ask = t('{name} bid {moves}. Name a lower number, or pass.', { name: nameOf(lowBidder.id), moves: movesText(v.lowest ?? 0) });
  else ask = t('Buzz: how many moves do you need?');

  const seatNote = (s: ToeView['seats'][number]) => {
    if (s.out) return t('out');
    if (s.safe) return t('safe #{n}', { n: s.safe });
    if (s.bid !== null) return s.extra ? t('bid {n} (late)', { n: s.bid }) : t('bid {n}', { n: s.bid });
    if (s.passed) return t('passed');
    if (!s.active) return t('sits out');
    return bidding ? t('thinking…') : '';
  };

  return (
    <Play
      top={
        <GameTop
          title="Tower of Equations"
          step={v.overtime ? t('Round {n} · overtime', { n: v.round }) : t('Round {n} · first to {goal}', { n: v.round, goal: v.goal })}
          score={me?.score ?? 0}
        />
      }
      stage={
        <div className="card toe-stage">
          <div className="toe-problem">
            <div>
              <span className="label">{t('Target')}</span>
              <strong className="toe-target">{v.target}</strong>
            </div>
            <div>
              <span className="label">{t('Floors')}</span>
              <strong className="toe-target">{v.floors}</strong>
            </div>
          </div>
          <div className="toe-stacks">
            {v.stacks.map((stack, s) => {
              const val = v.values[s] ?? null;
              const done = stack.length === v.floors && val === v.target;
              const from = lift?.from === s ? stack.length - lift.count : stack.length;
              return (
                // biome-ignore lint/suspicious/noArrayIndexKey: the three stacks are fixed
                <div key={s} className={`toe-stack${done ? ' done' : ''}${stack.length > 8 ? ' tall' : ''}`}>
                  <div className="toe-blocks">
                    {stack
                      .map((label, j) => ({ label, j }))
                      .reverse()
                      .map(({ label, j }) => (
                        <button
                          key={j}
                          type="button"
                          className={`toe-block${label.length > 1 ? ' op' : ''}${j >= from ? ' lifted' : ''}`}
                          disabled={!canMove}
                          onClick={() => grab(s, stack.length - j)}
                        >
                          {label}
                        </button>
                      ))}
                    {stack.length === 0 && <span className="toe-empty muted small">{t('empty')}</span>}
                  </div>
                  <div className="toe-foot">
                    <span className="toe-name">{t('Stack {n}', { n: s + 1 })}</span>
                    <span className={`toe-value${val === null ? ' bad' : ''}`}>{val === null ? '—' : `= ${val}`}</span>
                    <span className="muted small">{t('{n} floors', { n: stack.length })}</span>
                  </div>
                  {lift && (
                    <button type="button" className="btn small primary toe-drop" disabled={!canDrop(s)} onClick={() => drop(s)}>
                      {s === lift.from ? t('Flip back') : t('Drop here')}
                    </button>
                  )}
                </div>
              );
            })}
          </div>
          <ul className="list toe-seats">
            {v.seats.map((s) => (
              <li key={s.id} className={`${s.id === 'you' ? 'me' : ''}${s.id === v.builder ? ' toe-now' : ''}`}>
                <span>
                  {nameOf(s.id)} <span className="score">{s.score}</span>
                </span>
                <span className={`small${s.out ? ' toe-out' : s.safe ? ' toe-safe' : ' muted'}`}>{seatNote(s)}</span>
              </li>
            ))}
          </ul>
        </div>
      }
      controls={
        <>
          {v.phase !== 'over' && <TimerBar leftMs={v.timeLeftMs} totalMs={v.totalMs} />}
          <p className="ask">{ask}</p>
          {v.phase === 'result' && v.last?.builder && (
            <p className="muted small center">{t('Fewest moves: {moves}.', { moves: movesText(v.last.best) })}</p>
          )}
          {canBid && (
            <>
              <div className="toe-bids">
                {BIDS.map((n) => (
                  <button
                    key={n}
                    type="button"
                    className={`key${pick === n ? ' ok' : ''}`}
                    disabled={!allowed(n)}
                    onClick={() => setPick(n)}
                  >
                    {n}
                  </button>
                ))}
              </div>
              <div className="row">
                <button type="button" className="btn ghost" onClick={() => move({ type: 'pass' })}>
                  {t('Pass')}
                </button>
                <button type="button" className="btn primary" disabled={pick === null} onClick={() => buzz(pick)}>
                  {pick === null ? t('Buzz') : t('Buzz {moves}', { moves: movesText(pick) })}
                </button>
              </div>
              <KeyHint>{t('Keys: 1–9 pick a number, Enter buzzes, P passes.')}</KeyHint>
            </>
          )}
          {building && (
            <>
              <div className="toe-count">
                <span className="label">{t('Moves')}</span>
                <strong>
                  {v.moves} / {v.bid}
                </strong>
              </div>
              {lift ? (
                <div className="toe-group">
                  <span className="muted small">{t('Lifted from stack {n}, top first:', { n: lift.from + 1 })}</span>
                  <div className="toe-chips">
                    {groupTopFirst.map((label, i) => (
                      // biome-ignore lint/suspicious/noArrayIndexKey: blocks are positional in the group
                      <span key={i} className={`toe-chip${label.length > 1 ? ' op' : ''}`}>
                        {label}
                      </span>
                    ))}
                  </div>
                </div>
              ) : (
                <p className="muted small center">
                  {canMove ? t('Tap a block: it and every block above it lift together.') : t('No moves left: submit the tower.')}
                </p>
              )}
              <div className="row">
                <button
                  type="button"
                  className={`btn${flip ? ' violet' : ' ghost'}`}
                  aria-pressed={flip}
                  disabled={!lift}
                  onClick={() => setFlip((f) => !f)}
                >
                  {flip ? t('Flip: on') : t('Flip: off')}
                </button>
                <button type="button" className="btn ghost" disabled={!lift} onClick={() => setLift(null)}>
                  {t('Cancel')}
                </button>
              </div>
              <button type="button" className="btn primary" onClick={() => move({ type: 'submit' })}>
                {t('Submit the tower')}
              </button>
              <KeyHint>{t('Keys: 1–3 lift from or drop on a stack, ↑↓ change how many, F flips, Esc cancels, Enter submits.')}</KeyHint>
            </>
          )}
        </>
      }
    />
  );
}
