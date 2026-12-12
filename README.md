# navjotschahal.github.io

Personal research portfolio: React 19 + TypeScript + Vite, deployed to GitHub
Pages by `.github/workflows/deploy.yml` on every push to `main`.

## Develop

```sh
npm ci
npm run dev        # http://localhost:5173
npm run typecheck
npm run lint
npm run build      # type-checks, then builds to dist/
npm run preview    # serve the production build
```

Node version: see `.nvmrc`.

## Editing content

All content is JSON in `src/data/`; pages read it through `src/data/content.ts`.

| File | What it holds |
|---|---|
| `about.json` | Name, headline, bio, avatar, resume PDF(s), research `interests`, `social` links |
| `news.json` | Dated updates for the home page News feed (`date` is `YYYY-MM`; newest first) |
| `research.json` | Research entries (abstract, authors, venue, media) |
| `projects.json` | Projects (`status`: `In Progress`, `Completed`, `Archived`) |
| `experience.json` | Roles (`startDate`/`endDate` like `Jan 2026`, or `Present`) |

Placeholders `"#"` and `"-"` mean "none" and are not rendered.

**Academic profile links.** Add entries to `about.json` → `social` with one of
these `icon` keys: `github`, `linkedin`, `scholar`, `orcid`, `researchgate`,
`semanticscholar`, `twitter`, `website`. For example:

```json
{ "platform": "Google Scholar", "url": "https://scholar.google.com/citations?user=YOUR_ID", "icon": "scholar" },
{ "platform": "ORCID", "url": "https://orcid.org/0000-0000-0000-0000", "icon": "orcid" }
```

They appear in the hero and footer, and in the page's schema.org `sameAs` data,
which helps search engines link your profiles.

**Resume.** `resumeUrl` is required. Set `comprehensiveResumeUrl` only if that
PDF exists; the short/comprehensive toggle appears automatically.

## Media

Files live in `public/assets/media/` and are referenced as
`assets/media/<folder>/<file>`. Originals are served at full quality; nothing
is downscaled or recompressed.

- Photos: use the original file as-is.
- Videos: iPhone `.MOV` files are HEVC QuickTime, which only Safari plays.
  Keep the original and add a full-resolution H.264 copy as the fallback:

  ```sh
  ffmpeg -i in.MOV -c:v libx264 -preset slow -crf 17 -pix_fmt yuv420p -c:a aac -b:a 192k -movflags +faststart out.mp4
  ffmpeg -ss 1 -i in.MOV -frames:v 1 -q:v 1 out_poster.jpg
  ```

  ```json
  { "type": "video", "url": "assets/media/x/out.mp4", "original": "assets/media/x/in.MOV", "poster": "assets/media/x/out_poster.jpg" }
  ```

  Safari plays the original; other browsers skip it (without downloading it)
  and play the MP4.
- YouTube: use `"type": "youtube"` with the video URL; it loads only when clicked.

**Adaptive loading.** `npm run media` (run automatically before `dev` and
`build`) creates WebP versions at 480 / 960 / 1600 / 2560 px of every image the
content references, plus a tiny blurred preview, in
`public/assets/media-variants/` (generated, not committed) and records them
in `src/data/media-manifest.json`. Pages show the preview instantly, then the
browser loads the smallest version that is sharp on that screen, up to the
original. The fullscreen viewer always loads the original. Nothing is
generated for files that have not changed.

**Caching.** `public/sw.js` (a service worker, production only) keeps images
and build files after their first download. Originals are checked for
changes at most once a day with a lightweight conditional request.
- `public/og-image.jpg` is the link-preview image for LinkedIn / X / iMessage
  (those services reject very large files, so it is a 1200×1200 copy).

## Features

- Light / dark theme (follows the system until toggled; remembered).
- Site search: <kbd>⌘K</kbd> / <kbd>Ctrl K</kbd> or <kbd>/</kbd>.
- Tag, text and status filters on Research and Projects, kept in the URL
  (e.g. `/projects?tag=ROS2`), so filtered views can be shared.
- BibTeX "Cite" on research entries; your name is bolded in author lists.
- News feed, research interests, experience durations, printable resume.
- Carousels with arrows, counter, scrollable thumbnail strip and a fullscreen
  viewer (original resolution, click to zoom, arrow keys, Esc).
- Page fade transitions, cards that rise into view, floating back-to-top.
- Deep links to any card (`/projects#project-9`), a 404 page, per-page titles,
  skip link, keyboard-accessible menus and carousels, reduced-motion support.
