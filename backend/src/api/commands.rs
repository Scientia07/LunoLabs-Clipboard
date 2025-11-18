use axum::{
    extract::{Path, State, Query},
    http::StatusCode,
    response::Json,
    routing::{get, post, put, delete},
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    models::{Command, CreateCommand, UpdateCommand},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct CopyQuery {
    pub notify: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct CopyResponse {
    pub success: bool,
    pub message: String,
}

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", post(create_command))
        .route("/:id", get(get_command).put(update_command).delete(delete_command))
        .route("/:id/copy", post(copy_command))
        .route("/:id/increment", post(increment_usage))
}

async fn create_command(
    State(state): State<Arc<AppState>>,
    Json(create): Json<CreateCommand>,
) -> Result<(StatusCode, Json<Command>), StatusCode> {
    match state.command_service.create_command(create).await {
        Ok(command) => Ok((StatusCode::CREATED, Json(command))),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

async fn get_command(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Command>, StatusCode> {
    match state.command_service.get_command(id).await {
        Ok(Some(command)) => Ok(Json(command)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn update_command(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(update): Json<UpdateCommand>,
) -> Result<Json<Command>, StatusCode> {
    match state.command_service.update_command(id, update).await {
        Ok(command) => Ok(Json(command)),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

async fn delete_command(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    match state.command_service.delete_command(id).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(_) => Err(StatusCode::NOT_FOUND),
    }
}

async fn copy_command(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Query(query): Query<CopyQuery>,
) -> Result<Json<CopyResponse>, StatusCode> {
    let notify = query.notify.unwrap_or(true);

    match state.command_service.copy_to_clipboard(id, notify).await {
        Ok(_) => Ok(Json(CopyResponse {
            success: true,
            message: "Command copied to clipboard".to_string(),
        })),
        Err(e) => Ok(Json(CopyResponse {
            success: false,
            message: format!("Failed to copy: {}", e),
        })),
    }
}

async fn increment_usage(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    match state.command_service.increment_usage(id).await {
        Ok(count) => Ok(Json(serde_json::json!({
            "usage_count": count,
        }))),
        Err(_) => Err(StatusCode::NOT_FOUND),
    }
}