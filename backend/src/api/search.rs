use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Json,
    routing::get,
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::{
    models::{SearchResult},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: String,
    pub category: Option<String>,
    pub application: Option<String>,
    pub limit: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct SearchResponse {
    pub results: Vec<SearchResult>,
    pub total: usize,
    pub query: String,
}

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(search))
        .route("/suggestions", get(suggestions))
}

async fn search(
    State(state): State<Arc<AppState>>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<SearchResponse>, StatusCode> {
    let limit = query.limit.unwrap_or(20).min(100);

    match state.search_service.search(
        &query.q,
        query.category,
        query.application,
        limit,
    ).await {
        Ok(results) => {
            let total = results.len();
            Ok(Json(SearchResponse {
                results,
                total,
                query: query.q,
            }))
        },
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

#[derive(Debug, Deserialize)]
pub struct SuggestionsQuery {
    pub prefix: String,
    pub limit: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct SuggestionsResponse {
    pub suggestions: Vec<String>,
}

async fn suggestions(
    State(state): State<Arc<AppState>>,
    Query(query): Query<SuggestionsQuery>,
) -> Result<Json<SuggestionsResponse>, StatusCode> {
    let limit = query.limit.unwrap_or(10).min(20);

    match state.search_service.get_suggestions(&query.prefix, limit).await {
        Ok(suggestions) => Ok(Json(SuggestionsResponse { suggestions })),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}