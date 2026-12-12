import { useId, useState } from 'react';
import { hasValue } from '../data/content';
import type { ResearchType } from '../types/research';
import { useCopy } from '../hooks/useCopy';
import { CheckIcon, CopyIcon, QuoteIcon } from './Icons';
import './CitePanel.css';

/** "Navjot Singh Chahal" -> "Chahal, Navjot Singh" (BibTeX author order). */
function bibAuthor(name: string): string {
  const parts = name.trim().split(/\s+/);
  if (parts.length < 2) return name;
  const last = parts.pop();
  return `${last}, ${parts.join(' ')}`;
}

/** Escapes characters with special meaning in BibTeX field values. */
function bibEscape(value: string): string {
  return value.replace(/([&%$#_{}])/g, '\\$1');
}

function toBibtex(item: ResearchType): string {
  const lastName = (item.authors[0] ?? 'anon').trim().split(/\s+/).pop() ?? 'anon';
  const firstWord =
    item.title
      .toLowerCase()
      .split(/[^a-z0-9]+/)
      .find((w) => w.length > 3) ?? 'work';
  const key = `${lastName.toLowerCase().replace(/[^a-z0-9]/g, '')}${item.year}${firstWord}`;
  const url = [item.paperUrl, item.codeUrl].find((u) => hasValue(u) && /^https?:\/\//.test(u));

  const fields: [string, string | undefined][] = [
    ['title', item.title],
    ['author', item.authors.map(bibAuthor).join(' and ')],
    ['year', String(item.year)],
    ['howpublished', item.venue],
    ['url', url],
  ];
  const body = fields
    .filter(([, value]) => hasValue(value))
    .map(([field, value]) => `  ${field} = {${field === 'url' ? value : bibEscape(value ?? '')}}`)
    .join(',\n');
  return `@misc{${key},\n${body}\n}`;
}

/** "Cite" toggle that reveals a copyable BibTeX entry, as on academic sites. */
const CitePanel: React.FC<{ item: ResearchType }> = ({ item }) => {
  const [open, setOpen] = useState(false);
  const { copied, copy } = useCopy();
  const panelId = useId();
  const bibtex = toBibtex(item);

  return (
    <>
      <button
        type="button"
        className="link-btn"
        aria-expanded={open}
        aria-controls={panelId}
        onClick={() => setOpen((v) => !v)}
      >
        <QuoteIcon size={15} /> Cite
      </button>
      {open && (
        <div id={panelId} className="cite-panel">
          <pre>
            <code>{bibtex}</code>
          </pre>
          <button type="button" className="cite-copy" onClick={() => copy(bibtex)}>
            {copied ? <CheckIcon size={15} /> : <CopyIcon size={15} />}
            {copied ? 'Copied' : 'Copy BibTeX'}
          </button>
        </div>
      )}
    </>
  );
};

export default CitePanel;
