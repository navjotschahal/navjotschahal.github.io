import { useEffect } from 'react';
import { useLocation } from 'react-router';

/**
 * Scroll behaviour for client-side navigation, which the browser does not
 * handle by itself: new pages start at the top, and `#anchor` links (e.g.
 * from search) scroll to their target once the lazily loaded page renders.
 * Filter changes (same path, new query string) keep the scroll position.
 */
const ScrollManager: React.FC = () => {
  const { pathname, hash } = useLocation();

  useEffect(() => {
    if (!hash) {
      window.scrollTo({ top: 0, left: 0, behavior: 'instant' });
      return;
    }
    let attempts = 0;
    let frame = 0;
    const id = decodeURIComponent(hash.slice(1));
    const tryScroll = () => {
      const target = document.getElementById(id);
      if (target) {
        target.scrollIntoView({ block: 'start' });
        target.classList.add('flash-highlight');
        window.setTimeout(() => target.classList.remove('flash-highlight'), 1600);
      } else if (attempts++ < 60) {
        frame = window.requestAnimationFrame(tryScroll);
      }
    };
    tryScroll();
    return () => window.cancelAnimationFrame(frame);
  }, [pathname, hash]);

  return null;
};

export default ScrollManager;
