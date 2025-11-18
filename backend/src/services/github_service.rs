use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Clone)]
pub struct GitHubService {
    client: Client,
    token: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct GitHubFile {
    pub name: String,
    pub path: String,
    pub download_url: Option<String>,
    pub content: Option<String>,
}

impl GitHubService {
    pub fn new(token: Option<String>) -> Self {
        Self {
            client: Client::new(),
            token,
        }
    }

    pub async fn import_cheatsheet(&self, url: &str) -> Result<serde_json::Value> {
        let mut req = self.client.get(url);

        if let Some(token) = &self.token {
            req = req.header("Authorization", format!("Bearer {}", token));
        }

        let response = req.send().await?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!("Failed to fetch from GitHub: {}", response.status()));
        }

        let content = response.json::<serde_json::Value>().await?;
        Ok(content)
    }

    pub async fn list_repository_files(&self, owner: &str, repo: &str, path: &str) -> Result<Vec<GitHubFile>> {
        let url = format!(
            "https://api.github.com/repos/{}/{}/contents/{}",
            owner, repo, path
        );

        let mut req = self.client.get(&url);

        if let Some(token) = &self.token {
            req = req.header("Authorization", format!("Bearer {}", token));
        }

        let response = req.send().await?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!("Failed to list repository: {}", response.status()));
        }

        let files = response.json::<Vec<GitHubFile>>().await?;
        Ok(files)
    }
}