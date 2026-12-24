//! Cache endpoints for the launcher on `/internal/cache` (`cache` capability). The covers are read
//! again from the audio files when they are shown.

use crate::library::Service;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get},
    Json, Router,
};
use serde_json::json;
use std::sync::Arc;

const COVERS: &str = "covers";

pub fn router(service: Arc<Service>) -> Router {
    Router::new()
        .route("/internal/cache", get(list))
        .route("/internal/cache/{id}", delete(clear))
        .with_state(service)
}

async fn list(State(service): State<Arc<Service>>) -> Response {
    let (bytes, items) = tokio::task::spawn_blocking(move || service.covers.usage())
        .await
        .unwrap_or_default();
    Json(json!({
        "caches": [{
            "id": COVERS,
            "label": "Copertine dell’app Musica",
            "bytes": bytes,
            "items": items,
        }]
    }))
    .into_response()
}

async fn clear(State(service): State<Arc<Service>>, Path(id): Path<String>) -> Response {
    if id != COVERS {
        return (StatusCode::NOT_FOUND, "unknown cache").into_response();
    }
    match tokio::task::spawn_blocking(move || service.covers.clear()).await {
        Ok(Ok(())) => StatusCode::NO_CONTENT.into_response(),
        Ok(Err(error)) => error.into_response(),
        Err(error) => crate::error::ApiError::from(error).into_response(),
    }
}

#[cfg(test)]
#[path = "../tests/caches.rs"]
mod tests;
