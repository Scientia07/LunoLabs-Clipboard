use anyhow::Result;
use std::fs;
use crate::api::ApiClient;
use crate::display;

pub async fn execute(
    api: &ApiClient,
    id: &str,
    output: Option<String>,
) -> Result<()> {
    let data = api.export_cheatsheet(id).await?;

    let json = serde_json::to_string_pretty(&data)?;

    match output {
        Some(path) => {
            fs::write(&path, json)?;
            display::success(&format!("Exported cheatsheet to {}", path));
        }
        None => {
            println!("{}", json);
        }
    }

    Ok(())
}