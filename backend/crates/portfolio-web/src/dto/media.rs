use portfolio_domain::model::MediaItem;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{api_enum, clean};

api_enum!(
    /// How the frontend renders a media item.
    MediaKind { Image, Video, Youtube, Pdf }
);

/// A media item, shaped like the frontend's `MediaItemType`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MediaDto {
    #[serde(rename = "type")]
    pub kind: MediaKind,
    /// Relative media key (e.g. `quantum/bloch.mp4`) or absolute URL.
    pub url: String,
    /// Still image shown before a video plays.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poster: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt_text: Option<String>,
}

impl From<MediaItem> for MediaDto {
    fn from(item: MediaItem) -> Self {
        Self {
            kind: item.kind.into(),
            url: item.url,
            poster: item.poster_url,
            alt_text: item.alt_text,
        }
    }
}

impl From<MediaDto> for MediaItem {
    fn from(dto: MediaDto) -> Self {
        Self {
            kind: dto.kind.into(),
            url: dto.url.trim().to_owned(),
            poster_url: clean(dto.poster),
            alt_text: clean(dto.alt_text),
        }
    }
}

pub(crate) fn to_domain(media: Vec<MediaDto>) -> Vec<MediaItem> {
    media.into_iter().map(MediaItem::from).collect()
}

pub(crate) fn to_dto(media: Vec<MediaItem>) -> Vec<MediaDto> {
    media.into_iter().map(MediaDto::from).collect()
}
