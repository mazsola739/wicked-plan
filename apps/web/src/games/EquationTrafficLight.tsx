// Equation Traffic Light: hide a true 9-cell equation, find the other's from coloured cells.
// Rules page: docs/games/equation-traffic-light.md

import { useState } from 'react';
import { t } from '../i18n';
import { GameTop, KeyHint, move, nameOf, Play, type ScreenProps, TimerBar, useKeys } from './common';
import './EquationTrafficLight.css';

type Colour = 'green' | 'yellow' | 'red';
type Cells = string[];

interface GuessView {
  turn: number;
  cells: Cells | null;
  colours: Colour[] | null;
}

interface EtlView {
  phase: 'secret' | 'guess' | 'over';
  game: number;
  turn: number;
  turns: number;
  timeLeftMs: number;
  phaseMs: number;
  opponent: string;
  secret: Cells | null;
  theyHaveSecret: boolean;
  pending: Cells | null;
  theyGuessed: boolean;
  mine: GuessView[];
  theirs: GuessView[];
  replay: 'bothSolved' | 'turnLimit' | null;
  winner: string | null;
  theirSecret: Cells | null;
  over: boolean;
}

const LEN = 9;
const CELLS = [0, 1, 2, 3, 4, 5, 6, 7, 8];
const DIGITS = '0123456789';
/** The keypad: symbols as the rules spell them ('-' is minus), plus the cursor keys. */
const PAD = ['1', '2', '3', '4', '5', '+', '6', '7', '8', '9', '0', '-', '×', '÷', '^', '=', 'left', 'right'];
const SHOW: Record<string, string> = { '-': '−', left: '◀', right: '▶' };
const KEYS: Record<string, string> = { '*': '×', x: '×', X: '×', '/': '÷', ':': '÷' };
const MARK: Record<Colour, string> = { green: '✓', yellow: '↔', red: '✕' };
const COLOUR_NAME: Record<Colour, string> = { green: 'green', yellow: 'yellow', red: 'red' };

const show = (s: string) => SHOW[s] ?? s;

// The same check as the rules (crates/rules/src/games/equation_traffic_light.rs, `check`), so the
// builder can say at once whether the line is a true equation, and why not.
const MAX = 2n ** 63n - 1n;
type Check = { ok: true; value: bigint } | { ok: false; why: string };

class Why extends Error {}

function fit(v: bigint): bigint {
  if (v > MAX || v < -MAX - 1n) throw new Why('A number is too big');
  return v;
}

function evalSide(cells: Cells): bigint {
  const nums: bigint[] = [0n];
  const ops: string[] = [];
  for (const c of cells) {
    if (DIGITS.includes(c)) nums[nums.length - 1] = (nums[nums.length - 1] ?? 0n) * 10n + BigInt(c);
    else {
      ops.push(c);
      nums.push(0n);
    }
  }
  const at = (i: number) => nums[i] ?? 0n;
  for (let i = ops.length - 1; i >= 0; i--) {
    if (ops[i] !== '^') continue;
    const [base, exp] = [at(i), at(i + 1)];
    let v: bigint;
    if (base === 0n && exp === 0n) throw new Why('0^0 is not allowed');
    else if (base <= 1n || exp === 0n) v = exp === 0n ? 1n : base;
    else if (exp > 63n) throw new Why('A number is too big');
    else v = fit(base ** exp);
    nums.splice(i, 2, v);
    ops.splice(i, 1);
  }
  for (let i = 0; i < ops.length; ) {
    const op = ops[i];
    if (op !== '×' && op !== '÷') {
      i++;
      continue;
    }
    const [a, b] = [at(i), at(i + 1)];
    let v: bigint;
    if (op === '×') v = fit(a * b);
    else if (b === 0n) throw new Why('Division by zero');
    else if (a % b !== 0n) throw new Why('A step is not a whole number');
    else v = a / b;
    nums.splice(i, 2, v);
    ops.splice(i, 1);
  }
  let v = at(0);
  ops.forEach((op, i) => {
    v = fit(op === '+' ? v + at(i + 1) : v - at(i + 1));
  });
  return v;
}

function checkLine(cells: Cells): Check {
  const digit = (c: string | undefined) => c !== undefined && DIGITS.includes(c);
  if (!digit(cells[0]) || !digit(cells[LEN - 1])) return { ok: false, why: 'A side begins or ends with a sign' };
  for (let i = 1; i < LEN; i++) {
    if (!digit(cells[i]) && !digit(cells[i - 1])) return { ok: false, why: 'Two signs next to each other' };
    if (digit(cells[i]) && cells[i - 1] === '0' && (i === 1 || !digit(cells[i - 2]))) return { ok: false, why: 'A number starts with 0' };
  }
  if (!cells.includes('=')) return { ok: false, why: 'Use at least one =' };
  try {
    let value: bigint | null = null;
    let side: Cells = [];
    for (const c of [...cells, '=']) {
      if (c !== '=') {
        side.push(c);
        continue;
      }
      const v = evalSide(side);
      if (value !== null && v !== value) return { ok: false, why: 'Not true: the sides differ' };
      value = v;
      side = [];
    }
    return { ok: true, value: value ?? 0n };
  } catch (e) {
    if (e instanceof Why) return { ok: false, why: e.message };
    throw e;
  }
}

/** One row of nine cells; with colours each cell also carries a mark and a spoken colour. */
function Row({
  cells,
  colours,
  cursor,
  onCell,
}: {
  cells: (string | null)[];
  colours?: Colour[] | null;
  cursor?: number;
  onCell?: (i: number) => void;
}) {
  return (
    <div className="equation-traffic-light-row">
      {CELLS.map((i) => {
        const c = cells[i] ?? null;
        const colour = colours?.[i];
        const label = c === null ? t('empty') : colour ? `${show(c)}, ${t(COLOUR_NAME[colour])}` : show(c);
        const cls = `equation-traffic-light-cell${colour ? ` ${colour}` : ''}${cursor === i ? ' cursor' : ''}${c === null ? ' empty' : ''}`;
        const inner = (
          <>
            <span className="equation-traffic-light-sym">{c === null ? '' : show(c)}</span>
            {colour && (
              <span className="equation-traffic-light-mark" aria-hidden="true">
                {MARK[colour]}
              </span>
            )}
          </>
        );
        return onCell ? (
          <button
            key={i}
            type="button"
            className={cls}
            aria-label={t('Cell {n}: {what}', { n: i + 1, what: label })}
            onClick={() => onCell(i)}
          >
            {inner}
          </button>
        ) : (
          <span key={i} className={cls} role="img" aria-label={label}>
            {inner}
          </span>
        );
      })}
    </div>
  );
}

function Board({ title, list, empty }: { title: string; list: GuessView[]; empty: string }) {
  return (
    <div className="equation-traffic-light-board">
      <div className="label">{title}</div>
      {list.length === 0 && <p className="muted small">{empty}</p>}
      <ol className="equation-traffic-light-guesses">
        {list.map((g) => (
          <li key={g.turn}>
            <span className="equation-traffic-light-n">{g.turn}</span>
            {g.cells ? <Row cells={g.cells} colours={g.colours} /> : <span className="muted small">{t('No guess in time')}</span>}
          </li>
        ))}
      </ol>
    </div>
  );
}

export default function EquationTrafficLight({ view: raw }: ScreenProps) {
  const view = raw as EtlView;
  const them = nameOf(view.opponent);
  const [entry, setEntry] = useState<(string | null)[]>(() => Array(LEN).fill(null));
  const [cursor, setCursor] = useState(0);
  const stepKey = `${view.game}/${view.phase}/${view.turn}`;
  const [forStep, setForStep] = useState(stepKey);
  if (forStep !== stepKey) {
    setForStep(stepKey);
    setEntry(Array(LEN).fill(null));
    setCursor(0);
  }
  const building = view.phase === 'secret' && !view.secret;
  const guessing = view.phase === 'guess' && !view.pending;
  const editing = building || guessing;
  const full = entry.every((c) => c !== null);
  const cells = entry.map((c) => c ?? '');
  const checked = building && full ? checkLine(cells) : null;
  const ready = building ? checked?.ok === true : guessing && full;

  const put = (s: string) => {
    if (!editing) return;
    if (s === 'left') setCursor((c) => Math.max(0, c - 1));
    else if (s === 'right') setCursor((c) => Math.min(LEN - 1, c + 1));
    else {
      setEntry((e) => e.map((c, i) => (i === cursor ? s : c)));
      setCursor((c) => Math.min(LEN - 1, c + 1));
    }
  };
  const erase = () => {
    if (!editing) return;
    const at = entry[cursor] === null && cursor > 0 ? cursor - 1 : cursor;
    setEntry((e) => e.map((c, i) => (i === at ? null : c)));
    setCursor(at);
  };
  const clear = () => {
    setEntry(Array(LEN).fill(null));
    setCursor(0);
  };
  /** Fills every cell a guess has already turned green. */
  const keepGreens = () => setEntry((e) => e.map((c, i) => view.mine.find((g) => g.colours?.[i] === 'green')?.cells?.[i] ?? c));
  const greens = view.mine.some((g) => g.colours?.includes('green'));
  const submit = () => ready && move({ type: building ? 'secret' : 'guess', cells });

  useKeys((key) => {
    const s = KEYS[key] ?? key;
    if (DIGITS.includes(s) || '+-×÷=^'.includes(s)) put(s);
    else if (key === 'ArrowLeft') put('left');
    else if (key === 'ArrowRight') put('right');
    else if (key === 'Backspace' || key === 'Delete') erase();
    else if (key === 'Enter') submit();
    else return false;
    return true;
  });

  const step =
    view.phase === 'secret'
      ? t('Build your equation')
      : view.phase === 'guess'
        ? t('Turn {n} of {total}', { n: view.turn, total: view.turns })
        : t('Game over');
  const won = view.winner === 'you';

  return (
    <Play
      top={
        <>
          <GameTop
            title="Equation Traffic Light"
            step={view.game > 1 ? `${t('Rematch {n}', { n: view.game - 1 })} · ${step}` : step}
            score={won ? 1 : 0}
          />
          {!view.over && <TimerBar leftMs={view.timeLeftMs} totalMs={view.phaseMs} />}
        </>
      }
      stage={
        <div className="equation-traffic-light-stage">
          {view.replay && view.phase === 'secret' && (
            <p className="last">
              {view.replay === 'bothSolved'
                ? t('Both found the equation on the same turn: a new game with new equations.')
                : t('Nobody found the equation in {n} turns: a new game with new equations.', { n: view.turns })}
            </p>
          )}
          {view.over && (
            <p className={`last ${won ? 'ok' : 'bad'}`}>
              {won ? t('You found the equation first: you win!') : t('{name} found your equation first.', { name: them })}
            </p>
          )}
          {view.theirSecret && (
            <div className="equation-traffic-light-board">
              <div className="label">{t("{name}'s equation", { name: them })}</div>
              <Row cells={view.theirSecret} />
            </div>
          )}
          {view.phase !== 'secret' && (
            <Board title={t("Your guesses at {name}'s equation", { name: them })} list={view.mine} empty={t('No guesses yet.')} />
          )}
          {view.secret && (
            <div className="equation-traffic-light-board">
              <div className="label">{t('Your equation')}</div>
              <Row cells={view.secret} />
            </div>
          )}
          {view.phase !== 'secret' && (
            <Board title={t("{name}'s guesses at yours", { name: them })} list={view.theirs} empty={t('No guesses yet.')} />
          )}
          <p className="muted small center equation-traffic-light-legend">
            <span className="equation-traffic-light-cell green small">{MARK.green}</span> {t('right place')}{' '}
            <span className="equation-traffic-light-cell yellow small">{MARK.yellow}</span> {t('elsewhere')}{' '}
            <span className="equation-traffic-light-cell red small">{MARK.red}</span> {t('not in it (or too many)')}
          </p>
        </div>
      }
      controls={
        view.over ? null : !editing ? (
          <p className="ask">
            {view.phase === 'secret'
              ? t('Equation handed in. Waiting for {name}…', { name: them })
              : t('Guess entered. Waiting for {name}…', { name: them })}
          </p>
        ) : (
          <>
            <div className="label">
              {building ? t('Your secret equation') : t('Your guess')}{' '}
              {(building ? view.theyHaveSecret : view.theyGuessed) && (
                <span className="muted">· {t('{name} is ready', { name: them })}</span>
              )}
            </div>
            <Row cells={entry} cursor={cursor} onCell={setCursor} />
            {building && (
              <p className={`equation-traffic-light-check ${checked ? (checked.ok ? 'ok' : 'bad') : 'muted'}`} aria-live="polite">
                {!checked
                  ? t('Fill all 9 cells with a true equation.')
                  : checked.ok
                    ? `✓ ${t('True: every side is {v}', { v: String(checked.value) })}`
                    : `✕ ${t(checked.why)}`}
              </p>
            )}
            <div className="equation-traffic-light-pad">
              {PAD.map((s) => (
                <button
                  key={s}
                  type="button"
                  className="key"
                  aria-label={s === 'left' ? t('Previous cell') : s === 'right' ? t('Next cell') : show(s)}
                  onClick={() => put(s)}
                >
                  {show(s)}
                </button>
              ))}
            </div>
            <div className="row">
              <button type="button" className="btn ghost" aria-label={t('Erase')} onClick={erase}>
                ⌫
              </button>
              {guessing && greens ? (
                <button type="button" className="btn ghost" onClick={keepGreens}>
                  {t('Keep greens')}
                </button>
              ) : (
                <button type="button" className="btn ghost" onClick={clear}>
                  {t('Clear')}
                </button>
              )}
            </div>
            <button type="button" className="btn primary" disabled={!ready} onClick={submit}>
              {building ? t('Hand in') : t('Guess')}
            </button>
            <KeyHint>{t('Keys: type digits and + - * / = ^, ← → move, Backspace erases, Enter sends.')}</KeyHint>
          </>
        )
      }
    />
  );
}
