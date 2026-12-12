import { Fragment, Suspense, lazy, useMemo } from 'react';
import CitePanel from '../components/CitePanel';
import FilterBar from '../components/FilterBar';
import { about, hasValue, research, tagCounts } from '../data/content';
import { useContentFilter } from '../hooks/useContentFilter';
import type { ResearchType } from '../types/research';
import { resolveUrl } from '../utils/resolveUrl';
import './PageCommon.css';
import LinkedText from '../components/LinkedText';

const MediaBlockComponent = lazy(() => import('../components/MediaBlock'));

const filterOptions = {
  text: (r: ResearchType) => `${r.title} ${r.venue} ${r.description} ${r.abstract} ${r.authors.join(' ')}`,
  tags: (r: ResearchType) => r.tags,
};

/** Author list with the site owner's name emphasised. */
const Authors: React.FC<{ authors: string[] }> = ({ authors }) => (
  <p className="card-authors">
    {authors.map((name, i) => (
      <Fragment key={name}>
        {i > 0 && ', '}
        {name === about.name ? <span className="author-self">{name}</span> : name}
      </Fragment>
    ))}
  </p>
);

const ResearchComponent: React.FC = () => {
  const filter = useContentFilter(research, filterOptions);
  const tags = useMemo(() => tagCounts(research, (r) => r.tags), []);

  return (
    <div className="page">
      <title>{`Research · ${about.name}`}</title>
      <header className="page-header">
        <h1 className="page-title">Research</h1>
        <p className="page-subtitle">Ongoing and completed research in robotics, quantum hardware and autonomous systems.</p>
      </header>

      <FilterBar
        label="research"
        query={filter.query}
        onQueryChange={filter.setQuery}
        tags={tags}
        activeTags={filter.activeTags}
        onToggleTag={filter.toggleTag}
        resultCount={filter.filtered.length}
        totalCount={research.length}
        isFiltered={filter.isFiltered}
        onClear={filter.clear}
      />

      {filter.filtered.length === 0 ? (
        <p className="empty-state">No research matches these filters.</p>
      ) : (
        <div className="card-list">
          {filter.filtered.map((item) => (
            <article key={item.id} id={`research-${item.id}`} className="card">
              {item.media.length > 0 && (
                <Suspense fallback={<div className="media-skeleton" />}>
                  <MediaBlockComponent media={item.media} title={item.title} />
                </Suspense>
              )}
              <div className="card-body">
                <div className="card-header-row">
                  <h2 className="card-title">{item.title}</h2>
                  <span className="card-year">{item.year}</span>
                </div>
                {item.badge && <span className="badge-highlight">{item.badge}</span>}
                <p className="card-venue">
                  <LinkedText text={item.venue} />
                </p>
                <Authors authors={item.authors} />
                <p className="card-desc">
                  <LinkedText text={item.description} />
                </p>
                <details className="card-abstract">
                  <summary>Abstract</summary>
                  <p>
                    <LinkedText text={item.abstract} />
                  </p>
                </details>
                <div className="tag-list">
                  {item.tags.map((tag) => (
                    <span key={tag} className="tag">
                      {tag}
                    </span>
                  ))}
                </div>
                <div className="card-links">
                  {hasValue(item.paperUrl) && (
                    <a href={resolveUrl(item.paperUrl)} target="_blank" rel="noopener noreferrer" className="link-btn">
                      📄 Paper
                    </a>
                  )}
                  {hasValue(item.codeUrl) && (
                    <a href={resolveUrl(item.codeUrl)} target="_blank" rel="noopener noreferrer" className="link-btn">
                      💻 Code
                    </a>
                  )}
                  <CitePanel item={item} />
                </div>
              </div>
            </article>
          ))}
        </div>
      )}
    </div>
  );
};

export default ResearchComponent;
