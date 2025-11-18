// Contract tests - API endpoint testing
mod contract {
    mod test_cheatsheets_list;
    mod test_cheatsheets_create;
    mod test_cheatsheets_get;
    mod test_commands_copy;
    mod test_search;
}

// Integration tests - System component testing
mod integration {
    mod test_context_menu;
    mod test_clipboard;
}

// Common test utilities
pub mod common {
    use axum::{Router, routing::{get, post}, http::StatusCode};
    use sqlx::{SqlitePool, migrate::MigrateDatabase};
    use std::sync::Arc;

    pub struct TestApp {
        pub client: reqwest::Client,
        pub address: String,
        pub db_pool: SqlitePool,
    }

    impl TestApp {
        pub async fn new() -> Self {
            // Create test database
            let db_url = "sqlite::memory:";
            sqlx::Sqlite::create_database(db_url).await.unwrap();

            let db_pool = SqlitePool::connect(db_url).await.unwrap();

            // Run migrations
            sqlx::migrate!("./migrations")
                .run(&db_pool)
                .await
                .unwrap();

            // Create test router
            let app = create_test_router(db_pool.clone());

            // Start test server
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                .await
                .unwrap();
            let address = format!("http://{}", listener.local_addr().unwrap());

            tokio::spawn(async move {
                axum::serve(listener, app).await.unwrap();
            });

            Self {
                client: reqwest::Client::new(),
                address,
                db_pool,
            }
        }

        pub async fn get(&self, path: &str) -> reqwest::RequestBuilder {
            self.client.get(format!("{}{}", self.address, path))
        }

        pub async fn post(&self, path: &str) -> reqwest::RequestBuilder {
            self.client.post(format!("{}{}", self.address, path))
        }

        pub async fn put(&self, path: &str) -> reqwest::RequestBuilder {
            self.client.put(format!("{}{}", self.address, path))
        }

        pub async fn delete(&self, path: &str) -> reqwest::RequestBuilder {
            self.client.delete(format!("{}{}", self.address, path))
        }
    }

    fn create_test_router(db_pool: SqlitePool) -> Router {
        // This will be replaced with actual router when implementing
        Router::new()
            .route("/health", get(|| async { StatusCode::OK }))
            .route("/api/v1/cheatsheets", get(|| async { StatusCode::NOT_IMPLEMENTED }))
            .route("/api/v1/cheatsheets", post(|| async { StatusCode::NOT_IMPLEMENTED }))
            .route("/api/v1/search", post(|| async { StatusCode::NOT_IMPLEMENTED }))
            .with_state(Arc::new(db_pool))
    }
}

// Re-export for use in tests
pub use common::TestApp;