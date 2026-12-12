import { about } from '../data/content';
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
        <p className="footer-credit">Background: cryogenic system, Quantum Hardware Lab, UPenn</p>
      </div>
      <SocialLinks variant="compact" includeEmail />
    </div>
  </footer>
);

export default Footer;
