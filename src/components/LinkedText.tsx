import { Fragment } from 'react';
import { organizations } from '../data/content';
import './LinkedText.css';

const escape = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

// Every alias, longest first, so "Figueroa GRASP Lab" wins over "Figueroa Lab".
const aliases = organizations
  .flatMap((org) => org.aliases.map((alias) => ({ alias, url: org.url, name: org.name })))
  .sort((a, b) => b.alias.length - a.alias.length);
const byAlias = new Map(aliases.map((a) => [a.alias.toLowerCase(), a]));
const pattern = aliases.length ? new RegExp(`(${aliases.map((a) => escape(a.alias)).join('|')})`, 'gi') : null;

/**
 * Plain text in which known organisation names (src/data/organizations.json)
 * become links to their official sites: a reference for readers and a
 * relevant outbound link for search engines. Do not use inside another link.
 */
const LinkedText: React.FC<{ text: string }> = ({ text }) => {
  if (!pattern) return <>{text}</>;
  const parts = text.split(pattern);
  return (
    <>
      {parts.map((part, i) => {
        const org = i % 2 === 1 ? byAlias.get(part.toLowerCase()) : undefined;
        return org ? (
          <a key={i} href={org.url} target="_blank" rel="noopener" className="org-link" title={`${org.name} — official site`}>
            {part}
          </a>
        ) : (
          <Fragment key={i}>{part}</Fragment>
        );
      })}
    </>
  );
};

export default LinkedText;
