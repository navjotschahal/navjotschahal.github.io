#!/usr/bin/env node
/**
 * Responsive image variants for every image referenced in src/data/*.json.
 *
 * Originals are never modified. For each one this writes, into
 * public/assets/media-variants/:
 *   <hash>-480.webp, <hash>-960.webp, <hash>-1600.webp, <hash>-2560.webp
 * (only widths smaller than the original), and records in
 * src/data/media-manifest.json the original size, the variants and a tiny
 * blurred placeholder (inline data URI) shown while the image loads.
 *
 * <hash> is the content hash of the original, so variant URLs never change
 * for the same file and can be cached forever; replacing an image produces
 * new URLs. Existing variants are reused, so re-runs are fast.
 *
 * Run: npm run media   (also runs automatically before dev and build)
 */
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import sharp from 'sharp';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const PUBLIC = join(ROOT, 'public');
const OUT_DIR = join(PUBLIC, 'assets/media-variants');
const OUT_URL = 'assets/media-variants';
const MANIFEST = join(ROOT, 'src/data/media-manifest.json');
const WIDTHS = [480, 960, 1600, 2560];
const IMAGE = /\.(png|jpe?g|webp|avif|gif|tiff?)$/i;

/** Every local image path the content refers to. */
function referencedImages() {
  const paths = new Set();
  const visit = (value) => {
    if (typeof value === 'string') {
      if (IMAGE.test(value) && !/^(https?:)?\/\//.test(value)) paths.add(value.replace(/^\/+/, ''));
    } else if (Array.isArray(value)) {
      value.forEach(visit);
    } else if (value && typeof value === 'object') {
      Object.values(value).forEach(visit);
    }
  };
  for (const file of ['about.json', 'research.json', 'projects.json', 'experience.json']) {
    visit(JSON.parse(readFileSync(join(ROOT, 'src/data', file), 'utf8')));
  }
  return [...paths].sort();
}

async function processImage(relPath, previous) {
  const source = join(PUBLIC, relPath);
  if (!existsSync(source)) {
    console.warn(`  missing: ${relPath}`);
    return null;
  }
  const variantsPresent = (entry) => entry.variants.every((v) => existsSync(join(PUBLIC, v.src)));

  // Same size and modification time as last run: skip reading the file at
  // all (originals can be tens of MB). CI checkouts reset mtimes, so there
  // the content hash below decides instead.
  const { size, mtimeMs } = statSync(source);
  if (previous && previous.size === size && previous.mtimeMs === mtimeMs && variantsPresent(previous)) {
    return previous;
  }

  const buffer = readFileSync(source);
  const hash = createHash('sha256').update(buffer).digest('hex').slice(0, 16);
  if (previous?.hash === hash && variantsPresent(previous)) {
    return { ...previous, size, mtimeMs };
  }
  console.log(`  processing ${relPath}`);
  const image = sharp(buffer, { limitInputPixels: false });
  const meta = await image.metadata();
  // EXIF orientation 5-8 means the stored pixels are rotated 90°.
  const rotated = (meta.orientation ?? 1) >= 5;
  const width = rotated ? meta.height : meta.width;
  const height = rotated ? meta.width : meta.height;

  const variants = [];
  for (const w of WIDTHS.filter((w) => w < width)) {
    const file = `${hash}-${w}.webp`;
    const target = join(OUT_DIR, file);
    if (!existsSync(target)) {
      await sharp(buffer, { limitInputPixels: false })
        .rotate()
        .resize({ width: w })
        .webp({ quality: 86, effort: 5, smartSubsample: true })
        .toFile(target);
    }
    variants.push({ w, src: `${OUT_URL}/${file}` });
  }

  const placeholder = await sharp(buffer, { limitInputPixels: false })
    .rotate()
    .resize({ width: 24 })
    .webp({ quality: 40 })
    .toBuffer();

  return {
    hash,
    size,
    mtimeMs,
    width,
    height,
    lqip: `data:image/webp;base64,${placeholder.toString('base64')}`,
    variants,
  };
}

async function main() {
  mkdirSync(OUT_DIR, { recursive: true });
  const images = referencedImages();
  const previousManifest = existsSync(MANIFEST) ? JSON.parse(readFileSync(MANIFEST, 'utf8')) : {};
  const manifest = {};
  const started = Date.now();

  for (const path of images) {
    const entry = await processImage(path, previousManifest[path]);
    if (entry) manifest[path] = entry;
  }

  // Remove variants no longer referenced (an image was replaced or removed).
  const keep = new Set(Object.values(manifest).map((e) => e.hash));
  for (const file of readdirSync(OUT_DIR)) {
    if (file.endsWith('.webp') && !keep.has(file.split('-')[0])) rmSync(join(OUT_DIR, file));
  }

  const json = `${JSON.stringify(manifest, null, 2)}\n`;
  if (json !== `${JSON.stringify(previousManifest, null, 2)}\n`) writeFileSync(MANIFEST, json);
  console.log(`media: ${images.length} images, ${((Date.now() - started) / 1000).toFixed(1)}s`);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
