// The top bar of the picker and the Rules view: the brand, the in-page links, Rules, and EN / HU.

import { Grin } from './Emblem';
import { type Lang, setLang, t, useLang } from './i18n';
import { rulesHref } from './route';
import './Rules.css';

/** EN / HU in the top bar. */
function LangSwitch() {
  const lang = useLang();
  const pick = (l: Lang) => (
    <button type="button" className="lang-btn" aria-pressed={lang === l} onClick={() => setLang(l)}>
      {l.toUpperCase()}
    </button>
  );
  return (
    <fieldset className="lang-switch">
      <legend className="sr-only">{t('Language')}</legend>
      {pick('en')}
      {pick('hu')}
    </fieldset>
  );
}

// The owner's door to Pandemonium, the developer pages (docs/dev.md): an ∞ that opens them in a
// window of their own. Only on the dev server, and not for friends who come in through the tunnel.
const showDoor = import.meta.env.DEV && !location.hostname.endsWith('trycloudflare.com');

function DevDoor() {
  if (!showDoor) return null;
  const open = () => window.open(`${location.origin}${location.pathname}#/dev`, 'wicked-plan-pandemonium', 'popup,width=1440,height=900');
  return (
    <button
      type="button"
      className="dev-door"
      title="Pandemonium (developer pages)"
      aria-label="Pandemonium, the developer pages"
      onClick={open}
    >
      ∞
    </button>
  );
}

export function TopBar({ rules = false }: { rules?: boolean }) {
  // From the Rules view the in-page links bring the picker back first (the picker scrolls to its part).
  return (
    <nav className="topbar">
      <a className="brand" href="#top" aria-label={t('Wicked Plan, top of the page')}>
        <Grin className="brand-grin" />
        <span>Wicked Plan</span>
      </a>
      <span className="topnav">
        <a href="#how">{t('How it works')}</a>
        <a href="#games">{t('Games')}</a>
        <a className="topnav-keep" href={rulesHref()} aria-current={rules ? 'page' : undefined}>
          {t('Rules')}
        </a>
        <DevDoor />
        <LangSwitch />
      </span>
    </nav>
  );
}
