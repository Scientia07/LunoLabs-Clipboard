use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::{get, post, put, delete},
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    models::{Cheatsheet, CreateCheatsheet, UpdateCheatsheet, CheatsheetSource},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub category: Option<String>,
    pub source: Option<String>,
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct ListResponse {
    pub cheatsheets: Vec<Cheatsheet>,
    pub total: usize,
    pub page: u32,
    pub limit: u32,
}

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(list_cheatsheets).post(create_cheatsheet))
        .route("/:id", get(get_cheatsheet).put(update_cheatsheet).delete(delete_cheatsheet))
        .route("/:id/export", get(export_cheatsheet))
        .route("/:id/version", post(create_version))
}

async fn list_cheatsheets(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListQuery>,
) -> Result<Json<ListResponse>, StatusCode> {
    let limit = query.limit.unwrap_or(20).min(100);
    let page = query.page.unwrap_or(0);

    let source = query.source.and_then(|s| match s.as_str() {
        "local" => Some(CheatsheetSource::Local),
        "github" => Some(CheatsheetSource::GitHub),
        "community" => Some(CheatsheetSource::Community),
        _ => None,
    });

    match state.cheatsheet_service.list_cheatsheets(
        query.category,
        source,
        limit,
        page * limit,
    ).await {
        Ok(cheatsheets) => {
            let total = cheatsheets.len();
            Ok(Json(ListResponse {
                cheatsheets,
                total,
                page,
                limit,
            }))
        },
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn create_cheatsheet(
    State(state): State<Arc<AppState>>,
    Json(create): Json<CreateCheatsheet>,
) -> Result<(StatusCode, Json<Cheatsheet>), StatusCode> {
    match state.cheatsheet_service.create_cheatsheet(
        create,
        "current_user".to_string(), // TODO: Get from auth context
    ).await {
        Ok(cheatsheet) => Ok((StatusCode::CREATED, Json(cheatsheet))),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

async fn get_cheatsheet(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Cheatsheet>, StatusCode> {
    match state.cheatsheet_service.get_cheatsheet(id).await {
        Ok(Some(cheatsheet)) => Ok(Json(cheatsheet)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn update_cheatsheet(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(update): Json<UpdateCheatsheet>,
) -> Result<Json<Cheatsheet>, StatusCode> {
    match state.cheatsheet_service.update_cheatsheet(id, update).await {
        Ok(cheatsheet) => Ok(Json(cheatsheet)),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

async fn delete_cheatsheet(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    match state.cheatsheet_service.delete_cheatsheet(id).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(_) => Err(StatusCode::NOT_FOUND),
    }
}

async fn export_cheatsheet(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    match state.cheatsheet_service.export_cheatsheet(id).await {
        Ok(data) => Ok(Json(data)),
        Err(_) => Err(StatusCode::NOT_FOUND),
    }
}

async fn create_version(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<serde_json::Value>), StatusCode> {
    match state.cheatsheet_service.create_version(
        id,
        "Version created via API".to_string(),
    ).await {
        Ok(version) => Ok((StatusCode::CREATED, Json(serde_json::json!({
            "message": "Version created successfully",
            "version_id": version.id
        })))),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}