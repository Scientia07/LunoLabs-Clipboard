use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct UsageHistory {
    pub id: Uuid,
    pub user_id: String,
    pub command_id: Uuid,
    pub cheatsheet_id: Uuid,
    pub application_context: Option<String>,
    pub search_query: Option<String>,
    pub timestamp: DateTime<Utc>,
    pub source: UsageSource,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "usage_source", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum UsageSource {
    ContextMenu,
    Sidebar,
    Search,
    #[sqlx(rename = "keyboard")]
    KeyboardShortcut,
    Favorite,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUsageHistory {
    pub command_id: Uuid,
    pub source: UsageSource,
    pub application_context: Option<String>,
    pub search_query: Option<String>,
}

impl UsageHistory {
    pub fn new(
        user_id: String,
        command_id: Uuid,
        cheatsheet_id: Uuid,
        create: CreateUsageHistory,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id,
            command_id,
            cheatsheet_id,
            application_context: create.application_context,
            search_query: create.search_query,
            timestamp: Utc::now(),
            source: create.source,
        }
    }
}

// Usage statistics aggregation
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageStats {
    pub period: String,
    pub total_usage: i64,
    pub top_commands: Vec<CommandUsage>,
    pub top_cheatsheets: Vec<CheatsheetUsage>,
    pub usage_by_source: UsageBySource,
    pub usage_by_hour: Vec<HourlyUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandUsage {
    pub command_id: Uuid,
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheatsheetUsage {
    pub cheatsheet_id: Uuid,
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageBySource {
    pub context_menu: i64,
    pub sidebar: i64,
    pub search: i64,
    pub keyboard: i64,
    pub favorite: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HourlyUsage {
    pub hour: i32,
    pub count: i64,
}

impl Default for UsageBySource {
    fn default() -> Self {
        Self {
            context_menu: 0,
            sidebar: 0,
            search: 0,
            keyboard: 0,
            favorite: 0,
        }
    }
}

// Context-aware suggestions based on usage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextSuggestion {
    pub application: String,
    pub suggested_commands: Vec<Uuid>,
    pub confidence: f32,
}

impl ContextSuggestion {
    pub fn new(application: String, suggested_commands: Vec<Uuid>, confidence: f32) -> Self {
        Self {
            application,
            suggested_commands,
            confidence: confidence.clamp(0.0, 1.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage_history_creation() {
        let create = CreateUsageHistory {
            command_id: Uuid::new_v4(),
            source: UsageSource::Search,
            application_context: Some("vscode".to_string()),
            search_query: Some("git push".to_string()),
        };

        let history = UsageHistory::new(
            "test_user".to_string(),
            create.command_id,
            Uuid::new_v4(),
            create,
        );

        assert_eq!(history.user_id, "test_user");
        assert!(matches!(history.source, UsageSource::Search));
        assert_eq!(history.application_context, Some("vscode".to_string()));
        assert_eq!(history.search_query, Some("git push".to_string()));
    }

    #[test]
    fn test_context_suggestion_confidence() {
        let suggestion = ContextSuggestion::new(
            "vscode".to_string(),
            vec![Uuid::new_v4()],
            1.5, // Over 1.0
        );

        assert_eq!(suggestion.confidence, 1.0); // Should be clamped to 1.0

        let suggestion2 = ContextSuggestion::new(
            "terminal".to_string(),
            vec![],
            -0.5, // Below 0.0
        );

        assert_eq!(suggestion2.confidence, 0.0); // Should be clamped to 0.0
    }
}