import { useState, type ImgHTMLAttributes } from 'react';
import { mediaEntry, srcSetFor } from '../utils/media';
import { resolveUrl } from '../utils/resolveUrl';
import './AdaptiveImage.css';

interface AdaptiveImageProps extends Omit<ImgHTMLAttributes<HTMLImageElement>, 'src' | 'srcSet'> {
  /** Path of the original, e.g. `assets/media/quantum/x.png`. */
  src: string;
  /** Rendered width, for choosing the right file, e.g. `(max-width: 900px) 100vw, 50vw`. */
  sizes: string;
  /** Classes for the wrapper (which also shows the blurred preview). */
  wrapperClassName?: string;
}

/**
 * Image that shows a blurred preview instantly, then the smallest file that
 * is sharp on this screen (up to the untouched original), fading in once
 * decoded. Files come from the browser / service-worker cache on later
 * visits, so they are downloaded once.
 */
const AdaptiveImage: React.FC<AdaptiveImageProps> = ({
  src,
  sizes,
  wrapperClassName = '',
  className = '',
  alt = '',
  onLoad,
  ...rest
}) => {
  const entry = mediaEntry(src);
  const [loaded, setLoaded] = useState(false);

  return (
    <span
      className={`adaptive-image ${loaded ? 'is-loaded' : ''} ${wrapperClassName}`}
      style={entry ? { backgroundImage: `url("${entry.lqip}")` } : undefined}
    >
      <img
        {...rest}
        ref={(img) => {
          // Already decoded (e.g. from cache) before React attached onLoad.
          if (img?.complete && img.naturalWidth > 0) setLoaded(true);
        }}
        src={resolveUrl(src)}
        srcSet={srcSetFor(src)}
        sizes={entry ? sizes : undefined}
        width={entry?.width ?? rest.width}
        height={entry?.height ?? rest.height}
        alt={alt}
        className={className}
        onLoad={(event) => {
          setLoaded(true);
          onLoad?.(event);
        }}
      />
    </span>
  );
};

export default AdaptiveImage;
