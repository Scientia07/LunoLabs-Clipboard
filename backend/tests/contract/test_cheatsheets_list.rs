use axum::http::StatusCode;
use serde_json::json;

#[tokio::test]
async fn test_list_cheatsheets_returns_200() {
    // This test MUST fail initially - no implementation exists yet
    let app = create_test_app().await;

    let response = app
        .get("/api/v1/cheatsheets")
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::OK);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    assert!(body["data"].is_array());
    assert!(body["pagination"].is_object());
}

#[tokio::test]
async fn test_list_cheatsheets_with_category_filter() {
    let app = create_test_app().await;

    let response = app
        .get("/api/v1/cheatsheets?category=development")
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::OK);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    let cheatsheets = body["data"].as_array().expect("Expected array");

    for cheatsheet in cheatsheets {
        assert_eq!(cheatsheet["category"], "development");
    }
}

#[tokio::test]
async fn test_list_cheatsheets_with_search() {
    let app = create_test_app().await;

    let response = app
        .get("/api/v1/cheatsheets?search=git")
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::OK);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    let cheatsheets = body["data"].as_array().expect("Expected array");

    // All results should contain "git" in name or description
    for cheatsheet in cheatsheets {
        let name = cheatsheet["name"].as_str().unwrap_or("");
        let description = cheatsheet["description"].as_str().unwrap_or("");
        assert!(
            name.to_lowercase().contains("git") || description.to_lowercase().contains("git"),
            "Search results should contain 'git'"
        );
    }
}

#[tokio::test]
async fn test_list_cheatsheets_pagination() {
    let app = create_test_app().await;

    let response = app
        .get("/api/v1/cheatsheets?page=2&limit=10")
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::OK);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    let pagination = &body["pagination"];

    assert_eq!(pagination["page"], 2);
    assert_eq!(pagination["limit"], 10);
    assert!(pagination["total"].is_number());
    assert!(pagination["totalPages"].is_number());
}

// Helper function - will be implemented in test setup
async fn create_test_app() -> TestApp {
    unimplemented!("Test app creation not yet implemented")
}