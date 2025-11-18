use anyhow::Result;
use crate::config::Config;
use crate::display;
use colored::*;

pub fn set(key: &str, value: &str) -> Result<()> {
    let mut config = Config::load()?;
    config.set(key, value)?;

    display::success(&format!("Set {} = {}", key.bold(), value.green()));

    Ok(())
}

pub fn get(key: &str) -> Result<()> {
    let config = Config::load()?;
    let value = config.get(key)?;

    println!("{} = {}", key.bold(), value.green());

    Ok(())
}

pub fn show() -> Result<()> {
    let config = Config::load()?;

    println!("\n{}", "Configuration".bold().underline());
    println!("{}: {}", "API URL".bold(), config.api_url.cyan());
    println!("{}: {}", "User ID".bold(), config.user_id.cyan());
    println!("{}: {}", "Default Format".bold(), config.default_format.cyan());
    println!("{}: {}", "Color Output".bold(),
        if config.color_output { "enabled".green() } else { "disabled".red() });
    println!("{}: {}",  "Auto Copy".bold(),
        if config.auto_copy { "enabled".green() } else { "disabled".red() });
    println!("{}: {}", "Show Usage Stats".bold(),
        if config.show_usage_stats { "enabled".green() } else { "disabled".red() });

    display::info("\nUse 'cheat config set <key> <value>' to modify settings");

    Ok(())
}