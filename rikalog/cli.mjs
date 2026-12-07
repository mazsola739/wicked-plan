// Rikalog CLI for people and agents: `bun rikalog <command>`; short plain-text output to keep tokens low.
import { parseArgs } from 'node:util';

import {
  archive,
  archiveDone,
  create,
  docList,
  find,
  normalizeId,
  PRIORITIES,
  readDoc,
  readOpen,
  restore,
  STATUSES,
  search,
  update,
} from './store.mjs';

const HELP = `Usage: bun rikalog <command> [options]

  list [--status S] [--label L] [--priority P]  open tasks, one line each
  view ID                               one task (open or archived)
  add --title T [--parent ID] [--priority high|medium|low] [--label L]... [--desc D] [--ac TEXT]...
  edit ID [--title T] [--status S] [--priority P] [--label L]... [--desc D] [--plan P]
          [--ac TEXT]... (adds criteria) [--check N,N] [--uncheck N,N] [--check-dod N,N]
          [--notes TEXT] (appends a paragraph) [--summary TEXT] [--assignee NAME]
  start ID / done ID                    set status In Progress / Done
  archive ID... / archive-done / restore ID
  search TEXT [--open]                  open tasks first, then the archive
  docs                                  design docs in rikalog/docs/, one line each
  doc DOC-ID                            its sections with their sizes (read one, not the whole doc)
  doc DOC-ID --section S                one section: its number ("2"), or words of its title
  doc DOC-ID --all                      the whole doc

Statuses: ${STATUSES.join(', ')}. Ids: TASK-012.01 or 12.01.`;

const { positionals, values } = parseArgs({
  allowPositionals: true,
  options: {
    title: { type: 'string' },
    status: { type: 'string' },
    priority: { type: 'string' },
    label: { type: 'string', multiple: true },
    parent: { type: 'string' },
    desc: { type: 'string' },
    plan: { type: 'string' },
    ac: { type: 'string', multiple: true },
    check: { type: 'string' },
    uncheck: { type: 'string' },
    'check-dod': { type: 'string' },
    notes: { type: 'string' },
    summary: { type: 'string' },
    assignee: { type: 'string' },
    open: { type: 'boolean' },
    section: { type: 'string' },
    all: { type: 'boolean' },
    help: { type: 'boolean', short: 'h' },
  },
});
const [command, ...args] = positionals;

/** Splits a doc at its `## ` headings; the text before the first one is the intro */
function sections(text) {
  const parts = [{ title: 'Intro', lines: [] }];
  for (const row of text.split('\n')) {
    if (row.startsWith('## ')) parts.push({ title: row.slice(3).trim(), lines: [row] });
    else parts.at(-1).lines.push(row);
  }
  return parts.filter((p) => p.lines.join('').trim());
}

function showDoc(doc) {
  const parts = sections(doc.text);
  if (values.all) return console.log(doc.text);
  if (!values.section) {
    const toc = parts.map((p, i) => `  [${i}] ${p.title} (${p.lines.join('\n').length} chars)`);
    return console.log(
      [
        `${doc.id} ${doc.title} (${doc.text.length} chars)`,
        ...toc,
        `Read one: bun rikalog doc ${doc.id} --section <[n], number or title words>`,
      ].join('\n'),
    );
  }
  const wanted = values.section.toLowerCase();
  const part =
    parts.find((p) => p.title.startsWith(`${wanted}.`)) ??
    (/^\[\d+\]$/.test(wanted) ? parts[Number(wanted.slice(1, -1))] : undefined) ??
    parts.find((p) => p.title.toLowerCase().includes(wanted));
  if (!part) throw new Error(`No section "${values.section}" in ${doc.id}. Run: bun rikalog doc ${doc.id}`);
  console.log(part.lines.join('\n').trim());
}

const progress = (list) => (list?.length ? ` (ac ${list.filter((c) => c.done).length}/${list.length})` : '');
const line = (t, archived) =>
  `${t.id} [${t.status}${archived ? ', archived' : ''}]${t.priority ? ` ${t.priority.toUpperCase()}` : ''} ${t.title}${progress(t.ac)}`;

function show({ task: t, archived }) {
  const out = [
    `# ${t.id} ${t.title}`,
    `status: ${t.status}${archived ? ' (archived, read-only)' : ''}${t.priority ? ` · priority: ${t.priority}` : ''}${t.parent ? ` · parent: ${t.parent}` : ''}`,
  ];
  const meta = [
    ['labels', t.labels],
    ['depends', t.dependencies],
    ['assignee', t.assignee],
    ['references', t.references],
    ['docs', t.documentation],
  ];
  for (const [name, v] of meta) if (v?.length) out.push(`${name}: ${v.join(', ')}`);
  const subs = readOpen().filter((s) => s.parent === t.id);
  if (subs.length) out.push(`subtasks: ${subs.map((s) => `${s.id} [${s.status}]`).join(', ')}`);
  const checks = (name, list) =>
    list?.length && out.push('', `## ${name}`, ...list.map((c, i) => `- [${c.done ? 'x' : ' '}] ${i + 1}. ${c.text}`));
  const text = (name, v) => v && out.push('', `## ${name}`, v);
  text('Description', t.description);
  checks('Acceptance criteria', t.ac);
  text('Plan', t.plan);
  text('Notes', t.notes);
  text('Summary', t.summary);
  checks('Definition of done', t.dod);
  console.log(out.join('\n'));
}

const numbers = (v) => (v ? v.split(',').map((n) => Number(n) - 1) : []);
const setChecks = (list, on, off) => (list ?? []).map((c, i) => ({ ...c, done: on.includes(i) ? true : off.includes(i) ? false : c.done }));

function priority(v) {
  if (v && !PRIORITIES.includes(v)) throw new Error(`Priority must be one of: ${PRIORITIES.join(', ')}`);
  return v;
}

function edit(id) {
  const found = find(id);
  if (!found) throw new Error(`No task ${normalizeId(id)}`);
  const t = found.task;
  const changes = {};
  if (values.title) changes.title = values.title;
  if (values.status) changes.status = values.status;
  if (values.priority) changes.priority = priority(values.priority);
  if (values.label) changes.labels = values.label;
  if (values.desc) changes.description = values.desc;
  if (values.plan) changes.plan = values.plan;
  if (values.summary) changes.summary = values.summary;
  if (values.assignee) changes.assignee = [values.assignee];
  if (values.notes) changes.notes = t.notes ? `${t.notes}\n\n${values.notes}` : values.notes;
  if (values.ac || values.check || values.uncheck)
    changes.ac = [
      ...setChecks(t.ac, numbers(values.check), numbers(values.uncheck)),
      ...(values.ac ?? []).map((text) => ({ text, done: false })),
    ];
  if (values['check-dod']) changes.dod = setChecks(t.dod, numbers(values['check-dod']), []);
  const saved = update(id, changes);
  console.log(`updated ${line(saved)}`);
}

try {
  if (!command || values.help) console.log(HELP);
  else if (command === 'list') {
    const tasks = readOpen().filter(
      (t) =>
        (!values.status || t.status === values.status) &&
        (!values.label || values.label.some((l) => t.labels?.includes(l))) &&
        (!values.priority || t.priority === priority(values.priority)),
    );
    console.log(tasks.length ? tasks.map((t) => line(t)).join('\n') : '(no open tasks)');
  } else if (command === 'view') {
    const found = find(args[0] ?? '');
    if (!found) throw new Error(`No task ${args[0]}`);
    show(found);
  } else if (command === 'add') {
    const t = create({
      title: values.title,
      parent: values.parent,
      priority: priority(values.priority),
      labels: values.label,
      description: values.desc,
      ac: (values.ac ?? []).map((text) => ({ text, done: false })),
    });
    console.log(`created ${line(t)}`);
  } else if (command === 'edit') edit(args[0]);
  else if (command === 'start' || command === 'done')
    console.log(`updated ${line(update(args[0], { status: command === 'start' ? 'In Progress' : 'Done' }))}`);
  else if (command === 'archive') console.log(`archived: ${archive(args).join(', ') || '(none)'}`);
  else if (command === 'archive-done') {
    const ids = archiveDone();
    console.log(ids.length ? `archived ${ids.length}: ${ids.join(', ')}` : 'No Done tasks to archive.');
  } else if (command === 'restore') console.log(`restored ${line(restore(args[0]))}`);
  else if (command === 'search') {
    const hits = search(args.join(' '), { archived: !values.open });
    console.log(hits.length ? hits.map((h) => line(h.task, h.archived)).join('\n') : '(no match)');
  } else if (command === 'docs')
    console.log(
      docList()
        .map((d) => `${d.id} ${d.title}`)
        .join('\n'),
    );
  else if (command === 'doc') {
    const doc = readDoc(args[0] ?? '');
    if (!doc) throw new Error(`No doc ${args[0]}`);
    showDoc(doc);
  } else throw new Error(`Unknown command ${command}. Run: bun rikalog --help`);
} catch (error) {
  console.error(error.message);
  process.exit(1);
}
