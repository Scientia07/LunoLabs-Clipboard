use colored::*;
use tabled::{Table, Tabled, settings::Style};
use crate::api::{Cheatsheet, Command, SearchResult};

#[derive(Tabled)]
struct CheatsheetRow {
    #[tabled(rename = "ID")]
    id: String,
    #[tabled(rename = "Name")]
    name: String,
    #[tabled(rename = "Category")]
    category: String,
    #[tabled(rename = "Source")]
    source: String,
}

#[derive(Tabled)]
struct CommandRow {
    #[tabled(rename = "Name")]
    name: String,
    #[tabled(rename = "Command")]
    command: String,
    #[tabled(rename = "Description")]
    description: String,
    #[tabled(rename = "Uses")]
    usage_count: i32,
}

#[derive(Tabled)]
struct SearchRow {
    #[tabled(rename = "Type")]
    result_type: String,
    #[tabled(rename = "Name")]
    name: String,
    #[tabled(rename = "Description")]
    description: String,
    #[tabled(rename = "Score")]
    score: String,
}

pub fn display_cheatsheets(cheatsheets: &[Cheatsheet], format: Option<String>) {
    match format.as_deref() {
        Some("json") => {
            println!("{}", serde_json::to_string_pretty(cheatsheets).unwrap());
        }
        Some("plain") => {
            for cs in cheatsheets {
                println!("{}: {} ({})", cs.id, cs.name, cs.category.as_deref().unwrap_or(""));
            }
        }
        _ => {
            if cheatsheets.is_empty() {
                println!("{}", "No cheatsheets found".yellow());
                return;
            }

            let rows: Vec<CheatsheetRow> = cheatsheets.iter().map(|cs| CheatsheetRow {
                id: cs.id.clone(),
                name: cs.name.clone(),
                category: cs.category.clone().unwrap_or_else(|| "-".to_string()),
                source: cs.source.clone(),
            }).collect();

            let table = Table::new(rows)
                .with(Style::modern())
                .to_string();

            println!("{}", table);
        }
    }
}

pub fn display_commands(commands: &[Command], format: Option<String>) {
    match format.as_deref() {
        Some("json") => {
            println!("{}", serde_json::to_string_pretty(commands).unwrap());
        }
        Some("plain") => {
            for cmd in commands {
                println!("{}: {}", cmd.name.bold(), cmd.command.cyan());
                println!("  {}", cmd.description);
                println!();
            }
        }
        _ => {
            if commands.is_empty() {
                println!("{}", "No commands found".yellow());
                return;
            }

            let rows: Vec<CommandRow> = commands.iter().map(|cmd| CommandRow {
                name: cmd.name.clone(),
                command: truncate(&cmd.command, 40),
                description: truncate(&cmd.description, 30),
                usage_count: cmd.usage_count,
            }).collect();

            let table = Table::new(rows)
                .with(Style::modern())
                .to_string();

            println!("{}", table);
        }
    }
}

pub fn display_search_results(results: &[SearchResult], format: Option<String>) {
    match format.as_deref() {
        Some("json") => {
            println!("{}", serde_json::to_string_pretty(results).unwrap());
        }
        Some("plain") => {
            for result in results {
                let type_label = if result.result_type == "cheatsheet" {
                    "[Cheatsheet]".green()
                } else {
                    "[Command]".cyan()
                };
                println!("{} {} (score: {:.2})", type_label, result.name.bold(), result.score);
                println!("  {}", result.description);
                println!();
            }
        }
        _ => {
            if results.is_empty() {
                println!("{}", "No results found".yellow());
                return;
            }

            let rows: Vec<SearchRow> = results.iter().map(|r| SearchRow {
                result_type: r.result_type.clone(),
                name: r.name.clone(),
                description: truncate(&r.description, 40),
                score: format!("{:.2}", r.score),
            }).collect();

            let table = Table::new(rows)
                .with(Style::modern())
                .to_string();

            println!("{}", table);
        }
    }
}

pub fn display_cheatsheet_detail(cheatsheet: &Cheatsheet, commands: &[Command]) {
    println!("\n{}", "═".repeat(60).blue());
    println!("{}: {}", "Cheatsheet".bold(), cheatsheet.name.green().bold());
    println!("{}", "═".repeat(60).blue());

    if let Some(desc) = &cheatsheet.description {
        println!("\n{}: {}", "Description".bold(), desc);
    }

    if let Some(cat) = &cheatsheet.category {
        println!("{}: {}", "Category".bold(), cat);
    }

    println!("{}: {}", "Source".bold(), cheatsheet.source);
    println!("{}: {}", "ID".bold(), cheatsheet.id);

    if !commands.is_empty() {
        println!("\n{}", "Commands:".bold().underline());
        for cmd in commands {
            println!("\n  {} {}", "►".cyan(), cmd.name.yellow().bold());
            println!("    {}", cmd.command.cyan());
            println!("    {}", cmd.description.italic());
        }
    } else {
        println!("\n{}", "No commands in this cheatsheet".yellow());
    }

    println!("\n{}", "═".repeat(60).blue());
}

pub fn success(message: &str) {
    println!("{} {}", "✓".green().bold(), message);
}

pub fn error(message: &str) {
    eprintln!("{} {}", "✗".red().bold(), message);
}

pub fn info(message: &str) {
    println!("{} {}", "ℹ".blue().bold(), message);
}

pub fn warning(message: &str) {
    println!("{} {}", "⚠".yellow().bold(), message);
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len - 3])
    }
}