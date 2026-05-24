//! Storage abstraction (repository pattern).
//!
//! The `ShortLinkRepository` trait decouples the service layer from any
//! particular database. Swap `InMemoryRepository` for a SQL/Redis impl
//! without touching the service or HTTP layers.

mod in_memory;

pub use in_memory::InMemoryRepository;

use async_trait::async_trait;

use crate::domain::ShortLink;
use crate::error::AppResult;

#[async_trait]
pub trait ShortLinkRepository: Send + Sync + 'static {
    async fn insert(&self, link: ShortLink) -> AppResult<()>;
    async fn get(&self, code: &str) -> AppResult<Option<ShortLink>>;
    async fn exists(&self, code: &str) -> AppResult<bool>;
}
