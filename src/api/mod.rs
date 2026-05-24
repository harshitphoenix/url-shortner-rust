//! HTTP layer: router, handlers, DTOs.

mod dto;
mod handlers;

use std::sync::Arc;

use axum::routing::{get, post};
use axum::Router;
use tower_http::trace::TraceLayer;

use crate::service::UrlShortenerService;

pub type SharedService = Arc<UrlShortenerService>;

pub fn router(service: SharedService) -> Router {
    Router::new()
        .route("/health", get(handlers::health))
        .route("/shorten", post(handlers::shorten))
        .route("/:code", get(handlers::redirect))
        .layer(TraceLayer::new_for_http())
        .with_state(service)
}
