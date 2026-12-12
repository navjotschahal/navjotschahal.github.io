import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

// https://vite.dev/config/
export default defineConfig({
  plugins: [react()],
  // Root user site (navjotschahal.github.io), so assets live at "/".
  base: '/',
  define: {
    // Shown in the footer as "Last updated …".
    __BUILD_DATE__: JSON.stringify(new Date().toISOString()),
  },
})
