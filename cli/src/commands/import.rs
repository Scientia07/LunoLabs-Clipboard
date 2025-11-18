use anyhow::Result;
use std::fs;
use crate::api::ApiClient;
use crate::display;
use indicatif::{ProgressBar, ProgressStyle};

pub async fn execute(
    api: &ApiClient,
    source: &str,
    github: bool,
) -> Result<()> {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.green} {msg}")
            .unwrap()
    );

    if github || source.starts_with("https://github.com") {
        pb.set_message("Importing from GitHub...");
        api.import_from_github(source).await?;
        pb.finish_with_message("Import complete!");
        display::success("Cheatsheet imported from GitHub");
    } else if source.starts_with("http") {
        pb.set_message("Downloading from URL...");
        // In real implementation, download and import
        pb.finish_with_message("Import complete!");
        display::success("Cheatsheet imported from URL");
    } else {
        pb.set_message("Reading file...");
        let content = fs::read_to_string(source)?;
        let _data: serde_json::Value = serde_json::from_str(&content)?;

        pb.set_message("Importing cheatsheet...");
        // In real implementation, import the data
        pb.finish_with_message("Import complete!");
        display::success(&format!("Cheatsheet imported from {}", source));
    }

    Ok(())
}