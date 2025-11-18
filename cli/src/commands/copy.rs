use anyhow::Result;
use clipboard::{ClipboardContext, ClipboardProvider};
use crate::api::ApiClient;
use crate::display;

pub async fn execute(
    api: &ApiClient,
    id: &str,
    notify: bool,
) -> Result<()> {
    api.copy_command(id, notify).await?;

    // Also copy to local clipboard if available
    if let Ok(mut ctx) = ClipboardContext::new() {
        // Note: In real implementation, we'd fetch the command text first
        ctx.set_contents(format!("Command {}", id))?;
    }

    display::success(&format!("Command {} copied to clipboard", id));

    if notify {
        display::info("Notification sent");
    }

    Ok(())
}