use async_trait::async_trait;
use portfolio_domain::DomainResult;
use portfolio_domain::repository::MaintenanceRepository;
use sqlx::PgPool;

use crate::error::db_error;

#[derive(Debug, Clone)]
pub struct PgMaintenanceRepository {
    pool: PgPool,
}

impl PgMaintenanceRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl MaintenanceRepository for PgMaintenanceRepository {
    async fn ping(&self) -> DomainResult<()> {
        sqlx::query_scalar!("SELECT 1 AS \"ok!\"")
            .fetch_one(&self.pool)
            .await
            .map_err(db_error)?;
        Ok(())
    }

    async fn delete_all_content(&self) -> DomainResult<()> {
        sqlx::query!(
            r#"
            TRUNCATE research_media, project_media, experience_media, publications, documents,
                     research, projects, experience, media_assets, profile_links, profile
            RESTART IDENTITY
            "#
        )
        .execute(&self.pool)
        .await
        .map_err(db_error)?;
        tracing::warn!("all content deleted");
        Ok(())
    }
}
