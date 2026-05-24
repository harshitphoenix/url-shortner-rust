//! Business logic. Validates input, generates short codes, persists links.

use std::sync::Arc;

use rand::distributions::{Alphanumeric, DistString};
use url::Url;

use crate::config::Config;
use crate::domain::ShortLink;
use crate::error::{AppError, AppResult};
use crate::repository::ShortLinkRepository;

const MAX_GENERATE_ATTEMPTS: usize = 8;

pub struct UrlShortenerService {
    repo: Arc<dyn ShortLinkRepository>,
    config: Config,
}

impl UrlShortenerService {
    pub fn new(repo: Arc<dyn ShortLinkRepository>, config: Config) -> Self {
        Self { repo, config }
    }

    pub async fn shorten(&self, raw_url: &str) -> AppResult<ShortLink> {
        let target = self.validate_url(raw_url)?;

        for _ in 0..MAX_GENERATE_ATTEMPTS {
            let code = self.generate_code();
            if self.repo.exists(&code).await? {
                continue;
            }
            let link = ShortLink::new(code, target.clone());
            match self.repo.insert(link.clone()).await {
                Ok(()) => return Ok(link),
                Err(AppError::CodeAlreadyExists) => continue,
                Err(e) => return Err(e),
            }
        }
        Err(AppError::Internal)
    }

    pub async fn resolve(&self, code: &str) -> AppResult<ShortLink> {
        if !is_valid_code(code) {
            return Err(AppError::NotFound);
        }
        self.repo.get(code).await?.ok_or(AppError::NotFound)
    }

    pub fn build_short_url(&self, code: &str) -> String {
        format!("{}/{}", self.config.base_url.trim_end_matches('/'), code)
    }

    fn validate_url(&self, raw: &str) -> AppResult<String> {
        let raw = raw.trim();
        if raw.is_empty() {
            return Err(AppError::InvalidUrl);
        }
        if raw.len() > self.config.max_url_length {
            return Err(AppError::UrlTooLong);
        }
        let parsed = Url::parse(raw).map_err(|_| AppError::InvalidUrl)?;
        match parsed.scheme() {
            "http" | "https" => {}
            _ => return Err(AppError::InvalidUrl),
        }
        if parsed.host_str().map(|h| h.is_empty()).unwrap_or(true) {
            return Err(AppError::InvalidUrl);
        }
        Ok(parsed.to_string())
    }

    fn generate_code(&self) -> String {
        Alphanumeric.sample_string(&mut rand::thread_rng(), self.config.code_length)
    }
}

fn is_valid_code(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= 32
        && code.chars().all(|c| c.is_ascii_alphanumeric())
}
