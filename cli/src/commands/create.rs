use anyhow::Result;
use dialoguer::{Input, Editor};
use crate::api::ApiClient;
use crate::display;

pub async fn execute(
    api: &ApiClient,
    name: &str,
    description: Option<String>,
    category: Option<String>,
) -> Result<()> {
    let description = match description {
        Some(desc) => desc,
        None => {
            Input::new()
                .with_prompt("Description (optional)")
                .allow_empty(true)
                .interact_text()?
        }
    };

    let category = match category {
        Some(cat) => Some(cat),
        None => {
            let cat = Input::<String>::new()
                .with_prompt("Category (optional)")
                .allow_empty(true)
                .interact_text()?;
            if cat.is_empty() { None } else { Some(cat) }
        }
    };

    let cheatsheet = api.create_cheatsheet(
        name,
        if description.is_empty() { None } else { Some(description) },
        category,
    ).await?;

    display::success(&format!("Created cheatsheet '{}' with ID: {}", cheatsheet.name, cheatsheet.id));

    // Ask if user wants to add commands
    if dialoguer::Confirm::new()
        .with_prompt("Add commands now?")
        .default(true)
        .interact()?
    {
        display::info("Opening editor for commands (JSON format)...");

        let template = r#"[
  {
    "name": "Example Command",
    "command": "example --flag",
    "description": "Description of the command"
  }
]"#;

        if let Some(content) = Editor::new().edit(template)? {
            // In real implementation, parse and add commands
            display::info("Commands would be added here");
        }
    }

    Ok(())
}