#[cfg(target_os = "windows")]
use winreg::{enums::*, RegKey};
use anyhow::Result;
use std::env;

const APP_NAME: &str = "CheatsheetManager";

/// Enable auto-start on Windows login
#[cfg(target_os = "windows")]
pub fn enable_autostart() -> Result<()> {
    let exe_path = env::current_exe()?;
    let exe_str = exe_path.to_string_lossy();

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path = r"Software\Microsoft\Windows\CurrentVersion\Run";

    let (key, _) = hkcu.create_subkey(path)?;
    key.set_value(APP_NAME, &exe_str.as_ref())?;

    Ok(())
}

/// Disable auto-start on Windows login
#[cfg(target_os = "windows")]
pub fn disable_autostart() -> Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path = r"Software\Microsoft\Windows\CurrentVersion\Run";

    let key = hkcu.open_subkey_with_flags(path, KEY_ALL_ACCESS)?;
    key.delete_value(APP_NAME)?;

    Ok(())
}

/// Check if auto-start is enabled
#[cfg(target_os = "windows")]
pub fn is_autostart_enabled() -> Result<bool> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path = r"Software\Microsoft\Windows\CurrentVersion\Run";

    match hkcu.open_subkey(path) {
        Ok(key) => {
            let value: Result<String, _> = key.get_value(APP_NAME);
            Ok(value.is_ok())
        }
        Err(_) => Ok(false),
    }
}

#[cfg(not(target_os = "windows"))]
pub fn enable_autostart() -> Result<()> {
    Err(anyhow::anyhow!("Auto-start is only supported on Windows"))
}

#[cfg(not(target_os = "windows"))]
pub fn disable_autostart() -> Result<()> {
    Err(anyhow::anyhow!("Auto-start is only supported on Windows"))
}

#[cfg(not(target_os = "windows"))]
pub fn is_autostart_enabled() -> Result<bool> {
    Ok(false)
}