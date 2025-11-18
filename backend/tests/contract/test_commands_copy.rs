use axum::http::StatusCode;
use serde_json::json;

#[tokio::test]
async fn test_copy_command_success() {
    let app = create_test_app().await;

    // Create a cheatsheet with a command
    let cheatsheet_payload = json!({
        "name": "Test Cheatsheet",
        "description": "Test",
        "category": "test",
        "commands": [
            {
                "name": "Test Command",
                "description": "A test command",
                "command": "echo 'Hello, World!'"
            }
        ]
    });

    let cheatsheet_response = app
        .post("/api/v1/cheatsheets")
        .json(&cheatsheet_payload)
        .send()
        .await
        .expect("Failed to create cheatsheet");

    let cheatsheet: serde_json::Value = cheatsheet_response.json().await.unwrap();
    let command_id = cheatsheet["commands"][0]["id"].as_str().unwrap();

    // Copy the command
    let copy_payload = json!({
        "context": "terminal"
    });

    let response = app
        .post(&format!("/api/v1/commands/{}/copy", command_id))
        .json(&copy_payload)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::OK);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    assert_eq!(body["success"], true);
    assert_eq!(body["command"], "echo 'Hello, World!'");

    // In actual implementation, this would interact with clipboard
    // For testing, we verify the response structure
}

#[tokio::test]
async fn test_copy_command_not_found() {
    let app = create_test_app().await;

    let fake_id = uuid::Uuid::new_v4();
    let response = app
        .post(&format!("/api/v1/commands/{}/copy", fake_id))
        .json(&json!({}))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_copy_command_tracks_usage() {
    let app = create_test_app().await;

    // Create a cheatsheet with a command
    let cheatsheet_payload = json!({
        "name": "Usage Test Cheatsheet",
        "description": "Test",
        "category": "test",
        "commands": [
            {
                "name": "Tracked Command",
                "description": "This command's usage will be tracked",
                "command": "ls -la"
            }
        ]
    });

    let cheatsheet_response = app
        .post("/api/v1/cheatsheets")
        .json(&cheatsheet_payload)
        .send()
        .await
        .expect("Failed to create cheatsheet");

    let cheatsheet: serde_json::Value = cheatsheet_response.json().await.unwrap();
    let command_id = cheatsheet["commands"][0]["id"].as_str().unwrap();

    // Get initial usage count
    let initial_response = app
        .get(&format!("/api/v1/commands/{}", command_id))
        .send()
        .await
        .expect("Failed to get command");

    let initial: serde_json::Value = initial_response.json().await.unwrap();
    let initial_count = initial["usageCount"].as_u64().unwrap_or(0);

    // Copy the command
    let copy_payload = json!({
        "context": "vscode"
    });

    app.post(&format!("/api/v1/commands/{}/copy", command_id))
        .json(&copy_payload)
        .send()
        .await
        .expect("Failed to copy command");

    // Get updated usage count
    let updated_response = app
        .get(&format!("/api/v1/commands/{}", command_id))
        .send()
        .await
        .expect("Failed to get command");

    let updated: serde_json::Value = updated_response.json().await.unwrap();
    let updated_count = updated["usageCount"].as_u64().unwrap();

    assert_eq!(updated_count, initial_count + 1);
}

#[tokio::test]
async fn test_copy_command_with_application_context() {
    let app = create_test_app().await;

    // Create a cheatsheet with a command
    let cheatsheet_payload = json!({
        "name": "Context Test",
        "description": "Test",
        "category": "test",
        "commands": [
            {
                "name": "Git Command",
                "description": "A git command",
                "command": "git status",
                "context": ["terminal", "vscode"]
            }
        ]
    });

    let cheatsheet_response = app
        .post("/api/v1/cheatsheets")
        .json(&cheatsheet_payload)
        .send()
        .await
        .expect("Failed to create cheatsheet");

    let cheatsheet: serde_json::Value = cheatsheet_response.json().await.unwrap();
    let command_id = cheatsheet["commands"][0]["id"].as_str().unwrap();

    // Copy with specific context
    let copy_payload = json!({
        "context": "vscode",
        "searchQuery": "git st"
    });

    let response = app
        .post(&format!("/api/v1/commands/{}/copy", command_id))
        .json(&copy_payload)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::OK);

    // Verify usage history was created with context
    let usage_stats = app
        .get("/api/v1/usage?period=day")
        .send()
        .await
        .expect("Failed to get usage stats");

    let stats: serde_json::Value = usage_stats.json().await.unwrap();
    assert!(stats["totalUsage"].as_u64().unwrap() > 0);
}

// Helper function - will be implemented in test setup
async fn create_test_app() -> TestApp {
    unimplemented!("Test app creation not yet implemented")
}