// The Rikalog board's page and JSON API, served by the launcher (scripts/launcher.mjs).
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

import {
  archive,
  archiveDone,
  create,
  docList,
  find,
  openMtime,
  PRIORITIES,
  readArchive,
  readDoc,
  readOpen,
  restore,
  STATUSES,
  search,
  update,
} from './store.mjs';

const PAGE = resolve(import.meta.dirname, 'board.html');
const ARCHIVE_PAGE_SIZE = 60;

function send(res, code, body) {
  res.writeHead(code, { 'content-type': 'application/json; charset=utf-8' });
  res.end(JSON.stringify(body));
}

const readBody = (req) =>
  new Promise((done, fail) => {
    let text = '';
    req.on('data', (chunk) => (text += chunk));
    req.on('end', () => {
      try {
        done(text ? JSON.parse(text) : {});
      } catch (error) {
        fail(error);
      }
    });
  });

const brief = (t) => ({
  id: t.id,
  title: t.title,
  status: t.status,
  priority: t.priority,
  labels: t.labels,
  ac: t.ac?.length ? `${t.ac.filter((c) => c.done).length}/${t.ac.length}` : '',
});

/** Answers /rikalog and /api/rikalog/...; returns false for any other path */
export async function handleTasks(req, res) {
  const url = new URL(req.url, 'http://localhost');
  if (url.pathname === '/rikalog') {
    res.writeHead(200, { 'content-type': 'text/html; charset=utf-8' });
    res.end(readFileSync(PAGE));
    return true;
  }
  if (!url.pathname.startsWith('/api/rikalog')) return false;
  const [action, id] = url.pathname.split('/').slice(3).map(decodeURIComponent);
  try {
    if (req.method === 'GET') {
      if (!action) {
        const mtime = openMtime();
        if (url.searchParams.get('since') === String(mtime)) send(res, 200, { unchanged: true });
        else
          send(res, 200, {
            mtime,
            statuses: STATUSES,
            priorities: PRIORITIES,
            tasks: readOpen(),
            docs: docList().map(({ id, title }) => ({ id, title })),
          });
      } else if (action === 'archive') {
        const q = url.searchParams.get('q') ?? '';
        // The board's priority choice filters before the page is cut, so a page holds that priority only
        const priority = url.searchParams.get('priority') ?? '';
        const ofPriority = (t) => !priority || t.priority === priority;
        const tasks = q
          ? search(q, { limit: Number.POSITIVE_INFINITY })
              .filter((h) => h.archived && ofPriority(h.task))
              .map((h) => h.task)
              .slice(0, ARCHIVE_PAGE_SIZE)
          : readArchive().reverse().filter(ofPriority).slice(0, ARCHIVE_PAGE_SIZE);
        send(res, 200, { tasks: tasks.map(brief) });
      } else if (action === 'view') {
        const found = find(id);
        found ? send(res, 200, found) : send(res, 404, { error: `No task ${id}` });
      } else if (action === 'doc') {
        const doc = readDoc(id);
        doc ? send(res, 200, doc) : send(res, 404, { error: `No doc ${id}` });
      } else send(res, 404, { error: 'Unknown request' });
      return true;
    }
    // A custom header forces a CORS preflight, so no other web page can change tasks through the browser
    if (req.method !== 'POST' || req.headers['x-rikalog'] !== '1') {
      send(res, 403, { error: 'Forbidden' });
      return true;
    }
    const body = await readBody(req);
    if (action === 'create') send(res, 200, { task: create(body) });
    else if (action === 'update') send(res, 200, { task: update(id, body.changes ?? {}, body.expectUpdated) });
    else if (action === 'archive') send(res, 200, { archived: archive([id]) });
    else if (action === 'archive-done') send(res, 200, { archived: archiveDone() });
    else if (action === 'restore') send(res, 200, { task: restore(id) });
    else send(res, 404, { error: 'Unknown request' });
  } catch (error) {
    send(res, error.conflict ? 409 : 400, { error: error.message });
  }
  return true;
}
