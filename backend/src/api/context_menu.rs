use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{post, delete},
    Router,
};
use serde::Serialize;
use std::sync::Arc;

use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct ContextMenuResponse {
    pub success: bool,
    pub message: String,
}

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/register", post(register))
        .route("/unregister", delete(unregister))
}

async fn register(
    State(state): State<Arc<AppState>>,
) -> Result<Json<ContextMenuResponse>, StatusCode> {
    match state.context_menu_service.register_context_menu().await {
        Ok(_) => Ok(Json(ContextMenuResponse {
            success: true,
            message: "Context menu registered successfully".to_string(),
        })),
        Err(e) => Ok(Json(ContextMenuResponse {
            success: false,
            message: format!("Failed to register: {}", e),
        })),
    }
}

async fn unregister(
    State(state): State<Arc<AppState>>,
) -> Result<Json<ContextMenuResponse>, StatusCode> {
    match state.context_menu_service.unregister_context_menu().await {
        Ok(_) => Ok(Json(ContextMenuResponse {
            success: true,
            message: "Context menu unregistered successfully".to_string(),
        })),
        Err(e) => Ok(Json(ContextMenuResponse {
            success: false,
            message: format!("Failed to unregister: {}", e),
        })),
    }
}