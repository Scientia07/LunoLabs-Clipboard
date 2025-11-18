use anyhow::{Result, Context};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub api_url: String,
    pub user_id: String,
    pub default_format: String,
    pub color_output: bool,
    pub auto_copy: bool,
    pub show_usage_stats: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            api_url: "http://localhost:3001".to_string(),
            user_id: "default-user".to_string(),
            default_format: "table".to_string(),
            color_output: true,
            auto_copy: true,
            show_usage_stats: false,
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path()?;

        if !config_path.exists() {
            let config = Config::default();
            config.save()?;
            return Ok(config);
        }

        let contents = fs::read_to_string(&config_path)
            .context("Failed to read config file")?;

        toml::from_str(&contents)
            .context("Failed to parse config file")
    }

    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_path()?;

        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)
                .context("Failed to create config directory")?;
        }

        let contents = toml::to_string_pretty(self)
            .context("Failed to serialize config")?;

        fs::write(&config_path, contents)
            .context("Failed to write config file")?;

        Ok(())
    }

    pub fn set(&mut self, key: &str, value: &str) -> Result<()> {
        match key {
            "api_url" => self.api_url = value.to_string(),
            "user_id" => self.user_id = value.to_string(),
            "default_format" => self.default_format = value.to_string(),
            "color_output" => self.color_output = value.parse()
                .context("Invalid boolean value")?,
            "auto_copy" => self.auto_copy = value.parse()
                .context("Invalid boolean value")?,
            "show_usage_stats" => self.show_usage_stats = value.parse()
                .context("Invalid boolean value")?,
            _ => anyhow::bail!("Unknown config key: {}", key),
        }

        self.save()?;
        Ok(())
    }

    pub fn get(&self, key: &str) -> Result<String> {
        let value = match key {
            "api_url" => self.api_url.clone(),
            "user_id" => self.user_id.clone(),
            "default_format" => self.default_format.clone(),
            "color_output" => self.color_output.to_string(),
            "auto_copy" => self.auto_copy.to_string(),
            "show_usage_stats" => self.show_usage_stats.to_string(),
            _ => anyhow::bail!("Unknown config key: {}", key),
        };

        Ok(value)
    }

    fn config_path() -> Result<PathBuf> {
        let project_dirs = ProjectDirs::from("com", "cheatsheet", "cli")
            .context("Failed to determine config directory")?;

        Ok(project_dirs.config_dir().join("config.toml"))
    }
}