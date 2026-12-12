/*
 * Service worker: keeps images and build assets after their first download,
 * so revisits and page changes don't fetch them again.
 *
 * - Content-hashed files (generated image variants, Vite JS/CSS bundles):
 *   cache-first, forever. A changed file gets a new URL.
 * - Original media (/assets/media/…): cache-first, and at most once a day a
 *   conditional request (ETag) checks whether the file was replaced. An
 *   unchanged file costs one tiny 304 response, not a re-download.
 * - Not handled (straight to the network): pages (so a deploy is seen at
 *   once), videos and range requests (seeking), other origins.
 *
 * Bump VERSION to drop every cache.
 */
const VERSION = 'v1';
const IMMUTABLE = `immutable-${VERSION}`;
const MEDIA = `media-${VERSION}`;
const MEDIA_CHECKED = `media-checked-${VERSION}`;
const RECHECK_MS = 24 * 60 * 60 * 1000;
const MAX_IMMUTABLE_ENTRIES = 400;

const HASHED_BUILD_ASSET = /\/assets\/[^/]+-[A-Za-z0-9_-]{8,}\.(?:js|css|woff2?)$/;
const VIDEO = /\.(?:mp4|mov|m4v|webm)$/i;

self.addEventListener('install', () => self.skipWaiting());

self.addEventListener('activate', (event) => {
  event.waitUntil(
    (async () => {
      const keep = new Set([IMMUTABLE, MEDIA, MEDIA_CHECKED]);
      for (const key of await caches.keys()) {
        if (!keep.has(key)) await caches.delete(key);
      }
      await self.clients.claim();
    })(),
  );
});

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET' || request.headers.has('range')) return;
  const url = new URL(request.url);
  if (url.origin !== self.location.origin || VIDEO.test(url.pathname)) return;

  if (url.pathname.includes('/assets/media-variants/') || HASHED_BUILD_ASSET.test(url.pathname)) {
    event.respondWith(cacheFirst(event, IMMUTABLE));
  } else if (url.pathname.includes('/assets/media/')) {
    event.respondWith(cacheFirst(event, MEDIA, true));
  }
});

async function cacheFirst(event, cacheName, recheck = false) {
  const { request } = event;
  const cache = await caches.open(cacheName);
  const cached = await cache.match(request);
  if (cached) {
    if (recheck) event.waitUntil(recheckIfStale(request, cache, cached));
    return cached;
  }
  const response = await fetch(request);
  if (isCacheable(response)) {
    // Respond immediately; store a copy in the background.
    event.waitUntil(store(cache, request, response.clone(), cacheName === MEDIA));
  }
  return response;
}

function isCacheable(response) {
  return response.ok && response.status === 200 && response.type === 'basic';
}

async function store(cache, request, response, isMedia) {
  await cache.put(request, response);
  if (isMedia) {
    await markChecked(request.url);
    return;
  }
  // Old bundles accumulate across deploys; keep the newest entries.
  const keys = await cache.keys();
  for (const key of keys.slice(0, Math.max(0, keys.length - MAX_IMMUTABLE_ENTRIES))) {
    await cache.delete(key);
  }
}

async function markChecked(url) {
  const checked = await caches.open(MEDIA_CHECKED);
  await checked.put(url, new Response(String(Date.now())));
}

async function recheckIfStale(request, cache, cached) {
  const checked = await caches.open(MEDIA_CHECKED);
  const stamp = await checked.match(request.url);
  const last = stamp ? Number(await stamp.text()) : 0;
  if (Date.now() - last < RECHECK_MS) return;

  const headers = {};
  const etag = cached.headers.get('etag');
  const lastModified = cached.headers.get('last-modified');
  if (etag) headers['If-None-Match'] = etag;
  if (lastModified) headers['If-Modified-Since'] = lastModified;

  try {
    const response = await fetch(request.url, { headers });
    if (response.status === 304) {
      await markChecked(request.url);
    } else if (isCacheable(response)) {
      await cache.put(request, response);
      await markChecked(request.url);
    }
  } catch {
    // Offline: keep serving the cached copy.
  }
}
