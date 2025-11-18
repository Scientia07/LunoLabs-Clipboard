use anyhow::Result;
use crate::api::ApiClient;
use crate::display;
use colored::*;

pub async fn execute(
    api: &ApiClient,
    period: &str,
) -> Result<()> {
    let stats = api.get_stats(period).await?;

    println!("\n{}", "═".repeat(60).blue());
    println!("{} for {}", "Usage Statistics".bold(), period.yellow());
    println!("{}", "═".repeat(60).blue());

    if let Some(total) = stats.get("total_usage") {
        println!("\n{}: {}", "Total Usage".bold(), total);
    }

    if let Some(top_commands) = stats.get("top_commands").and_then(|v| v.as_array()) {
        println!("\n{}:", "Top Commands".bold().underline());
        for (i, cmd) in top_commands.iter().take(5).enumerate() {
            if let Some(name) = cmd.get("name").and_then(|v| v.as_str()) {
                if let Some(count) = cmd.get("count").and_then(|v| v.as_i64()) {
                    println!("  {}. {} ({}x)", i + 1, name.cyan(), count);
                }
            }
        }
    }

    if let Some(top_cheatsheets) = stats.get("top_cheatsheets").and_then(|v| v.as_array()) {
        println!("\n{}:", "Top Cheatsheets".bold().underline());
        for (i, cs) in top_cheatsheets.iter().take(5).enumerate() {
            if let Some(name) = cs.get("name").and_then(|v| v.as_str()) {
                if let Some(count) = cs.get("count").and_then(|v| v.as_i64()) {
                    println!("  {}. {} ({}x)", i + 1, name.green(), count);
                }
            }
        }
    }

    if let Some(by_source) = stats.get("usage_by_source").and_then(|v| v.as_object()) {
        println!("\n{}:", "Usage by Source".bold().underline());
        for (source, count) in by_source {
            if let Some(count) = count.as_i64() {
                let bar = "█".repeat((count as usize / 10).min(20));
                println!("  {:12} {} {}", source, bar.yellow(), count);
            }
        }
    }

    println!("\n{}", "═".repeat(60).blue());

    display::info(&format!("Statistics for period: {}", period));

    Ok(())
}