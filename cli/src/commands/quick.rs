use anyhow::Result;
use crate::api::ApiClient;
use crate::display;
use clipboard::{ClipboardContext, ClipboardProvider};
use dialoguer::Select;
use colored::*;

pub async fn execute(
    api: &ApiClient,
    query: &str,
) -> Result<()> {
    // Search for commands
    let response = api.search(query, None, None).await?;

    if response.results.is_empty() {
        display::warning(&format!("No results found for '{}'", query));
        return Ok(());
    }

    // Filter to only commands
    let commands: Vec<_> = response.results
        .iter()
        .filter(|r| r.result_type == "command")
        .collect();

    if commands.is_empty() {
        display::warning("No commands found. Showing cheatsheets:");
        display::display_search_results(&response.results, None);
        return Ok(());
    }

    // If only one command, copy it immediately
    if commands.len() == 1 {
        let cmd = &commands[0];
        copy_to_clipboard(&cmd.id, &cmd.name)?;
        return Ok(());
    }

    // Multiple commands - let user choose
    let items: Vec<String> = commands
        .iter()
        .map(|cmd| format!("{} - {}", cmd.name.bold(), cmd.description))
        .collect();

    let selection = Select::new()
        .with_prompt("Select a command to copy")
        .items(&items)
        .default(0)
        .interact_opt()?;

    if let Some(index) = selection {
        let cmd = &commands[index];
        copy_to_clipboard(&cmd.id, &cmd.name)?;
    } else {
        display::info("No command selected");
    }

    Ok(())
}

fn copy_to_clipboard(id: &str, name: &str) -> Result<()> {
    // In real implementation, fetch actual command text
    let command_text = format!("Command content for {}", id);

    if let Ok(mut ctx) = ClipboardContext::new() {
        ctx.set_contents(command_text)?;
        display::success(&format!("Copied '{}' to clipboard", name));
    } else {
        display::error("Failed to access clipboard");
    }

    Ok(())
}