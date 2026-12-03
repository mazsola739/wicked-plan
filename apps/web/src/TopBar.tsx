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
        <LangSwitch />
      </span>
    </nav>
  );
}
