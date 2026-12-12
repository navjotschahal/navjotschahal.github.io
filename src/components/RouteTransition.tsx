import type { ReactNode } from 'react';
import { useLocation } from 'react-router';
import './RouteTransition.css';

/**
 * Fades each page in on navigation. Keyed by path only, so changing filters
 * (query string) does not replay the animation.
 */
const RouteTransition: React.FC<{ children: ReactNode }> = ({ children }) => {
  const { pathname } = useLocation();
  return (
    <div key={pathname} className="route-transition">
      {children}
    </div>
  );
};

export default RouteTransition;
