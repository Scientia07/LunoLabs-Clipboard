use tauri::{AppHandle, GlobalShortcutManager, Manager};
use anyhow::Result;

pub fn register_global_hotkeys(app: &AppHandle) -> Result<()> {
    let mut shortcut_manager = app.global_shortcut_manager();

    // Ctrl+Shift+C - Quick search
    shortcut_manager
        .register("Ctrl+Shift+C", {
            let handle = app.clone();
            move || {
                let window = handle.get_window("main").unwrap();
                window.show().unwrap();
                window.set_focus().unwrap();
                window.emit("focus-search", ()).unwrap();
            }
        })
        .map_err(|e| anyhow::anyhow!("Failed to register hotkey: {}", e))?;

    // Ctrl+Shift+V - Show/Hide window
    shortcut_manager
        .register("Ctrl+Shift+V", {
            let handle = app.clone();
            move || {
                let window = handle.get_window("main").unwrap();
                if window.is_visible().unwrap() {
                    window.hide().unwrap();
                } else {
                    window.show().unwrap();
                    window.set_focus().unwrap();
                }
            }
        })
        .map_err(|e| anyhow::anyhow!("Failed to register hotkey: {}", e))?;

    Ok(())
}

pub fn unregister_global_hotkeys(app: &AppHandle) -> Result<()> {
    let mut shortcut_manager = app.global_shortcut_manager();

    shortcut_manager
        .unregister("Ctrl+Shift+C")
        .map_err(|e| anyhow::anyhow!("Failed to unregister hotkey: {}", e))?;

    shortcut_manager
        .unregister("Ctrl+Shift+V")
        .map_err(|e| anyhow::anyhow!("Failed to unregister hotkey: {}", e))?;

    Ok(())
}