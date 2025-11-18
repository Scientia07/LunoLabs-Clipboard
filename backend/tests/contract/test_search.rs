use axum::http::StatusCode;
use serde_json::json;

#[tokio::test]
async fn test_search_basic_query() {
    let app = create_test_app().await;

    // Create test data
    create_test_cheatsheets(&app).await;

    let search_payload = json!({
        "query": "git"
    });

    let response = app
        .post("/api/v1/search")
        .json(&search_payload)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::OK);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    assert!(body["commands"].is_array());
    assert!(body["cheatsheets"].is_array());
    assert!(body["totalResults"].is_number());
    assert!(body["queryTime"].is_number());

    // Verify results contain git-related items
    let commands = body["commands"].as_array().unwrap();
    for command in commands {
        let name = command["name"].as_str().unwrap();
        let cmd = command["command"].as_str().unwrap();
        assert!(
            name.to_lowercase().contains("git") || cmd.to_lowercase().contains("git"),
            "Search results should be relevant to 'git'"
        );
    }
}

#[tokio::test]
async fn test_search_with_context() {
    let app = create_test_app().await;

    create_test_cheatsheets(&app).await;

    let search_payload = json!({
        "query": "copy",
        "context": "vscode"
    });

    let response = app
        .post("/api/v1/search")
        .json(&search_payload)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::OK);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    let commands = body["commands"].as_array().unwrap();

    // Commands relevant to VSCode context should have higher scores
    if !commands.is_empty() {
        let first_score = commands[0]["score"].as_f64().unwrap();
        let last_score = commands[commands.len() - 1]["score"].as_f64().unwrap();
        assert!(first_score >= last_score, "Results should be ordered by score");
    }
}

#[tokio::test]
async fn test_search_with_filters() {
    let app = create_test_app().await;

    create_test_cheatsheets(&app).await;

    let search_payload = json!({
        "query": "command",
        "filters": {
            "categories": ["development"],
            "applications": ["git", "docker"]
        }
    });

    let response = app
        .post("/api/v1/search")
        .json(&search_payload)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::OK);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    let cheatsheets = body["cheatsheets"].as_array().unwrap();

    // All results should match the filters
    for cheatsheet in cheatsheets {
        let category = cheatsheet["category"].as_str().unwrap();
        let application = cheatsheet["application"].as_str();

        assert_eq!(category, "development");
        if let Some(app) = application {
            assert!(app == "git" || app == "docker");
        }
    }
}

#[tokio::test]
async fn test_search_empty_query() {
    let app = create_test_app().await;

    let search_payload = json!({
        "query": ""
    });

    let response = app
        .post("/api/v1/search")
        .json(&search_payload)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    assert!(body["error"]["message"]
        .as_str()
        .unwrap()
        .contains("query"));
}

#[tokio::test]
async fn test_search_fuzzy_matching() {
    let app = create_test_app().await;

    // Create a cheatsheet with specific commands
    let cheatsheet_payload = json!({
        "name": "Fuzzy Test",
        "description": "Test fuzzy search",
        "category": "test",
        "commands": [
            {
                "name": "Copy Line",
                "description": "Copy current line",
                "command": "Ctrl+C"
            },
            {
                "name": "Paste Content",
                "description": "Paste from clipboard",
                "command": "Ctrl+V"
            }
        ]
    });

    app.post("/api/v1/cheatsheets")
        .json(&cheatsheet_payload)
        .send()
        .await
        .expect("Failed to create cheatsheet");

    // Search with typo
    let search_payload = json!({
        "query": "cpoy"  // Typo for "copy"
    });

    let response = app
        .post("/api/v1/search")
        .json(&search_payload)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), StatusCode::OK);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    let commands = body["commands"].as_array().unwrap();

    // Should still find "Copy Line" despite typo
    assert!(
        commands.iter().any(|cmd| cmd["name"] == "Copy Line"),
        "Fuzzy search should find 'Copy Line' even with typo 'cpoy'"
    );
}

#[tokio::test]
async fn test_search_performance() {
    let app = create_test_app().await;

    // Create many cheatsheets for performance testing
    for i in 0..100 {
        let cheatsheet_payload = json!({
            "name": format!("Cheatsheet {}", i),
            "description": format!("Description {}", i),
            "category": "test",
            "commands": [
                {
                    "name": format!("Command {}", i),
                    "description": format!("Description {}", i),
                    "command": format!("cmd {}", i)
                }
            ]
        });

        app.post("/api/v1/cheatsheets")
            .json(&cheatsheet_payload)
            .send()
            .await
            .expect("Failed to create cheatsheet");
    }

    let search_payload = json!({
        "query": "command"
    });

    let start = std::time::Instant::now();
    let response = app
        .post("/api/v1/search")
        .json(&search_payload)
        .send()
        .await
        .expect("Failed to send request");

    let duration = start.elapsed();

    assert_eq!(response.status(), StatusCode::OK);

    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    let query_time = body["queryTime"].as_f64().unwrap();

    // Search should complete within 50ms as per requirements
    assert!(duration.as_millis() < 50, "Search took too long: {:?}", duration);
    assert!(query_time < 50.0, "Query time exceeds 50ms: {}", query_time);
}

// Helper function to create test data
async fn create_test_cheatsheets(app: &TestApp) {
    let cheatsheets = vec![
        json!({
            "name": "Git Commands",
            "description": "Essential git commands",
            "category": "development",
            "application": "git",
            "commands": [
                {
                    "name": "Git Clone",
                    "description": "Clone a repository",
                    "command": "git clone <url>"
                },
                {
                    "name": "Git Push",
                    "description": "Push changes",
                    "command": "git push origin main"
                }
            ]
        }),
        json!({
            "name": "Docker Commands",
            "description": "Docker container management",
            "category": "development",
            "application": "docker",
            "commands": [
                {
                    "name": "List Containers",
                    "description": "List all containers",
                    "command": "docker ps -a"
                }
            ]
        }),
        json!({
            "name": "VSCode Shortcuts",
            "description": "VSCode productivity shortcuts",
            "category": "editors",
            "application": "vscode",
            "commands": [
                {
                    "name": "Copy Line",
                    "description": "Copy current line",
                    "command": "Ctrl+C",
                    "context": ["vscode"]
                }
            ]
        })
    ];

    for cheatsheet in cheatsheets {
        app.post("/api/v1/cheatsheets")
            .json(&cheatsheet)
            .send()
            .await
            .expect("Failed to create test cheatsheet");
    }
}

// Helper function - will be implemented in test setup
async fn create_test_app() -> TestApp {
    unimplemented!("Test app creation not yet implemented")
}