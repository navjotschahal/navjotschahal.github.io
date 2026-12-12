//! In-memory repository for service unit tests.

use std::sync::Mutex;

use async_trait::async_trait;
use chrono::Utc;
use portfolio_domain::DomainResult;
use portfolio_domain::model::{Content, Document, DocumentKind, Entity, Id, Visibility};
use portfolio_domain::repository::CrudRepository;

#[derive(Debug)]
pub struct InMemoryRepository<T> {
    rows: Mutex<Vec<Entity<T>>>,
    next_id: Mutex<Id>,
}

impl<T> Default for InMemoryRepository<T> {
    fn default() -> Self {
        Self {
            rows: Mutex::new(Vec::new()),
            next_id: Mutex::new(1),
        }
    }
}

fn visible<T: Content>(entity: &Entity<T>, visibility: Visibility) -> bool {
    visibility.includes_unpublished() || entity.data.is_published()
}

#[async_trait]
impl<T: Content> CrudRepository<T> for InMemoryRepository<T> {
    async fn find_all(&self, visibility: Visibility) -> DomainResult<Vec<Entity<T>>> {
        let mut rows: Vec<_> = self
            .rows
            .lock()
            .unwrap()
            .iter()
            .filter(|e| visible(e, visibility))
            .cloned()
            .collect();
        rows.sort_by_key(|e| (e.data.sort_order(), e.id));
        Ok(rows)
    }

    async fn find_by_id(&self, id: Id, visibility: Visibility) -> DomainResult<Option<Entity<T>>> {
        Ok(self
            .rows
            .lock()
            .unwrap()
            .iter()
            .find(|e| e.id == id && visible(e, visibility))
            .cloned())
    }

    async fn create(&self, data: &T) -> DomainResult<Entity<T>> {
        let mut next_id = self.next_id.lock().unwrap();
        let now = Utc::now();
        let entity = Entity {
            id: *next_id,
            data: data.clone(),
            created_at: now,
            updated_at: now,
        };
        *next_id += 1;
        self.rows.lock().unwrap().push(entity.clone());
        Ok(entity)
    }

    async fn update(&self, id: Id, data: &T) -> DomainResult<Option<Entity<T>>> {
        let mut rows = self.rows.lock().unwrap();
        Ok(rows.iter_mut().find(|e| e.id == id).map(|e| {
            e.data = data.clone();
            e.updated_at = Utc::now();
            e.clone()
        }))
    }

    async fn delete(&self, id: Id) -> DomainResult<bool> {
        let mut rows = self.rows.lock().unwrap();
        let before = rows.len();
        rows.retain(|e| e.id != id);
        Ok(rows.len() != before)
    }
}

pub fn sample_document() -> Document {
    Document {
        kind: DocumentKind::ResearchStatement,
        title: "Research Statement".into(),
        description: None,
        url: "documents/research_statement.pdf".into(),
        version_label: Some("2026".into()),
        sort_order: 0,
        is_published: true,
    }
}
