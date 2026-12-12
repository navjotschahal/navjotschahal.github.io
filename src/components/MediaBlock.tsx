import React, { useRef, useState } from 'react';
import { Swiper, SwiperSlide } from 'swiper/react';
import { A11y, Autoplay, Keyboard, Navigation, Thumbs } from 'swiper/modules';
import type { Swiper as SwiperType } from 'swiper';

import 'swiper/css';
import 'swiper/css/navigation';
import 'swiper/css/thumbs';

import type { MediaItemType } from '../types/media';
import { resolveUrl } from '../utils/resolveUrl';
import './MediaBlock.css';

interface MediaBlockProps {
  media: MediaItemType[];
  /** Title of the item the media belongs to; used for accessible labels. */
  title?: string;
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

const MediaBlockComponent: React.FC<MediaBlockProps> = ({ media, title = 'Project' }) => {
  const [thumbsSwiper, setThumbsSwiper] = useState<SwiperType | null>(null);
  // YouTube iframes load only when clicked (they are heavy); the poster is a
  // plain thumbnail image until then.
  const [activeYouTube, setActiveYouTube] = useState<number | null>(null);
  const rootRef = useRef<HTMLDivElement>(null);

  if (!media || media.length === 0) {
    return null;
  }

  const total = media.length;
  const label = (item: MediaItemType, index: number) =>
    item.alt ?? `${title}: ${item.type === 'image' ? 'image' : 'video'} ${index + 1} of ${total}`;

  // Autoplay only advances through images: it stops on videos so they are
  // never skipped mid-play, and it is off entirely for reduced-motion users.
  const syncAutoplay = (swiper: SwiperType) => {
    if (prefersReducedMotion || isPlayable(media[swiper.realIndex])) swiper.autoplay?.stop();
    else swiper.autoplay?.start();
  };

  // Leaving a slide stops whatever it was playing (videos keep playing
  // off-screen otherwise, and YouTube iframes keep their audio).
  const stopPlayback = () => {
    rootRef.current?.querySelectorAll('video').forEach((video) => video.pause());
    setActiveYouTube(null);
  };

  return (
    <div className="media-carousel-wrapper" ref={rootRef} role="region" aria-label={`${title} media`}>
      <Swiper
        modules={[Navigation, Thumbs, Autoplay, A11y, Keyboard]}
        navigation={total > 1}
        keyboard={{ enabled: true, onlyInViewport: true }}
        thumbs={{ swiper: thumbsSwiper && !thumbsSwiper.destroyed ? thumbsSwiper : null }}
        autoplay={{ delay: 5000, disableOnInteraction: true, pauseOnMouseEnter: true }}
        loop={total > 1}
        onSwiper={syncAutoplay}
        onSlideChange={(swiper) => {
          stopPlayback();
          syncAutoplay(swiper);
        }}
        className="main-swiper"
      >
        {media.map((item, index) => {
          const id = item.type === 'youtube' ? youTubeId(item.url) : null;
          return (
            <SwiperSlide key={`${item.url}-${index}`}>
              <div className="media-content">
                {item.type === 'image' && (
                  <>
                    <img
                      src={resolveUrl(item.url)}
                      alt=""
                      aria-hidden="true"
                      loading="lazy"
                      decoding="async"
                      className="media-image-blur"
                    />
                    <img
                      src={resolveUrl(item.url)}
                      alt={label(item, index)}
                      loading="lazy"
                      decoding="async"
                      className="media-image live-photo-effect"
                    />
                  </>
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
                      <span className="media-youtube-play" aria-hidden="true">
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
                    poster={item.poster ? resolveUrl(item.poster) : undefined}
                    className="media-video"
                    aria-label={label(item, index)}
                  >
                    {/* The browser plays the first source it can decode and
                        falls back to the next one if decoding fails. */}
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
        <Swiper
          onSwiper={setThumbsSwiper}
          modules={[Thumbs]}
          watchSlidesProgress
          slidesPerView="auto"
          spaceBetween={8}
          className="thumbs-swiper"
          aria-label={`${title} media thumbnails`}
        >
          {media.map((item, index) => {
            const id = item.type === 'youtube' ? youTubeId(item.url) : null;
            const thumb =
              item.type === 'image'
                ? resolveUrl(item.url)
                : id
                  ? `https://i.ytimg.com/vi/${id}/default.jpg`
                  : item.poster
                    ? resolveUrl(item.poster)
                    : null;
            return (
              <SwiperSlide key={`${item.url}-thumb-${index}`} className="thumbnail-slide">
                <div className="thumbnail-item">
                  {thumb ? (
                    <img src={thumb} alt={`Show ${label(item, index)}`} loading="lazy" decoding="async" />
                  ) : (
                    <div className="thumbnail-placeholder">{item.type}</div>
                  )}
                  {isPlayable(item) && <span className="thumbnail-play" aria-hidden="true">▶</span>}
                </div>
              </SwiperSlide>
            );
          })}
        </Swiper>
      )}
    </div>
  );
};

export default MediaBlockComponent;
