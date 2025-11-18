pub mod cheatsheets;
pub mod commands;
pub mod preferences;
pub mod search;
pub mod usage;
pub mod github;
pub mod llm;
pub mod context_menu;

use axum::{Router, Extension};
use std::sync::Arc;
use crate::state::AppState;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .nest("/api/cheatsheets", cheatsheets::routes())
        .nest("/api/commands", commands::routes())
        .nest("/api/preferences", preferences::routes())
        .nest("/api/search", search::routes())
        .nest("/api/usage", usage::routes())
        .nest("/api/github", github::routes())
        .nest("/api/llm", llm::routes())
        .nest("/api/context-menu", context_menu::routes())
}