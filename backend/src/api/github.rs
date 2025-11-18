use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct ImportQuery {
    pub url: String,
}

#[derive(Debug, Serialize)]
pub struct ImportResponse {
    pub success: bool,
    pub message: String,
    pub cheatsheet_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ListFilesQuery {
    pub owner: String,
    pub repo: String,
    pub path: Option<String>,
}

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/import", post(import_cheatsheet))
        .route("/list", get(list_files))
}

async fn import_cheatsheet(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ImportQuery>,
) -> Result<Json<ImportResponse>, StatusCode> {
    match state.github_service.import_cheatsheet(&query.url).await {
        Ok(content) => {
            // TODO: Parse content and create cheatsheet
            Ok(Json(ImportResponse {
                success: true,
                message: "Cheatsheet imported successfully".to_string(),
                cheatsheet_id: Some("placeholder-id".to_string()),
            }))
        },
        Err(e) => Ok(Json(ImportResponse {
            success: false,
            message: format!("Failed to import: {}", e),
            cheatsheet_id: None,
        })),
    }
}

async fn list_files(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListFilesQuery>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let path = query.path.as_deref().unwrap_or("");

    match state.github_service.list_repository_files(&query.owner, &query.repo, path).await {
        Ok(files) => Ok(Json(serde_json::to_value(files).unwrap())),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}