mod commands;
mod config;
mod api;
mod display;

use clap::{Parser, Subcommand};
use anyhow::Result;
use colored::*;

#[derive(Parser)]
#[command(name = "cheat")]
#[command(author, version, about = "Command-line interface for Cheatsheet Manager", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(short, long, global = true, help = "Output format")]
    format: Option<String>,

    #[arg(short, long, global = true, help = "Suppress output")]
    quiet: bool,
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "List all cheatsheets")]
    List {
        #[arg(short, long, help = "Filter by category")]
        category: Option<String>,

        #[arg(short, long, help = "Filter by source")]
        source: Option<String>,
    },

    #[command(about = "Search for commands")]
    Search {
        #[arg(help = "Search query")]
        query: String,

        #[arg(short, long, help = "Filter by category")]
        category: Option<String>,

        #[arg(short = 'a', long, help = "Filter by application")]
        application: Option<String>,
    },

    #[command(about = "Show a specific cheatsheet")]
    Show {
        #[arg(help = "Cheatsheet ID or name")]
        id: String,
    },

    #[command(about = "Copy a command to clipboard")]
    Copy {
        #[arg(help = "Command ID")]
        id: String,

        #[arg(short, long, help = "Don't show notification")]
        no_notify: bool,
    },

    #[command(about = "Create a new cheatsheet")]
    Create {
        #[arg(help = "Cheatsheet name")]
        name: String,

        #[arg(short, long, help = "Description")]
        description: Option<String>,

        #[arg(short, long, help = "Category")]
        category: Option<String>,
    },

    #[command(about = "Add a command to a cheatsheet")]
    Add {
        #[arg(help = "Cheatsheet ID")]
        cheatsheet_id: String,

        #[arg(help = "Command name")]
        name: String,

        #[arg(help = "Command")]
        command: String,

        #[arg(short, long, help = "Description")]
        description: Option<String>,
    },

    #[command(about = "Import a cheatsheet")]
    Import {
        #[arg(help = "Source URL or file path")]
        source: String,

        #[arg(short, long, help = "Import from GitHub")]
        github: bool,
    },

    #[command(about = "Export a cheatsheet")]
    Export {
        #[arg(help = "Cheatsheet ID")]
        id: String,

        #[arg(short, long, help = "Output file")]
        output: Option<String>,
    },

    #[command(about = "Generate a cheatsheet using AI")]
    Generate {
        #[arg(help = "Application name")]
        application: String,

        #[arg(short, long, help = "Custom instructions")]
        instructions: Option<String>,
    },

    #[command(about = "Get usage statistics")]
    Stats {
        #[arg(short, long, default_value = "week", help = "Time period")]
        period: String,
    },

    #[command(about = "Configure CLI settings")]
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },

    #[command(about = "Quick search and copy")]
    Quick {
        #[arg(help = "Search query")]
        query: String,
    },
}

#[derive(Subcommand)]
enum ConfigAction {
    #[command(about = "Set a configuration value")]
    Set {
        #[arg(help = "Configuration key")]
        key: String,

        #[arg(help = "Configuration value")]
        value: String,
    },

    #[command(about = "Get a configuration value")]
    Get {
        #[arg(help = "Configuration key")]
        key: String,
    },

    #[command(about = "Show all configuration")]
    Show,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize configuration
    let config = config::Config::load()?;

    // Create API client
    let api_client = api::ApiClient::new(&config.api_url)?;

    let result = match cli.command {
        Commands::List { category, source } => {
            commands::list::execute(&api_client, category, source, cli.format).await
        }
        Commands::Search { query, category, application } => {
            commands::search::execute(&api_client, &query, category, application, cli.format).await
        }
        Commands::Show { id } => {
            commands::show::execute(&api_client, &id, cli.format).await
        }
        Commands::Copy { id, no_notify } => {
            commands::copy::execute(&api_client, &id, !no_notify).await
        }
        Commands::Create { name, description, category } => {
            commands::create::execute(&api_client, &name, description, category).await
        }
        Commands::Add { cheatsheet_id, name, command, description } => {
            commands::add::execute(&api_client, &cheatsheet_id, &name, &command, description).await
        }
        Commands::Import { source, github } => {
            commands::import::execute(&api_client, &source, github).await
        }
        Commands::Export { id, output } => {
            commands::export::execute(&api_client, &id, output).await
        }
        Commands::Generate { application, instructions } => {
            commands::generate::execute(&api_client, &application, instructions).await
        }
        Commands::Stats { period } => {
            commands::stats::execute(&api_client, &period).await
        }
        Commands::Config { action } => {
            match action {
                ConfigAction::Set { key, value } => {
                    commands::config::set(&key, &value)
                }
                ConfigAction::Get { key } => {
                    commands::config::get(&key)
                }
                ConfigAction::Show => {
                    commands::config::show()
                }
            }
        }
        Commands::Quick { query } => {
            commands::quick::execute(&api_client, &query).await
        }
    };

    if let Err(e) = result {
        if !cli.quiet {
            eprintln!("{}: {}", "Error".red().bold(), e);
        }
        std::process::exit(1);
    }

    Ok(())
}
