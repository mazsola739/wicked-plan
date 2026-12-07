// The launcher's tests page (/tests): runs `cargo test` for the whole workspace and groups the results by game.
// A rules test is `games::<game>::tests::<name>`: its group is the game; any other test is grouped by its crate.
import { spawn } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

import { ROOT } from './launcherJobs.mjs';
import { killPid } from './processes.mjs';

const PAGE = resolve(import.meta.dirname, 'launcherTests.html');
const CMD = 'cargo test --manifest-path crates/Cargo.toml --no-fail-fast';
const OUTPUT_LIMIT = 20000;

/** `test games::minus_one::tests::x ... ok` (doc-tests have spaces in their names) */
const RESULT = /^test (.+?) \.\.\. (ok|FAILED|ignored)/;
/** A failed test's captured output, printed after its binary's run */
const FAILURE = /^---- (.+?) stdout ----$/;
/** `Running unittests src/lib.rs (…\wp_rules-0123abcd.exe)` names the crate of the tests that follow */
const RUNNING = /^\s*Running .*[\\/]([a-z0-9_]+)-[0-9a-f]{8,}(\.exe)?\)/;
const DOC_TESTS = /^\s*Doc-tests (\S+)/;
/** `test result: ok. 559 passed; 0 failed; … finished in 1.23s` */
const FINISHED = /^test result: .*finished in ([\d.]+)s/;
const STATUS = { ok: 'passed', FAILED: 'failed', ignored: 'ignored' };

const run = {
  running: false,
  stopped: false,
  code: null,
  startedAt: null,
  endedAt: null,
  testSeconds: 0,
  output: '',
  tests: new Map(),
  pid: null,
  /** The crate whose tests come now: cargo names it on stderr, the tests print on stdout */
  crate: 'other',
};

const crateName = (crate) => crate.replace(/^wp[-_]/, '');

function groupOf(name, crate) {
  const parts = name.split('::');
  if (parts[0] === 'games' && parts.length > 2)
    return {
      group: parts[1],
      short: parts
        .slice(2)
        .join('::')
        .replace(/^tests::/, ''),
    };
  return { group: crate, short: name };
}

/** Reads cargo's output line by line; stdout and stderr each keep their own unfinished line */
function reader() {
  let rest = '';
  let failing = null;
  return (chunk) => {
    const lines = (rest + chunk).split('\n');
    rest = lines.pop();
    for (const raw of lines) {
      const line = raw.trimEnd();
      const running = line.match(RUNNING);
      const doc = line.match(DOC_TESTS);
      const result = line.match(RESULT);
      const failure = line.match(FAILURE);
      const finished = line.match(FINISHED);
      if (running) run.crate = crateName(running[1]);
      else if (doc) run.crate = `${crateName(doc[1])} (doc)`;
      else if (result) {
        const key = `${run.crate}|${result[1]}`;
        run.tests.set(key, {
          ...groupOf(result[1], run.crate),
          name: result[1],
          status: STATUS[result[2]],
          output: run.tests.get(key)?.output ?? '',
        });
      } else if (failure) failing = `${run.crate}|${failure[1]}`;
      else if (finished) {
        run.testSeconds += Number(finished[1]);
        failing = null;
      } else if (failing && (line === 'failures:' || line.startsWith('---- '))) failing = null;
      else if (failing) {
        const test = run.tests.get(failing);
        if (test) test.output += `${line}\n`;
      }
    }
  };
}

function startRun() {
  if (run.running) return;
  Object.assign(run, {
    running: true,
    stopped: false,
    code: null,
    startedAt: Date.now(),
    endedAt: null,
    testSeconds: 0,
    output: '',
    tests: new Map(),
    crate: 'other',
  });
  const child = spawn(CMD, { cwd: ROOT, shell: true });
  run.pid = child.pid;
  for (const stream of [child.stdout, child.stderr]) {
    const read = reader();
    stream.on('data', (chunk) => {
      const text = chunk.toString();
      run.output = (run.output + text).slice(-OUTPUT_LIMIT);
      read(text);
    });
  }
  child.on('exit', (code) => Object.assign(run, { running: false, code: run.stopped ? null : code, endedAt: Date.now() }));
}

function snapshot() {
  const groups = new Map();
  for (const test of run.tests.values()) {
    const group =
      groups.get(test.group) ?? groups.set(test.group, { name: test.group, passed: 0, failed: 0, ignored: 0, tests: [] }).get(test.group);
    group[test.status]++;
    group.tests.push({ name: test.short, full: test.name, status: test.status, output: test.output });
  }
  // The games in name order, then the crates' own groups
  const crates = new Set(['rules', 'server', 'rules (doc)', 'server (doc)', 'other']);
  const list = [...groups.values()].sort((a, b) => crates.has(a.name) - crates.has(b.name) || a.name.localeCompare(b.name));
  const count = (status) => list.reduce((sum, g) => sum + g[status], 0);
  const { running, stopped, code, startedAt, endedAt, testSeconds, output } = run;
  return {
    cmd: CMD,
    running,
    stopped,
    code,
    startedAt,
    elapsedMs: startedAt ? (endedAt ?? Date.now()) - startedAt : null,
    testSeconds,
    totals: { passed: count('passed'), failed: count('failed'), ignored: count('ignored') },
    groups: list,
    output,
  };
}

function json(res, body) {
  res.writeHead(200, { 'content-type': 'application/json; charset=utf-8' });
  res.end(JSON.stringify(body));
}

/** Answers /tests and /api/tests[/run|/stop]; returns false for any other path */
export async function handleTests(req, res) {
  const { pathname } = new URL(req.url, 'http://localhost');
  if (pathname === '/tests') {
    res.writeHead(200, { 'content-type': 'text/html; charset=utf-8' });
    res.end(readFileSync(PAGE));
    return true;
  }
  if (!pathname.startsWith('/api/tests')) return false;
  if (req.method === 'POST') {
    if (req.headers['x-launcher'] !== '1') {
      res.writeHead(403);
      res.end('Forbidden');
      return true;
    }
    if (pathname === '/api/tests/run') startRun();
    if (pathname === '/api/tests/stop' && run.running) {
      run.stopped = true;
      killPid(run.pid);
    }
  }
  json(res, snapshot());
  return true;
}
