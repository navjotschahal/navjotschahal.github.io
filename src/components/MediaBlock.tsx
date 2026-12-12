import React, { Suspense, lazy, useCallback, useEffect, useRef, useState } from 'react';
import { Swiper, SwiperSlide } from 'swiper/react';
import { A11y, Autoplay } from 'swiper/modules';
import type { Swiper as SwiperType } from 'swiper';
import 'swiper/css';

import type { MediaItemType } from '../types/media';
import { bestSource, mediaEntry } from '../utils/media';
import { resolveUrl } from '../utils/resolveUrl';
import AdaptiveImage from './AdaptiveImage';
import { ChevronLeftIcon, ChevronRightIcon, ExpandIcon } from './Icons';
import './MediaBlock.css';

const Lightbox = lazy(() => import('./Lightbox'));

interface MediaBlockProps {
  media: MediaItemType[];
  /** Title of the item the media belongs to; used for accessible labels. */
  title?: string;
  /** Rendered width of the viewer, so images load at the right resolution. */
  sizes?: string;
}

/** Video id from youtu.be/…, youtube.com/watch?v=…, /embed/… or /shorts/… URLs. */
function youTubeId(url: string): string | null {
  try {
    const parsed = new URL(url);
    if (parsed.hostname.endsWith('youtu.be')) return parsed.pathname.slice(1) || null;
    const v = parsed.searchParams.get('v');
    if (v) return v;
    const match = /\/(?:embed|shorts)\/([\w-]+)/.exec(parsed.pathname);
    return match ? match[1] : null;
  } catch {
    return null;
  }
}

const prefersReducedMotion =
  typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;

const isPlayable = (item: MediaItemType | undefined) => item?.type === 'video' || item?.type === 'youtube';

const MediaBlockComponent: React.FC<MediaBlockProps> = ({
  media,
  title = 'Project',
  sizes = '(max-width: 1040px) 100vw, 1000px',
}) => {
  const [swiper, setSwiper] = useState<SwiperType | null>(null);
  const [active, setActive] = useState(0);
  // YouTube iframes load only when clicked (they are heavy).
  const [activeYouTube, setActiveYouTube] = useState<number | null>(null);
  const [lightboxAt, setLightboxAt] = useState<number | null>(null);
  const [strip, setStrip] = useState({ left: false, right: false });
  const rootRef = useRef<HTMLDivElement>(null);
  const stripRef = useRef<HTMLDivElement>(null);

  const total = media?.length ?? 0;
  const images = media?.filter((m) => m.type === 'image') ?? [];

  const updateStrip = useCallback(() => {
    const el = stripRef.current;
    if (!el) return;
    setStrip({ left: el.scrollLeft > 2, right: el.scrollLeft + el.clientWidth < el.scrollWidth - 2 });
  }, []);

  // Keep the active thumbnail in view (without scrolling the page).
  useEffect(() => {
    const el = stripRef.current;
    const thumb = el?.children[active] as HTMLElement | undefined;
    if (!el || !thumb) return;
    const left = thumb.offsetLeft - el.offsetLeft;
    if (left < el.scrollLeft || left + thumb.offsetWidth > el.scrollLeft + el.clientWidth) {
      el.scrollTo({ left: left - (el.clientWidth - thumb.offsetWidth) / 2, behavior: 'smooth' });
    }
  }, [active]);

  useEffect(() => {
    updateStrip();
    window.addEventListener('resize', updateStrip);
    return () => window.removeEventListener('resize', updateStrip);
  }, [updateStrip]);

  if (total === 0) return null;

  const label = (item: MediaItemType, index: number) =>
    item.alt ?? `${title}: ${item.type === 'image' ? 'image' : 'video'} ${index + 1} of ${total}`;

  // Autoplay only advances through images: it stops on videos so they are
  // never skipped mid-play, and it is off entirely for reduced-motion users.
  const syncAutoplay = (s: SwiperType) => {
    if (prefersReducedMotion || isPlayable(media[s.realIndex])) s.autoplay?.stop();
    else s.autoplay?.start();
  };

  // Leaving a slide stops whatever it was playing.
  const stopPlayback = () => {
    rootRef.current?.querySelectorAll('video').forEach((video) => video.pause());
    setActiveYouTube(null);
  };

  const openLightbox = (item: MediaItemType) => {
    swiper?.autoplay?.stop();
    setLightboxAt(images.indexOf(item));
  };

  const current = media[active];

  return (
    <div
      className="media-carousel-wrapper"
      ref={rootRef}
      role="region"
      aria-roledescription="carousel"
      aria-label={`${title} media`}
      tabIndex={0}
      onKeyDown={(event) => {
        // Only the focused carousel reacts (not every carousel on the page).
        if (event.target !== event.currentTarget) return;
        if (event.key === 'ArrowRight') swiper?.slideNext();
        if (event.key === 'ArrowLeft') swiper?.slidePrev();
      }}
    >
      <div className="media-viewer">
        <Swiper
          modules={[Autoplay, A11y]}
          autoplay={{ delay: 5000, disableOnInteraction: true, pauseOnMouseEnter: true }}
          loop={total > 1}
          onSwiper={(s) => {
            setSwiper(s);
            syncAutoplay(s);
          }}
          onSlideChange={(s) => {
            stopPlayback();
            setActive(s.realIndex);
            syncAutoplay(s);
          }}
          className="main-swiper"
        >
          {media.map((item, index) => {
            const id = item.type === 'youtube' ? youTubeId(item.url) : null;
            const lqip = mediaEntry(item.type === 'image' ? item.url : item.poster)?.lqip;
            return (
              <SwiperSlide key={`${item.url}-${index}`}>
                <div className="media-content">
                  {lqip && <div className="media-backdrop" style={{ backgroundImage: `url("${lqip}")` }} aria-hidden="true" />}

                  {item.type === 'image' && (
                    <button
                      type="button"
                      className="media-image-button"
                      onClick={() => openLightbox(item)}
                      aria-label={`View full size: ${label(item, index)}`}
                    >
                      <AdaptiveImage
                        src={item.url}
                        sizes={sizes}
                        alt={label(item, index)}
                        loading="lazy"
                        decoding="async"
                        wrapperClassName="media-image-wrap"
                        className="media-image live-photo-effect"
                      />
                    </button>
                  )}

                  {item.type === 'youtube' &&
                    (id && activeYouTube === index ? (
                      <iframe
                        src={`https://www.youtube-nocookie.com/embed/${id}?autoplay=1&rel=0`}
                        title={label(item, index)}
                        className="media-youtube"
                        allow="autoplay; encrypted-media; picture-in-picture; fullscreen"
                        allowFullScreen
                      />
                    ) : id ? (
                      <button
                        type="button"
                        className="media-youtube-poster"
                        onClick={() => setActiveYouTube(index)}
                        aria-label={`Play ${label(item, index)}`}
                        style={{ backgroundImage: `url(https://i.ytimg.com/vi/${id}/hqdefault.jpg)` }}
                      >
                        <span className="media-play-badge" aria-hidden="true">
                          ▶
                        </span>
                      </button>
                    ) : (
                      <a className="media-fallback" href={item.url} target="_blank" rel="noopener noreferrer">
                        Watch on YouTube
                      </a>
                    ))}

                  {item.type === 'video' && (
                    <video
                      controls
                      muted
                      playsInline
                      preload="none"
                      poster={item.poster ? bestSource(item.poster, 1000) : undefined}
                      className="media-video"
                      aria-label={label(item, index)}
                    >
                      {/* The browser plays the first source it can decode. */}
                      {item.original && <source src={resolveUrl(item.original)} type="video/quicktime" />}
                      <source src={resolveUrl(item.url)} type={item.url.toLowerCase().endsWith('.webm') ? 'video/webm' : 'video/mp4'} />
                      <a href={resolveUrl(item.url)}>Download the video</a>
                    </video>
                  )}

                  {item.type === 'pdf' && (
                    <a className="media-fallback" href={resolveUrl(item.url)} target="_blank" rel="noopener noreferrer">
                      Open PDF
                    </a>
                  )}
                </div>
              </SwiperSlide>
            );
          })}
        </Swiper>

        {total > 1 && (
          <>
            <button type="button" className="media-nav prev" onClick={() => swiper?.slidePrev()} aria-label="Previous">
              <ChevronLeftIcon size={22} />
            </button>
            <button type="button" className="media-nav next" onClick={() => swiper?.slideNext()} aria-label="Next">
              <ChevronRightIcon size={22} />
            </button>
            <span className="media-counter" aria-live="polite">
              {active + 1} / {total}
            </span>
          </>
        )}
        {current?.type === 'image' && (
          <button
            type="button"
            className="media-expand"
            onClick={() => openLightbox(current)}
            aria-label="View full size"
            title="View full size"
          >
            <ExpandIcon size={17} />
          </button>
        )}
      </div>

      {total > 1 && (
        <div className="media-strip">
          <button
            type="button"
            className="strip-nav prev"
            onClick={() => stripRef.current?.scrollBy({ left: -stripRef.current.clientWidth * 0.8, behavior: 'smooth' })}
            aria-label="Scroll thumbnails left"
            hidden={!strip.left}
          >
            <ChevronLeftIcon size={18} />
          </button>
          <div className="media-thumbs" ref={stripRef} onScroll={updateStrip}>
            {media.map((item, index) => {
              const id = item.type === 'youtube' ? youTubeId(item.url) : null;
              const thumb =
                item.type === 'image'
                  ? bestSource(item.url, 80)
                  : id
                    ? `https://i.ytimg.com/vi/${id}/default.jpg`
                    : item.poster
                      ? bestSource(item.poster, 80)
                      : null;
              return (
                <button
                  key={`${item.url}-thumb-${index}`}
                  type="button"
                  className={`media-thumb ${index === active ? 'active' : ''}`}
                  aria-label={`Show ${label(item, index)}`}
                  aria-current={index === active}
                  onClick={() => swiper?.slideToLoop(index)}
                >
                  {thumb ? (
                    <img src={thumb} alt="" loading="lazy" decoding="async" />
                  ) : (
                    <span className="thumbnail-placeholder">{item.type}</span>
                  )}
                  {isPlayable(item) && (
                    <span className="thumbnail-play" aria-hidden="true">
                      ▶
                    </span>
                  )}
                </button>
              );
            })}
          </div>
          <button
            type="button"
            className="strip-nav next"
            onClick={() => stripRef.current?.scrollBy({ left: stripRef.current.clientWidth * 0.8, behavior: 'smooth' })}
            aria-label="Scroll thumbnails right"
            hidden={!strip.right}
          >
            <ChevronRightIcon size={18} />
          </button>
        </div>
      )}

      {lightboxAt !== null && lightboxAt >= 0 && (
        <Suspense fallback={null}>
          <Lightbox images={images} startIndex={lightboxAt} title={title} onClose={() => setLightboxAt(null)} />
        </Suspense>
      )}
    </div>
  );
};

export default MediaBlockComponent;
