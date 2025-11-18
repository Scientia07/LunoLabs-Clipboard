#[cfg(target_os = "windows")]
use winreg::{enums::*, RegKey};
use anyhow::Result;
use std::env;

/// Register the application with Windows Explorer context menu
#[cfg(target_os = "windows")]
pub fn register_context_menu() -> Result<()> {
    let exe_path = env::current_exe()?;
    let exe_str = exe_path.to_string_lossy();

    // Register for all files
    register_for_file_type("*", &exe_str)?;

    // Register for folders
    register_for_folders(&exe_str)?;

    // Register for desktop background
    register_for_desktop(&exe_str)?;

    Ok(())
}

#[cfg(target_os = "windows")]
fn register_for_file_type(file_type: &str, exe_path: &str) -> Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path = format!(r"Software\Classes\{}\shell\CheatsheetManager", file_type);

    // Create main key
    let (key, _) = hkcu.create_subkey(&path)?;
    key.set_value("", &"Open with Cheatsheet Manager")?;
    key.set_value("Icon", &exe_path)?;

    // Create command key
    let command_path = format!(r"{}\command", path);
    let (command_key, _) = hkcu.create_subkey(&command_path)?;
    command_key.set_value("", &format!(r#""{}" "%1""#, exe_path))?;

    Ok(())
}

#[cfg(target_os = "windows")]
fn register_for_folders(exe_path: &str) -> Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path = r"Software\Classes\Folder\shell\CheatsheetManager";

    let (key, _) = hkcu.create_subkey(path)?;
    key.set_value("", &"Cheatsheet Manager")?;
    key.set_value("Icon", &exe_path)?;

    let command_path = format!(r"{}\command", path);
    let (command_key, _) = hkcu.create_subkey(&command_path)?;
    command_key.set_value("", &format!(r#""{}" "%V""#, exe_path))?;

    Ok(())
}

#[cfg(target_os = "windows")]
fn register_for_desktop(exe_path: &str) -> Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path = r"Software\Classes\DesktopBackground\Shell\CheatsheetManager";

    let (key, _) = hkcu.create_subkey(path)?;
    key.set_value("", &"Open Cheatsheet Manager")?;
    key.set_value("Icon", &exe_path)?;
    key.set_value("Position", &"Bottom")?;

    let command_path = format!(r"{}\command", path);
    let (command_key, _) = hkcu.create_subkey(&command_path)?;
    command_key.set_value("", &format!(r#""{}""#, exe_path))?;

    Ok(())
}

/// Unregister from Windows Explorer context menu
#[cfg(target_os = "windows")]
pub fn unregister_context_menu() -> Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    // Try to delete all registered keys
    let _ = hkcu.delete_subkey_all(r"Software\Classes\*\shell\CheatsheetManager");
    let _ = hkcu.delete_subkey_all(r"Software\Classes\Folder\shell\CheatsheetManager");
    let _ = hkcu.delete_subkey_all(r"Software\Classes\DesktopBackground\Shell\CheatsheetManager");

    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn register_context_menu() -> Result<()> {
    Err(anyhow::anyhow!("Context menu registration is only supported on Windows"))
}

#[cfg(not(target_os = "windows"))]
pub fn unregister_context_menu() -> Result<()> {
    Err(anyhow::anyhow!("Context menu unregistration is only supported on Windows"))
}