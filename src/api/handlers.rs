use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::Json;

use crate::error::AppResult;

use super::dto::{ShortenRequest, ShortenResponse};
use super::SharedService;

pub async fn health() -> impl IntoResponse {
    (StatusCode::OK, [(header::CONTENT_TYPE, "application/json")], r#"{"status":"ok"}"#)
}

pub async fn shorten(
    State(service): State<SharedService>,
    Json(payload): Json<ShortenRequest>,
) -> AppResult<Response> {
    let link = service.shorten(&payload.url).await?;
    let body = ShortenResponse {
        short_url: service.build_short_url(&link.code),
        code: link.code,
        target_url: link.target_url,
    };
    Ok((StatusCode::CREATED, Json(body)).into_response())
}

pub async fn redirect(
    State(service): State<SharedService>,
    Path(code): Path<String>,
) -> AppResult<Response> {
    let link = service.resolve(&code).await?;
    // 307 preserves method; for a shortener 302 is also fine. Using 302 to avoid
    // browser/proxy caching of stale targets.
    Ok(Redirect::to(&link.target_url).into_response())
}
