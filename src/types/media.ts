export type MediaType = 'image' | 'video' | 'youtube' | 'pdf';

export interface MediaItemType {
  type: MediaType;
  url: string;
  /** Optional still shown before a video plays and in the thumbnail strip. */
  poster?: string;
  /**
   * Videos only: the untouched original (e.g. an iPhone HEVC .MOV). Browsers
   * that support QuickTime (Safari) play it; others skip it without
   * downloading and play `url`, a full-resolution H.264 MP4.
   */
  original?: string;
  /** Describes the media for screen readers; falls back to the item title. */
  alt?: string;
}
