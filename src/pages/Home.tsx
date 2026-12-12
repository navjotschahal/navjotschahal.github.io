import { Suspense, lazy, useState } from 'react';
import { Link } from 'react-router';
import AdaptiveImage from '../components/AdaptiveImage';
import { CheckIcon, CopyIcon, DownloadIcon } from '../components/Icons';
import NewsList from '../components/NewsList';
import SocialLinks from '../components/SocialLinks';
import {
  about,
  duration,
  experience,
  hasValue,
  initials,
  projects,
  research,
  statusClass,
} from '../data/content';
import { useCopy } from '../hooks/useCopy';
import { resolveUrl } from '../utils/resolveUrl';
import './PageCommon.css';
import './Home.css';
import LinkedText from '../components/LinkedText';

// Defer Swiper (heavy) off the initial paint — the media showcases are below
// the hero fold, so the carousel bundle loads after the page is interactive.
const MediaBlockComponent = lazy(() => import('../components/MediaBlock'));

const FEATURED_MEDIA = 2;
const PREVIEW_RESEARCH = 3;
const PREVIEW_PROJECTS = 6;
const PREVIEW_EXPERIENCE = 3;
/** Featured carousels: full width on narrow screens, half the content column otherwise. */
const FEATURE_MEDIA_SIZES = '(max-width: 900px) 100vw, 500px';

const FOCUS_AREAS = [
  {
    icon: '🤖',
    title: 'Robotics & Autonomous Systems',
    text: 'Proprioception sensing, MPC, SLAM, NeRF 3D perception, LiDAR/depth pipelines on NVIDIA Jetson with ROS2.',
  },
  {
    icon: '⚡',
    title: 'Heterogeneous Computing & FPGA',
    text: 'Custom FPGA kernels (Vitis HLS), CPU NEON intrinsics, OpenCL pipelines, RISC-V microprocessor design on Lattice FPGA.',
  },
  {
    icon: '🧠',
    title: 'ML / DNN & Quantum',
    text: 'DNN compression (pruning, quantization), transformer-based image enhancement, quantum algorithms on IBM hardware (Grover, Shor, QFT).',
  },
  {
    icon: '⚙️',
    title: 'Backend & Distributed Systems',
    text: 'Scala/Akka Actor systems for agentic AI, Java Spring Boot NLP automation, functional programming at UHG Optum Fortune-5 scale.',
  },
];

const badges = [...new Set(experience.map((e) => e.badge).filter(hasValue))];
const featuredResearch = research.filter((r) => r.media.length > 0).slice(0, FEATURED_MEDIA);
const featuredProjects = projects.filter((p) => p.media.length > 0).slice(0, FEATURED_MEDIA);

const HomeComponent: React.FC = () => {
  const [resumeMode, setResumeMode] = useState<'short' | 'comprehensive'>('short');
  const { copied, copy } = useCopy();

  const hasComprehensive = hasValue(about.comprehensiveResumeUrl);
  const isComprehensive = hasComprehensive && resumeMode === 'comprehensive';
  const resumeUrl = resolveUrl(isComprehensive ? about.comprehensiveResumeUrl : about.resumeUrl);

  return (
    <div className="home-page">
      <title>{`${about.name} — Robotics & Systems Engineer`}</title>

      {/* ── HERO ── */}
      <section className="home-hero" aria-labelledby="home-name">
        <div className="home-avatar">
          {hasValue(about.avatar) ? (
            <AdaptiveImage
              src={about.avatar}
              sizes="(max-width: 680px) 160px, 200px"
              alt={about.name}
              decoding="async"
              fetchPriority="high"
              wrapperClassName="home-avatar-image"
            />
          ) : (
            <span>{initials(about.name)}</span>
          )}
        </div>
        <div className="home-intro">
          {badges.length > 0 && (
            <div className="home-badges">
              {badges.map((badge) => (
                <span key={badge} className="badge-highlight">
                  {badge}
                </span>
              ))}
            </div>
          )}
          <h1 id="home-name">{about.name}</h1>
          <p className="home-headline">{about.title}</p>
          <p className="home-tagline">{about.tagline}</p>
          <p className="home-bio">
            <LinkedText text={about.bio} />
          </p>

          {about.interests && about.interests.length > 0 && (
            <ul className="home-interests" aria-label="Research interests">
              {about.interests.map((interest) => (
                <li key={interest}>{interest}</li>
              ))}
            </ul>
          )}

          <div className="home-meta">
            {hasValue(about.location) && <span>📍 {about.location}</span>}
            {hasValue(about.email) && (
              <span className="home-email">
                ✉️ <a href={`mailto:${about.email}`}>{about.email}</a>
                <button
                  type="button"
                  className="copy-inline"
                  onClick={() => copy(about.email ?? '')}
                  aria-label={copied ? 'Email copied' : 'Copy email address'}
                  title={copied ? 'Copied' : 'Copy email'}
                >
                  {copied ? <CheckIcon size={14} /> : <CopyIcon size={14} />}
                </button>
              </span>
            )}
            {hasValue(about.phone) && <span>📞 {about.phone}</span>}
          </div>

          <SocialLinks />

          <div className="home-resume-actions">
            {hasComprehensive && (
              <div className="resume-toggle-group" role="group" aria-label="Resume format">
                <button
                  type="button"
                  className={`resume-toggle-button ${!isComprehensive ? 'active' : ''}`}
                  aria-pressed={!isComprehensive}
                  onClick={() => setResumeMode('short')}
                >
                  Short
                </button>
                <button
                  type="button"
                  className={`resume-toggle-button ${isComprehensive ? 'active' : ''}`}
                  aria-pressed={isComprehensive}
                  onClick={() => setResumeMode('comprehensive')}
                >
                  Comprehensive
                </button>
              </div>
            )}
            {hasValue(about.resumeUrl) && (
              <a href={resumeUrl} className="btn-primary" download>
                <DownloadIcon size={17} /> Download resume
              </a>
            )}
          </div>
        </div>
      </section>

      {/* ── NEWS ── */}
      <section className="home-section" aria-labelledby="news-heading">
        <div className="section-heading">
          <h2 id="news-heading">News</h2>
        </div>
        <NewsList />
      </section>

      {/* ── WHAT I DO ── */}
      <section className="home-section" aria-labelledby="focus-heading">
        <div className="section-heading">
          <h2 id="focus-heading">What I Do</h2>
        </div>
        <div className="highlights-grid">
          {FOCUS_AREAS.map((area) => (
            <div key={area.title} className="highlight-card">
              <div className="highlight-icon" aria-hidden="true">
                {area.icon}
              </div>
              <h3>{area.title}</h3>
              <p>{area.text}</p>
            </div>
          ))}
        </div>
      </section>

      {/* ── RESEARCH ── */}
      <section className="home-section" aria-labelledby="research-heading">
        <div className="section-heading">
          <h2 id="research-heading">Research</h2>
          <Link to="/research" className="see-all-link">
            All research →
          </Link>
        </div>
        {featuredResearch.map((item) => (
          <div key={item.id} className="home-feature">
            <div className="home-feature-copy">
              <p className="feature-kicker">Featured research</p>
              <h3>
                <Link to={`/research#research-${item.id}`}>{item.title}</Link>
              </h3>
              <p className="card-desc">
                <LinkedText text={item.description} />
              </p>
              <div className="tag-list">
                {item.tags.slice(0, 5).map((tag) => (
                  <span key={tag} className="tag">
                    {tag}
                  </span>
                ))}
              </div>
            </div>
            <div className="home-feature-media">
              <Suspense fallback={<div className="media-skeleton" />}>
                <MediaBlockComponent media={item.media} title={item.title} sizes={FEATURE_MEDIA_SIZES} />
              </Suspense>
            </div>
          </div>
        ))}
        <div className="preview-card-list">
          {research.slice(0, PREVIEW_RESEARCH).map((item) => (
            <Link key={item.id} to={`/research#research-${item.id}`} className="preview-card">
              <div className="preview-card-top">
                <h3>{item.title}</h3>
                <span className="card-year">{item.year}</span>
              </div>
              <p className="card-venue">{item.venue}</p>
              <p className="card-desc clamp-3">{item.description}</p>
            </Link>
          ))}
        </div>
      </section>

      {/* ── PROJECTS ── */}
      <section className="home-section" aria-labelledby="projects-heading">
        <div className="section-heading">
          <h2 id="projects-heading">Projects</h2>
          <Link to="/projects" className="see-all-link">
            All {projects.length} projects →
          </Link>
        </div>
        {featuredProjects.map((project) => (
          <div key={project.id} className="home-feature">
            <div className="home-feature-copy">
              <p className="feature-kicker">Featured project</p>
              <h3>
                <Link to={`/projects#project-${project.id}`}>{project.title}</Link>
              </h3>
              <p className="card-desc">{project.description}</p>
              <div className="tag-list">
                {project.tags.slice(0, 5).map((tag) => (
                  <span key={tag} className="tag">
                    {tag}
                  </span>
                ))}
              </div>
              {hasValue(project.githubUrl) && (
                <div className="card-links">
                  <a href={project.githubUrl} target="_blank" rel="noopener noreferrer" className="link-btn">
                    💻 GitHub
                  </a>
                </div>
              )}
            </div>
            <div className="home-feature-media">
              <Suspense fallback={<div className="media-skeleton" />}>
                <MediaBlockComponent media={project.media} title={project.title} sizes={FEATURE_MEDIA_SIZES} />
              </Suspense>
            </div>
          </div>
        ))}
        <div className="preview-card-list">
          {projects.slice(0, PREVIEW_PROJECTS).map((item) => (
            <Link key={item.id} to={`/projects#project-${item.id}`} className="preview-card">
              <div className="preview-card-top">
                <h3>{item.title}</h3>
                <span className={`card-status ${statusClass(item.status)}`}>{item.status}</span>
              </div>
              <p className="card-desc clamp-3">{item.description}</p>
              <div className="tag-list">
                {item.tags.slice(0, 4).map((tag) => (
                  <span key={tag} className="tag">
                    {tag}
                  </span>
                ))}
              </div>
            </Link>
          ))}
        </div>
      </section>

      {/* ── EXPERIENCE ── */}
      <section className="home-section" aria-labelledby="experience-heading">
        <div className="section-heading">
          <h2 id="experience-heading">Experience</h2>
          <Link to="/experience" className="see-all-link">
            Full timeline →
          </Link>
        </div>
        <div className="preview-card-list">
          {experience.slice(0, PREVIEW_EXPERIENCE).map((item) => (
            <Link key={item.id} to={`/experience#experience-${item.id}`} className="preview-card">
              <div className="preview-card-top">
                <h3>{item.role}</h3>
              </div>
              <p className="exp-company">{item.company}</p>
              <p className="card-year">
                {item.startDate} – {item.endDate}
                {duration(item.startDate, item.endDate) && ` · ${duration(item.startDate, item.endDate)}`}
              </p>
              <p className="card-desc clamp-3">{item.description}</p>
            </Link>
          ))}
        </div>
      </section>
    </div>
  );
};

export default HomeComponent;
