// Hit, Stay: bet, hit or stay, and get closest to the die's limit without going over. Rules: docs/games/hit-stay.md

import { useState } from 'react';
import { t } from '../i18n';
import { GameTop, KeyHint, move, nameOf, Play, type ScreenProps, useKeys } from './common';
import './HitStay.css';

type Phase = 'show' | 'bet1' | 'hit' | 'bet2' | 'over';
type Action = 'ante' | 'check' | 'call' | 'raise' | 'fold' | 'hit' | 'stay';

interface RoundLog {
  round: number;
  limit: number;
  pot: number;
  winners: string[];
  shown: { id: string; cards: number[]; total: number; over: boolean }[];
  out: string[];
}

interface HsView {
  phase: Phase;
  round: number;
  rounds: number;
  limit: number;
  ante: number;
  pot: number;
  toCall: number;
  maxRaise: number;
  myTurn: boolean;
  cards: number[];
  myShown: number | null;
  myTotal: number;
  deckLeft: number;
  seats: {
    id: string;
    chips: number;
    bet: number;
    inHand: boolean;
    out: boolean;
    last: Action | null;
    first: boolean;
    toAct: boolean;
    shown: number | null;
    hits: number[];
    openSum: number;
    hidden: number;
    stayed: boolean;
  }[];
  last: RoundLog | null;
}

const ACTIONS: Record<Action, string> = {
  ante: 'ante',
  check: 'check',
  call: 'call',
  raise: 'raise',
  fold: 'fold',
  hit: 'hit',
  stay: 'stay',
};

function Card({ value, small, mark }: { value: number | null; small?: boolean; mark?: boolean }) {
  if (value === null) return <span className={`hs-card back${small ? ' small' : ''}`} />;
  return <span className={`hs-card${value < 0 ? ' neg' : ''}${small ? ' small' : ''}${mark ? ' mark' : ''}`}>{value}</span>;
}

export default function HitStay({ view }: ScreenProps) {
  const v = view as HsView;
  const me = v.seats.find((s) => s.id === 'you');
  const betting = v.phase === 'bet1' || v.phase === 'bet2';
  const canShow = v.phase === 'show' && v.myTurn;
  const myBet = betting && v.myTurn;
  const myHit = v.phase === 'hit' && v.myTurn;
  const [amount, setAmount] = useState(1);
  const raise = Math.max(1, Math.min(amount, v.maxRaise));
  const doRaise = () => myBet && v.maxRaise >= 1 && move({ type: 'raise', amount: raise });
  useKeys((k) => {
    const key = k.toLowerCase();
    if (canShow && /^[1-3]$/.test(k)) move({ type: 'show', card: Number(k) - 1 });
    else if (myBet && key === 'c') move({ type: 'call' });
    else if (myBet && key === 'f') move({ type: 'fold' });
    else if (myBet && key === 'r') doRaise();
    else if (myBet && (k === '+' || k === '=' || k === 'ArrowUp')) setAmount(Math.min(v.maxRaise, raise + 1));
    else if (myBet && (k === '-' || k === 'ArrowDown')) setAmount(Math.max(1, raise - 1));
    else if (myHit && key === 'h') move({ type: 'hit' });
    else if (myHit && key === 's') move({ type: 'stay' });
    else return false;
    return true;
  });

  const actor = v.seats.find((s) => s.toAct);
  let ask = '';
  if (v.phase === 'over') ask = t('Game over.');
  else if (!me || me.out) ask = t('You are out. The bots play on…');
  else if (!me.inHand) ask = t('You folded. Waiting for the round to end…');
  else if (v.phase === 'show') ask = canShow ? t('Show one of your three cards.') : t('Waiting for the others to show a card…');
  else if (v.myTurn && betting) ask = v.toCall > 0 ? t('{n} to call.', { n: v.toCall }) : t('Your bet: check or raise.');
  else if (myHit) ask = t('Hit or stay? Your total is {n}.', { n: v.myTotal });
  else ask = t('{name} is thinking…', { name: actor ? nameOf(actor.id) : '' });

  const step = { show: 'Show a card', bet1: 'First bets', hit: 'Hit or stay', bet2: 'Second bets', over: 'Game over' }[v.phase];
  const last = v.last;
  const over = v.myTotal > v.limit;
  return (
    <Play
      top={
        <GameTop
          title="Hit, Stay"
          step={`${t('Round {n} of {total}', { n: v.round, total: v.rounds })} · ${t(step)}`}
          score={me?.chips ?? 0}
        />
      }
      stage={
        <div className="card">
          <div className="hs-table">
            <div className="hs-limit">
              <span className="label">{t('Limit')}</span>
              <strong>{v.limit}</strong>
            </div>
            <div className="muted small center">
              {t('Pot')} <strong className="score">{v.pot}</strong> · {t('ante {n}', { n: v.ante })} ·{' '}
              {t('{n} cards in the deck', { n: v.deckLeft })}
            </div>
          </div>
          <ul className="list hs-seats">
            {v.seats.map((s) => (
              <li key={s.id} className={s.toAct ? 'hs-turn' : s.out ? 'hs-gone' : s.inHand ? '' : 'hs-folded'}>
                <span className="hs-who">
                  <span>
                    {nameOf(s.id)}
                    {s.first && <span className="hs-first">1</span>}{' '}
                    <span className="muted small">
                      {s.out ? t('out') : s.last ? t(ACTIONS[s.last]) : ''}
                      {s.bet > 0 && ` · ${t('bet {n}', { n: s.bet })}`}
                    </span>
                  </span>
                  {s.inHand && s.id !== 'you' && (
                    <span className="hs-row">
                      {Array.from({ length: s.hidden }, (_, k) => (
                        // biome-ignore lint/suspicious/noArrayIndexKey: identical face-down cards
                        <Card key={`h${k}`} value={null} small />
                      ))}
                      {s.shown !== null && <Card value={s.shown} small />}
                      {s.hits.map((c, k) => (
                        // biome-ignore lint/suspicious/noArrayIndexKey: hits in order
                        <Card key={`x${k}`} value={c} small />
                      ))}
                      {s.shown !== null && <span className="muted small">{t('shows {n}', { n: s.openSum })}</span>}
                    </span>
                  )}
                </span>
                <span className="score">{s.chips}</span>
              </li>
            ))}
          </ul>
          {last && (
            <div className="hs-last">
              <div className="label">{t('Round {n}: limit {limit}, pot {pot}', { n: last.round, limit: last.limit, pot: last.pot })}</div>
              <ul className="list">
                {last.shown.length === 0 && (
                  <li className="muted small">
                    {t('Everyone else folded: {name} takes the pot.', { name: nameOf(last.winners[0] ?? '') })}
                  </li>
                )}
                {last.shown.map((h) => (
                  <li key={h.id} className={last.winners.includes(h.id) ? 'hs-win' : ''}>
                    <span>
                      {nameOf(h.id)}{' '}
                      <span className={h.over ? 'hs-bust' : 'muted small'}>{h.over ? t('{n}, over', { n: h.total }) : h.total}</span>
                    </span>
                    <span className="hs-row">
                      {h.cards.map((c, k) => (
                        // biome-ignore lint/suspicious/noArrayIndexKey: a shown hand in order
                        <Card key={k} value={c} small />
                      ))}
                    </span>
                  </li>
                ))}
                {last.out.length > 0 && <li className="muted small">{t('Out: {names}', { names: last.out.map(nameOf).join(', ') })}</li>}
              </ul>
            </div>
          )}
        </div>
      }
      controls={
        <>
          {me?.inHand && v.cards.length > 0 && (
            <div className="hs-mine">
              <div className="hs-row">
                {v.cards.map((c, k) =>
                  canShow && k < 3 ? (
                    <button
                      // biome-ignore lint/suspicious/noArrayIndexKey: your cards in order
                      key={k}
                      type="button"
                      className="hs-pick"
                      onClick={() => move({ type: 'show', card: k })}
                      aria-label={t('Show {n}', { n: c })}
                    >
                      <Card value={c} />
                    </button>
                  ) : (
                    // biome-ignore lint/suspicious/noArrayIndexKey: your cards in order
                    <Card key={k} value={c} mark={k === v.myShown || k >= 3} />
                  ),
                )}
              </div>
              <span className={`label${over ? ' hs-bust' : ''}`}>{t('Your total: {n} of {limit}', { n: v.myTotal, limit: v.limit })}</span>
            </div>
          )}
          <p className="ask">{ask}</p>
          {betting && me?.inHand && (
            <>
              <div className="row">
                <button
                  type="button"
                  className="btn"
                  disabled={!myBet || v.maxRaise < 1 || raise <= 1}
                  onClick={() => setAmount(raise - 1)}
                >
                  −
                </button>
                <button type="button" className="btn primary" disabled={!myBet || v.maxRaise < 1} onClick={doRaise}>
                  {t('Raise +{n}', { n: raise })}
                </button>
                <button
                  type="button"
                  className="btn"
                  disabled={!myBet || v.maxRaise < 1 || raise >= v.maxRaise}
                  onClick={() => setAmount(raise + 1)}
                >
                  +
                </button>
              </div>
              <div className="row">
                <button type="button" className="btn" disabled={!myBet} onClick={() => move({ type: 'fold' })}>
                  {t('Fold')}
                </button>
                <button type="button" className="btn" disabled={!myBet} onClick={() => move({ type: 'call' })}>
                  {v.toCall > 0 ? t('Call {n}', { n: v.toCall }) : t('Check')}
                </button>
              </div>
            </>
          )}
          {v.phase === 'hit' && me?.inHand && !me.stayed && (
            <div className="row">
              <button type="button" className="btn" disabled={!myHit} onClick={() => move({ type: 'stay' })}>
                {t('Stay')}
              </button>
              <button type="button" className="btn primary" disabled={!myHit} onClick={() => move({ type: 'hit' })}>
                {t('Hit')}
              </button>
            </div>
          )}
          <KeyHint>{t('1–3 show a card · C check/call · R raise · + / − amount · F fold · H hit · S stay.')}</KeyHint>
        </>
      }
    />
  );
}
