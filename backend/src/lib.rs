use tauri::Manager;

pub mod models;
pub mod services;
pub mod api;
pub mod state;
pub mod windows;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let system_tray = windows::create_system_tray();

    tauri::Builder::default()
        .system_tray(system_tray)
        .on_system_tray_event(windows::handle_system_tray_event)
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_global_shortcut::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            #[cfg(debug_assertions)]
            {
                let window = app.get_webview_window("main").unwrap();
                window.open_devtools();
            }

            // Register global hotkeys
            if let Err(e) = windows::register_global_hotkeys(&app.handle()) {
                eprintln!("Failed to register global hotkeys: {}", e);
            }

            // Start the API server
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = start_api_server().await {
                    eprintln!("Failed to start API server: {}", e);
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            cmd_register_context_menu,
            cmd_unregister_context_menu,
            cmd_enable_autostart,
            cmd_disable_autostart,
            cmd_is_autostart_enabled,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// Tauri Commands
#[tauri::command]
async fn cmd_register_context_menu() -> Result<String, String> {
    windows::register_context_menu()
        .map(|_| "Context menu registered successfully".to_string())
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn cmd_unregister_context_menu() -> Result<String, String> {
    windows::unregister_context_menu()
        .map(|_| "Context menu unregistered successfully".to_string())
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn cmd_enable_autostart() -> Result<String, String> {
    windows::enable_autostart()
        .map(|_| "Auto-start enabled successfully".to_string())
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn cmd_disable_autostart() -> Result<String, String> {
    windows::disable_autostart()
        .map(|_| "Auto-start disabled successfully".to_string())
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn cmd_is_autostart_enabled() -> Result<bool, String> {
    windows::is_autostart_enabled()
        .map_err(|e| e.to_string())
}

async fn start_api_server() -> anyhow::Result<()> {
    use axum::Server;
    use std::sync::Arc;

    // Initialize database
    let database_url = "sqlite:cheatsheets.db";
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;

    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await?;

    // Create app state
    let app_state = Arc::new(state::AppState::new(pool).await?);

    // Build router
    let app = api::routes().with_state(app_state);

    // Start server
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], 3001));
    println!("API server listening on {}", addr);

    Server::bind(&addr)
        .serve(app.into_make_service())
        .await?;

    Ok(())
}