#[cfg(test)]
mod api_endpoint_tests {
    use axum::{
        body::Body,
        http::{Request, StatusCode},
        Router,
    };
    use tower::ServiceExt;
    use sqlx::SqlitePool;
    use std::sync::Arc;

    async fn setup_test_app() -> Router {
        let pool = SqlitePool::connect(":memory:").await.unwrap();

        // Run migrations
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();

        let app_state = Arc::new(cheatsheet_manager::state::AppState::new(pool).await.unwrap());
        cheatsheet_manager::api::routes().with_state(app_state)
    }

    #[tokio::test]
    async fn test_list_cheatsheets_empty() {
        let app = setup_test_app().await;

        let response = app
            .oneshot(Request::builder()
                .uri("/api/cheatsheets")
                .body(Body::empty())
                .unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_create_cheatsheet() {
        let app = setup_test_app().await;

        let body = r#"{
            "name": "Git Commands",
            "description": "Common Git commands",
            "category": "Development",
            "commands": []
        }"#;

        let response = app
            .oneshot(Request::builder()
                .uri("/api/cheatsheets")
                .method("POST")
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn test_search_endpoint() {
        let app = setup_test_app().await;

        let response = app
            .oneshot(Request::builder()
                .uri("/api/search?q=test")
                .body(Body::empty())
                .unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_preferences_endpoint() {
        let app = setup_test_app().await;

        let response = app
            .oneshot(Request::builder()
                .uri("/api/preferences/test-user")
                .body(Body::empty())
                .unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }
}