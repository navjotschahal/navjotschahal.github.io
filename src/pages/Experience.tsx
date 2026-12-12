import { Suspense, lazy } from 'react';
import { about, duration, experience, hasValue } from '../data/content';
import './PageCommon.css';
import './Experience.css';
import LinkedText from '../components/LinkedText';

const MediaBlockComponent = lazy(() => import('../components/MediaBlock'));

const ExperienceComponent: React.FC = () => (
  <div className="page">
    <title>{`Experience · ${about.name}`}</title>
    <header className="page-header">
      <h1 className="page-title">Experience</h1>
      <p className="page-subtitle">Research, teaching and industry roles.</p>
    </header>
    <ol className="timeline">
      {experience.map((item) => {
        const length = duration(item.startDate, item.endDate);
        const current = /present/i.test(item.endDate);
        return (
          <li key={item.id} id={`experience-${item.id}`} className="timeline-item">
            <span className={`timeline-dot ${current ? 'current' : ''}`} aria-hidden="true" />
            <article className="card">
              {item.media.length > 0 && (
                <Suspense fallback={<div className="media-skeleton" />}>
                  <MediaBlockComponent media={item.media} title={item.role} />
                </Suspense>
              )}
              <div className="card-body">
                <div className="card-header-row">
                  <div>
                    {item.badge && <span className="badge-highlight">{item.badge}</span>}
                    <h2 className="card-title">
                      <LinkedText text={item.role} />
                    </h2>
                    <p className="exp-company">
                      <LinkedText text={item.company} />
                      {hasValue(item.location) && <span className="exp-location"> — {item.location}</span>}
                    </p>
                  </div>
                  <div className="exp-dates">
                    <span className="card-year">
                      {item.startDate} – {item.endDate}
                    </span>
                    {length && <span className="exp-duration">{length}</span>}
                    <span className="exp-type">{item.type}</span>
                  </div>
                </div>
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
                  {item.technologies.map((t) => (
                    <span key={t} className="tag">
                      {t}
                    </span>
                  ))}
                </div>
              </div>
            </article>
          </li>
        );
      })}
    </ol>
  </div>
);

export default ExperienceComponent;
