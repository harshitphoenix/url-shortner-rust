use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortLink {
    pub code: String,
    pub target_url: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

impl ShortLink {
    pub fn new(code: String, target_url: String) -> Self {
        Self {
            code,
            target_url,
            created_at: OffsetDateTime::now_utc(),
        }
    }
}
