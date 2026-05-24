use async_trait::async_trait;
use dashmap::DashMap;

use crate::domain::ShortLink;
use crate::error::{AppError, AppResult};

use super::ShortLinkRepository;

#[derive(Default)]
pub struct InMemoryRepository {
    inner: DashMap<String, ShortLink>,
}

impl InMemoryRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl ShortLinkRepository for InMemoryRepository {
    async fn insert(&self, link: ShortLink) -> AppResult<()> {
        use dashmap::mapref::entry::Entry;
        match self.inner.entry(link.code.clone()) {
            Entry::Occupied(_) => Err(AppError::CodeAlreadyExists),
            Entry::Vacant(slot) => {
                slot.insert(link);
                Ok(())
            }
        }
    }

    async fn get(&self, code: &str) -> AppResult<Option<ShortLink>> {
        Ok(self.inner.get(code).map(|v| v.clone()))
    }

    async fn exists(&self, code: &str) -> AppResult<bool> {
        Ok(self.inner.contains_key(code))
    }
}
