use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Cheatsheet {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub category: String,
    pub application: Option<String>,
    pub author: String,
    pub source: CheatsheetSource,
    pub schema_version: String,
    pub icon: Option<String>,
    pub is_public: bool,
    pub download_count: i32,
    pub fork_count: i32,
    pub parent_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[sqlx(json)]
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "cheatsheet_source", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum CheatsheetSource {
    System,
    Github,
    Community,
    Custom,
    #[sqlx(rename = "llm")]
    #[serde(rename = "llm")]
    LLMGenerated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCheatsheet {
    pub name: String,
    pub description: String,
    pub category: String,
    pub application: Option<String>,
    pub icon: Option<String>,
    pub is_public: Option<bool>,
    pub commands: Option<Vec<CreateCommand>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheatsheet {
    pub name: Option<String>,
    pub description: Option<String>,
    pub category: Option<String>,
    pub application: Option<String>,
    pub icon: Option<String>,
    pub is_public: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCommand {
    pub name: String,
    pub description: String,
    pub command: String,
    pub keyboard_shortcut: Option<Vec<String>>,
    pub context: Option<Vec<String>>,
    pub category: Option<String>,
    pub tags: Option<Vec<String>>,
    pub order: Option<i32>,
}

impl Cheatsheet {
    pub fn new(create: CreateCheatsheet, author: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name: create.name,
            description: create.description,
            category: create.category,
            application: create.application,
            author,
            source: CheatsheetSource::Custom,
            schema_version: "1.0.0".to_string(),
            icon: create.icon,
            is_public: create.is_public.unwrap_or(false),
            download_count: 0,
            fork_count: 0,
            parent_id: None,
            created_at: now,
            updated_at: now,
            metadata: serde_json::json!({}),
        }
    }

    pub fn update(&mut self, update: UpdateCheatsheet) {
        if let Some(name) = update.name {
            self.name = name;
        }
        if let Some(description) = update.description {
            self.description = description;
        }
        if let Some(category) = update.category {
            self.category = category;
        }
        if let Some(application) = update.application {
            self.application = Some(application);
        }
        if let Some(icon) = update.icon {
            self.icon = Some(icon);
        }
        if let Some(is_public) = update.is_public {
            self.is_public = is_public;
        }
        self.updated_at = Utc::now();
    }

    pub fn fork(&self, new_author: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name: format!("{} (Fork)", self.name),
            description: self.description.clone(),
            category: self.category.clone(),
            application: self.application.clone(),
            author: new_author,
            source: CheatsheetSource::Community,
            schema_version: self.schema_version.clone(),
            icon: self.icon.clone(),
            is_public: false,
            download_count: 0,
            fork_count: 0,
            parent_id: Some(self.id),
            created_at: now,
            updated_at: now,
            metadata: self.metadata.clone(),
        }
    }
}

// Validation
impl CreateCheatsheet {
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.name.trim().is_empty() || self.name.len() < 3 || self.name.len() > 100 {
            return Err(ValidationError::InvalidField("name must be 3-100 characters".into()));
        }
        if self.description.trim().is_empty() || self.description.len() < 10 || self.description.len() > 500 {
            return Err(ValidationError::InvalidField("description must be 10-500 characters".into()));
        }
        if !Self::is_valid_category(&self.category) {
            return Err(ValidationError::InvalidField(format!("invalid category: {}", self.category)));
        }
        Ok(())
    }

    fn is_valid_category(category: &str) -> bool {
        matches!(
            category,
            "development" | "test" | "editors" | "terminal" | "devops" |
            "database" | "networking" | "security" | "productivity" | "other"
        )
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ValidationError {
    #[error("Invalid field: {0}")]
    InvalidField(String),
    #[error("Duplicate name")]
    DuplicateName,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cheatsheet_creation() {
        let create = CreateCheatsheet {
            name: "Test Cheatsheet".to_string(),
            description: "A test cheatsheet for testing".to_string(),
            category: "development".to_string(),
            application: Some("test".to_string()),
            icon: None,
            is_public: Some(true),
            commands: None,
        };

        let cheatsheet = Cheatsheet::new(create, "test_user".to_string());
        assert_eq!(cheatsheet.name, "Test Cheatsheet");
        assert_eq!(cheatsheet.author, "test_user");
        assert!(cheatsheet.is_public);
    }

    #[test]
    fn test_cheatsheet_validation() {
        let mut create = CreateCheatsheet {
            name: "Te".to_string(), // Too short
            description: "Valid description".to_string(),
            category: "development".to_string(),
            application: None,
            icon: None,
            is_public: None,
            commands: None,
        };

        assert!(create.validate().is_err());

        create.name = "Valid Name".to_string();
        create.category = "invalid_category".to_string();
        assert!(create.validate().is_err());

        create.category = "development".to_string();
        assert!(create.validate().is_ok());
    }
}