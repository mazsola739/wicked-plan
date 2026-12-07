// Rikalog, the task store: open tasks in one JSON file, archived tasks one per line; shared by the CLI and the launcher board.
import { existsSync, readdirSync, readFileSync, renameSync, statSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';

const DIR = import.meta.dirname;
const OPEN = resolve(DIR, 'open.json');
const ARCHIVE = resolve(DIR, 'archive.jsonl');
const CONFIG = resolve(DIR, 'config.json');
export const DOCS = resolve(DIR, 'docs');

export const STATUSES = ['To Do', 'In Progress', 'Done'];
export const PRIORITIES = ['high', 'medium', 'low'];
// Field order in the files, so diffs stay readable; empty fields are left out
const FIELDS = [
  'id',
  'title',
  'status',
  'priority',
  'type',
  'parent',
  'labels',
  'assignee',
  'dependencies',
  'references',
  'documentation',
  'modifiedFiles',
  'created',
  'updated',
  'description',
  'plan',
  'ac',
  'dod',
  'notes',
  'summary',
];

const isEmpty = (v) => v === undefined || v === null || v === '' || (Array.isArray(v) && !v.length);

export function clean(task) {
  const out = {};
  for (const key of FIELDS) if (!isEmpty(task[key])) out[key] = task[key];
  return out;
}

const idParts = (id) =>
  id
    .replace(/^TASK-/, '')
    .split('.')
    .map(Number);
export function compareIds(a, b) {
  const [x, y] = [idParts(a), idParts(b)];
  for (let i = 0; i < Math.max(x.length, y.length); i++) if ((x[i] ?? -1) !== (y[i] ?? -1)) return (x[i] ?? -1) - (y[i] ?? -1);
  return 0;
}
const byId = (a, b) => compareIds(a.id, b.id);

function writeAtomic(file, text) {
  writeFileSync(`${file}.tmp`, text);
  renameSync(`${file}.tmp`, file);
}

export const config = () => (existsSync(CONFIG) ? JSON.parse(readFileSync(CONFIG, 'utf8')) : { definitionOfDone: [] });
export const openMtime = () => (existsSync(OPEN) ? statSync(OPEN).mtimeMs : 0);
export const readOpen = () => (existsSync(OPEN) ? JSON.parse(readFileSync(OPEN, 'utf8')) : []);
export const writeOpen = (tasks) => writeAtomic(OPEN, `${JSON.stringify(tasks.map(clean).sort(byId), null, 2)}\n`);

export const readArchive = () =>
  existsSync(ARCHIVE)
    ? readFileSync(ARCHIVE, 'utf8')
        .split('\n')
        .filter(Boolean)
        .map((line) => JSON.parse(line))
    : [];
export const writeArchive = (tasks) =>
  writeAtomic(
    ARCHIVE,
    `${[...tasks]
      .sort(byId)
      .map((t) => JSON.stringify(clean(t)))
      .join('\n')}\n`,
  );

export const now = () => new Date().toISOString().slice(0, 16).replace('T', ' ');

export function find(id) {
  id = normalizeId(id);
  const open = readOpen().find((t) => t.id === id);
  if (open) return { task: open, archived: false };
  const archived = readArchive().find((t) => t.id === id);
  return archived ? { task: archived, archived: true } : null;
}

export function normalizeId(id) {
  const s = String(id).toUpperCase();
  return s.startsWith('TASK-') ? s : `TASK-${s}`;
}

/** Next free id: a top-level number, or the next sub-number under a parent; archived ids stay taken */
export function nextId(parent) {
  const ids = [...readOpen(), ...readArchive()].map((t) => t.id);
  if (parent) {
    const subs = ids
      .filter((id) => id.startsWith(`${parent}.`) && !id.slice(parent.length + 1).includes('.'))
      .map((id) => Number(id.split('.').pop()));
    return `${parent}.${String(Math.max(0, ...subs) + 1).padStart(2, '0')}`;
  }
  const top = ids.map((id) => idParts(id)[0]);
  return `TASK-${String(Math.max(0, ...top) + 1).padStart(3, '0')}`;
}

export function create(fields) {
  const tasks = readOpen();
  const parent = fields.parent ? normalizeId(fields.parent) : undefined;
  if (parent && !tasks.some((t) => t.id === parent)) throw new Error(`No open parent task ${parent}`);
  const task = {
    status: 'To Do',
    dod: config().definitionOfDone.map((text) => ({ text, done: false })),
    ...fields,
    parent,
    id: nextId(parent),
    created: now(),
    updated: now(),
  };
  if (!task.title) throw new Error('A task needs a title');
  writeOpen([...tasks, task]);
  return task;
}

/** Updates an open task; `expectUpdated` rejects a save made over a newer version (two editors at once) */
export function update(id, changes, expectUpdated) {
  id = normalizeId(id);
  const tasks = readOpen();
  const task = tasks.find((t) => t.id === id);
  if (!task) throw new Error(find(id) ? `${id} is archived: restore it before changing it` : `No task ${id}`);
  if (expectUpdated && task.updated !== expectUpdated)
    throw Object.assign(new Error(`${id} was changed elsewhere; reload it`), { conflict: true });
  if (changes.status && !STATUSES.includes(changes.status)) throw new Error(`Status must be one of: ${STATUSES.join(', ')}`);
  // A save without a real change (the board's Save on an untouched task) leaves the file and the date alone
  if (JSON.stringify(clean({ ...task, ...changes, id })) === JSON.stringify(clean(task))) return task;
  Object.assign(task, changes, { id, updated: now() });
  writeOpen(tasks);
  return task;
}

export function archive(ids) {
  const wanted = new Set(ids.map(normalizeId));
  const tasks = readOpen();
  const moving = tasks.filter((t) => wanted.has(t.id));
  if (!moving.length) return [];
  writeArchive([...readArchive(), ...moving]);
  writeOpen(tasks.filter((t) => !wanted.has(t.id)));
  return moving.map((t) => t.id);
}

export const archiveDone = () =>
  archive(
    readOpen()
      .filter((t) => t.status === 'Done')
      .map((t) => t.id),
  );

export function restore(id) {
  id = normalizeId(id);
  const archived = readArchive();
  const task = archived.find((t) => t.id === id);
  if (!task) throw new Error(`No archived task ${id}`);
  writeOpen([...readOpen(), task]);
  writeArchive(archived.filter((t) => t.id !== id));
  return task;
}

/** Case-insensitive search over id, title, labels and texts; open tasks first */
export function search(query, { archived = true, limit = 30 } = {}) {
  const q = query.toLowerCase();
  const hit = (t) => [t.id, t.title, t.description, t.notes, t.summary, ...(t.labels ?? [])].some((v) => v?.toLowerCase().includes(q));
  const open = readOpen().filter(hit);
  const old = archived ? readArchive().filter(hit).reverse() : [];
  return [...open.map((task) => ({ task, archived: false })), ...old.map((task) => ({ task, archived: true }))].slice(0, limit);
}

export const docList = () =>
  existsSync(DOCS)
    ? readdirSync(DOCS)
        .filter((name) => name.endsWith('.md'))
        .sort()
        .map((name) => ({
          id: name.slice(0, 7),
          file: name,
          title: readFileSync(resolve(DOCS, name), 'utf8').match(/^# (.+)$/m)?.[1] ?? name,
        }))
    : [];

export function readDoc(id) {
  const doc = docList().find((d) => d.id === id.toLowerCase() || d.file === id);
  return doc ? { ...doc, text: readFileSync(resolve(DOCS, doc.file), 'utf8') } : null;
}
