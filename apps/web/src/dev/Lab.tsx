// The Puppeteer (Lab.tsx; docs/dev.md, Developer pages): the owner's test tables on the server (crates/server
// lab.rs). Any game with any seed and seat count; the chosen seat's real screen to play on, every
// other seat's screen beside it; the clock moved by hand; a step back; a bug report that rebuilds
// the same table (game, seed, seats, bots and every event).

import { Suspense, useCallback, useEffect, useRef, useState } from 'react';
import { GameIdContext, nameOf, PreviewContext } from '../games/common';
import { SCREENS } from '../games/registry';
import { setMoveHandler } from '../play';
import type { GameInfo, Moment, PlayerResult } from '../types';

type LabEvent = { type: 'move'; seat: string; move: unknown } | { type: 'tick'; ms: number } | { type: 'bot'; seat: string };
interface Seat {
  id: string;
  bot: boolean;
  view: unknown;
  moments: Moment[];
}
interface Table {
  id: number;
  gameId: string;
  seed: number;
  seats: Seat[];
  toMove: string[];
  over: boolean;
  results: PlayerResult[] | null;
  log: LabEvent[];
}
interface Row {
  id: number;
  gameId: string;
  seed: number;
  events: number;
  over: boolean;
}
interface Report {
  gameId: string;
  seed: number;
  seats: number;
  bots: string[];
  log: LabEvent[];
}

async function api<T>(path: string, method = 'GET', body?: unknown): Promise<T> {
  const r = await fetch(new URL(`api/dev/${path}`, location.href), {
    method,
    headers: body === undefined ? undefined : { 'content-type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (r.status === 204) return undefined as T;
  const data = (await r.json().catch(() => ({ error: r.statusText }))) as T & { error?: string };
  if (!r.ok) throw new Error(data.error ?? r.statusText);
  return data;
}

const seatIds = (n: number) => Array.from({ length: n }, (_, i) => (i === 0 ? 'you' : `bot-${i}`));

function describe(e: LabEvent): string {
  if (e.type === 'tick') return `+${e.ms} ms`;
  if (e.type === 'bot') return `${nameOf(e.seat)}: bot move`;
  return `${nameOf(e.seat)}: ${JSON.stringify(e.move)}`;
}

export default function Lab({ games, initialGame }: { games: GameInfo[]; initialGame: string | null }) {
  const [gameId, setGameId] = useState(initialGame ?? '');
  const info = games.find((g) => g.id === gameId);
  const [seed, setSeed] = useState('');
  const [seats, setSeats] = useState(0);
  const [bots, setBots] = useState<string[]>([]);
  const [table, setTable] = useState<Table | null>(null);
  const [rows, setRows] = useState<Row[]>([]);
  const [seat, setSeat] = useState('you');
  const [auto, setAuto] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [paste, setPaste] = useState('');
  const [copied, setCopied] = useState(false);
  const busy = useRef(false);

  // A new game picks its usual seat count, everyone moved by hand.
  useEffect(() => {
    if (!info) return;
    setSeats(Math.max(info.minPlayers, Math.min(4, info.maxPlayers)));
    setBots([]);
  }, [info]);

  const refreshRows = useCallback(() => {
    api<Row[]>('tables').then(setRows, (e: Error) => setError(e.message));
  }, []);
  useEffect(refreshRows, [refreshRows]);

  const run = useCallback(async (work: () => Promise<Table>) => {
    if (busy.current) return;
    busy.current = true;
    try {
      const t = await work();
      setTable(t);
      setError(null);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      busy.current = false;
    }
  }, []);

  const open = (t: Table) => {
    setTable(t);
    setSeat(t.toMove[0] ?? 'you');
    setAuto(false);
    refreshRows();
  };
  const create = (body: object) => api<Table>('tables', 'POST', body).then(open, (e: Error) => setError(e.message));

  const act = useCallback((event: LabEvent) => table && run(() => api<Table>(`tables/${table.id}/act`, 'POST', event)), [table, run]);
  const back = (steps: number) => table && run(() => api<Table>(`tables/${table.id}/back`, 'POST', { steps }));

  // The screen on show plays for its seat: its moves go to this table, not to a game.
  useEffect(() => {
    setMoveHandler((m) => act({ type: 'move', seat, move: m }));
    return () => setMoveHandler(null);
  }, [act, seat]);

  // Auto: the clock runs as in a game (bots move on it), a quarter second at a time.
  useEffect(() => {
    if (!auto || !table || table.over) return;
    const timer = setInterval(() => act({ type: 'tick', ms: 250 }), 250);
    return () => clearInterval(timer);
  }, [auto, table, act]);

  const report = (): Report | null =>
    table && {
      gameId: table.gameId,
      seed: table.seed,
      seats: table.seats.length,
      bots: table.seats.filter((s) => s.bot).map((s) => s.id),
      log: table.log,
    };
  const copyReport = async () => {
    const r = report();
    if (!r) return;
    await navigator.clipboard.writeText(JSON.stringify(r));
    setCopied(true);
    setTimeout(() => setCopied(false), 1500);
  };
  const loadReport = () => {
    try {
      create(JSON.parse(paste) as Report);
      setPaste('');
    } catch {
      setError('That is not a bug report (JSON from Copy bug report).');
    }
  };

  const Screen = table ? SCREENS[table.gameId] : undefined;
  const active = table?.seats.find((s) => s.id === seat) ?? table?.seats[0];

  return (
    <div className="lab">
      <aside className="lab-side">
        <section>
          <h2>New table</h2>
          <label>
            Game
            <select value={gameId} onChange={(e) => setGameId(e.target.value)}>
              <option value="">Pick a game…</option>
              {[...games]
                .sort((a, b) => a.name.localeCompare(b.name))
                .map((g) => (
                  <option key={g.id} value={g.id}>
                    {g.name}
                  </option>
                ))}
            </select>
          </label>
          <div className="lab-row">
            <label>
              Seed
              <input value={seed} placeholder="random" inputMode="numeric" onChange={(e) => setSeed(e.target.value.replace(/\D/g, ''))} />
            </label>
            <label>
              Seats
              <input
                type="number"
                value={seats}
                min={info?.minPlayers ?? 1}
                max={info?.maxPlayers ?? 1}
                disabled={!info || info.minPlayers === info.maxPlayers}
                onChange={(e) => setSeats(Number(e.target.value))}
              />
            </label>
          </div>
          {info && seats > 1 && (
            <fieldset className="lab-bots">
              <legend>Moves by itself (bot)</legend>
              {seatIds(seats).map((id) => (
                <label key={id}>
                  <input
                    type="checkbox"
                    checked={bots.includes(id)}
                    onChange={(e) => setBots((b) => (e.target.checked ? [...b, id] : b.filter((x) => x !== id)))}
                  />
                  {nameOf(id)}
                </label>
              ))}
            </fieldset>
          )}
          <button
            type="button"
            className="btn primary small"
            disabled={!info}
            onClick={() => create({ gameId, seed: seed ? Number(seed) : undefined, seats, bots })}
          >
            New table
          </button>
        </section>

        {table && (
          <>
            <section>
              <h2>Clock</h2>
              <div className="lab-buttons">
                {[250, 1000, 5000, 30000].map((ms) => (
                  <button
                    key={ms}
                    type="button"
                    className="btn small ghost"
                    disabled={table.over}
                    onClick={() => act({ type: 'tick', ms })}
                  >
                    +{ms < 1000 ? `${ms} ms` : `${ms / 1000} s`}
                  </button>
                ))}
                <button
                  type="button"
                  className={auto ? 'btn small violet' : 'btn small ghost'}
                  aria-pressed={auto}
                  disabled={table.over}
                  onClick={() => setAuto((a) => !a)}
                >
                  {auto ? 'Auto: on' : 'Auto: off'}
                </button>
              </div>
              <h2>Steps</h2>
              <div className="lab-buttons">
                <button type="button" className="btn small ghost" disabled={!table.log.length} onClick={() => back(1)}>
                  ← Back 1
                </button>
                <button type="button" className="btn small ghost" disabled={!table.log.length} onClick={() => back(10)}>
                  ← Back 10
                </button>
                <button type="button" className="btn small ghost" disabled={!table.log.length} onClick={() => back(table.log.length)}>
                  ⇤ Start
                </button>
                <button type="button" className="btn small ghost" disabled={table.over} onClick={() => act({ type: 'bot', seat })}>
                  Bot move for {nameOf(seat)}
                </button>
              </div>
            </section>
            <section>
              <h2>Bug report</h2>
              <p className="muted">Game, seed, seats and every event: paste it to Claude, or below to rebuild this table.</p>
              <button type="button" className="btn small ghost" onClick={copyReport}>
                {copied ? 'Copied' : 'Copy bug report'}
              </button>
            </section>
            <section>
              <h2>Log ({table.log.length})</h2>
              <ol className="lab-log" reversed>
                {table.log
                  .map((e, i) => ({ e, i }))
                  .reverse()
                  .slice(0, 40)
                  .map(({ e, i }) => (
                    <li key={i}>{describe(e)}</li>
                  ))}
              </ol>
            </section>
          </>
        )}

        <section>
          <h2>Tables</h2>
          {rows.length === 0 && <p className="muted">None yet.</p>}
          <ul className="lab-tables">
            {rows.map((r) => (
              <li key={r.id} className={r.id === table?.id ? 'on' : undefined}>
                <button
                  type="button"
                  className="link"
                  onClick={() => api<Table>(`tables/${r.id}`).then(open, (e: Error) => setError(e.message))}
                >
                  #{r.id} {games.find((g) => g.id === r.gameId)?.name ?? r.gameId} · seed {r.seed} · {r.events} events
                  {r.over ? ' · over' : ''}
                </button>
                <button
                  type="button"
                  className="link"
                  aria-label={`Remove table ${r.id}`}
                  onClick={() =>
                    api(`tables/${r.id}`, 'DELETE').then(() => {
                      if (table?.id === r.id) setTable(null);
                      refreshRows();
                    })
                  }
                >
                  ×
                </button>
              </li>
            ))}
          </ul>
          <textarea value={paste} placeholder="Paste a bug report here" rows={3} onChange={(e) => setPaste(e.target.value)} />
          <button type="button" className="btn small ghost" disabled={!paste.trim()} onClick={loadReport}>
            Rebuild from report
          </button>
        </section>
      </aside>

      <main className="lab-main">
        {error && <div className="banner error">{error}</div>}
        {!table || !active ? (
          <p className="muted center">Pick a game and press New table, or open one of the tables.</p>
        ) : (
          <>
            <div className="lab-seats" role="tablist" aria-label="Seat to play">
              {table.seats.map((s) => (
                <button
                  key={s.id}
                  type="button"
                  role="tab"
                  aria-selected={s.id === active.id}
                  className={s.id === active.id ? 'btn small violet' : 'btn small ghost'}
                  onClick={() => setSeat(s.id)}
                >
                  {table.toMove.includes(s.id) && <span className="lab-turn" title="To move" />}
                  {nameOf(s.id)}
                  {s.bot && <span className="lab-tag">bot</span>}
                </button>
              ))}
              <span className="muted">
                seed {table.seed}
                {table.over && ' · over'}
              </span>
            </div>
            {table.results && (
              <ol className="lab-results">
                {[...table.results]
                  .sort((a, b) => a.rank - b.rank)
                  .map((r) => (
                    <li key={r.playerId}>
                      {r.rank}. {nameOf(r.playerId)} · {r.points} points
                    </li>
                  ))}
              </ol>
            )}
            <GameIdContext.Provider value={table.gameId}>
              <div className="lab-screen">
                {Screen && (
                  <Suspense fallback={<p className="muted center">Loading…</p>}>
                    <Screen key={`${table.id}-${active.id}`} view={active.view} />
                  </Suspense>
                )}
              </div>
              <details className="lab-json">
                <summary>
                  {nameOf(active.id)}’s view as JSON · {active.moments.length} moments
                </summary>
                <pre>{JSON.stringify({ view: active.view, moments: active.moments }, null, 2)}</pre>
              </details>
              {table.seats.length > 1 && (
                <>
                  <h2>Every seat</h2>
                  <div className="lab-grid">
                    {table.seats
                      .filter((s) => s.id !== active.id)
                      .map((s) => (
                        <button key={s.id} type="button" className="lab-mini" onClick={() => setSeat(s.id)}>
                          <span className="lab-mini-name">
                            {nameOf(s.id)}
                            {table.toMove.includes(s.id) && ' · to move'}
                          </span>
                          <div className="lab-mini-screen" inert>
                            <PreviewContext.Provider value={true}>
                              {Screen && (
                                <Suspense fallback={null}>
                                  <Screen view={s.view} />
                                </Suspense>
                              )}
                            </PreviewContext.Provider>
                          </div>
                        </button>
                      ))}
                  </div>
                </>
              )}
            </GameIdContext.Provider>
          </>
        )}
      </main>
    </div>
  );
}
