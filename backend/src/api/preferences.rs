use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{get, put, post},
    Router,
};
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    models::{UserPreferences, UpdateUserPreferences},
    state::AppState,
};

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/:user_id", get(get_preferences).put(update_preferences))
        .route("/:user_id/favorites/:cheatsheet_id", post(add_favorite).delete(remove_favorite))
        .route("/:user_id/recent/:cheatsheet_id", post(add_recent))
        .route("/:user_id/search-history", post(add_search_history))
}

async fn get_preferences(
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<String>,
) -> Result<Json<UserPreferences>, StatusCode> {
    match state.preferences_service.get_preferences(&user_id).await {
        Ok(prefs) => Ok(Json(prefs)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn update_preferences(
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<String>,
    Json(update): Json<UpdateUserPreferences>,
) -> Result<Json<UserPreferences>, StatusCode> {
    match state.preferences_service.update_preferences(&user_id, update).await {
        Ok(prefs) => Ok(Json(prefs)),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

async fn add_favorite(
    State(state): State<Arc<AppState>>,
    Path((user_id, cheatsheet_id)): Path<(String, Uuid)>,
) -> Result<StatusCode, StatusCode> {
    match state.preferences_service.add_to_favorites(&user_id, cheatsheet_id).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

async fn remove_favorite(
    State(state): State<Arc<AppState>>,
    Path((user_id, cheatsheet_id)): Path<(String, Uuid)>,
) -> Result<StatusCode, StatusCode> {
    // TODO: Implement remove from favorites in service
    Ok(StatusCode::NO_CONTENT)
}

async fn add_recent(
    State(state): State<Arc<AppState>>,
    Path((user_id, cheatsheet_id)): Path<(String, Uuid)>,
) -> Result<StatusCode, StatusCode> {
    match state.preferences_service.add_to_recent(&user_id, cheatsheet_id).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

#[derive(serde::Deserialize)]
pub struct AddSearchHistoryRequest {
    pub query: String,
}

async fn add_search_history(
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<String>,
    Json(req): Json<AddSearchHistoryRequest>,
) -> Result<StatusCode, StatusCode> {
    match state.preferences_service.add_search_history(&user_id, req.query).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}