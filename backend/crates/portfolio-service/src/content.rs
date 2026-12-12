use std::sync::Arc;

use portfolio_domain::model::{Content, Entity, Id, Visibility};
use portfolio_domain::repository::CrudRepository;
use portfolio_domain::{DomainError, DomainResult};

/// CRUD use cases for one content type, like an abstract `CrudService<T>`
/// base class in a Spring application.
pub struct ContentService<T: Content> {
    repository: Arc<dyn CrudRepository<T>>,
}

impl<T: Content> std::fmt::Debug for ContentService<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ContentService").field("entity", &T::NAME).finish()
    }
}

impl<T: Content> ContentService<T> {
    pub fn new(repository: Arc<dyn CrudRepository<T>>) -> Self {
        Self { repository }
    }

    pub async fn list(&self, visibility: Visibility) -> DomainResult<Vec<Entity<T>>> {
        self.repository.find_all(visibility).await
    }

    pub async fn get(&self, id: Id, visibility: Visibility) -> DomainResult<Entity<T>> {
        self.repository
            .find_by_id(id, visibility)
            .await?
            .ok_or_else(|| DomainError::not_found(T::NAME, id))
    }

    pub async fn create(&self, data: T) -> DomainResult<Entity<T>> {
        data.validate()?;
        let created = self.repository.create(&data).await?;
        tracing::info!(entity = T::NAME, id = created.id, "created");
        Ok(created)
    }

    pub async fn update(&self, id: Id, data: T) -> DomainResult<Entity<T>> {
        data.validate()?;
        let updated = self
            .repository
            .update(id, &data)
            .await?
            .ok_or_else(|| DomainError::not_found(T::NAME, id))?;
        tracing::info!(entity = T::NAME, id, "updated");
        Ok(updated)
    }

    pub async fn delete(&self, id: Id) -> DomainResult<()> {
        if self.repository.delete(id).await? {
            tracing::info!(entity = T::NAME, id, "deleted");
            Ok(())
        } else {
            Err(DomainError::not_found(T::NAME, id))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{InMemoryRepository, sample_document};

    fn service() -> ContentService<portfolio_domain::model::Document> {
        ContentService::new(Arc::new(InMemoryRepository::default()))
    }

    #[tokio::test]
    async fn create_rejects_invalid_content_without_storing_it() {
        let service = service();
        let mut doc = sample_document();
        doc.title = "  ".into();

        assert!(matches!(
            service.create(doc).await,
            Err(DomainError::Validation(_))
        ));
        assert!(service.list(Visibility::All).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn unpublished_items_are_hidden_from_public_reads() {
        let service = service();
        let mut doc = sample_document();
        doc.is_published = false;
        let created = service.create(doc).await.unwrap();

        assert!(
            service
                .list(Visibility::PublishedOnly)
                .await
                .unwrap()
                .is_empty()
        );
        assert!(matches!(
            service.get(created.id, Visibility::PublishedOnly).await,
            Err(DomainError::NotFound { .. })
        ));
        assert_eq!(
            service.get(created.id, Visibility::All).await.unwrap().id,
            created.id
        );
    }

    #[tokio::test]
    async fn update_and_delete_report_missing_ids() {
        let service = service();
        assert!(matches!(
            service.update(42, sample_document()).await,
            Err(DomainError::NotFound { id: 42, .. })
        ));
        assert!(matches!(
            service.delete(42).await,
            Err(DomainError::NotFound { id: 42, .. })
        ));
    }

    #[tokio::test]
    async fn full_lifecycle() {
        let service = service();
        let created = service.create(sample_document()).await.unwrap();

        let mut changed = sample_document();
        changed.title = "Teaching Statement".into();
        let updated = service.update(created.id, changed).await.unwrap();
        assert_eq!(updated.data.title, "Teaching Statement");

        service.delete(created.id).await.unwrap();
        assert!(service.list(Visibility::All).await.unwrap().is_empty());
    }
}
