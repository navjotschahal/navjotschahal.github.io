import { about } from '../data/content';
import { ArrowUpIcon } from './Icons';
import SocialLinks from './SocialLinks';
import './Footer.css';

const lastUpdated = new Date(__BUILD_DATE__).toLocaleDateString('en-US', {
  year: 'numeric',
  month: 'long',
  day: 'numeric',
});

const Footer: React.FC = () => (
  <footer className="site-footer">
    <div className="footer-inner">
      <div className="footer-meta">
        <p className="footer-name">
          © {new Date().getFullYear()} {about.name}
        </p>
        <p className="footer-updated">Last updated {lastUpdated}</p>
      </div>
      <SocialLinks variant="compact" includeEmail />
      <button
        type="button"
        className="icon-button footer-top"
        onClick={() => window.scrollTo({ top: 0, behavior: 'smooth' })}
        aria-label="Back to top"
        title="Back to top"
      >
        <ArrowUpIcon size={18} />
      </button>
    </div>
  </footer>
);

export default Footer;
