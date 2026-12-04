// Color Link: place pieces so every colour stays joinable, call "impossible", prove it with paths.
// Rules page: docs/games/color-link.md

import { useRef, useState } from 'react';
import { t } from '../i18n';
import { GameTop, KeyHint, move, nameOf, Play, type ScreenProps, TimerBar, useKeys } from './common';
import './ColorLink.css';

type Phase = 'order' | 'place' | 'prove' | 'result' | 'over';
type Reason = 'timeout' | 'proved' | 'proofFailed' | 'proofTimeout' | 'fullSolved' | 'fullStuck';

interface ColorLinkView {
  size: number;
  /** -1 empty, 0–13 a piece of colour A–N, 14 a black block, 15 a white block. */
  cells: number[];
  left: number[];
  phase: Phase;
  round: number;
  rounds: number;
  toWin: number;
  minPath: number;
  seats: { id: string; score: number }[];
  you: number;
  turn: string | null;
  yourTurn: boolean;
  need: number;
  canDeclare: boolean;
  timeLeftMs: number;
  totalMs: number;
  lastPlaced: number[];
  declarer: string | null;
  proof: number[][] | null;
  result: { round: number; winner: string; who: string; reason: Reason } | null;
  over: boolean;
}

const LETTERS = 'ABCDEFGHIJKLMN';
/** 14 colours far apart; the letter in each piece means colour is never the only cue. */
const COLORS = [
  '#ff4d6d',
  '#3ddc84',
  '#ffd23f',
  '#4d8dff',
  '#ff8a3d',
  '#b26bff',
  '#22d3ee',
  '#ff5cc8',
  '#c6f04a',
  '#ffb3c7',
  '#2fa58f',
  '#d9c2ff',
  '#b07a3c',
  '#aaffc3',
];
const BLACK = 14;
const WHITE = 15;

const REASONS: Record<Reason, string> = {
  timeout: '{name} ran out of time.',
  proved: '{name} showed every path: the proof holds.',
  proofFailed: "{name}'s proof failed.",
  proofTimeout: '{name} ran out of time for the proof.',
  fullSolved: 'Every piece is placed and every colour can be joined.',
  fullStuck: 'Every piece is placed and no full set of paths was found.',
};

const isPiece = (c: number | undefined) => c !== undefined && c >= 0 && c < 14;

function adjacent(n: number, a: number, b: number): boolean {
  const dx = Math.abs((a % n) - (b % n));
  const dy = Math.abs(Math.floor(a / n) - Math.floor(b / n));
  return dx + dy === 1;
}

/** The path lines drawn over the board, in board units (one per square). */
function Lines({ n, paths, colours }: { n: number; paths: number[][]; colours: number[] }) {
  return (
    <svg className="color-link-lines" viewBox={`0 0 ${n} ${n}`} aria-hidden="true">
      {paths.map((p, i) =>
        p.length > 1 ? (
          <polyline
            // biome-ignore lint/suspicious/noArrayIndexKey: one line per path
            key={i}
            points={p.map((c) => `${(c % n) + 0.5},${Math.floor(c / n) + 0.5}`).join(' ')}
            style={{ stroke: COLORS[colours[i] ?? 0] }}
          />
        ) : null,
      )}
    </svg>
  );
}

export default function ColorLink({ view: raw }: ScreenProps) {
  const view = raw as ColorLinkView;
  const n = view.size;
  const them = view.seats.find((_, i) => i !== view.you);
  const me = view.seats[view.you];
  const themName = nameOf(them?.id ?? 'bot-1');

  // Placement: the colour picked and the pieces waiting to be placed.
  const [sel, setSel] = useState<number | null>(null);
  const [pending, setPending] = useState<{ colour: number; cell: number }[]>([]);
  // Proof: one path per colour (cells, from its piece) and the colour being drawn.
  const [paths, setPaths] = useState<Record<number, number[]>>({});
  const [active, setActive] = useState<number | null>(null);
  const stepKey = `${view.round}/${view.phase}/${view.turn}/${view.lastPlaced.join(',')}`;
  const [forStep, setForStep] = useState(stepKey);
  if (forStep !== stepKey) {
    setForStep(stepKey);
    setPending([]);
    setPaths({});
    setActive(null);
  }

  const placing = view.phase === 'place' && view.yourTurn;
  const proving = view.phase === 'prove' && view.yourTurn;
  const onBoard = Array.from({ length: 14 }, (_, k) => view.cells.flatMap((c, i) => (c === k ? [i] : [])));
  const boardColours = onBoard.flatMap((cells, k) => (cells.length > 0 ? [k] : []));

  // --- Placement ---
  const available = (k: number) => (view.left[k] ?? 0) > 0 && !pending.some((p) => p.colour === k);
  const tapPlace = (i: number) => {
    const here = pending.findIndex((p) => p.cell === i);
    if (here >= 0) {
      setPending(pending.filter((_, j) => j !== here));
      return;
    }
    if (view.cells[i] !== -1 || sel === null || !available(sel)) return;
    const next = [...pending, { colour: sel, cell: i }];
    setPending(next.slice(-view.need));
    setSel(null);
  };
  const place = () => {
    if (!placing || pending.length !== view.need) return;
    move({ type: 'place', pieces: pending.map((p) => ({ colour: p.colour, x: p.cell % n, y: Math.floor(p.cell / n) })) });
  };
  const declare = () => view.canDeclare && move({ type: 'declare' });

  // --- Proof ---
  const usedBy = new Map<number, number>();
  for (const [k, p] of Object.entries(paths)) for (const c of p) usedBy.set(c, Number(k));
  const pairOf = (k: number) => (onBoard[k]?.length ?? 0) === 2;
  const complete = (k: number) => {
    const p = paths[k];
    if (!p || p.length < view.minPath) return false;
    const end = p[p.length - 1] ?? -1;
    return pairOf(k) ? view.cells[end] === k && end !== p[0] : view.cells[end] === -1;
  };
  const allDone = boardColours.every(complete);
  // A drag sends several squares before React re-renders: the drawing works on these copies.
  const live = useRef({ paths, active });
  live.current = { paths, active };
  const setLive = (next: Record<number, number[]>, colour: number | null) => {
    live.current = { paths: next, active: colour };
    setPaths(next);
    setActive(colour);
  };
  /** One step of drawing on square i; `drag` only extends or backs up the colour being drawn. */
  const stepProof = (i: number, drag: boolean) => {
    const { paths: now, active: act } = live.current;
    const c = view.cells[i];
    const cur = act === null ? undefined : now[act];
    if (act !== null && cur) {
      const at = cur.indexOf(i);
      if (at >= 0) {
        if (at < cur.length - 1) setLive({ ...now, [act]: cur.slice(0, at + 1) }, act);
        return;
      }
      const head = cur[cur.length - 1] ?? -1;
      const closed = pairOf(act) && cur.length > 1 && view.cells[head] === act;
      const taken = Object.entries(now).some(([k, p]) => Number(k) !== act && p.includes(i));
      if (!closed && adjacent(n, head, i) && !taken && (c === -1 || (c === act && pairOf(act)))) {
        setLive({ ...now, [act]: [...cur, i] }, act);
        return;
      }
    }
    if (drag) return;
    if (isPiece(c) && c !== undefined) {
      const own = now[c];
      // A piece starts its colour's path again, unless that path already ends here.
      if (!own || own[own.length - 1] !== i || own.length === 1) setLive({ ...now, [c]: [i] }, c);
      else setLive(now, c);
      return;
    }
    const owner = Object.entries(now).find(([, p]) => p.includes(i));
    if (owner) {
      const [k, p] = owner;
      setLive({ ...now, [k]: p.slice(0, p.indexOf(i) + 1) }, Number(k));
    }
  };
  const submitProof = (give: boolean) => {
    if (!proving) return;
    move({ type: 'proof', paths: give ? [] : boardColours.map((k) => paths[k] ?? []) });
  };

  // Dragging a path with a finger or the mouse: the square under the pointer.
  const boardRef = useRef<HTMLDivElement>(null);
  const dragging = useRef(false);
  const lastCell = useRef(-1);
  const cellAt = (e: React.PointerEvent) => {
    const r = boardRef.current?.getBoundingClientRect();
    if (!r) return -1;
    // The board has 4 px of padding round the squares.
    const x = Math.floor(((e.clientX - r.left - 4) / (r.width - 8)) * n);
    const y = Math.floor(((e.clientY - r.top - 4) / (r.height - 8)) * n);
    return x >= 0 && y >= 0 && x < n && y < n ? y * n + x : -1;
  };
  const onDown = (e: React.PointerEvent) => {
    if (!proving) return;
    const i = cellAt(e);
    if (i < 0) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    dragging.current = true;
    lastCell.current = i;
    stepProof(i, false);
  };
  const onMove = (e: React.PointerEvent) => {
    if (!dragging.current) return;
    const i = cellAt(e);
    if (i < 0 || i === lastCell.current) return;
    // A fast drag may skip squares: walk there one square at a time.
    let at = lastCell.current;
    while (at !== i) {
      const dx = (i % n) - (at % n);
      const dy = Math.floor(i / n) - Math.floor(at / n);
      at += Math.abs(dx) >= Math.abs(dy) ? Math.sign(dx) : Math.sign(dy) * n;
      stepProof(at, true);
    }
    lastCell.current = i;
  };
  const onUp = () => {
    dragging.current = false;
  };

  useKeys((key) => {
    const k = LETTERS.indexOf(key.toUpperCase());
    if (placing && key.length === 1 && k >= 0) setSel(available(k) ? k : sel);
    else if (placing && key === 'Enter') place();
    else if (view.canDeclare && (key === 'x' || key === 'X')) declare();
    else if (proving && key === 'Backspace' && active !== null) {
      const p = paths[active] ?? [];
      if (p.length > 1) setPaths({ ...paths, [active]: p.slice(0, -1) });
    } else if (proving && key === 'Enter' && allDone) submitProof(false);
    else if (view.phase === 'order' && view.yourTurn && (key === '1' || key === '2')) move({ type: 'order', first: key === '1' });
    else return false;
    return true;
  });

  // Lines on the board: your proof while drawing, the settled proof after the round.
  const shown: [number[][], number[]] = proving
    ? [boardColours.map((k) => paths[k] ?? []), boardColours]
    : view.proof
      ? [view.proof, view.proof.map((p) => [p[0], p[p.length - 1]].map((c) => view.cells[c ?? 0] ?? -1).find(isPiece) ?? 0)]
      : [[], []];
  const pendingAt = new Map(pending.map((p) => [p.cell, p.colour]));
  const last = new Set(view.lastPlaced);
  const status = (() => {
    if (view.over) return t('Game over.');
    if (view.phase === 'result') return '';
    if (!view.yourTurn) {
      if (view.phase === 'prove') return t('You called it impossible. {name} is drawing the proof…', { name: themName });
      if (view.phase === 'order') return t('{name} chooses who goes first…', { name: themName });
      return t('{name} is thinking…', { name: themName });
    }
    if (view.phase === 'order') return t('You lost the round: choose who goes first.');
    if (view.phase === 'prove') return t('{name} called it impossible: draw a path for every colour.', { name: themName });
    return view.need === 1
      ? t('Place 1 piece: pick a colour, then tap an empty square.')
      : t('Place 2 pieces of different colours: pick a colour, then tap a square.');
  })();

  const step = `${t('Round {n} of {total}', { n: view.round, total: view.rounds })} · ${t('first to {n}', { n: view.toWin })}`;

  return (
    <Play
      top={
        <>
          <GameTop title="Color Link" step={step} score={me?.score ?? 0} />
          {!view.over && <TimerBar leftMs={view.timeLeftMs} totalMs={view.totalMs} />}
        </>
      }
      stage={
        <div
          ref={boardRef}
          className={`color-link-board${proving ? ' drawing' : ''}`}
          style={{ gridTemplateColumns: `repeat(${n}, 1fr)`, gridTemplateRows: `repeat(${n}, 1fr)` }}
          onPointerDown={onDown}
          onPointerMove={onMove}
          onPointerUp={onUp}
          onPointerCancel={onUp}
        >
          {view.cells.map((c, i) => {
            const p = pendingAt.get(i);
            const k = p ?? (isPiece(c) ? c : undefined);
            const trail = usedBy.get(i);
            const label =
              c === BLACK || c === WHITE
                ? t('Blocked square')
                : k !== undefined
                  ? t('Piece {letter}', { letter: LETTERS[k] ?? '' })
                  : t('Empty square');
            return (
              <button
                // biome-ignore lint/suspicious/noArrayIndexKey: squares are positional
                key={i}
                type="button"
                aria-label={`${label} (${(i % n) + 1}, ${Math.floor(i / n) + 1})`}
                className={[
                  'color-link-sq',
                  c === BLACK ? 'black' : c === WHITE ? 'white' : '',
                  p !== undefined ? 'pending' : '',
                  last.has(i) ? 'last' : '',
                  proving && trail !== undefined && !isPiece(c) ? 'trail' : '',
                ].join(' ')}
                style={
                  proving && trail !== undefined && !isPiece(c)
                    ? { background: `color-mix(in srgb, ${COLORS[trail]} 30%, var(--board))` }
                    : undefined
                }
                disabled={!placing && !proving}
                onClick={placing ? () => tapPlace(i) : undefined}
              >
                {k !== undefined && (
                  <span className={`color-link-piece${active === k && proving ? ' active' : ''}`} style={{ background: COLORS[k] }}>
                    {LETTERS[k]}
                  </span>
                )}
                {(c === BLACK || c === WHITE) && <span className="color-link-block">{c === BLACK ? 'X' : 'Y'}</span>}
              </button>
            );
          })}
          <Lines n={n} paths={shown[0]} colours={shown[1]} />
        </div>
      }
      controls={
        <>
          <div className="color-link-score">
            <span className={view.turn === me?.id ? 'on' : ''}>
              {t('You')} <strong>{me?.score ?? 0}</strong>
            </span>
            <span className={view.turn === them?.id ? 'on' : ''}>
              {themName} <strong>{them?.score ?? 0}</strong>
            </span>
          </div>
          {view.result && (view.phase === 'result' || view.over || view.round === view.result.round + 1) && (
            <p className={`last${view.phase === 'result' ? ' color-link-result' : ''}`}>
              {t('Round {n}:', { n: view.result.round })} {t(REASONS[view.result.reason], { name: nameOf(view.result.who) })}{' '}
              <strong>{t('{name} takes the point.', { name: nameOf(view.result.winner) })}</strong>
            </p>
          )}
          {status && <p className="ask">{status}</p>}

          {placing && (
            <>
              <div className="color-link-palette">
                {LETTERS.split('').map((letter, k) => (
                  <button
                    key={letter}
                    type="button"
                    className={`color-link-colour${sel === k ? ' sel' : ''}`}
                    disabled={!available(k)}
                    aria-label={t('Colour {letter}, {n} left', { letter, n: view.left[k] ?? 0 })}
                    aria-pressed={sel === k}
                    onClick={() => setSel(sel === k ? null : k)}
                  >
                    <span className="color-link-piece" style={{ background: COLORS[k] }}>
                      {letter}
                    </span>
                    <span className="color-link-left">{'•'.repeat(view.left[k] ?? 0)}</span>
                  </button>
                ))}
              </div>
              <div className="row">
                <button type="button" className="btn violet" disabled={!view.canDeclare} onClick={declare}>
                  {t('Impossible')}
                </button>
                <button type="button" className="btn primary" disabled={pending.length !== view.need} onClick={place}>
                  {t('Place ({n}/{need})', { n: pending.length, need: view.need })}
                </button>
              </div>
              <p className="muted small center">
                {t('Every colour must stay joinable by a path of {n} or more squares; paths never share a square.', { n: view.minPath })}
              </p>
              <KeyHint>{t('Keys: A–N pick a colour, Enter places, X calls impossible.')}</KeyHint>
            </>
          )}

          {proving && (
            <>
              <div className="color-link-progress">
                {boardColours.map((k) => (
                  <button
                    key={k}
                    type="button"
                    className={`color-link-colour${active === k ? ' sel' : ''}${complete(k) ? ' done' : ''}`}
                    aria-label={t('Colour {letter}', { letter: LETTERS[k] ?? '' })}
                    onClick={() => {
                      const start = onBoard[k]?.[0];
                      setActive(k);
                      if (!paths[k] && start !== undefined) setPaths({ ...paths, [k]: [start] });
                    }}
                  >
                    <span className="color-link-piece" style={{ background: COLORS[k] }}>
                      {LETTERS[k]}
                    </span>
                    <span className="color-link-left">{complete(k) ? '✓' : (paths[k]?.length ?? 0)}</span>
                  </button>
                ))}
              </div>
              <p className="muted small center">
                {t(
                  'Tap a piece, then drag or tap square by square to its partner. A lone piece needs {n} squares and its partner goes at the end. Tap a square of a path to cut it back there.',
                  { n: view.minPath },
                )}
              </p>
              <div className="row">
                <button type="button" className="btn ghost" onClick={() => submitProof(true)}>
                  {t('Give up')}
                </button>
                <button type="button" className="btn" onClick={() => setPaths({})}>
                  {t('Clear all')}
                </button>
                <button type="button" className="btn primary" disabled={!allDone} onClick={() => submitProof(false)}>
                  {t('Submit proof')}
                </button>
              </div>
              <KeyHint>{t('Drag with the mouse; Backspace takes a square back, Enter submits.')}</KeyHint>
            </>
          )}

          {view.phase === 'order' && view.yourTurn && (
            <>
              <div className="row">
                <button type="button" className="btn primary" onClick={() => move({ type: 'order', first: true })}>
                  {t('I go first')}
                </button>
                <button type="button" className="btn" onClick={() => move({ type: 'order', first: false })}>
                  {t('{name} goes first', { name: themName })}
                </button>
              </div>
              <KeyHint>{t('Keys: 1 you first, 2 the other first.')}</KeyHint>
            </>
          )}
        </>
      }
    />
  );
}
