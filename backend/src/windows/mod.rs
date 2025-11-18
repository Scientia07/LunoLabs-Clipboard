pub mod context_menu;
pub mod system_tray;
pub mod global_hotkey;
pub mod autostart;

pub use context_menu::{register_context_menu, unregister_context_menu};
pub use system_tray::{create_system_tray, handle_system_tray_event};
pub use global_hotkey::{register_global_hotkeys, unregister_global_hotkeys};
pub use autostart::{enable_autostart, disable_autostart, is_autostart_enabled};