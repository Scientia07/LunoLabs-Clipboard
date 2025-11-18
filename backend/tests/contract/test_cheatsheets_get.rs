use axum::http::StatusCode;
use serde_json::json;
use uuid::Uuid;

#[tokio::test]
async fn test_get_cheatsheet_by_id_success() {
    let app = create_test_app().await;

    // First create a cheatsheet
    let create_payload = json!({
        "name": "Test Cheatsheet",
        "description": "Test description",
        "category": "test"
    });

    let create_response = app
        .post("/api/v1/cheatsheets")
        .json(&create_payload)
        .send()
        .await
        .expect("Failed to create cheatsheet");

    let created: serde_json::Value = create_response.json().await.unwrap();
    let id = created["id"].as_str().unwrap();

    // Now get it by ID
    let response = app
        .get(&format!("/api/v1/cheatsheets/{}", id))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::OK);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    assert_eq!(body["id"], id);
    assert_eq!(body["name"], "Test Cheatsheet");
    assert_eq!(body["description"], "Test description");
}

#[tokio::test]
async fn test_get_cheatsheet_not_found() {
    let app = create_test_app().await;

    let fake_id = Uuid::new_v4();
    let response = app
        .get(&format!("/api/v1/cheatsheets/{}", fake_id))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    assert!(body["error"].is_object());
    assert!(body["error"]["code"].as_str().unwrap().contains("NOT_FOUND"));
}

#[tokio::test]
async fn test_get_cheatsheet_invalid_id() {
    let app = create_test_app().await;

    let response = app
        .get("/api/v1/cheatsheets/not-a-valid-uuid")
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    assert!(body["error"]["message"]
        .as_str()
        .unwrap()
        .contains("Invalid"));
}

#[tokio::test]
async fn test_get_cheatsheet_includes_commands() {
    let app = create_test_app().await;

    // Create cheatsheet with commands
    let create_payload = json!({
        "name": "Cheatsheet with Commands",
        "description": "Test description",
        "category": "test",
        "commands": [
            {
                "name": "Command 1",
                "description": "First command",
                "command": "echo 'hello'"
            },
            {
                "name": "Command 2",
                "description": "Second command",
                "command": "echo 'world'"
            }
        ]
    });

    let create_response = app
        .post("/api/v1/cheatsheets")
        .json(&create_payload)
        .send()
        .await
        .expect("Failed to create cheatsheet");

    let created: serde_json::Value = create_response.json().await.unwrap();
    let id = created["id"].as_str().unwrap();

    // Get cheatsheet and verify commands are included
    let response = app
        .get(&format!("/api/v1/cheatsheets/{}", id))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::OK);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    let commands = body["commands"].as_array().expect("Expected commands array");
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0]["name"], "Command 1");
    assert_eq!(commands[1]["name"], "Command 2");
}

// Helper function - will be implemented in test setup
async fn create_test_app() -> TestApp {
    unimplemented!("Test app creation not yet implemented")
}