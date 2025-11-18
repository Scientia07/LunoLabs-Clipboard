use anyhow::Result;
use crate::api::ApiClient;
use crate::display;
use indicatif::{ProgressBar, ProgressStyle};
use dialoguer::Input;

pub async fn execute(
    api: &ApiClient,
    application: &str,
    instructions: Option<String>,
) -> Result<()> {
    let instructions = match instructions {
        Some(inst) => Some(inst),
        None => {
            if dialoguer::Confirm::new()
                .with_prompt("Add custom instructions?")
                .default(false)
                .interact()?
            {
                let inst = Input::<String>::new()
                    .with_prompt("Enter instructions")
                    .interact_text()?;
                Some(inst)
            } else {
                None
            }
        }
    };

    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.cyan} {msg}")
            .unwrap()
    );

    pb.set_message(&format!("Generating cheatsheet for {}...", application));

    api.generate_cheatsheet(application, instructions).await?;

    pb.finish_with_message("Generation complete!");

    display::success(&format!(
        "Generated cheatsheet for {} successfully",
        application
    ));

    display::info("Use 'cheat list' to see your new cheatsheet");

    Ok(())
}