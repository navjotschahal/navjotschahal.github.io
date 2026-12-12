import { Suspense, lazy, useCallback, useEffect, useState } from 'react';
import { BrowserRouter, Route, Routes } from 'react-router';
import Footer from './components/Footer';
import NavbarComponent from './components/Navbar';
import PersonSchema from './components/PersonSchema';
import ScrollManager from './components/ScrollManager';
import { about, hasValue } from './data/content';
import HomeComponent from './pages/Home';
import AdaptiveImage from './components/AdaptiveImage';
import BackToTop from './components/BackToTop';
import RouteTransition from './components/RouteTransition';
import './App.css';

// Route-level code splitting: keep the initial (Home) bundle small and load
// the other pages — and Swiper, which only the media blocks use — on demand.
const ResearchComponent = lazy(() => import('./pages/Research'));
const ProjectsComponent = lazy(() => import('./pages/Projects'));
const ExperienceComponent = lazy(() => import('./pages/Experience'));
const ResumeComponent = lazy(() => import('./pages/Resume'));
const NotFound = lazy(() => import('./pages/NotFound'));
const SearchDialog = lazy(() => import('./components/SearchDialog'));

const background = hasValue(about.backgroundImage) ? about.backgroundImage : null;

/** True while the user is typing somewhere, so "/" is a character, not a shortcut. */
function isTyping(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLElement &&
    (target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName))
  );
}

const AppComponent: React.FC = () => {
  const [searchOpen, setSearchOpen] = useState(false);
  const openSearch = useCallback(() => setSearchOpen(true), []);
  const closeSearch = useCallback(() => setSearchOpen(false), []);

  // ⌘K / Ctrl+K anywhere, or "/" when not typing, opens site search.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const commandK = event.key.toLowerCase() === 'k' && (event.metaKey || event.ctrlKey);
      const slash = event.key === '/' && !isTyping(event.target);
      if (commandK || slash) {
        event.preventDefault();
        setSearchOpen(true);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  return (
    <BrowserRouter basename={import.meta.env.BASE_URL}>
      <ScrollManager />
      <PersonSchema />
      <div className="app-root">
        <a href="#main-content" className="skip-link">
          Skip to content
        </a>
        {/* Fixed background layer — avoids `background-attachment: fixed`,
            which repaints the whole background on every scroll frame. */}
        {background && (
          <>
            <AdaptiveImage
              src={background}
              sizes="100vw"
              alt=""
              aria-hidden="true"
              decoding="async"
              fetchPriority="low"
              wrapperClassName="app-bg"
            />
            <div className="app-bg-overlay" />
          </>
        )}
        <NavbarComponent onOpenSearch={openSearch} />
        <main id="main-content" tabIndex={-1}>
          <Suspense fallback={<div className="route-fallback">Loading…</div>}>
            <RouteTransition>
              <Routes>
                <Route path="/" element={<HomeComponent />} />
                <Route path="/research" element={<ResearchComponent />} />
                <Route path="/projects" element={<ProjectsComponent />} />
                <Route path="/experience" element={<ExperienceComponent />} />
                <Route path="/resume" element={<ResumeComponent />} />
                <Route path="*" element={<NotFound />} />
              </Routes>
            </RouteTransition>
          </Suspense>
        </main>
        <Footer />
        <BackToTop />
      </div>
      {searchOpen && (
        <Suspense fallback={null}>
          <SearchDialog open={searchOpen} onClose={closeSearch} />
        </Suspense>
      )}
    </BrowserRouter>
  );
};

export default AppComponent;
