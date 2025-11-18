use anyhow::Result;
use crate::api::{ApiClient, Command};
use crate::display;

pub async fn execute(
    api: &ApiClient,
    id: &str,
    format: Option<String>,
) -> Result<()> {
    let cheatsheet = api.get_cheatsheet(id).await?;

    // In a real implementation, we'd fetch commands for this cheatsheet
    let commands: Vec<Command> = vec![];

    match format.as_deref() {
        Some("json") => {
            let output = serde_json::json!({
                "cheatsheet": cheatsheet,
                "commands": commands,
            });
            println!("{}", serde_json::to_string_pretty(&output)?);
        }
        _ => {
            display::display_cheatsheet_detail(&cheatsheet, &commands);
        }
    }

    Ok(())
}