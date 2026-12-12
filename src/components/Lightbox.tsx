import { useEffect, useRef, useState } from 'react';
import type { MediaItemType } from '../types/media';
import { largestVariant, mediaEntry } from '../utils/media';
import { resolveUrl } from '../utils/resolveUrl';
import { ChevronLeftIcon, ChevronRightIcon, CloseIcon, ExternalIcon } from './Icons';
import './Lightbox.css';

interface LightboxProps {
  images: MediaItemType[];
  startIndex: number;
  title: string;
  onClose: () => void;
}

/**
 * Fullscreen viewer. Shows the largest generated variant immediately, then
 * swaps in the untouched original once it has downloaded in the background.
 * Click the image to view it at full resolution (scrollable).
 */
const Lightbox: React.FC<LightboxProps> = ({ images, startIndex, title, onClose }) => {
  const dialogRef = useRef<HTMLDialogElement>(null);
  const [index, setIndex] = useState(startIndex);
  const [zoomed, setZoomed] = useState(false);
  // Originals that finished downloading during this session.
  const [originals, setOriginals] = useState<Record<string, boolean>>({});

  const item = images[index];
  const total = images.length;
  const original = resolveUrl(item.url);
  const hasOriginal = originals[item.url] ?? false;
  const entry = mediaEntry(item.url);

  useEffect(() => {
    dialogRef.current?.showModal();
  }, []);

  // Fetch the original in the background, and the next one so paging
  // forward is instant.
  useEffect(() => {
    const preload = total > 1 ? [item, images[(index + 1) % total]] : [item];
    const loaders = preload.map((media) => {
      const img = new Image();
      img.decoding = 'async';
      img.onload = () => setOriginals((done) => (done[media.url] ? done : { ...done, [media.url]: true }));
      img.src = resolveUrl(media.url);
      return img;
    });
    return () => loaders.forEach((img) => (img.onload = null));
  }, [index, item, images, total]);

  const go = (delta: number) => {
    setZoomed(false);
    setIndex((i) => (i + delta + total) % total);
  };

  const onKeyDown = (event: React.KeyboardEvent) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      onClose();
    } else if (event.key === 'ArrowRight') {
      go(1);
    } else if (event.key === 'ArrowLeft') {
      go(-1);
    }
  };

  const alt = item.alt ?? `${title}: image ${index + 1} of ${total}`;

  return (
    <dialog ref={dialogRef} className="lightbox" aria-label={`${title} images`} onKeyDown={onKeyDown} onClose={onClose}>
      <div className="lightbox-toolbar">
        <span className="lightbox-counter">
          {index + 1} / {total}
        </span>
        <span className={`lightbox-quality ${hasOriginal ? 'ready' : ''}`} aria-live="polite">
          {hasOriginal ? `Original · ${entry ? `${entry.width}×${entry.height}` : 'full size'}` : 'Loading original…'}
        </span>
        <a className="lightbox-button" href={original} target="_blank" rel="noopener noreferrer" title="Open original in a new tab">
          <ExternalIcon size={18} />
          <span className="visually-hidden">Open original in a new tab</span>
        </a>
        <button type="button" className="lightbox-button" onClick={onClose} aria-label="Close" title="Close (Esc)" autoFocus>
          <CloseIcon size={20} />
        </button>
      </div>

      <div className={`lightbox-stage ${zoomed ? 'zoomed' : ''}`}>
        <img
          key={item.url}
          src={hasOriginal ? original : largestVariant(item.url)}
          alt={alt}
          className="lightbox-image"
          onClick={() => setZoomed((z) => !z)}
          title={zoomed ? 'Click to fit to screen' : 'Click to view at full resolution'}
        />
      </div>

      {total > 1 && (
        <>
          <button type="button" className="lightbox-nav prev" onClick={() => go(-1)} aria-label="Previous image">
            <ChevronLeftIcon size={26} />
          </button>
          <button type="button" className="lightbox-nav next" onClick={() => go(1)} aria-label="Next image">
            <ChevronRightIcon size={26} />
          </button>
        </>
      )}
    </dialog>
  );
};

export default Lightbox;
