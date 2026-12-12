import { Suspense, lazy, useMemo } from 'react';
import FilterBar from '../components/FilterBar';
import { about, hasValue, projectStatusOrder, projects, statusClass, tagCounts } from '../data/content';
import { useContentFilter } from '../hooks/useContentFilter';
import type { ProjectType } from '../types/project';
import { resolveUrl } from '../utils/resolveUrl';
import './PageCommon.css';
import LinkedText from '../components/LinkedText';

const MediaBlockComponent = lazy(() => import('../components/MediaBlock'));

const filterOptions = {
  text: (p: ProjectType) => `${p.title} ${p.description} ${p.highlights.join(' ')}`,
  tags: (p: ProjectType) => p.tags,
  facet: (p: ProjectType) => p.status,
};

const statuses = projectStatusOrder.filter((s) => projects.some((p) => p.status === s));

const ProjectsComponent: React.FC = () => {
  const filter = useContentFilter(projects, filterOptions);
  const tags = useMemo(() => tagCounts(projects, (p) => p.tags), []);

  return (
    <div className="page">
      <title>{`Projects · ${about.name}`}</title>
      <header className="page-header">
        <h1 className="page-title">Projects</h1>
        <p className="page-subtitle">Robotics, hardware acceleration, ML and systems projects.</p>
      </header>

      <FilterBar
        label="projects"
        query={filter.query}
        onQueryChange={filter.setQuery}
        tags={tags}
        activeTags={filter.activeTags}
        onToggleTag={filter.toggleTag}
        facets={statuses}
        activeFacet={filter.facet}
        onFacetChange={filter.setFacet}
        resultCount={filter.filtered.length}
        totalCount={projects.length}
        isFiltered={filter.isFiltered}
        onClear={filter.clear}
      />

      {filter.filtered.length === 0 ? (
        <p className="empty-state">No projects match these filters.</p>
      ) : (
        <div className="card-list">
          {filter.filtered.map((item) => (
            <article key={item.id} id={`project-${item.id}`} className="card">
              {item.media.length > 0 && (
                <Suspense fallback={<div className="media-skeleton" />}>
                  <MediaBlockComponent media={item.media} title={item.title} />
                </Suspense>
              )}
              <div className="card-body">
                <div className="card-header-row">
                  <h2 className="card-title">{item.title}</h2>
                  <span className={`card-status ${statusClass(item.status)}`}>
                    {item.status} · {item.year}
                  </span>
                </div>
                {item.badge && <span className="badge-highlight">{item.badge}</span>}
                <p className="card-desc">
                  <LinkedText text={item.description} />
                </p>
                {item.highlights.length > 0 && (
                  <ul className="card-highlights">
                    {item.highlights.map((h) => (
                      <li key={h}>{h}</li>
                    ))}
                  </ul>
                )}
                <div className="tag-list">
                  {item.tags.map((tag) => (
                    <span key={tag} className="tag">
                      {tag}
                    </span>
                  ))}
                </div>
                <div className="card-links">
                  {hasValue(item.githubUrl) && (
                    <a href={resolveUrl(item.githubUrl)} target="_blank" rel="noopener noreferrer" className="link-btn">
                      💻 GitHub
                    </a>
                  )}
                  {hasValue(item.liveUrl) && (
                    <a href={resolveUrl(item.liveUrl)} target="_blank" rel="noopener noreferrer" className="link-btn">
                      🌐 Live
                    </a>
                  )}
                  {hasValue(item.reportUrl) && (
                    <a href={resolveUrl(item.reportUrl)} target="_blank" rel="noopener noreferrer" className="link-btn">
                      📄 Report
                    </a>
                  )}
                </div>
              </div>
            </article>
          ))}
        </div>
      )}
    </div>
  );
};

export default ProjectsComponent;
