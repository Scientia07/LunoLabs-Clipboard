use anyhow::Result;

#[cfg(target_os = "windows")]
use winreg::{enums::*, RegKey};

#[derive(Clone)]
pub struct ContextMenuService;

impl ContextMenuService {
    pub fn new() -> Self {
        Self
    }

    #[cfg(target_os = "windows")]
    pub async fn register_context_menu(&self) -> Result<()> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let path = r"Software\Classes\*\shell\CheatsheetManager";

        // Create main key
        let (key, _) = hkcu.create_subkey(path)?;
        key.set_value("", &"Open Cheatsheet Manager")?;
        key.set_value("Icon", &get_executable_path()?)?;

        // Create command key
        let command_path = format!(r"{}\command", path);
        let (command_key, _) = hkcu.create_subkey(&command_path)?;
        command_key.set_value("", &format!("\"{}\" \"%1\"", get_executable_path()?))?;

        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    pub async fn register_context_menu(&self) -> Result<()> {
        Err(anyhow::anyhow!("Context menu registration is only supported on Windows"))
    }

    #[cfg(target_os = "windows")]
    pub async fn unregister_context_menu(&self) -> Result<()> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        hkcu.delete_subkey_all(r"Software\Classes\*\shell\CheatsheetManager")?;
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    pub async fn unregister_context_menu(&self) -> Result<()> {
        Err(anyhow::anyhow!("Context menu unregistration is only supported on Windows"))
    }
}

fn get_executable_path() -> Result<String> {
    let exe = std::env::current_exe()?;
    Ok(exe.to_string_lossy().to_string())
}