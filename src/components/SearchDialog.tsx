import { useEffect, useMemo, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { experience, projects, research } from '../data/content';
import { SearchIcon } from './Icons';
import './SearchDialog.css';

interface SearchEntry {
  kind: 'Page' | 'Research' | 'Project' | 'Experience';
  title: string;
  detail: string;
  to: string;
  haystack: string;
}

const PAGES: SearchEntry[] = [
  ['Home', '/'],
  ['Research', '/research'],
  ['Projects', '/projects'],
  ['Experience', '/experience'],
  ['Resume', '/resume'],
].map(([title, to]) => ({ kind: 'Page', title, detail: to, to, haystack: title.toLowerCase() }));

const ENTRIES: SearchEntry[] = [
  ...PAGES,
  ...research.map((r) => ({
    kind: 'Research' as const,
    title: r.title,
    detail: `${r.year} · ${r.venue}`,
    to: `/research#research-${r.id}`,
    haystack: `${r.title} ${r.venue} ${r.tags.join(' ')} ${r.description}`.toLowerCase(),
  })),
  ...projects.map((p) => ({
    kind: 'Project' as const,
    title: p.title,
    detail: `${p.year} · ${p.status}`,
    to: `/projects#project-${p.id}`,
    haystack: `${p.title} ${p.tags.join(' ')} ${p.description}`.toLowerCase(),
  })),
  ...experience.map((e) => ({
    kind: 'Experience' as const,
    title: e.role,
    detail: `${e.company} · ${e.startDate} – ${e.endDate}`,
    to: `/experience#experience-${e.id}`,
    haystack: `${e.role} ${e.company} ${e.technologies.join(' ')} ${e.description}`.toLowerCase(),
  })),
];

function search(query: string): SearchEntry[] {
  const terms = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (terms.length === 0) return ENTRIES.slice(0, 8);
  return ENTRIES.filter((entry) => terms.every((term) => entry.haystack.includes(term))).slice(0, 12);
}

interface SearchDialogProps {
  open: boolean;
  onClose: () => void;
}

/** Site-wide quick search (⌘K / Ctrl+K / "/"), built on the native <dialog>. */
const SearchDialog: React.FC<SearchDialogProps> = ({ open, onClose }) => {
  const dialogRef = useRef<HTMLDialogElement>(null);
  const [query, setQuery] = useState('');
  const [active, setActive] = useState(0);
  const navigate = useNavigate();
  const results = useMemo(() => search(query), [query]);

  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;
    if (open && !dialog.open) dialog.showModal();
    if (!open && dialog.open) dialog.close();
  }, [open]);

  const choose = (entry: SearchEntry | undefined) => {
    if (!entry) return;
    onClose();
    setQuery('');
    setActive(0);
    navigate(entry.to);
  };

  const onKeyDown = (event: React.KeyboardEvent) => {
    // Handled explicitly: the native dialog's own Esc handling is not
    // reliable here (e.g. Chrome may skip it for dialogs opened by a shortcut).
    if (event.key === 'Escape') {
      event.preventDefault();
      onClose();
    } else if (event.key === 'ArrowDown') {
      event.preventDefault();
      setActive((i) => Math.min(i + 1, results.length - 1));
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      setActive((i) => Math.max(i - 1, 0));
    } else if (event.key === 'Enter') {
      event.preventDefault();
      choose(results[active]);
    }
  };

  return (
    <dialog
      ref={dialogRef}
      className="search-dialog"
      aria-label="Search the site"
      onClose={onClose}
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
      onClick={(event) => {
        // A click on the backdrop lands on the <dialog> element itself.
        if (event.target === dialogRef.current) onClose();
      }}
    >
      <div className="search-panel" onKeyDown={onKeyDown}>
        <div className="search-input-row">
          <SearchIcon size={18} />
          <input
            className="search-input"
            type="text"
            role="combobox"
            aria-expanded="true"
            aria-autocomplete="list"
            autoComplete="off"
            spellCheck={false}
            placeholder="Search research, projects, experience…"
            value={query}
            autoFocus
            aria-controls="search-results"
            aria-activedescendant={results[active] ? `search-option-${active}` : undefined}
            onChange={(event) => {
              setQuery(event.target.value);
              setActive(0);
            }}
          />
          <button type="button" className="search-esc" onClick={onClose} aria-label="Close search">
            <kbd>Esc</kbd>
          </button>
        </div>
        <ul id="search-results" className="search-results" role="listbox" aria-label="Results">
          {results.length === 0 && <li className="search-empty">No matches for “{query}”.</li>}
          {results.map((entry, index) => (
            <li
              key={`${entry.kind}-${entry.to}`}
              id={`search-option-${index}`}
              role="option"
              aria-selected={index === active}
              className={`search-result ${index === active ? 'active' : ''}`}
              onMouseEnter={() => setActive(index)}
              onClick={() => choose(entry)}
            >
              <span className="search-kind">{entry.kind}</span>
              <span className="search-text">
                <span className="search-title">{entry.title}</span>
                <span className="search-detail">{entry.detail}</span>
              </span>
            </li>
          ))}
        </ul>
        <p className="search-hint">
          <kbd>↑</kbd> <kbd>↓</kbd> to move · <kbd>Enter</kbd> to open
        </p>
      </div>
    </dialog>
  );
};

export default SearchDialog;
