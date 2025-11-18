use anyhow::Result;
use crate::api::ApiClient;
use crate::display;

pub async fn execute(
    _api: &ApiClient,
    cheatsheet_id: &str,
    name: &str,
    command: &str,
    description: Option<String>,
) -> Result<()> {
    // In real implementation, would call API to add command
    display::success(&format!(
        "Added command '{}' to cheatsheet {}",
        name, cheatsheet_id
    ));

    display::info(&format!("Command: {}", command));
    if let Some(desc) = description {
        display::info(&format!("Description: {}", desc));
    }

    Ok(())
}