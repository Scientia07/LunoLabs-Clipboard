#[cfg(target_os = "windows")]
use windows::Win32::System::Registry::*;
use std::path::PathBuf;

#[tokio::test]
#[cfg(target_os = "windows")]
async fn test_context_menu_registration() {
    // This test MUST fail initially - no implementation exists yet
    let app = create_app().await;

    // Register context menu
    let result = app.register_context_menu().await;
    assert!(result.is_ok(), "Context menu registration failed");

    // Verify registry entries
    #[cfg(target_os = "windows")]
    {
        let key_path = r"SOFTWARE\Classes\*\shell\CheatsheetManager";
        let hkey = open_registry_key(HKEY_CURRENT_USER, key_path).unwrap();

        // Check command exists
        let command_key = r"SOFTWARE\Classes\*\shell\CheatsheetManager\command";
        let command_hkey = open_registry_key(HKEY_CURRENT_USER, command_key).unwrap();

        // Verify executable path is set
        let exe_path = read_registry_value(command_hkey, "").unwrap();
        assert!(exe_path.contains("cheatsheet_backend.exe"));

        close_registry_key(hkey);
        close_registry_key(command_hkey);
    }
}

#[tokio::test]
#[cfg(target_os = "windows")]
async fn test_context_menu_unregistration() {
    let app = create_app().await;

    // First register
    app.register_context_menu().await.unwrap();

    // Then unregister
    let result = app.unregister_context_menu().await;
    assert!(result.is_ok(), "Context menu unregistration failed");

    // Verify registry entries are removed
    #[cfg(target_os = "windows")]
    {
        let key_path = r"SOFTWARE\Classes\*\shell\CheatsheetManager";
        let result = open_registry_key(HKEY_CURRENT_USER, key_path);
        assert!(result.is_err(), "Registry key should be removed");
    }
}

#[tokio::test]
async fn test_context_menu_shows_on_right_click() {
    let app = create_app().await;

    // Register context menu
    app.register_context_menu().await.unwrap();

    // Simulate right-click event
    let event = ContextMenuEvent {
        x: 100,
        y: 100,
        file_path: None,
    };

    let result = app.handle_context_menu_event(event).await;
    assert!(result.is_ok());

    // Verify menu is shown
    let menu_state = app.get_menu_state().await;
    assert!(menu_state.is_visible);
    assert_eq!(menu_state.x, 100);
    assert_eq!(menu_state.y, 100);
}

#[tokio::test]
async fn test_context_menu_with_file_context() {
    let app = create_app().await;

    // Register context menu
    app.register_context_menu().await.unwrap();

    // Simulate right-click on a .py file
    let event = ContextMenuEvent {
        x: 200,
        y: 200,
        file_path: Some(PathBuf::from("test.py")),
    };

    let result = app.handle_context_menu_event(event).await;
    assert!(result.is_ok());

    // Verify Python-related cheatsheets are prioritized
    let menu_items = app.get_menu_items().await;
    assert!(!menu_items.is_empty());

    // First items should be Python-related
    let first_item = &menu_items[0];
    assert!(
        first_item.cheatsheet_name.to_lowercase().contains("python") ||
        first_item.category == "python",
        "Python cheatsheets should be prioritized for .py files"
    );
}

#[tokio::test]
#[cfg(target_os = "windows")]
async fn test_context_menu_admin_rights_handling() {
    let app = create_app().await;

    // Try to register without admin rights (in test environment)
    std::env::set_var("TEST_NO_ADMIN", "1");

    let result = app.register_context_menu().await;

    // Should either succeed or return specific admin error
    match result {
        Ok(_) => {
            // If it succeeds, verify it used user-level registration
            let key_path = r"SOFTWARE\Classes\*\shell\CheatsheetManager";
            let hkey = open_registry_key(HKEY_CURRENT_USER, key_path);
            assert!(hkey.is_ok(), "Should use HKEY_CURRENT_USER without admin");
        }
        Err(e) => {
            assert!(
                e.to_string().contains("admin") || e.to_string().contains("permission"),
                "Should indicate admin rights issue"
            );
        }
    }
}

// Helper functions
async fn create_app() -> Application {
    unimplemented!("Application creation not yet implemented")
}

#[cfg(target_os = "windows")]
fn open_registry_key(root: HKEY, path: &str) -> Result<HKEY, Box<dyn std::error::Error>> {
    unimplemented!("Registry operations not yet implemented")
}

#[cfg(target_os = "windows")]
fn read_registry_value(key: HKEY, name: &str) -> Result<String, Box<dyn std::error::Error>> {
    unimplemented!("Registry operations not yet implemented")
}

#[cfg(target_os = "windows")]
fn close_registry_key(key: HKEY) {
    unimplemented!("Registry operations not yet implemented")
}

struct ContextMenuEvent {
    x: i32,
    y: i32,
    file_path: Option<PathBuf>,
}

struct MenuState {
    is_visible: bool,
    x: i32,
    y: i32,
}

struct MenuItem {
    cheatsheet_name: String,
    category: String,
}

struct Application;

impl Application {
    async fn register_context_menu(&self) -> Result<(), Box<dyn std::error::Error>> {
        unimplemented!()
    }

    async fn unregister_context_menu(&self) -> Result<(), Box<dyn std::error::Error>> {
        unimplemented!()
    }

    async fn handle_context_menu_event(&self, _event: ContextMenuEvent) -> Result<(), Box<dyn std::error::Error>> {
        unimplemented!()
    }

    async fn get_menu_state(&self) -> MenuState {
        unimplemented!()
    }

    async fn get_menu_items(&self) -> Vec<MenuItem> {
        unimplemented!()
    }
}