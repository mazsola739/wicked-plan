// Point Gomoku: lines of 3, 4 and 5 score points; first to 15 wins. Rules page: docs/games/point-gomoku.md

import { useState } from 'react';
import { t } from '../i18n';
import { GameTop, KeyHint, move, nameOf, Play, type ScreenProps, TimerBar, useKeys } from './common';
import './PointGomoku.css';

type Colour = 'dark' | 'light';

interface PointGomokuView {
  size: number;
  cells: (null | Colour)[];
  colour: Colour;
  opponent: string;
  yourScore: number;
  theirScore: number;
  target: number;
  yourTurn: boolean;
  turnLeftMs: number;
  turnMs: number;
  last: number | null;
  lastGain: number;
  lastYours: boolean;
  lit: number[];
  stones: number;
  outcome: null | 'won' | 'lost' | 'draw';
  points: number;
  over: boolean;
}

export default function PointGomoku({ view: raw }: ScreenProps) {
  const view = raw as PointGomokuView;
  const n = view.size;
  const them = nameOf(view.opponent);
  const theirColour: Colour = view.colour === 'dark' ? 'light' : 'dark';
  const [cursor, setCursor] = useState<number | null>(null);
  const free = (c: number | null): c is number => c !== null && view.cells[c] === null;
  const place = (c: number | null) => {
    if (!view.yourTurn || !free(c)) return;
    move({ type: 'place', cell: c });
    setCursor(null);
  };
  const tap = (c: number) => (cursor === c ? place(c) : setCursor(c));
  useKeys((key) => {
    const d = ({ ArrowLeft: -1, ArrowRight: 1, ArrowUp: -n, ArrowDown: n } as Record<string, number>)[key];
    if (d !== undefined) setCursor((c) => Math.min(n * n - 1, Math.max(0, (c ?? Math.floor((n * n) / 2) - d) + d)));
    else if (key === 'Enter' || key === ' ') place(cursor);
    else return false;
    return true;
  });
  const lit = new Set(view.lit);
  const status = view.over
    ? view.outcome === 'won'
      ? t('You won!')
      : view.outcome === 'lost'
        ? t('{name} won.', { name: them })
        : t('The board is full and the points are equal: a draw.')
    : view.yourTurn
      ? cursor !== null && free(cursor)
        ? t('Tap again (or Place) to put your stone here.')
        : t('Your turn: tap an empty square.')
      : t('{name} is thinking…', { name: them });
  const scored =
    view.lastGain > 0
      ? view.lastYours
        ? t('Your stone scored +{n}.', { n: view.lastGain })
        : t('{name} scored +{n}.', { name: them, n: view.lastGain })
      : null;
  const who = (c: Colour | null) => (c === null ? t('empty') : c === view.colour ? t('yours') : them);
  return (
    <Play
      top={
        <>
          <GameTop title="Point Gomoku" step={t('First to {n} points', { n: view.target })} score={view.yourScore} />
          {!view.over && <TimerBar leftMs={view.turnLeftMs} totalMs={view.turnMs} />}
        </>
      }
      stage={
        <div className="pg-board" style={{ gridTemplateColumns: `repeat(${n}, 1fr)`, gridTemplateRows: `repeat(${n}, 1fr)` }}>
          {view.cells.map((cell, i) => (
            <button
              // biome-ignore lint/suspicious/noArrayIndexKey: squares are positional
              key={i}
              type="button"
              aria-label={t('Square {n}: {state}', { n: i + 1, state: who(cell) })}
              className={`pg-sq${cursor === i ? ' cursor' : ''}${view.last === i ? ' last' : ''}${lit.has(i) ? ' lit' : ''}`}
              disabled={view.over}
              onClick={() => tap(i)}
            >
              {cell && <span className={`pg-stone ${cell}`} />}
              {!cell && cursor === i && view.yourTurn && <span className="pg-stone ghost" />}
            </button>
          ))}
        </div>
      }
      controls={
        <>
          <div className="pg-scores">
            {[
              { name: t('You'), colour: view.colour, score: view.yourScore, on: view.yourTurn },
              { name: them, colour: theirColour, score: view.theirScore, on: !view.yourTurn && !view.over },
            ].map((s) => (
              <div key={s.colour} className={`pg-seat${s.on ? ' on' : ''}`}>
                <span className={`pg-stone ${s.colour}`} />
                <span className="pg-name">{s.name}</span>
                <span className="pg-pts">
                  {s.score}/{view.target}
                </span>
                <span className="pg-bar">
                  <span style={{ width: `${Math.min(100, (100 * s.score) / view.target)}%` }} />
                </span>
              </div>
            ))}
          </div>
          <p className={`last${view.outcome === 'won' ? ' ok' : view.outcome === 'lost' ? ' bad' : ''}`}>{status}</p>
          {scored && <p className="muted small center">{scored}</p>}
          {!view.over && (
            <div className="row">
              <button type="button" className="btn primary" disabled={!view.yourTurn || !free(cursor)} onClick={() => place(cursor)}>
                {t('Place')}
              </button>
            </div>
          )}
          <p className="muted small center">{t('A line of 3 scores 1, of 4 scores 3, of 5 or more scores 6.')}</p>
          <KeyHint>{t('Keys: arrows move, Enter places.')}</KeyHint>
        </>
      }
    />
  );
}
