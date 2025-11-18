use axum::http::StatusCode;
use serde_json::json;
use uuid::Uuid;

#[tokio::test]
async fn test_create_cheatsheet_success() {
    let app = create_test_app().await;

    let payload = json!({
        "name": "Git Commands",
        "description": "Essential Git commands for version control",
        "category": "development",
        "application": "git",
        "isPublic": false,
        "commands": [
            {
                "name": "Clone Repository",
                "description": "Clone a repository to local machine",
                "command": "git clone <url>",
                "tags": ["clone", "repository"]
            }
        ]
    });

    let response = app
        .post("/api/v1/cheatsheets")
        .json(&payload)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::CREATED);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    assert_eq!(body["name"], "Git Commands");
    assert!(Uuid::parse_str(body["id"].as_str().unwrap()).is_ok());
    assert!(body["createdAt"].is_string());
    assert!(body["updatedAt"].is_string());
}

#[tokio::test]
async fn test_create_cheatsheet_invalid_data() {
    let app = create_test_app().await;

    // Missing required field "name"
    let payload = json!({
        "description": "Test description",
        "category": "development"
    });

    let response = app
        .post("/api/v1/cheatsheets")
        .json(&payload)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    assert!(body["error"].is_object());
    assert!(body["error"]["message"].as_str().unwrap().contains("name"));
}

#[tokio::test]
async fn test_create_cheatsheet_with_duplicate_name() {
    let app = create_test_app().await;

    let payload = json!({
        "name": "Duplicate Cheatsheet",
        "description": "First cheatsheet",
        "category": "test"
    });

    // First creation should succeed
    let response1 = app
        .post("/api/v1/cheatsheets")
        .json(&payload)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response1.status(), StatusCode::CREATED);

    // Second creation with same name should fail
    let response2 = app
        .post("/api/v1/cheatsheets")
        .json(&payload)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response2.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn test_create_cheatsheet_validates_category() {
    let app = create_test_app().await;

    let payload = json!({
        "name": "Test Cheatsheet",
        "description": "Test description",
        "category": "invalid_category_xyz"
    });

    let response = app
        .post("/api/v1/cheatsheets")
        .json(&payload)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    assert!(body["error"]["message"]
        .as_str()
        .unwrap()
        .contains("category"));
}

// Helper function - will be implemented in test setup
async fn create_test_app() -> TestApp {
    unimplemented!("Test app creation not yet implemented")
}