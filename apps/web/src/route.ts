// The one route the page has besides the picker and a game: the Rules view, at the hash
// "#/rules" (the overview) or "#/rules/<page id>" (one game's or season's page). A hash needs no
// server, so it works on GitHub Pages, and the browser's Back button steps between pages.

import { useSyncExternalStore } from 'react';

const subscribe = (notify: () => void) => {
  window.addEventListener('hashchange', notify);
  return () => window.removeEventListener('hashchange', notify);
};

/** The Rules page named in the address: '' for the overview, an id for a page, null on any other view. */
export function useRulesPage(): string | null {
  const hash = useSyncExternalStore(subscribe, () => window.location.hash);
  if (hash !== '#/rules' && !hash.startsWith('#/rules/')) return null;
  return decodeURIComponent(hash.slice('#/rules/'.length));
}

// Leaving the Rules view by a link like "#games" shows the picker, which then scrolls to that part.
let leftRules = false;
export const markLeftRules = () => {
  leftRules = true;
};
export function takeLeftRules(): boolean {
  const was = leftRules;
  leftRules = false;
  return was;
}

/** The developer page named in the address ("#/dev", "#/dev/lab" …): '' for the index, null elsewhere. */
export function useDevPage(): string | null {
  const hash = useSyncExternalStore(subscribe, () => window.location.hash);
  if (hash !== '#/dev' && !hash.startsWith('#/dev/')) return null;
  return decodeURIComponent(hash.slice('#/dev/'.length));
}

export const rulesHref = (id = '') => (id ? `#/rules/${encodeURIComponent(id)}` : '#/rules');
