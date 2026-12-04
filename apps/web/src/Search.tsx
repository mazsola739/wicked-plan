import { useRef } from 'react';
import { useKeys } from './games/common';
import { t } from './i18n';

/** The search field of the picker and of the Rules list; "/" jumps to it on a keyboard. */
export function Search({ value, onChange, label = 'Search games' }: { value: string; onChange: (q: string) => void; label?: string }) {
  const input = useRef<HTMLInputElement>(null);
  useKeys((key) => {
    if (key !== '/') return false;
    input.current?.focus();
    return true;
  });
  return (
    <label className="search">
      <svg className="search-icon" viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="10.5" cy="10.5" r="6.5" />
        <path d="M15.5 15.5 L21 21" />
      </svg>
      <input
        ref={input}
        type="search"
        value={value}
        placeholder={t(label)}
        aria-label={t(label)}
        onChange={(e) => onChange(e.target.value)}
      />
      <kbd className="key-hint search-key">/</kbd>
    </label>
  );
}
