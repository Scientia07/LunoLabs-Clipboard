use anyhow::{Result, Context};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Cheatsheet {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub category: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Command {
    pub id: String,
    pub name: String,
    pub command: String,
    pub description: String,
    pub usage_count: i32,
}

#[derive(Debug, Deserialize)]
pub struct SearchResult {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(rename = "type")]
    pub result_type: String,
    pub score: f32,
}

#[derive(Debug, Deserialize)]
pub struct ListResponse {
    pub cheatsheets: Vec<Cheatsheet>,
    pub total: usize,
}

#[derive(Debug, Deserialize)]
pub struct SearchResponse {
    pub results: Vec<SearchResult>,
    pub total: usize,
}

pub struct ApiClient {
    client: Client,
    base_url: String,
}

impl ApiClient {
    pub fn new(base_url: &str) -> Result<Self> {
        Ok(Self {
            client: Client::new(),
            base_url: base_url.to_string(),
        })
    }

    pub async fn list_cheatsheets(
        &self,
        category: Option<String>,
        source: Option<String>,
    ) -> Result<ListResponse> {
        let mut url = format!("{}/api/cheatsheets", self.base_url);
        let mut params = vec![];

        if let Some(cat) = category {
            params.push(format!("category={}", cat));
        }
        if let Some(src) = source {
            params.push(format!("source={}", src));
        }

        if !params.is_empty() {
            url = format!("{}?{}", url, params.join("&"));
        }

        let response = self.client
            .get(&url)
            .send()
            .await
            .context("Failed to send request")?;

        if !response.status().is_success() {
            anyhow::bail!("API error: {}", response.status());
        }

        response.json::<ListResponse>()
            .await
            .context("Failed to parse response")
    }

    pub async fn search(
        &self,
        query: &str,
        category: Option<String>,
        application: Option<String>,
    ) -> Result<SearchResponse> {
        let mut params = vec![format!("q={}", urlencoding::encode(query))];

        if let Some(cat) = category {
            params.push(format!("category={}", cat));
        }
        if let Some(app) = application {
            params.push(format!("application={}", app));
        }

        let url = format!("{}/api/search?{}", self.base_url, params.join("&"));

        let response = self.client
            .get(&url)
            .send()
            .await
            .context("Failed to send request")?;

        if !response.status().is_success() {
            anyhow::bail!("API error: {}", response.status());
        }

        response.json::<SearchResponse>()
            .await
            .context("Failed to parse response")
    }

    pub async fn get_cheatsheet(&self, id: &str) -> Result<Cheatsheet> {
        let url = format!("{}/api/cheatsheets/{}", self.base_url, id);

        let response = self.client
            .get(&url)
            .send()
            .await
            .context("Failed to send request")?;

        if !response.status().is_success() {
            anyhow::bail!("Cheatsheet not found");
        }

        response.json::<Cheatsheet>()
            .await
            .context("Failed to parse response")
    }

    pub async fn create_cheatsheet(
        &self,
        name: &str,
        description: Option<String>,
        category: Option<String>,
    ) -> Result<Cheatsheet> {
        let url = format!("{}/api/cheatsheets", self.base_url);

        let body = serde_json::json!({
            "name": name,
            "description": description,
            "category": category,
        });

        let response = self.client
            .post(&url)
            .json(&body)
            .send()
            .await
            .context("Failed to send request")?;

        if !response.status().is_success() {
            anyhow::bail!("Failed to create cheatsheet");
        }

        response.json::<Cheatsheet>()
            .await
            .context("Failed to parse response")
    }

    pub async fn copy_command(&self, id: &str, notify: bool) -> Result<()> {
        let url = format!(
            "{}/api/commands/{}/copy?notify={}",
            self.base_url, id, notify
        );

        let response = self.client
            .post(&url)
            .send()
            .await
            .context("Failed to send request")?;

        if !response.status().is_success() {
            anyhow::bail!("Failed to copy command");
        }

        Ok(())
    }

    pub async fn export_cheatsheet(&self, id: &str) -> Result<Value> {
        let url = format!("{}/api/cheatsheets/{}/export", self.base_url, id);

        let response = self.client
            .get(&url)
            .send()
            .await
            .context("Failed to send request")?;

        if !response.status().is_success() {
            anyhow::bail!("Failed to export cheatsheet");
        }

        response.json::<Value>()
            .await
            .context("Failed to parse response")
    }

    pub async fn import_from_github(&self, url: &str) -> Result<()> {
        let api_url = format!("{}/api/github/import", self.base_url);

        let body = serde_json::json!({ "url": url });

        let response = self.client
            .post(&api_url)
            .json(&body)
            .send()
            .await
            .context("Failed to send request")?;

        if !response.status().is_success() {
            anyhow::bail!("Failed to import from GitHub");
        }

        Ok(())
    }

    pub async fn generate_cheatsheet(
        &self,
        application: &str,
        instructions: Option<String>,
    ) -> Result<()> {
        let url = format!("{}/api/llm/generate", self.base_url);

        let body = serde_json::json!({
            "application": application,
            "custom_instructions": instructions,
        });

        let response = self.client
            .post(&url)
            .json(&body)
            .send()
            .await
            .context("Failed to send request")?;

        if !response.status().is_success() {
            anyhow::bail!("Failed to generate cheatsheet");
        }

        Ok(())
    }

    pub async fn get_stats(&self, period: &str) -> Result<Value> {
        let url = format!(
            "{}/api/usage/default-user/stats?period={}",
            self.base_url, period
        );

        let response = self.client
            .get(&url)
            .send()
            .await
            .context("Failed to send request")?;

        if !response.status().is_success() {
            anyhow::bail!("Failed to get statistics");
        }

        response.json::<Value>()
            .await
            .context("Failed to parse response")
    }
}