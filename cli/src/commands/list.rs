use anyhow::Result;
use crate::api::ApiClient;
use crate::display;

pub async fn execute(
    api: &ApiClient,
    category: Option<String>,
    source: Option<String>,
    format: Option<String>,
) -> Result<()> {
    let response = api.list_cheatsheets(category, source).await?;

    display::display_cheatsheets(&response.cheatsheets, format);

    if response.cheatsheets.is_empty() {
        display::info("No cheatsheets found. Create one with 'cheat create'");
    } else {
        display::info(&format!("Found {} cheatsheets", response.total));
    }

    Ok(())
}