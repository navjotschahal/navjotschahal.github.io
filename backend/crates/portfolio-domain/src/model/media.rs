use std::collections::HashSet;

use super::string_enum;
use crate::validation::{MAX_SHORT_TEXT, Validator};

string_enum!(
    /// What a media item is, which decides how the frontend renders it.
    MediaKind, "media kind" {
        Image => "image",
        Video => "video",
        Youtube => "youtube",
        Pdf => "pdf",
    }
);

/// A media file or external video attached to a content item, in display order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaItem {
    pub kind: MediaKind,
    /// Relative media key (served from the media host) or absolute URL.
    pub url: String,
    pub poster_url: Option<String>,
    pub alt_text: Option<String>,
}

pub const MAX_MEDIA_ITEMS: usize = 50;

const YOUTUBE_PREFIXES: &[&str] = &[
    "https://youtu.be/",
    "https://www.youtube.com/",
    "https://youtube.com/",
    "https://www.youtube-nocookie.com/",
];

pub(crate) fn validate_media(v: &mut Validator, items: &[MediaItem]) {
    if items.len() > MAX_MEDIA_ITEMS {
        v.fail(
            "media",
            format!("must have at most {MAX_MEDIA_ITEMS} items"),
        );
    }
    let mut seen = HashSet::new();
    for (i, item) in items.iter().enumerate() {
        let field = format!("media[{i}]");
        v.link(&format!("{field}.url"), &item.url)
            .optional_link(&format!("{field}.posterUrl"), item.poster_url.as_deref())
            .optional(
                &format!("{field}.altText"),
                item.alt_text.as_deref(),
                MAX_SHORT_TEXT,
            );
        if item.kind == MediaKind::Youtube
            && !YOUTUBE_PREFIXES.iter().any(|p| item.url.starts_with(p))
        {
            v.fail(&format!("{field}.url"), "must be a https YouTube URL");
        }
        if !seen.insert(item.url.as_str()) {
            v.fail(&format!("{field}.url"), "is listed more than once");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(kind: MediaKind, url: &str) -> MediaItem {
        MediaItem {
            kind,
            url: url.into(),
            poster_url: None,
            alt_text: None,
        }
    }

    #[test]
    fn rejects_non_youtube_hosts_for_youtube_items() {
        let mut v = Validator::new();
        validate_media(&mut v, &[item(MediaKind::Youtube, "https://evil.example/v")]);
        assert!(v.finish().is_err());
    }

    #[test]
    fn rejects_duplicate_urls() {
        let mut v = Validator::new();
        validate_media(
            &mut v,
            &[item(MediaKind::Image, "a.png"), item(MediaKind::Image, "a.png")],
        );
        assert!(v.finish().is_err());
    }

    #[test]
    fn accepts_relative_media_and_youtube() {
        let mut v = Validator::new();
        validate_media(
            &mut v,
            &[
                item(MediaKind::Video, "assets/media/x.mp4"),
                item(MediaKind::Youtube, "https://youtu.be/abc"),
            ],
        );
        assert!(v.finish().is_ok());
    }
}
