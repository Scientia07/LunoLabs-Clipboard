use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::post,
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::{
    models::{CreateCheatsheet, CreateCommand},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct GenerateCheatsheetRequest {
    pub application: String,
    pub custom_instructions: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct GenerateCheatsheetResponse {
    pub success: bool,
    pub cheatsheet: Option<CreateCheatsheet>,
    pub error: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SuggestCommandsRequest {
    pub context: String,
    pub existing_commands: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct SuggestCommandsResponse {
    pub success: bool,
    pub commands: Vec<CreateCommand>,
    pub error: Option<String>,
}

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/generate", post(generate_cheatsheet))
        .route("/suggest", post(suggest_commands))
}

async fn generate_cheatsheet(
    State(state): State<Arc<AppState>>,
    Json(req): Json<GenerateCheatsheetRequest>,
) -> Result<Json<GenerateCheatsheetResponse>, StatusCode> {
    match state.llm_service.generate_cheatsheet(
        &req.application,
        req.custom_instructions.as_deref(),
    ).await {
        Ok(cheatsheet) => Ok(Json(GenerateCheatsheetResponse {
            success: true,
            cheatsheet: Some(cheatsheet),
            error: None,
        })),
        Err(e) => Ok(Json(GenerateCheatsheetResponse {
            success: false,
            cheatsheet: None,
            error: Some(e.to_string()),
        })),
    }
}

async fn suggest_commands(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SuggestCommandsRequest>,
) -> Result<Json<SuggestCommandsResponse>, StatusCode> {
    match state.llm_service.suggest_commands(
        &req.context,
        req.existing_commands,
    ).await {
        Ok(commands) => Ok(Json(SuggestCommandsResponse {
            success: true,
            commands,
            error: None,
        })),
        Err(e) => Ok(Json(SuggestCommandsResponse {
            success: false,
            commands: vec![],
            error: Some(e.to_string()),
        })),
    }
}