// Card Janggi: move with five cards laid face down in a secret order. Rules page: docs/games/card-janggi.md

import { useState } from 'react';
import { t } from '../i18n';
import { GameTop, KeyHint, move, nameOf, Play, type ScreenProps, TimerBar, useKeys } from './common';
import './CardJanggi.css';

type Card = 'rat' | 'horse' | 'monkey' | 'elephant' | 'giraffe';
type Sq = [number, number];

interface LastMove {
  by: string;
  card: Card;
  from: Sq | null;
  to: Sq | null;
  took: boolean;
  tookLarge: boolean;
  forced: boolean;
}

interface RoundLog {
  winner: string | null;
  how: 'capture' | 'target' | 'pieces' | 'closer' | 'replay';
  moves: number;
}

interface CardJanggiView {
  phase: 'lay' | 'play' | 'over';
  seat: number;
  opponent: string;
  cells: number[];
  yourTarget: Sq;
  theirTarget: Sq;
  yourTurn: boolean;
  first: string;
  yourOrder: Card[];
  yourUsed: number;
  yourOpen: Card | null;
  theirUsed: Card[];
  theirOpen: Card | null;
  theirHidden: number;
  youLaid: boolean;
  theyLaid: boolean;
  layCount: number;
  moves: [Sq, Sq][];
  last: LastMove | null;
  movesMade: number;
  maxMoves: number;
  timeLeftMs: number;
  totalMs: number;
  yourWins: number;
  theirWins: number;
  rounds: RoundLog[];
  over: boolean;
}

const CARDS: Card[] = ['rat', 'horse', 'monkey', 'elephant', 'giraffe'];
const CARD_NAME: Record<Card, string> = { rat: 'Rat', horse: 'Horse', monkey: 'Monkey', elephant: 'Elephant', giraffe: 'Giraffe' };
const STEPS: Record<Card, Sq[]> = {
  rat: [
    [1, 0],
    [-1, 0],
    [0, 1],
    [0, -1],
  ],
  horse: [
    [1, 2],
    [-1, 2],
    [1, -2],
    [-1, -2],
    [2, 1],
    [-2, 1],
    [2, -1],
    [-2, -1],
  ],
  monkey: [
    [1, 0],
    [-1, 0],
    [0, 1],
    [0, -1],
    [1, 1],
    [1, -1],
    [-1, 1],
    [-1, -1],
  ],
  elephant: [
    [1, 1],
    [1, -1],
    [-1, 1],
    [-1, -1],
    [2, 2],
    [2, -2],
    [-2, 2],
    [-2, -2],
  ],
  giraffe: [
    [2, 0],
    [-2, 0],
    [0, 2],
    [0, -2],
  ],
};

const HOW: Record<RoundLog['how'], string> = {
  capture: 'large piece taken',
  target: 'target square reached',
  pieces: 'more pieces after 40 moves',
  closer: 'large piece nearer its target after 40 moves',
  replay: 'a full tie after 40 moves: played again',
};

const key = ([c, r]: Sq) => r * 5 + c;

/** The card's moves as a little 5×5 pattern around the piece. */
function Pattern({ card }: { card: Card }) {
  const on = new Set(STEPS[card].map(([dx, dy]) => (2 - dy) * 5 + (2 + dx)));
  return (
    <span className="card-janggi-pattern" aria-hidden="true">
      {Array.from({ length: 25 }, (_, i) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: fixed 5×5 pattern
        <i key={i} className={i === 12 ? 'me' : on.has(i) ? 'on' : ''} />
      ))}
    </span>
  );
}

function CardFace({ card, state }: { card: Card; state?: string }) {
  return (
    <span className={`card-janggi-card${state ? ` ${state}` : ''}`}>
      <Pattern card={card} />
      <span className="card-janggi-name">{t(CARD_NAME[card])}</span>
    </span>
  );
}

export default function CardJanggi({ view: raw }: ScreenProps) {
  const view = raw as CardJanggiView;
  const them = nameOf(view.opponent);
  const [sel, setSel] = useState<number | null>(null);
  const [picks, setPicks] = useState<Card[]>([]);
  const laying = view.phase === 'lay' && !view.youLaid;
  // A new laying starts with an empty row.
  const [forLay, setForLay] = useState(laying);
  if (forLay !== laying) {
    setForLay(laying);
    setPicks([]);
  }
  const movable = new Set(view.moves.map(([f]) => key(f)));
  const targets = new Set(view.moves.filter(([f]) => key(f) === sel).map(([, to]) => key(to)));
  if (sel !== null && !movable.has(sel)) setSel(null);

  // With 4 to lay, the left-over fifth card goes last by itself.
  const full = picks.length >= view.layCount;
  const shown = full && picks.length < 5 ? [...picks, ...CARDS.filter((c) => !picks.includes(c))] : picks;
  const pick = (c: Card) => {
    if (laying && !full && !picks.includes(c)) setPicks([...picks, c]);
  };
  const lay = () => {
    if (laying && full) move({ type: 'lay', order: picks });
  };

  const tap = (i: number) => {
    if (!view.yourTurn) return;
    if (movable.has(i)) setSel(sel === i ? null : i);
    else if (sel !== null && targets.has(i)) {
      move({ type: 'move', from: [sel % 5, Math.floor(sel / 5)], to: [i % 5, Math.floor(i / 5)] });
      setSel(null);
    }
  };

  useKeys((k) => {
    if (k === 'Escape') setSel(null);
    else if (laying && /^[1-5]$/.test(k)) pick(CARDS[Number(k) - 1] as Card);
    else if (laying && k === 'Backspace') setPicks(picks.slice(0, -1));
    else if (laying && k === 'Enter') lay();
    else return false;
    return true;
  });

  // Your side at the bottom: seat 0 starts on rows 0–1, so row 4 is drawn first.
  const rows = view.seat === 0 ? [4, 3, 2, 1, 0] : [0, 1, 2, 3, 4];
  const cols = view.seat === 0 ? [0, 1, 2, 3, 4] : [4, 3, 2, 1, 0];
  const lastFrom = view.last?.from ? key(view.last.from) : null;
  const lastTo = view.last?.to ? key(view.last.to) : null;
  const round = Math.min(view.yourWins + view.theirWins + (view.over ? 0 : 1), 3);

  const lastLine = (() => {
    const l = view.last;
    if (!l) return '';
    const who = nameOf(l.by);
    const card = t(CARD_NAME[l.card]);
    if (!l.from) return t('{name}: {card} had no move and was passed.', { name: who, card });
    if (l.forced) return t('Time ran out: {name} was moved with the {card}.', { name: who, card });
    if (l.tookLarge) return t('{name}: {card} took the large piece!', { name: who, card });
    if (l.took) return t('{name}: {card} took a piece.', { name: who, card });
    return t('{name} moved with the {card}.', { name: who, card });
  })();

  const lastRound = view.rounds[view.rounds.length - 1];
  const roundLine = (r: RoundLog, n: number) =>
    r.winner === null
      ? t('Round {n}: {how}', { n, how: t(HOW[r.how]) })
      : t('Round {n}: {name} won ({how})', { n, name: nameOf(r.winner), how: t(HOW[r.how]) });

  const status = view.over
    ? view.yourWins > view.theirWins
      ? t('You won the duel!')
      : t('{name} won the duel.', { name: them })
    : laying
      ? view.layCount === 4
        ? t('Lay 4 cards in the order you will use them; the fifth goes last.')
        : t('Lay your 5 cards in the order you will use them.')
      : view.phase === 'lay'
        ? t('Waiting for {name} to lay…', { name: them })
        : view.yourTurn
          ? sel === null
            ? t('Your turn: pick a piece to move with the {card}.', { card: t(CARD_NAME[view.yourOpen ?? 'rat']) })
            : t('Now tap where it goes.')
          : t('{name} is thinking…', { name: them });

  return (
    <Play
      top={
        <>
          <GameTop
            title="Card Janggi"
            step={`${t('Round {n}', { n: round })} · ${
              view.phase === 'lay' ? t('laying') : t('move {n} of {max}', { n: view.movesMade + 1, max: view.maxMoves })
            }`}
            score={view.yourWins}
          />
          {!view.over && <TimerBar leftMs={view.timeLeftMs} totalMs={view.totalMs} />}
        </>
      }
      stage={
        <div className="card-janggi-board">
          {rows.flatMap((r) =>
            cols.map((c) => {
              const i = r * 5 + c;
              const v = view.cells[i] ?? 0;
              const cls = [
                'card-janggi-sq',
                i === key(view.yourTarget) ? 'goal' : '',
                i === key(view.theirTarget) ? 'their-goal' : '',
                sel === i ? 'sel' : '',
                targets.has(i) ? 'can' : '',
                view.yourTurn && sel === null && movable.has(i) ? 'movable' : '',
                i === lastFrom || i === lastTo ? 'last' : '',
              ].join(' ');
              const what = v === 0 ? t('empty') : `${v > 0 ? t('yours') : t('theirs')}, ${Math.abs(v) === 2 ? t('large') : t('small')}`;
              return (
                <button
                  key={i}
                  type="button"
                  className={cls}
                  aria-label={t('Square {c},{r}: {what}', { c: c + 1, r: r + 1, what })}
                  disabled={!view.yourTurn}
                  onClick={() => tap(i)}
                >
                  {v !== 0 && <span className={`card-janggi-piece ${v > 0 ? 'mine' : 'theirs'}${Math.abs(v) === 2 ? ' large' : ''}`} />}
                </button>
              );
            }),
          )}
        </div>
      }
      controls={
        <>
          <div className="card-janggi-score">
            <span>
              {t('You')} <b>{view.yourWins}</b>
            </span>
            <span className="muted small">{t('first to 2 rounds')}</span>
            <span>
              <b>{view.theirWins}</b> {them}
            </span>
          </div>
          <p className={view.over ? `last ${view.yourWins > view.theirWins ? 'ok' : 'bad'}` : 'ask'}>{status}</p>
          {laying ? (
            <>
              <div className="card-janggi-hand">
                {CARDS.map((c, n) => (
                  <button
                    key={c}
                    type="button"
                    className="card-janggi-pick"
                    disabled={full || picks.includes(c)}
                    onClick={() => pick(c)}
                    aria-label={t(CARD_NAME[c])}
                  >
                    <CardFace card={c} />
                    <span className="card-janggi-keyno">{n + 1}</span>
                  </button>
                ))}
              </div>
              <div className="card-janggi-row">
                {Array.from({ length: 5 }, (_, n) => {
                  const c = shown[n];
                  return (
                    // biome-ignore lint/suspicious/noArrayIndexKey: the five order slots
                    <span key={n} className="card-janggi-slot">
                      {c ? <CardFace card={c} /> : <span className="card-janggi-step">{n + 1}</span>}
                    </span>
                  );
                })}
              </div>
              <div className="row">
                <button type="button" className="btn" disabled={picks.length === 0} onClick={() => setPicks([])}>
                  {t('Clear')}
                </button>
                <button type="button" className="btn primary" disabled={!full} onClick={lay}>
                  {t('Lay cards')}
                </button>
              </div>
              <KeyHint>{t('Keys: 1–5 pick a card, Backspace takes it back, Enter lays.')}</KeyHint>
            </>
          ) : (
            <>
              <div className="card-janggi-cards">
                <span className="label">{t('Your cards')}</span>
                <div className="card-janggi-row">
                  {view.yourOrder.map((c, n) => (
                    <CardFace
                      key={c}
                      card={c}
                      state={n < view.yourUsed ? 'used' : view.phase === 'play' && n === view.yourUsed ? 'open' : 'hidden-mine'}
                    />
                  ))}
                </div>
              </div>
              <div className="card-janggi-cards">
                <span className="label">{t("{name}'s cards", { name: them })}</span>
                <div className="card-janggi-row">
                  {view.theirUsed.map((c) => (
                    <CardFace key={c} card={c} state="used" />
                  ))}
                  {view.theirOpen && <CardFace card={view.theirOpen} state="open their" />}
                  {Array.from({ length: view.theirHidden }, (_, n) => (
                    // biome-ignore lint/suspicious/noArrayIndexKey: identical face-down cards
                    <span key={n} className="card-janggi-card back">
                      <span className="sr-only">{t('face down')}</span>
                    </span>
                  ))}
                  {view.phase === 'lay' && (
                    <span className="muted small">
                      {view.theyLaid ? t('{name} has laid.', { name: them }) : t('{name} is laying…', { name: them })}
                    </span>
                  )}
                </div>
              </div>
              {lastLine && <p className="last">{lastLine}</p>}
              <KeyHint>{t('Click a piece, then where it goes. Esc cancels.')}</KeyHint>
            </>
          )}
          {lastRound && (
            <ul className="card-janggi-rounds muted small">
              {view.rounds.map((r, n) => (
                // biome-ignore lint/suspicious/noArrayIndexKey: rounds in order
                <li key={n}>{roundLine(r, n + 1)}</li>
              ))}
            </ul>
          )}
          <p className="muted small center">{t('Your large piece wins on the ringed square; theirs on the dashed one.')}</p>
        </>
      }
    />
  );
}
