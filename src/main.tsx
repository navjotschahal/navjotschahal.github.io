import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './index.css'
import AppComponent from './App'

createRoot(document.getElementById('root') as HTMLElement).render(
  <StrictMode>
    <AppComponent />
  </StrictMode>,
)

// Keep media and build assets cached across visits (see public/sw.js).
// Production only: in development it would cache files being edited.
if (import.meta.env.PROD && 'serviceWorker' in navigator) {
  window.addEventListener('load', () => {
    navigator.serviceWorker.register(`${import.meta.env.BASE_URL}sw.js`).catch(() => {
      // Unsupported or blocked (e.g. private mode): the site works without it.
    });
  });
}
