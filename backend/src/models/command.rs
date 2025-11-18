use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Command {
    pub id: Uuid,
    pub cheatsheet_id: Uuid,
    pub name: String,
    pub description: String,
    pub command: String,
    #[sqlx(json)]
    pub keyboard_shortcut: Option<Vec<String>>,
    #[sqlx(json)]
    pub context: Option<Vec<String>>,
    pub category: Option<String>,
    #[sqlx(json)]
    pub tags: Vec<String>,
    pub usage_count: i32,
    pub order: i32,
    pub is_favorite: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCommand {
    pub name: Option<String>,
    pub description: Option<String>,
    pub command: Option<String>,
    pub keyboard_shortcut: Option<Vec<String>>,
    pub context: Option<Vec<String>>,
    pub category: Option<String>,
    pub tags: Option<Vec<String>>,
    pub order: Option<i32>,
    pub is_favorite: Option<bool>,
}

impl Command {
    pub fn new(cheatsheet_id: Uuid, create: CreateCommand, order: i32) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            cheatsheet_id,
            name: create.name,
            description: create.description,
            command: create.command,
            keyboard_shortcut: create.keyboard_shortcut,
            context: create.context,
            category: create.category,
            tags: create.tags.unwrap_or_default(),
            usage_count: 0,
            order: create.order.unwrap_or(order),
            is_favorite: false,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn update(&mut self, update: UpdateCommand) {
        if let Some(name) = update.name {
            self.name = name;
        }
        if let Some(description) = update.description {
            self.description = description;
        }
        if let Some(command) = update.command {
            self.command = command;
        }
        if let Some(keyboard_shortcut) = update.keyboard_shortcut {
            self.keyboard_shortcut = Some(keyboard_shortcut);
        }
        if let Some(context) = update.context {
            self.context = Some(context);
        }
        if let Some(category) = update.category {
            self.category = Some(category);
        }
        if let Some(tags) = update.tags {
            self.tags = tags;
        }
        if let Some(order) = update.order {
            self.order = order;
        }
        if let Some(is_favorite) = update.is_favorite {
            self.is_favorite = is_favorite;
        }
        self.updated_at = Utc::now();
    }

    pub fn increment_usage(&mut self) {
        self.usage_count += 1;
        self.updated_at = Utc::now();
    }

    pub fn toggle_favorite(&mut self) {
        self.is_favorite = !self.is_favorite;
        self.updated_at = Utc::now();
    }
}

// Validation
impl CreateCommand {
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.name.trim().is_empty() || self.name.len() < 2 || self.name.len() > 100 {
            return Err(ValidationError::InvalidField("name must be 2-100 characters".into()));
        }
        if self.description.trim().is_empty() || self.description.len() < 5 || self.description.len() > 200 {
            return Err(ValidationError::InvalidField("description must be 5-200 characters".into()));
        }
        if self.command.trim().is_empty() {
            return Err(ValidationError::InvalidField("command cannot be empty".into()));
        }
        if let Some(tags) = &self.tags {
            if tags.len() > 10 {
                return Err(ValidationError::InvalidField("maximum 10 tags allowed".into()));
            }
            for tag in tags {
                if tag.len() < 2 || tag.len() > 20 {
                    return Err(ValidationError::InvalidField("tags must be 2-20 characters".into()));
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ValidationError {
    #[error("Invalid field: {0}")]
    InvalidField(String),
}

// Search result wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandSearchResult {
    #[serde(flatten)]
    pub command: Command,
    pub score: f32,
    pub cheatsheet_name: String,
}

impl CommandSearchResult {
    pub fn new(command: Command, score: f32, cheatsheet_name: String) -> Self {
        Self {
            command,
            score,
            cheatsheet_name,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_creation() {
        let create = CreateCommand {
            name: "Test Command".to_string(),
            description: "A test command".to_string(),
            command: "echo test".to_string(),
            keyboard_shortcut: Some(vec!["Ctrl+T".to_string()]),
            context: Some(vec!["terminal".to_string()]),
            category: Some("test".to_string()),
            tags: Some(vec!["test".to_string(), "echo".to_string()]),
            order: None,
        };

        let command = Command::new(Uuid::new_v4(), create, 0);
        assert_eq!(command.name, "Test Command");
        assert_eq!(command.command, "echo test");
        assert_eq!(command.usage_count, 0);
        assert!(!command.is_favorite);
    }

    #[test]
    fn test_command_validation() {
        let mut create = CreateCommand {
            name: "T".to_string(), // Too short
            description: "Valid description".to_string(),
            command: "echo test".to_string(),
            keyboard_shortcut: None,
            context: None,
            category: None,
            tags: None,
            order: None,
        };

        assert!(create.validate().is_err());

        create.name = "Valid Name".to_string();
        create.description = "Bad".to_string(); // Too short
        assert!(create.validate().is_err());

        create.description = "Valid description".to_string();
        create.tags = Some(vec!["a".to_string()]); // Tag too short
        assert!(create.validate().is_err());

        create.tags = Some(vec!["valid".to_string()]);
        assert!(create.validate().is_ok());
    }

    #[test]
    fn test_command_usage_increment() {
        let create = CreateCommand {
            name: "Test".to_string(),
            description: "Test command".to_string(),
            command: "test".to_string(),
            keyboard_shortcut: None,
            context: None,
            category: None,
            tags: None,
            order: None,
        };

        let mut command = Command::new(Uuid::new_v4(), create, 0);
        assert_eq!(command.usage_count, 0);

        command.increment_usage();
        assert_eq!(command.usage_count, 1);

        command.increment_usage();
        assert_eq!(command.usage_count, 2);
    }
}