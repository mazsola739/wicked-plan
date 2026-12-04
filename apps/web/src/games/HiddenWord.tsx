// Hidden Word: hint at your secret noun, guess the others'. Rules page: docs/games/hidden-word.md

import { useState } from 'react';
import { t, useLang } from '../i18n';
import { Search } from '../Search';
import { GameTop, KeyHint, move, nameOf, Play, type ScreenProps, TimerBar, useKeys } from './common';
import './HiddenWord.css';

interface HintView {
  word: string;
  /** Tenths of a percent. */
  score: number;
  phase: number;
  best: boolean;
}

interface SeatView {
  id: string;
  points: number;
  pieces: number;
  done: boolean;
  guess: string | null;
  extra: string | null;
  correct: boolean | null;
}

interface HwView {
  phase: 'pick' | 'hint' | 'guess' | 'reveal' | 'over';
  round: number;
  rounds: number;
  turn: number;
  turns: number;
  questioner: string;
  youAsk: boolean;
  hand: { word: string; used: boolean }[];
  word: string | null;
  hintPhase: number;
  phases: number;
  hintsLeft: number;
  hints: HintView[];
  wrong: string[];
  found: boolean;
  turnOver: boolean;
  timeLeftMs: number;
  totalMs: number;
  seats: SeatView[];
  pieces: number;
  myGuess: string | null;
  myExtra: string | null;
  done: boolean;
  score: number;
  words: string[];
}

/** A hint at or above this (tenths of a percent) ends the hint phase. */
const CLOSE = 950;

const pct = (score: number) => `${(score / 10).toFixed(1)}%`;
/** Lower case without accents, so "fenyo" finds "fenyőfa". */
const fold = (s: string) => s.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();

/** The word list: a filter box and a scrollable list (the words stay English in both languages); tap a word to choose it. */
function WordList({
  words,
  chosen,
  onChoose,
  blocked,
}: {
  words: string[];
  chosen: string | null;
  onChoose: (w: string) => void;
  blocked: (w: string) => boolean;
}) {
  const lang = useLang();
  const [query, setQuery] = useState('');
  const q = fold(query.trim());
  const shown = words
    .map((w) => ({ w, name: t(w) }))
    .filter((x) => fold(x.name).includes(q))
    .sort((a, b) => a.name.localeCompare(b.name, lang));
  return (
    <div className="hidden-word-picker">
      <Search value={query} onChange={setQuery} label="Filter words" />
      <ul className="hidden-word-words">
        {shown.map(({ w, name }) => (
          <li key={w}>
            <button
              type="button"
              className={`hidden-word-word${w === chosen ? ' on' : ''}`}
              disabled={blocked(w)}
              onClick={() => onChoose(w)}
            >
              {name}
            </button>
          </li>
        ))}
        {shown.length === 0 && <li className="muted small">{t('No word matches.')}</li>}
      </ul>
    </div>
  );
}

export default function HiddenWord({ view }: ScreenProps) {
  const v = view as HwView;
  const [chosen, setChosen] = useState<string | null>(null);
  const asker = nameOf(v.questioner);
  const given = new Set(v.hints.map((h) => h.word));
  const hinting = v.phase === 'hint' && v.youAsk;
  const guessing = v.phase === 'guess' && !v.youAsk && !v.done;
  const illegalHint = (w: string) => given.has(w) || (v.word !== null && (w.includes(v.word) || v.word.includes(w)));
  const send = (type: 'hint' | 'guess' | 'extra') => {
    if (!chosen || (type === 'hint' && illegalHint(chosen))) return;
    move({ type, word: chosen });
    setChosen(null);
  };
  const canExtra = guessing && v.pieces > 0 && v.myExtra === null;

  useKeys((key) => {
    if (key !== 'Enter' || !chosen) return false;
    if (hinting) send('hint');
    else if (guessing) send('guess');
    else return false;
    return true;
  });

  let status: string;
  switch (v.phase) {
    case 'pick':
      status = v.youAsk ? t('You ask now: pick your hidden word.') : t('{name} is picking a hidden word…', { name: asker });
      break;
    case 'hint':
      status = v.youAsk
        ? t('Your word: {word}. Give hints ({n} left in this phase).', { word: t(v.word ?? ''), n: v.hintsLeft })
        : t('{name} gives hints. Watch the scores.', { name: asker });
      break;
    case 'guess':
      status = v.youAsk
        ? t('The others are writing their guesses…')
        : v.done
          ? t('Your guess is in. Waiting for the others…')
          : t('Write one guess: which word is {name} hiding?', { name: asker });
      break;
    case 'reveal':
      status = v.found
        ? t('Found! The word was {word}.', { word: t(v.word ?? '') })
        : v.turnOver
          ? t('Nobody found it. The word was {word}.', { word: t(v.word ?? '') })
          : t('Nobody found it. A new hint phase begins.');
      break;
    default:
      status = v.word ? t('The last word was {word}.', { word: t(v.word) }) : '';
  }

  const shown = v.phase === 'reveal' || v.phase === 'over';
  const phases = [...new Set(v.hints.map((h) => h.phase))];

  return (
    <Play
      top={
        <GameTop
          title="Hidden Word"
          step={t('Round {r} of {rr} · turn {n} of {total}', { r: v.round, rr: v.rounds, n: v.turn, total: v.turns })}
          score={v.score}
        />
      }
      stage={
        <div className="hidden-word-stage">
          <p className="ask">{status}</p>
          {v.phase !== 'pick' && v.phase !== 'over' && (
            <div className="label">{t('{name} asks · hint phase {n} of {total}', { name: asker, n: v.hintPhase, total: v.phases })}</div>
          )}
          {v.totalMs > 0 && <TimerBar leftMs={v.timeLeftMs} totalMs={v.totalMs} />}
          {v.hints.length === 0
            ? v.phase !== 'pick' && <p className="muted small">{t('No hints yet.')}</p>
            : phases.map((p) => (
                <div key={p}>
                  {phases.length > 1 && <div className="label">{t('Phase {n}', { n: p })}</div>}
                  <ol className="list hidden-word-hints">
                    {v.hints
                      .filter((h) => h.phase === p)
                      .map((h) => (
                        <li key={h.word} className={`${h.best ? 'best' : ''}${h.score >= CLOSE ? ' close' : ''}`}>
                          <span className="hidden-word-hint-word">
                            {t(h.word)}
                            {h.best && <small> · {t('best hint')}</small>}
                          </span>
                          <span className="hidden-word-meter" aria-hidden="true">
                            <span style={{ width: `${h.score / 10}%` }} />
                          </span>
                          <strong>{pct(h.score)}</strong>
                        </li>
                      ))}
                  </ol>
                </div>
              ))}
          {v.wrong.length > 0 && (
            <div>
              <div className="label">{t('Wrong guesses so far')}</div>
              <p className="hidden-word-wrong">{v.wrong.map((w) => t(w)).join(' · ')}</p>
            </div>
          )}
          <div>
            <div className="label">{t('Players')}</div>
            <ul className="list hidden-word-seats">
              {v.seats.map((s) => {
                const asks = s.id === v.questioner;
                const wrote = [s.guess, s.extra].filter((w): w is string => w !== null).map((w) => t(w));
                return (
                  <li key={s.id} className={s.id === 'you' ? 'me' : ''}>
                    <span>
                      {nameOf(s.id)}
                      {asks && <small className="hidden-word-tag">{t('asks')}</small>}
                      {!asks && v.phase === 'guess' && s.done && <small className="hidden-word-tag">{t('guessed')}</small>}
                    </span>
                    {wrote.length > 0 && (
                      <span
                        className={`small${s.correct === true ? ' hidden-word-right' : s.correct === false ? ' hidden-word-miss' : ''}`}
                      >
                        {wrote.join(' + ')}
                        {shown && s.correct !== null && (s.correct ? ' ✓' : ' ✗')}
                      </span>
                    )}
                    <span className="small muted">
                      {t('{n} pieces', { n: s.pieces })} · <strong className="score">{s.points}</strong>
                    </span>
                  </li>
                );
              })}
            </ul>
          </div>
        </div>
      }
      controls={
        <>
          {v.phase === 'pick' && v.youAsk ? (
            <div>
              <div className="label">{t('Your hand: tap the word to hide')}</div>
              <div className="hidden-word-hand">
                {v.hand.map((h) => (
                  <button
                    key={h.word}
                    type="button"
                    className="btn primary"
                    disabled={h.used}
                    onClick={() => move({ type: 'pick', word: h.word })}
                  >
                    {t(h.word)}
                  </button>
                ))}
              </div>
            </div>
          ) : (
            <div>
              <div className="label">{t('Your hand')}</div>
              <p className="hidden-word-wrong">
                {v.hand.map((h, i) => (
                  <span key={h.word} className={h.used ? 'used' : ''}>
                    {i > 0 && ' · '}
                    {t(h.word)}
                  </span>
                ))}
              </p>
            </div>
          )}
          {(hinting || guessing) && (
            <>
              <WordList words={v.words} chosen={chosen} onChoose={setChosen} blocked={hinting ? illegalHint : () => false} />
              {hinting ? (
                <button type="button" className="btn primary" disabled={!chosen} onClick={() => send('hint')}>
                  {chosen ? t('Give the hint: {word}', { word: t(chosen) }) : t('Choose a hint word')}
                </button>
              ) : (
                <>
                  {v.myExtra && <p className="muted small center">{t('Extra word: {word}', { word: t(v.myExtra) })}</p>}
                  <button type="button" className="btn primary" disabled={!chosen} onClick={() => send('guess')}>
                    {chosen ? t('Guess: {word}', { word: t(chosen) }) : t('Choose your guess')}
                  </button>
                  {canExtra && (
                    <button type="button" className="btn" disabled={!chosen} onClick={() => send('extra')}>
                      {t('Extra word for a piece ({n} left)', { n: v.pieces })}
                    </button>
                  )}
                </>
              )}
              <KeyHint>{t('Keys: / searches the list, Enter sends the chosen word.')}</KeyHint>
            </>
          )}
        </>
      }
    />
  );
}
