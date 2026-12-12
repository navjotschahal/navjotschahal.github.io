//! Media attachments shared by research, projects and experience.
//!
//! Reads aggregate attachments into a JSON array inside the parent query (one
//! round trip per list). Writes replace the attachment list inside the
//! parent's transaction, reusing `media_assets` rows by URL.

use portfolio_domain::DomainResult;
use portfolio_domain::model::{MediaItem, MediaKind};
use serde::Deserialize;
use sqlx::PgConnection;

use crate::error::corrupt;

/// One element of the `media` JSON array built by the read queries.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MediaRow {
    kind: String,
    url: String,
    poster_url: Option<String>,
    alt_text: Option<String>,
}

pub(crate) fn to_domain(rows: Vec<MediaRow>) -> DomainResult<Vec<MediaItem>> {
    rows.into_iter()
        .map(|row| {
            Ok(MediaItem {
                kind: row.kind.parse::<MediaKind>().map_err(corrupt)?,
                url: row.url,
                poster_url: row.poster_url,
                alt_text: row.alt_text,
            })
        })
        .collect()
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum MediaOwner {
    Research,
    Project,
    Experience,
}

/// Replaces the owner's attachments with `items`, in order.
pub(crate) async fn replace_media(
    conn: &mut PgConnection,
    owner: MediaOwner,
    owner_id: i64,
    items: &[MediaItem],
) -> Result<(), sqlx::Error> {
    match owner {
        MediaOwner::Research => {
            sqlx::query!("DELETE FROM research_media WHERE research_id = $1", owner_id)
                .execute(&mut *conn)
                .await?;
        }
        MediaOwner::Project => {
            sqlx::query!("DELETE FROM project_media WHERE project_id = $1", owner_id)
                .execute(&mut *conn)
                .await?;
        }
        MediaOwner::Experience => {
            sqlx::query!(
                "DELETE FROM experience_media WHERE experience_id = $1",
                owner_id
            )
            .execute(&mut *conn)
            .await?;
        }
    }

    for (index, item) in items.iter().enumerate() {
        // Validation caps the list at 50 items, so the index always fits.
        let position = i32::try_from(index).unwrap_or(i32::MAX);
        let media_id = sqlx::query_scalar!(
            r#"
            INSERT INTO media_assets (kind, url, poster_url, alt_text)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (url) DO UPDATE
                SET kind = EXCLUDED.kind,
                    poster_url = EXCLUDED.poster_url,
                    alt_text = EXCLUDED.alt_text
            RETURNING id
            "#,
            item.kind.as_str(),
            item.url,
            item.poster_url,
            item.alt_text,
        )
        .fetch_one(&mut *conn)
        .await?;

        match owner {
            MediaOwner::Research => {
                sqlx::query!(
                    "INSERT INTO research_media (research_id, media_id, position) VALUES ($1, $2, $3)",
                    owner_id,
                    media_id,
                    position
                )
                .execute(&mut *conn)
                .await?;
            }
            MediaOwner::Project => {
                sqlx::query!(
                    "INSERT INTO project_media (project_id, media_id, position) VALUES ($1, $2, $3)",
                    owner_id,
                    media_id,
                    position
                )
                .execute(&mut *conn)
                .await?;
            }
            MediaOwner::Experience => {
                sqlx::query!(
                    "INSERT INTO experience_media (experience_id, media_id, position) VALUES ($1, $2, $3)",
                    owner_id,
                    media_id,
                    position
                )
                .execute(&mut *conn)
                .await?;
            }
        }
    }
    Ok(())
}
