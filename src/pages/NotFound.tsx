import { Link } from 'react-router';
import { about } from '../data/content';
import './PageCommon.css';

const NotFound: React.FC = () => (
  <div className="page not-found">
    <title>{`Page not found · ${about.name}`}</title>
    <h1 className="page-title">Page not found</h1>
    <p className="page-subtitle">That page doesn’t exist. It may have moved.</p>
    <p>
      <Link to="/" className="btn-primary">
        Back to home
      </Link>
    </p>
  </div>
);

export default NotFound;
