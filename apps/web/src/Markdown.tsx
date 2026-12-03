// A small Markdown reader for the pages in docs/show: headings, paragraphs, bullet and numbered
// lists (nested by indent), tables, and **bold**, `code` and [links] inside the text. Nothing
// else is needed there, so nothing else is read.

import type { ReactNode } from 'react';

type Node =
  | { key: string; type: 'heading'; level: number; text: string }
  | { key: string; type: 'paragraph'; text: string }
  | { key: string; type: 'list'; ordered: boolean; items: { key: string; text: string; kids: Node[] }[] }
  | { key: string; type: 'table'; head: string[]; rows: { key: string; cells: string[] }[] };

const ITEM = /^(\s*)([-*]|\d+\.)\s+(.*)$/;
const indentOf = (line: string) => line.length - line.trimStart().length;
const cells = (line: string) =>
  line
    .trim()
    .replace(/^\||\|$/g, '')
    .split('|')
    .map((c) => c.trim());

/** Reads the lines into blocks. `n` numbers the blocks, so each one has a stable key. */
function parse(lines: string[], n: { v: number }): Node[] {
  const out: Node[] = [];
  const key = () => `n${n.v++}`;
  let i = 0;
  while (i < lines.length) {
    const line = lines[i] ?? '';
    const head = /^(#{1,6})\s+(.*)$/.exec(line);
    if (!line.trim()) {
      i++;
    } else if (head) {
      out.push({ key: key(), type: 'heading', level: (head[1] ?? '#').length, text: head[2] ?? '' });
      i++;
    } else if (line.trimStart().startsWith('|')) {
      const rows: string[][] = [];
      while (i < lines.length && (lines[i] ?? '').trimStart().startsWith('|')) {
        const row = lines[i] ?? '';
        if (!/^\s*\|[\s:|-]+\|\s*$/.test(row)) rows.push(cells(row));
        i++;
      }
      out.push({
        key: key(),
        type: 'table',
        head: rows[0] ?? [],
        rows: rows.slice(1).map((r) => ({ key: key(), cells: r })),
      });
    } else if (ITEM.test(line)) {
      const base = indentOf(line);
      const ordered = /^\s*\d/.test(line);
      const items: { key: string; text: string; rest: string[] }[] = [];
      while (i < lines.length) {
        const next = lines[i] ?? '';
        const m = ITEM.exec(next);
        if (!next.trim() || indentOf(next) < base) break;
        if (indentOf(next) === base) {
          if (!m) break;
          items.push({ key: key(), text: m[3] ?? '', rest: [] });
        } else if (items.length) {
          // Deeper than the list: a nested list, or the wrapped rest of the item's text.
          items[items.length - 1]?.rest.push(next);
        }
        i++;
      }
      out.push({
        key: key(),
        type: 'list',
        ordered,
        items: items.map((it) => {
          const text = [it.text];
          const kids = it.rest.findIndex((l) => ITEM.test(l));
          if (kids < 0) text.push(...it.rest.map((l) => l.trim()));
          else text.push(...it.rest.slice(0, kids).map((l) => l.trim()));
          return { key: it.key, text: text.join(' '), kids: kids < 0 ? [] : parse(it.rest.slice(kids), n) };
        }),
      });
    } else {
      const text: string[] = [];
      while (i < lines.length) {
        const next = lines[i] ?? '';
        if (!next.trim() || /^#{1,6}\s/.test(next) || next.trimStart().startsWith('|') || ITEM.test(next)) break;
        text.push(next.trim());
        i++;
      }
      out.push({ key: key(), type: 'paragraph', text: text.join(' ') });
    }
  }
  return out;
}

/** What a link points to: another record page, one of our rules pages, or nowhere we can follow. */
export type LinkTarget = { page: string } | { game: string } | null;

export function linkTarget(href: string): LinkTarget {
  const file = href.split('#')[0] ?? '';
  const game = /^\.\.\/games\/([a-z0-9-]+)\.md$/.exec(file);
  if (game) return { game: game[1] ?? '' };
  const page = /^([A-Za-z0-9-]+)\.md$/.exec(file);
  if (page) return { page: page[1] === 'README' ? '' : (page[1] ?? '') };
  return null;
}

export type Links = {
  /** The address of a record page. */
  page: (id: string) => string;
  /** A game we have: opens it. */
  play: (id: string) => void;
  /** Whether a rules page of ours is a game one can play. */
  playable: (id: string) => boolean;
};

function inline(text: string, links: Links, prefix: string): ReactNode[] {
  return text.split(/(\*\*.+?\*\*|`[^`]+`|\[[^\]]+\]\([^)]+\))/).map((part, i) => {
    const key = `${prefix}${i}`;
    if (part.startsWith('**') && part.endsWith('**') && part.length > 4) {
      return <strong key={key}>{inline(part.slice(2, -2), links, `${key}.`)}</strong>;
    }
    if (part.startsWith('`') && part.endsWith('`') && part.length > 2) return <code key={key}>{part.slice(1, -1)}</code>;
    const link = /^\[([^\]]+)\]\(([^)]+)\)$/.exec(part);
    if (!link) return part;
    const label = link[1] ?? '';
    const target = linkTarget(link[2] ?? '');
    if (target && 'page' in target) {
      return (
        <a key={key} href={links.page(target.page)}>
          {label}
        </a>
      );
    }
    if (target && 'game' in target && links.playable(target.game)) {
      return (
        <button key={key} type="button" className="md-link" onClick={() => links.play(target.game)}>
          {label}
        </button>
      );
    }
    return label;
  });
}

function render(nodes: Node[], links: Links): ReactNode[] {
  return nodes.map((node) => {
    switch (node.type) {
      case 'heading': {
        // The page's own title is shown by the Rules view; the sections start one level lower.
        const Tag = `h${Math.min(node.level + 1, 6)}` as 'h2';
        return <Tag key={node.key}>{inline(node.text, links, `${node.key}.`)}</Tag>;
      }
      case 'paragraph':
        return <p key={node.key}>{inline(node.text, links, `${node.key}.`)}</p>;
      case 'list': {
        const Tag = node.ordered ? 'ol' : 'ul';
        return (
          <Tag key={node.key}>
            {node.items.map((it) => (
              <li key={it.key}>
                {inline(it.text, links, `${it.key}.`)}
                {render(it.kids, links)}
              </li>
            ))}
          </Tag>
        );
      }
      case 'table':
        return (
          <div key={node.key} className="md-table">
            <table>
              <thead>
                <tr>
                  {node.head.map((c) => (
                    <th key={c}>{inline(c, links, `${node.key}h.`)}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {node.rows.map((row) => (
                  <tr key={row.key}>
                    {row.cells.map((c, i) => (
                      <td key={`${row.key}.${node.head[i] ?? i}`}>{inline(c, links, `${row.key}.${i}.`)}</td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        );
      default:
        return null;
    }
  });
}

/** The page's title: its first "# " line. The rest of the text is read without it. */
export function splitTitle(md: string): { title: string; body: string } {
  const lines = md.split(/\r?\n/);
  const at = lines.findIndex((l) => /^#\s+/.test(l));
  if (at < 0) return { title: '', body: md };
  return { title: (lines[at] ?? '').replace(/^#\s+/, ''), body: lines.slice(at + 1).join('\n') };
}

export function Markdown({ text, links }: { text: string; links: Links }) {
  return <>{render(parse(text.split(/\r?\n/), { v: 0 }), links)}</>;
}
