use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::{get, post, delete},
    Router,
};
use serde::Deserialize;
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    models::{CreateUsageHistory, UsageStats},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct StatsQuery {
    pub period: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TrackUsageRequest {
    pub cheatsheet_id: Uuid,
    pub usage: CreateUsageHistory,
}

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/:user_id/track", post(track_usage))
        .route("/:user_id/stats", get(get_stats))
        .route("/:user_id/suggestions", get(get_suggestions))
        .route("/cleanup", delete(cleanup_old))
}

async fn track_usage(
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<String>,
    Json(req): Json<TrackUsageRequest>,
) -> Result<StatusCode, StatusCode> {
    match state.usage_service.track_usage(
        user_id,
        req.cheatsheet_id,
        req.usage,
    ).await {
        Ok(_) => Ok(StatusCode::CREATED),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

async fn get_stats(
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<String>,
    Query(query): Query<StatsQuery>,
) -> Result<Json<UsageStats>, StatusCode> {
    let period = query.period.as_deref().unwrap_or("week");

    match state.usage_service.get_usage_stats(&user_id, period).await {
        Ok(stats) => Ok(Json(stats)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

#[derive(Debug, Deserialize)]
pub struct SuggestionsQuery {
    pub application: String,
}

async fn get_suggestions(
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<String>,
    Query(query): Query<SuggestionsQuery>,
) -> Result<Json<Vec<Uuid>>, StatusCode> {
    match state.usage_service.get_context_suggestions(&user_id, &query.application).await {
        Ok(suggestions) => Ok(Json(suggestions)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

#[derive(Debug, Deserialize)]
pub struct CleanupQuery {
    pub days: Option<i64>,
}

#[derive(Debug, serde::Serialize)]
pub struct CleanupResponse {
    pub deleted: u64,
}

async fn cleanup_old(
    State(state): State<Arc<AppState>>,
    Query(query): Query<CleanupQuery>,
) -> Result<Json<CleanupResponse>, StatusCode> {
    let days = query.days.unwrap_or(90);

    match state.usage_service.cleanup_old_history(days).await {
        Ok(deleted) => Ok(Json(CleanupResponse { deleted })),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}