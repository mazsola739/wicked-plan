// `bun go`: a local control panel on http://localhost:2020 (127.0.0.1 only). Starts and stops the dev tools,
// runs the checks, serves the tests page (/tests) and the task board (/rikalog).
import { spawn } from 'node:child_process';
import { openSync, readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { createConnection } from 'node:net';
import { tmpdir } from 'node:os';
import { resolve } from 'node:path';

import { handleTasks } from '../rikalog/routes.mjs';
import { JOBS, ROOT, shell } from './launcherJobs.mjs';
import { handleTests } from './launcherTests.mjs';
import { killPid, pidsOnPort } from './processes.mjs';

const PORT = Number(process.env.LAUNCHER_PORT) || 2020;
const PAGE = resolve(ROOT, 'scripts', 'launcher.html');
const OUTPUT_LIMIT = 20000;
const TUNNEL_LINK = /https:\/\/[a-z0-9-]+\.trycloudflare\.com/;

// A tool is "running" when all its ports answer; Stop ends what the launcher started and whatever listens on its ports.
const TOOLS = {
  dev: { label: 'Game server + page', hint: 'bun run dev · server :8787, page :5173', cmd: 'bun run dev', ports: [8787, 5173] },
  tunnel: { label: 'Tunnel', hint: 'bun run tunnel · cloudflared to :5173', cmd: 'bun run tunnel', ports: [] },
};

/** id -> the child process the launcher started */
const running = new Map();
/** id -> why a started tool stopped */
const problems = {};
const jobs = {};

const logFile = (id) => resolve(tmpdir(), `wicked-launcher-${id}.log`);

function toolLog(id) {
  try {
    return readFileSync(logFile(id), 'utf8').slice(-OUTPUT_LIMIT);
  } catch {
    return '';
  }
}

const portOpenOn = (port, host) =>
  new Promise((done) => {
    const sock = createConnection({ port, host }, () => {
      sock.destroy();
      done(true);
    });
    sock.on('error', () => done(false));
    sock.setTimeout(500, () => {
      sock.destroy();
      done(false);
    });
  });
// Vite may listen on ::1 only, the server on 127.0.0.1 only
const portOpen = async (port) => (await portOpenOn(port, '127.0.0.1')) || (await portOpenOn(port, '::1'));

function start(id) {
  if (running.has(id)) return;
  delete problems[id];
  const log = openSync(logFile(id), 'w');
  // stdin stays open (never written): Vite stops when its stdin ends, so an ended launcher leaves no orphan behind
  const child = spawn(shell(TOOLS[id].cmd), { cwd: ROOT, shell: true, stdio: ['pipe', log, log] });
  child.on('exit', (code) => {
    if (running.get(id) !== child) return;
    running.delete(id);
    if (code) problems[id] = `Stopped with exit code ${code}. See the log.`;
  });
  running.set(id, child);
}

function stop(id) {
  delete problems[id];
  const child = running.get(id);
  running.delete(id);
  if (child) killPid(child.pid);
  for (const port of TOOLS[id].ports) for (const pid of pidsOnPort(port)) killPid(pid);
}

function runJob(id) {
  if (jobs[id]?.running) return;
  const state = { running: true, code: null, stopped: false, output: '', startedAt: Date.now() };
  jobs[id] = state;
  const child = spawn(shell(JOBS[id].cmd), { cwd: ROOT, shell: true });
  state.pid = child.pid;
  const add = (chunk) => {
    state.output = (state.output + chunk).slice(-OUTPUT_LIMIT);
  };
  child.stdout.on('data', add);
  child.stderr.on('data', add);
  child.on('exit', (code) => Object.assign(state, { running: false, code: state.stopped ? null : code, at: Date.now() }));
}

function stopJob(id) {
  const state = jobs[id];
  if (!state?.running) return;
  state.stopped = true;
  killPid(state.pid);
}

async function status() {
  const tools = {};
  for (const [id, tool] of Object.entries(TOOLS)) {
    const ports = await Promise.all(tool.ports.map(async (port) => ({ port, open: await portOpen(port) })));
    const started = running.has(id);
    const link = id === 'tunnel' && started ? (toolLog(id).match(TUNNEL_LINK)?.[0] ?? '') : '';
    const up = tool.ports.length ? ports.every((p) => p.open) : started;
    tools[id] = { label: tool.label, hint: tool.hint, ports, started, up, link, problem: problems[id] ?? null };
  }
  const checks = Object.fromEntries(
    Object.entries(JOBS).map(([id, job]) => {
      const s = jobs[id];
      return [
        id,
        {
          label: job.label,
          cmd: job.cmd,
          running: !!s?.running,
          stopped: !!s?.stopped,
          code: s?.code ?? null,
          startedAt: s?.startedAt ?? null,
          at: s?.at ?? null,
        },
      ];
    }),
  );
  return { tools, checks };
}

function json(res, body) {
  res.writeHead(200, { 'content-type': 'application/json; charset=utf-8' });
  res.end(JSON.stringify(body));
}

const server = createServer(async (req, res) => {
  if (await handleTasks(req, res)) return;
  if (await handleTests(req, res)) return;
  const [, action, id] = new URL(req.url, 'http://localhost').pathname.split('/');
  if (req.method === 'POST') {
    // A custom header forces a CORS preflight, so no other web page can start or stop anything
    if (req.headers['x-launcher'] !== '1') {
      res.writeHead(403);
      return res.end('Forbidden');
    }
    if (action === 'start' && TOOLS[id]) start(id);
    if (action === 'stop' && TOOLS[id]) stop(id);
    if (action === 'run' && JOBS[id]) runJob(id);
    if (action === 'stopJob' && JOBS[id]) stopJob(id);
    return json(res, await status());
  }
  if (action === 'status') return json(res, await status());
  if (action === 'log') {
    res.writeHead(200, { 'content-type': 'text/plain; charset=utf-8' });
    return res.end(TOOLS[id] ? toolLog(id) : (jobs[id]?.output ?? ''));
  }
  if (action) {
    res.writeHead(404);
    return res.end('Not found');
  }
  res.writeHead(200, { 'content-type': 'text/html; charset=utf-8' });
  res.end(readFileSync(PAGE));
});

server.listen(PORT, '127.0.0.1', () => {
  console.log(`Launcher: http://localhost:${PORT}`);
  // Opens the browser only when started from a terminal (not from a preview or a background run)
  if (process.platform === 'win32' && process.stdout.isTTY)
    spawn('cmd', ['/c', 'start', '', `http://localhost:${PORT}`], { stdio: 'ignore' });
});

// What the launcher started goes down with it, so no orphan holds a port for the next run
for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) {
  process.on(signal, () => {
    for (const id of [...running.keys()]) stop(id);
    process.exit(0);
  });
}
