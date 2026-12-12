import { Link } from 'react-router';
import { formatNewsDate, news } from '../data/content';
import './NewsList.css';
import LinkedText from './LinkedText';

/** "News" feed of recent milestones, from src/data/news.json. */
const NewsList: React.FC<{ limit?: number }> = ({ limit = 5 }) => {
  if (news.length === 0) return null;
  return (
    <ol className="news-list">
      {news.slice(0, limit).map((item) => (
        <li key={`${item.date}-${item.text}`} className="news-item">
          <time dateTime={item.date} className="news-date">
            {formatNewsDate(item.date)}
          </time>
          <p className="news-text">
            <LinkedText text={item.text} />{' '}
            {item.link &&
              (item.link.startsWith('/') ? (
                <Link to={item.link} className="news-link">
                  More →
                </Link>
              ) : (
                <a href={item.link} target="_blank" rel="noopener noreferrer" className="news-link">
                  More →
                </a>
              ))}
          </p>
        </li>
      ))}
    </ol>
  );
};

export default NewsList;
