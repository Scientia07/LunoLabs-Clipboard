use anyhow::Result;
use std::sync::Arc;
use tokio::sync::RwLock;

#[cfg(target_os = "windows")]
use windows::Win32::{
    Foundation::{HWND, MAX_PATH},
    System::{ProcessStatus::*, Threading::*},
    UI::WindowsAndMessaging::*,
};

#[derive(Clone)]
pub struct ApplicationDetectionService {
    cache: Arc<RwLock<Option<ApplicationInfo>>>,
}

#[derive(Debug, Clone)]
pub struct ApplicationInfo {
    pub process_name: String,
    pub window_title: String,
    pub executable_path: String,
    pub detected_at: std::time::Instant,
}

impl ApplicationDetectionService {
    pub fn new() -> Self {
        Self {
            cache: Arc::new(RwLock::new(None)),
        }
    }

    // Get the currently active application
    pub async fn get_active_application(&self) -> Result<ApplicationInfo> {
        // Check cache first (valid for 1 second)
        {
            let cache = self.cache.read().await;
            if let Some(ref info) = *cache {
                if info.detected_at.elapsed() < std::time::Duration::from_secs(1) {
                    return Ok(info.clone());
                }
            }
        }

        // Detect fresh
        let info = self.detect_active_application().await?;

        // Update cache
        {
            let mut cache = self.cache.write().await;
            *cache = Some(info.clone());
        }

        Ok(info)
    }

    #[cfg(target_os = "windows")]
    async fn detect_active_application(&self) -> Result<ApplicationInfo> {
        unsafe {
            // Get foreground window
            let hwnd = GetForegroundWindow();
            if hwnd.0 == 0 {
                return Err(anyhow::anyhow!("No active window found"));
            }

            // Get window title
            let mut title_buffer = vec![0u16; 256];
            let title_len = GetWindowTextW(hwnd, &mut title_buffer);
            let window_title = String::from_utf16_lossy(&title_buffer[..title_len as usize]);

            // Get process ID
            let mut process_id = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut process_id));

            if process_id == 0 {
                return Err(anyhow::anyhow!("Failed to get process ID"));
            }

            // Open process
            let process_handle = OpenProcess(
                PROCESS_QUERY_INFORMATION | PROCESS_VM_READ,
                false,
                process_id,
            )?;

            if process_handle.is_invalid() {
                return Err(anyhow::anyhow!("Failed to open process"));
            }

            // Get executable path
            let mut path_buffer = vec![0u16; MAX_PATH as usize];
            let path_len = GetModuleFileNameExW(
                process_handle,
                None,
                &mut path_buffer,
            );

            CloseHandle(process_handle);

            let executable_path = String::from_utf16_lossy(&path_buffer[..path_len as usize]);

            // Extract process name from path
            let process_name = std::path::Path::new(&executable_path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown")
                .to_string();

            Ok(ApplicationInfo {
                process_name,
                window_title,
                executable_path,
                detected_at: std::time::Instant::now(),
            })
        }
    }

    #[cfg(not(target_os = "windows"))]
    async fn detect_active_application(&self) -> Result<ApplicationInfo> {
        // For non-Windows platforms, return a mock or use platform-specific APIs
        Ok(ApplicationInfo {
            process_name: "unknown".to_string(),
            window_title: "Unknown Application".to_string(),
            executable_path: "/unknown".to_string(),
            detected_at: std::time::Instant::now(),
        })
    }

    // Get suggested application category based on process name
    pub fn get_application_category(&self, process_name: &str) -> ApplicationCategory {
        let lower_name = process_name.to_lowercase();

        if lower_name.contains("code") || lower_name.contains("vim") || lower_name.contains("emacs") {
            ApplicationCategory::Editor
        } else if lower_name.contains("term") || lower_name.contains("cmd") || lower_name.contains("powershell") {
            ApplicationCategory::Terminal
        } else if lower_name.contains("chrome") || lower_name.contains("firefox") || lower_name.contains("edge") {
            ApplicationCategory::Browser
        } else if lower_name.contains("docker") || lower_name.contains("kubectl") {
            ApplicationCategory::DevOps
        } else if lower_name.contains("git") {
            ApplicationCategory::VersionControl
        } else if lower_name.contains("sql") || lower_name.contains("mongo") || lower_name.contains("postgres") {
            ApplicationCategory::Database
        } else {
            ApplicationCategory::Other
        }
    }

    // Check if application is a development tool
    pub fn is_development_tool(&self, process_name: &str) -> bool {
        const DEV_TOOLS: &[&str] = &[
            "code", "vscode", "vim", "nvim", "emacs", "sublime", "atom",
            "idea", "pycharm", "webstorm", "rider", "clion", "goland",
            "terminal", "cmd", "powershell", "bash", "zsh",
            "git", "docker", "kubectl", "terraform",
            "postman", "insomnia", "datagrip",
        ];

        let lower_name = process_name.to_lowercase();
        DEV_TOOLS.iter().any(|tool| lower_name.contains(tool))
    }

    // Get context-aware cheatsheet suggestions
    pub async fn get_suggested_cheatsheets(&self, app_info: &ApplicationInfo) -> Vec<String> {
        let mut suggestions = Vec::new();
        let lower_name = app_info.process_name.to_lowercase();

        // Direct application matches
        if lower_name.contains("vscode") || lower_name.contains("code") {
            suggestions.extend(vec!["vscode", "git", "markdown", "typescript"]);
        } else if lower_name.contains("vim") || lower_name.contains("nvim") {
            suggestions.extend(vec!["vim", "regex", "bash"]);
        } else if lower_name.contains("terminal") || lower_name.contains("cmd") {
            suggestions.extend(vec!["bash", "powershell", "git", "docker"]);
        } else if lower_name.contains("chrome") || lower_name.contains("firefox") {
            suggestions.extend(vec!["devtools", "javascript", "css"]);
        } else if lower_name.contains("docker") {
            suggestions.extend(vec!["docker", "kubernetes", "docker-compose"]);
        }

        // Window title analysis
        let lower_title = app_info.window_title.to_lowercase();
        if lower_title.contains("python") {
            suggestions.push("python");
        }
        if lower_title.contains("javascript") || lower_title.contains(".js") {
            suggestions.push("javascript");
        }
        if lower_title.contains("rust") || lower_title.contains(".rs") {
            suggestions.push("rust");
        }
        if lower_title.contains("sql") {
            suggestions.push("sql");
        }

        // Deduplicate
        suggestions.sort();
        suggestions.dedup();

        suggestions.into_iter().map(String::from).collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ApplicationCategory {
    Editor,
    Terminal,
    Browser,
    DevOps,
    VersionControl,
    Database,
    Other,
}

impl Default for ApplicationDetectionService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_application_category_detection() {
        let service = ApplicationDetectionService::new();

        assert_eq!(
            service.get_application_category("vscode.exe"),
            ApplicationCategory::Editor
        );
        assert_eq!(
            service.get_application_category("terminal.exe"),
            ApplicationCategory::Terminal
        );
        assert_eq!(
            service.get_application_category("chrome.exe"),
            ApplicationCategory::Browser
        );
        assert_eq!(
            service.get_application_category("docker.exe"),
            ApplicationCategory::DevOps
        );
    }

    #[test]
    fn test_is_development_tool() {
        let service = ApplicationDetectionService::new();

        assert!(service.is_development_tool("vscode.exe"));
        assert!(service.is_development_tool("PyCharm64.exe"));
        assert!(service.is_development_tool("git.exe"));
        assert!(!service.is_development_tool("notepad.exe"));
        assert!(!service.is_development_tool("excel.exe"));
    }
}