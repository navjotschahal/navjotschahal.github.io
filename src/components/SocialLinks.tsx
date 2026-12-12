import { about, hasValue } from '../data/content';
import { resolveUrl } from '../utils/resolveUrl';
import { SocialIcon } from './Icons';
import './SocialLinks.css';

interface SocialLinksProps {
  /** `full` shows labels; `compact` shows icons only (footer). */
  variant?: 'full' | 'compact';
  includeEmail?: boolean;
}

/** GitHub, LinkedIn, Google Scholar, ORCID, … from about.json `social`. */
const SocialLinks: React.FC<SocialLinksProps> = ({ variant = 'full', includeEmail = false }) => {
  const links = about.social.filter((s) => hasValue(s.url));
  return (
    <ul className={`social-links social-links-${variant}`}>
      {links.map((s) => (
        <li key={s.platform}>
          <a
            href={resolveUrl(s.url)}
            target="_blank"
            rel="noopener noreferrer me"
            className="social-link"
            aria-label={variant === 'compact' ? s.platform : undefined}
            title={s.platform}
          >
            <SocialIcon name={s.icon} size={variant === 'compact' ? 18 : 17} />
            {variant === 'full' && <span>{s.platform}</span>}
          </a>
        </li>
      ))}
      {includeEmail && hasValue(about.email) && (
        <li>
          <a href={`mailto:${about.email}`} className="social-link" aria-label="Email" title="Email">
            <SocialIcon name="email" size={18} />
          </a>
        </li>
      )}
    </ul>
  );
};

export default SocialLinks;
