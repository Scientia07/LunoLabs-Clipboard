use anyhow::Result;
use std::time::Duration;
use tokio::time::{sleep, timeout};

#[cfg(target_os = "windows")]
use windows::Win32::{
    Foundation::{HWND, BOOL},
    System::DataExchange::*,
    System::Memory::*,
};

#[cfg(not(target_os = "windows"))]
use clipboard::{ClipboardContext, ClipboardProvider};

#[derive(Clone)]
pub struct ClipboardService {
    retry_attempts: u32,
    retry_delay: Duration,
}

impl ClipboardService {
    pub fn new() -> Self {
        Self {
            retry_attempts: 3,
            retry_delay: Duration::from_millis(100),
        }
    }

    pub fn with_retry_policy(retry_attempts: u32, retry_delay: Duration) -> Self {
        Self {
            retry_attempts,
            retry_delay,
        }
    }

    // Copy text to clipboard with retries
    pub async fn copy_to_clipboard(&self, text: &str) -> Result<()> {
        let mut last_error = None;

        for attempt in 0..self.retry_attempts {
            if attempt > 0 {
                sleep(self.retry_delay).await;
            }

            match self.copy_to_clipboard_impl(text).await {
                Ok(()) => return Ok(()),
                Err(e) => {
                    last_error = Some(e);
                    if attempt < self.retry_attempts - 1 {
                        tracing::warn!(
                            "Clipboard copy attempt {} failed, retrying: {}",
                            attempt + 1,
                            last_error.as_ref().unwrap()
                        );
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| anyhow::anyhow!("Failed to copy to clipboard")))
    }

    // Platform-specific implementation
    #[cfg(target_os = "windows")]
    async fn copy_to_clipboard_impl(&self, text: &str) -> Result<()> {
        use std::ptr;
        use windows::core::PCSTR;

        unsafe {
            // Open clipboard
            if !OpenClipboard(HWND(0)).as_bool() {
                return Err(anyhow::anyhow!("Failed to open clipboard"));
            }

            // Empty clipboard
            if !EmptyClipboard().as_bool() {
                CloseClipboard();
                return Err(anyhow::anyhow!("Failed to empty clipboard"));
            }

            // Prepare text data
            let text_bytes = text.as_bytes();
            let size = text_bytes.len() + 1; // +1 for null terminator

            // Allocate global memory
            let h_mem = GlobalAlloc(GMEM_MOVEABLE, size)?;
            if h_mem.is_invalid() {
                CloseClipboard();
                return Err(anyhow::anyhow!("Failed to allocate memory"));
            }

            // Lock memory and copy text
            let p_mem = GlobalLock(h_mem);
            if p_mem.is_null() {
                GlobalFree(h_mem);
                CloseClipboard();
                return Err(anyhow::anyhow!("Failed to lock memory"));
            }

            std::ptr::copy_nonoverlapping(text_bytes.as_ptr(), p_mem as *mut u8, text_bytes.len());
            *(p_mem.add(text_bytes.len()) as *mut u8) = 0; // Null terminator

            GlobalUnlock(h_mem);

            // Set clipboard data
            if SetClipboardData(CF_TEXT.0, h_mem).is_err() {
                GlobalFree(h_mem);
                CloseClipboard();
                return Err(anyhow::anyhow!("Failed to set clipboard data"));
            }

            // Close clipboard
            CloseClipboard();

            Ok(())
        }
    }

    #[cfg(not(target_os = "windows"))]
    async fn copy_to_clipboard_impl(&self, text: &str) -> Result<()> {
        // For non-Windows platforms, use a cross-platform clipboard crate
        let mut ctx: ClipboardContext = ClipboardProvider::new()
            .map_err(|e| anyhow::anyhow!("Failed to create clipboard context: {}", e))?;

        ctx.set_contents(text.to_string())
            .map_err(|e| anyhow::anyhow!("Failed to set clipboard contents: {}", e))?;

        Ok(())
    }

    // Get current clipboard content
    #[cfg(target_os = "windows")]
    pub async fn get_clipboard_content(&self) -> Result<String> {
        unsafe {
            // Open clipboard
            if !OpenClipboard(HWND(0)).as_bool() {
                return Err(anyhow::anyhow!("Failed to open clipboard"));
            }

            // Get clipboard data
            let h_data = GetClipboardData(CF_TEXT.0)?;
            if h_data.is_invalid() {
                CloseClipboard();
                return Err(anyhow::anyhow!("No text data in clipboard"));
            }

            // Lock and read data
            let p_data = GlobalLock(h_data);
            if p_data.is_null() {
                CloseClipboard();
                return Err(anyhow::anyhow!("Failed to lock clipboard data"));
            }

            // Convert to string
            let c_str = std::ffi::CStr::from_ptr(p_data as *const i8);
            let text = c_str.to_string_lossy().into_owned();

            GlobalUnlock(h_data);
            CloseClipboard();

            Ok(text)
        }
    }

    #[cfg(not(target_os = "windows"))]
    pub async fn get_clipboard_content(&self) -> Result<String> {
        let mut ctx: ClipboardContext = ClipboardProvider::new()
            .map_err(|e| anyhow::anyhow!("Failed to create clipboard context: {}", e))?;

        ctx.get_contents()
            .map_err(|e| anyhow::anyhow!("Failed to get clipboard contents: {}", e))
    }

    // Copy with timeout
    pub async fn copy_to_clipboard_with_timeout(
        &self,
        text: &str,
        timeout_duration: Duration,
    ) -> Result<()> {
        timeout(timeout_duration, self.copy_to_clipboard(text))
            .await
            .map_err(|_| anyhow::anyhow!("Clipboard operation timed out"))?
    }

    // Check if clipboard is available
    pub async fn is_clipboard_available(&self) -> bool {
        self.get_clipboard_content().await.is_ok()
    }

    // Clear clipboard
    #[cfg(target_os = "windows")]
    pub async fn clear_clipboard(&self) -> Result<()> {
        unsafe {
            if !OpenClipboard(HWND(0)).as_bool() {
                return Err(anyhow::anyhow!("Failed to open clipboard"));
            }

            if !EmptyClipboard().as_bool() {
                CloseClipboard();
                return Err(anyhow::anyhow!("Failed to empty clipboard"));
            }

            CloseClipboard();
            Ok(())
        }
    }

    #[cfg(not(target_os = "windows"))]
    pub async fn clear_clipboard(&self) -> Result<()> {
        self.copy_to_clipboard("").await
    }
}

impl Default for ClipboardService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_clipboard_copy() {
        let service = ClipboardService::new();
        let text = "Test clipboard text";

        // This test might fail in CI environments without clipboard access
        if service.is_clipboard_available().await {
            let result = service.copy_to_clipboard(text).await;
            assert!(result.is_ok());

            let content = service.get_clipboard_content().await;
            assert!(content.is_ok());
            assert_eq!(content.unwrap(), text);
        }
    }

    #[tokio::test]
    async fn test_clipboard_with_timeout() {
        let service = ClipboardService::new();
        let text = "Timeout test";

        if service.is_clipboard_available().await {
            let result = service
                .copy_to_clipboard_with_timeout(text, Duration::from_secs(1))
                .await;
            assert!(result.is_ok());
        }
    }
}