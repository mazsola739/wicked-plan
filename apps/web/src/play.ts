// The game being played, as a tiny store React reads with useSyncExternalStore.
// Every game runs on the server (crates/server; the protocol is in its main.rs): the page opens
// one WebSocket, starts a game, sends your moves and shows the view the server sends back. The
// clock and the bots run there; the player sits in seat "you".

import { useSyncExternalStore } from 'react';
import type { GameInfo, Moment, PlayerResult } from './types';

/** How long a replay stays up unless it is skipped. */
const REPLAY_MS = 3200;
/** How long to wait before connecting again after the connection drops. */
const RETRY_MS = 1500;

export interface PlayState {
  ready: boolean;
  games: GameInfo[];
  current: { gameId: string; view: unknown; results: PlayerResult[] | null } | null;
  /** A big moment being replayed: the game is frozen until it ends (docs/design.md, Replays). */
  replay: Moment | null;
  error: string | null;
  /** No server answers (GitHub Pages): the page shows the picker, the rules and each game's opening screen. */
  offline: boolean;
}

type ServerMessage =
  | { type: 'state'; gameId: string; view: unknown; results: PlayerResult[] | null; moments: Moment[] }
  | { type: 'error'; message: string };

let state: PlayState = { ready: false, games: [], current: null, replay: null, error: null, offline: false };
/** Without a server: every game's opening view, from offline.json (`bun run build` writes it). */
let offlineViews: Record<string, unknown> = {};
const OFFLINE = 'Playing needs the game server. This is the opening screen.';
let socket: WebSocket | null = null;
let paused = false;
let lastSeq = 0;
let queue: Moment[] = [];
let replayTimer: ReturnType<typeof setTimeout> | undefined;
const listeners = new Set<() => void>();

function set(patch: Partial<PlayState>): void {
  state = { ...state, ...patch };
  for (const l of listeners) l();
}

/** The server's address, next to the page (the dev server and the tunnel pass it through). */
const address = (path: string) => new URL(path, location.href);

function send(msg: object): void {
  if (socket?.readyState === WebSocket.OPEN) socket.send(JSON.stringify(msg));
}

/** Shows a message for a moment (a refused move, a dropped connection). */
function flash(message: string): void {
  set({ error: message });
  setTimeout(() => state.error === message && set({ error: null }), 2500);
}

function connect(): void {
  const url = address('ws');
  url.protocol = url.protocol === 'https:' ? 'wss:' : 'ws:';
  const ws = new WebSocket(url);
  socket = ws;
  ws.onopen = () => {
    // A game open when the connection dropped starts again: the server forgot it.
    if (state.current) {
      lastSeq = 0;
      send({ type: 'start', gameId: state.current.gameId });
      send({ type: 'pause', paused: paused || state.replay !== null });
    }
  };
  ws.onmessage = (e) => receive(JSON.parse(String(e.data)) as ServerMessage);
  ws.onclose = () => {
    if (socket !== ws) return;
    socket = null;
    if (state.current) flash('The connection dropped; the game starts again.');
    setTimeout(connect, RETRY_MS);
  };
}

function receive(msg: ServerMessage): void {
  if (msg.type === 'error') {
    flash(msg.message);
    return;
  }
  if (state.current?.gameId !== msg.gameId) return;
  set({ current: { gameId: msg.gameId, view: msg.view, results: msg.results } });
  // New big moments are replayed once each; at most two wait, so a burst does not drag on.
  const fresh = msg.moments.filter((m) => m.seq > lastSeq);
  if (fresh.length) {
    lastSeq = fresh[fresh.length - 1]?.seq ?? lastSeq;
    queue = [...queue, ...fresh].slice(-2);
    nextReplay();
  }
}

/** While the rules are open or a replay shows, no game time passes, so timers and bots wait. */
function syncPause(): void {
  send({ type: 'pause', paused: paused || state.replay !== null });
}

function nextReplay(): void {
  if (state.replay) return;
  const m = queue.shift();
  if (!m) return;
  set({ replay: m });
  syncPause();
  replayTimer = setTimeout(endReplay, REPLAY_MS);
}

/** Ends the replay on screen (a tap or a key skips it); the game goes on, or the next one shows. */
export function endReplay(): void {
  clearTimeout(replayTimer);
  if (!state.replay) return;
  set({ replay: null });
  syncPause();
  nextReplay();
}

export function start(gameId: string): void {
  stop();
  if (state.offline) {
    set({ current: { gameId, view: offlineViews[gameId] ?? null, results: null }, error: OFFLINE });
    return;
  }
  set({ current: { gameId, view: null, results: null }, error: null });
  send({ type: 'start', gameId });
}

export function stop(): void {
  clearTimeout(replayTimer);
  if (state.current) send({ type: 'stop' });
  lastSeq = 0;
  queue = [];
  set({ current: null, replay: null, error: state.offline ? null : state.error });
}

const previews = new Map<string, Promise<unknown>>();

/** The opening view of a game with a fixed seed, for the still preview on its picker card. */
export function previewView(gameId: string): Promise<unknown> {
  if (state.offline) return Promise.resolve(offlineViews[gameId] ?? null);
  let p = previews.get(gameId);
  if (!p) {
    p = fetch(address(`api/preview/${encodeURIComponent(gameId)}`)).then((r) => {
      if (!r.ok) throw new Error(r.statusText);
      return r.json() as Promise<unknown>;
    });
    p.catch(() => previews.delete(gameId));
    previews.set(gameId, p);
  }
  return p;
}

/** While paused (the rules are open) no game time passes, so timers and bots wait. */
export function setPaused(p: boolean): void {
  paused = p;
  syncPause();
}

let moveHandler: ((m: unknown) => void) | null = null;
/** The Lab (dev/Lab.tsx) takes the screens' moves for the seat it shows; null gives them back to the game. */
export function setMoveHandler(handler: ((m: unknown) => void) | null): void {
  moveHandler = handler;
}

/** Sends one of your moves; a refused move shows its reason for a moment. */
export function move(m: unknown): void {
  if (moveHandler) {
    moveHandler(m);
    return;
  }
  if (state.offline) {
    set({ error: OFFLINE });
    return;
  }
  if (!state.current || state.replay) return;
  send({ type: 'move', move: m });
}

async function load(): Promise<void> {
  try {
    const r = await fetch(address('api/catalogue'));
    if (!r.ok) throw new Error(r.statusText);
    set({ ready: true, games: (await r.json()) as GameInfo[], error: null });
    connect();
  } catch {
    // No server: the built page brings the game list and the opening screens with it.
    try {
      const r = await fetch(address('offline.json'));
      if (!r.ok) throw new Error(r.statusText);
      const data = (await r.json()) as { catalogue: GameInfo[]; previews: Record<string, unknown> };
      offlineViews = data.previews;
      set({ ready: true, offline: true, games: data.catalogue, error: null });
    } catch {
      set({ error: 'The game server is not running.' });
      setTimeout(load, RETRY_MS * 2);
    }
  }
}
load();

export function usePlay(): PlayState {
  return useSyncExternalStore(
    (l) => {
      listeners.add(l);
      return () => listeners.delete(l);
    },
    () => state,
  );
}
