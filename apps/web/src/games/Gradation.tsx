// Gradation: duels with 7 shaded containers of secret ascending cubes. Rules: docs/games/gradation.md

import { useState } from 'react';
import { t } from '../i18n';
import { GameTop, KeyHint, move, nameOf, Play, type ScreenProps, TimerBar, useKeys } from './common';
import './Gradation.css';

type Phase = 'fill' | 'lead' | 'answer' | 'over';
type Shade = 'dark' | 'mid' | 'light' | 'white';

interface RoundView {
  leader: string;
  leadShade: Shade;
  leadValue: number;
  answerer: string;
  answerShade: Shade;
  answerValue: number;
  winner: string | null;
}

interface GrView {
  phase: Phase;
  duel: number;
  maxDuels: number;
  round: number;
  roundsPerDuel: number;
  me: string;
  playing: boolean;
  lineup: { shade: Shade; value: number; used: boolean }[];
  duellists: { id: string; score: number; filled: boolean; left: number[] }[];
  leader: string;
  pending: Shade | null;
  pendingSlot: number | null;
  turn: string[];
  rounds: RoundView[];
  lastRounds: RoundView[];
  duels: { a: string; b: string; scoreA: number; scoreB: number; winner: string | null }[];
  seats: { id: string; points: number; duelWins: number; streak: number }[];
  timeLeftMs: number;
  fillMs: number;
  maxSum: number;
  over: boolean;
  winner: string | null;
}

const SHADES: Shade[] = ['dark', 'mid', 'light', 'white'];
/** The shade of each container, left to right. */
const ROW: Shade[] = ['dark', 'mid', 'light', 'white', 'light', 'mid', 'dark'];
const shadeName = (s: Shade) => t(s);

/** One container: its shade as the fill, its number (or "?") inside, the shade named for screen readers. */
function Box({ shade, value, label }: { shade: Shade; value?: number | string | null; label?: string }) {
  return (
    <span
      className={`gradation-box gradation-${shade}`}
      role="img"
      aria-label={label ?? (value == null ? shadeName(shade) : t('{shade}: {n}', { shade: shadeName(shade), n: value }))}
      title={shadeName(shade)}
    >
      {value ?? ''}
    </span>
  );
}

function RoundsList({ rounds }: { rounds: RoundView[] }) {
  return (
    <ol className="gradation-rounds">
      {rounds.map((r, i) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: rounds in order
        <li key={i}>
          <span className="muted small">{i + 1}.</span>
          <span className={r.winner === r.leader ? 'gradation-won' : ''}>
            {nameOf(r.leader)} <Box shade={r.leadShade} value={r.leadValue} />
          </span>
          <span className="muted small">{t('vs')}</span>
          <span className={r.winner === r.answerer ? 'gradation-won' : ''}>
            <Box shade={r.answerShade} value={r.answerValue} /> {nameOf(r.answerer)}
          </span>
        </li>
      ))}
    </ol>
  );
}

/** The cubes picked so far, a rule check, and the supply of two cubes per number. */
function FillPanel({ maxSum, duel }: { maxSum: number; duel: number }) {
  const [cubes, setCubes] = useState<number[]>([]);
  const [forDuel, setForDuel] = useState(duel);
  if (forDuel !== duel) {
    setForDuel(duel);
    setCubes([]);
  }
  const sorted = [...cubes].sort((a, b) => a - b);
  const sum = cubes.reduce((a, b) => a + b, 0);
  const left = (n: number) => 2 - cubes.filter((c) => c === n).length;
  const full = cubes.length === 7;
  const ok = full && sum <= maxSum;
  const add = (n: number) => {
    if (!full && left(n) > 0) setCubes((c) => [...c, n]);
  };
  const removeAt = (i: number) => {
    const n = sorted[i];
    setCubes((c) => {
      const k = c.lastIndexOf(n ?? -1);
      return k < 0 ? c : [...c.slice(0, k), ...c.slice(k + 1)];
    });
  };
  const confirm = () => {
    if (ok) move({ type: 'fill', cubes: sorted });
  };
  useKeys((key) => {
    if (/^[0-9]$/.test(key)) add(Number(key));
    else if (key === 'Backspace') setCubes((c) => c.slice(0, -1));
    else if (key === 'Enter') confirm();
    else return false;
    return true;
  });
  const check = !full
    ? t('{n} more cubes', { n: 7 - cubes.length })
    : sum > maxSum
      ? t('Sum above {max}: take a cube out', { max: maxSum })
      : t('Ready to set');
  return (
    <div className="gradation-fill">
      <div className="gradation-row">
        {ROW.map((shade, i) => {
          const v = sorted[i];
          return (
            <button
              // biome-ignore lint/suspicious/noArrayIndexKey: fixed containers
              key={i}
              type="button"
              className={`gradation-box gradation-slot gradation-${shade}`}
              disabled={v === undefined}
              onClick={() => removeAt(i)}
              aria-label={v === undefined ? shadeName(shade) : t('{shade}: {n}, tap to take out', { shade: shadeName(shade), n: v })}
              title={shadeName(shade)}
            >
              {v ?? ''}
            </button>
          );
        })}
      </div>
      <p className={`gradation-check small center${full && sum > maxSum ? ' bad' : ok ? ' ok' : ''}`}>
        {t('Sum {sum} / {max}', { sum, max: maxSum })} · {check}
      </p>
      <div className="gradation-supply">
        {Array.from({ length: 10 }, (_, n) => (
          <button
            // biome-ignore lint/suspicious/noArrayIndexKey: the numbers 0-9
            key={n}
            type="button"
            className="key gradation-cube"
            disabled={full || left(n) === 0}
            onClick={() => add(n)}
            aria-label={t('Cube {n}, {left} left', { n, left: left(n) })}
          >
            {n}
            <span className="gradation-left">{'•'.repeat(left(n))}</span>
          </button>
        ))}
      </div>
      <div className="row">
        <button type="button" className="btn ghost" disabled={cubes.length === 0} onClick={() => setCubes([])}>
          {t('Clear')}
        </button>
        <button type="button" className="btn primary" disabled={!ok} onClick={confirm}>
          {t('Set line-up')}
        </button>
      </div>
      <KeyHint>{t('Type 0–9 to add a cube, Backspace takes the last out, Enter sets.')}</KeyHint>
    </div>
  );
}

function status(v: GrView, myTurn: boolean): string {
  if (v.over) {
    if (v.winner === v.me) return t('You won two duels in a row!');
    if (v.winner) return t('{name} won two duels in a row.', { name: nameOf(v.winner) });
    return t('No one won two in a row: the most round points win.');
  }
  const [a, b] = v.duellists;
  if (!v.playing) {
    return t('You sit out: {a} duels {b}.', { a: nameOf(a?.id ?? ''), b: nameOf(b?.id ?? '') });
  }
  const opp = v.duellists.find((d) => d.id !== v.me)?.id ?? '';
  switch (v.phase) {
    case 'fill':
      return myTurn
        ? t('Fill your 7 containers: small to large, sum at most {max}.', { max: v.maxSum })
        : t('Waiting for {name} to fill…', { name: nameOf(opp) });
    case 'lead':
      return myTurn ? t('Your lead: tap a container to put forward.') : t('{name} is choosing a container…', { name: nameOf(opp) });
    case 'answer':
      return myTurn
        ? t('{name} put forward a {shade} container. Tap yours to answer.', {
            name: nameOf(opp),
            shade: shadeName(v.pending ?? 'white'),
          })
        : t('Waiting for {name} to answer…', { name: nameOf(opp) });
    default:
      return '';
  }
}

export default function Gradation({ view }: ScreenProps) {
  const v = view as GrView;
  const myTurn = v.turn.includes(v.me);
  const filling = v.phase === 'fill' && v.playing && myTurn;
  const canPick = myTurn && (v.phase === 'lead' || v.phase === 'answer');
  const pick = (i: number) => {
    const slot = v.lineup[i];
    if (!canPick || !slot || slot.used) return;
    move({ type: v.phase === 'lead' ? 'lead' : 'answer', container: i });
  };
  useKeys((key) => {
    if (!canPick || !/^[1-7]$/.test(key)) return false;
    pick(Number(key) - 1);
    return true;
  });
  const me = v.seats.find((s) => s.id === v.me);
  const step = v.over
    ? t('Game over')
    : v.phase === 'fill'
      ? t('Duel {d} · filling', { d: v.duel })
      : t('Duel {d} · round {n} of {total}', { d: v.duel, n: v.round, total: v.roundsPerDuel });
  const [a, b] = v.duellists;
  const shown = v.rounds.length > 0 || v.phase !== 'fill' ? v.rounds : v.lastRounds;
  return (
    <Play
      top={
        <>
          <GameTop title="Gradation" step={step} score={me?.duelWins ?? 0} />
          {filling && <TimerBar leftMs={v.timeLeftMs} totalMs={v.fillMs} />}
        </>
      }
      stage={
        <div className="card">
          {a && b && !v.over && (
            <div className="gradation-duel">
              {[a, b].map((d) => (
                <div key={d.id} className="gradation-side">
                  <div className="gradation-name">
                    {nameOf(d.id)}
                    {v.phase !== 'fill' && d.id === v.leader && <span className="muted small"> · {t('leads')}</span>}
                    {v.phase === 'fill' && <span className="muted small"> · {d.filled ? t('set') : t('filling')}</span>}
                    <span className="score big">{d.score}</span>
                  </div>
                  <div
                    className="gradation-left-row"
                    role="img"
                    aria-label={t('Containers left: {dark} dark, {mid} mid, {light} light, {white} white', {
                      dark: d.left[0] ?? 0,
                      mid: d.left[1] ?? 0,
                      light: d.left[2] ?? 0,
                      white: d.left[3] ?? 0,
                    })}
                  >
                    {SHADES.flatMap((s, k) =>
                      Array.from({ length: d.left[k] ?? 0 }, (_, j) => (
                        // biome-ignore lint/suspicious/noArrayIndexKey: identical containers
                        <span key={`${s}${j}`} className={`gradation-mini gradation-${s}`} />
                      )),
                    )}
                  </div>
                </div>
              ))}
            </div>
          )}
          {v.pending && !v.over && (
            <div className="gradation-pending">
              <span>{t('{name} puts forward', { name: nameOf(v.leader) })}</span>
              <Box shade={v.pending} value={v.pendingSlot === null ? '?' : v.lineup[v.pendingSlot]?.value} />
            </div>
          )}
          {shown.length > 0 && (
            <>
              <div className="label">{shown === v.rounds ? t('This duel') : t('Last duel')}</div>
              <RoundsList rounds={shown} />
            </>
          )}
          <ul className="list">
            {v.seats.map((s) => (
              <li key={s.id}>
                <span>
                  {nameOf(s.id)}
                  {s.streak > 0 && <span className="muted small"> · {t('{n} in a row', { n: s.streak })}</span>}
                </span>
                <span className="small">
                  {t('{w} duels won', { w: s.duelWins })} · {t('{p} points', { p: s.points })}
                </span>
              </li>
            ))}
          </ul>
          {v.duels.length > 0 && (
            <ol className="gradation-duels muted small">
              {v.duels.map((d, i) => (
                // biome-ignore lint/suspicious/noArrayIndexKey: duels in order
                <li key={i}>
                  {t('Duel {n}: {a} {sa}:{sb} {b}', { n: i + 1, a: nameOf(d.a), b: nameOf(d.b), sa: d.scoreA, sb: d.scoreB })}
                  {d.winner === null && ` · ${t('tied, played again')}`}
                </li>
              ))}
            </ol>
          )}
        </div>
      }
      controls={
        <>
          <p className="ask">{status(v, myTurn)}</p>
          {filling && <FillPanel maxSum={v.maxSum} duel={v.duel} />}
          {v.playing && v.lineup.length > 0 && (
            <>
              <div className="label center">{t('Your containers')}</div>
              <div className="gradation-row">
                {v.lineup.map((c, i) => (
                  <button
                    // biome-ignore lint/suspicious/noArrayIndexKey: fixed containers
                    key={i}
                    type="button"
                    className={`gradation-box gradation-slot gradation-${c.shade}${c.used ? ' used' : ''}${v.pendingSlot === i ? ' sel' : ''}`}
                    disabled={!canPick || c.used}
                    onClick={() => pick(i)}
                    aria-label={`${t('{shade}: {n}', { shade: shadeName(c.shade), n: c.value })}${c.used ? `, ${t('used')}` : ''}`}
                    title={shadeName(c.shade)}
                  >
                    {c.value}
                  </button>
                ))}
              </div>
              <KeyHint>{t('Keys 1–7 pick a container from the left.')}</KeyHint>
            </>
          )}
        </>
      }
    />
  );
}
