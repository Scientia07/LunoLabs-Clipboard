use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct UserPreferences {
    pub id: Uuid,
    pub user_id: String, // Can be local machine ID or authenticated user ID
    pub theme: Theme,
    pub sidebar_position: SidebarPosition,
    pub sidebar_width: i32,
    #[sqlx(json)]
    pub keyboard_shortcuts: KeyboardShortcuts,
    #[sqlx(json)]
    pub favorite_cheatsheets: Vec<Uuid>,
    #[sqlx(json)]
    pub recent_cheatsheets: Vec<Uuid>,
    #[sqlx(json)]
    pub search_history: Vec<String>,
    pub auto_detect_app: bool,
    pub show_tooltips: bool,
    pub copy_notification: bool,
    pub startup_with_windows: bool,
    pub llm_provider: Option<String>,
    pub llm_api_key: Option<String>, // Should be encrypted in production
    pub language: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "theme", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "sidebar_position", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum SidebarPosition {
    Left,
    Right,
    Floating,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyboardShortcuts {
    pub open_sidebar: String,
    pub global_search: String,
    pub quick_copy_last: String,
    pub toggle_favorites: String,
}

impl Default for KeyboardShortcuts {
    fn default() -> Self {
        Self {
            open_sidebar: "Ctrl+Shift+C".to_string(),
            global_search: "Ctrl+Space".to_string(),
            quick_copy_last: "Ctrl+Shift+V".to_string(),
            toggle_favorites: "Ctrl+F".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserPreferences {
    pub theme: Option<Theme>,
    pub sidebar_position: Option<SidebarPosition>,
    pub sidebar_width: Option<i32>,
    pub keyboard_shortcuts: Option<KeyboardShortcuts>,
    pub favorite_cheatsheets: Option<Vec<Uuid>>,
    pub auto_detect_app: Option<bool>,
    pub show_tooltips: Option<bool>,
    pub copy_notification: Option<bool>,
    pub startup_with_windows: Option<bool>,
    pub llm_provider: Option<String>,
    pub llm_api_key: Option<String>,
    pub language: Option<String>,
}

impl UserPreferences {
    pub fn new(user_id: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            user_id,
            theme: Theme::System,
            sidebar_position: SidebarPosition::Right,
            sidebar_width: 300,
            keyboard_shortcuts: KeyboardShortcuts::default(),
            favorite_cheatsheets: Vec::new(),
            recent_cheatsheets: Vec::new(),
            search_history: Vec::new(),
            auto_detect_app: true,
            show_tooltips: true,
            copy_notification: true,
            startup_with_windows: false,
            llm_provider: None,
            llm_api_key: None,
            language: "en".to_string(),
            created_at: now,
            updated_at: now,
        }
    }

    pub fn update(&mut self, update: UpdateUserPreferences) {
        if let Some(theme) = update.theme {
            self.theme = theme;
        }
        if let Some(sidebar_position) = update.sidebar_position {
            self.sidebar_position = sidebar_position;
        }
        if let Some(sidebar_width) = update.sidebar_width {
            self.sidebar_width = sidebar_width.clamp(200, 600);
        }
        if let Some(keyboard_shortcuts) = update.keyboard_shortcuts {
            self.keyboard_shortcuts = keyboard_shortcuts;
        }
        if let Some(favorite_cheatsheets) = update.favorite_cheatsheets {
            self.favorite_cheatsheets = favorite_cheatsheets;
        }
        if let Some(auto_detect_app) = update.auto_detect_app {
            self.auto_detect_app = auto_detect_app;
        }
        if let Some(show_tooltips) = update.show_tooltips {
            self.show_tooltips = show_tooltips;
        }
        if let Some(copy_notification) = update.copy_notification {
            self.copy_notification = copy_notification;
        }
        if let Some(startup_with_windows) = update.startup_with_windows {
            self.startup_with_windows = startup_with_windows;
        }
        if let Some(llm_provider) = update.llm_provider {
            self.llm_provider = Some(llm_provider);
        }
        if let Some(llm_api_key) = update.llm_api_key {
            // In production, this should be encrypted before storage
            self.llm_api_key = Some(llm_api_key);
        }
        if let Some(language) = update.language {
            self.language = language;
        }
        self.updated_at = Utc::now();
    }

    pub fn add_to_favorites(&mut self, cheatsheet_id: Uuid) {
        if !self.favorite_cheatsheets.contains(&cheatsheet_id) {
            self.favorite_cheatsheets.push(cheatsheet_id);
            self.updated_at = Utc::now();
        }
    }

    pub fn remove_from_favorites(&mut self, cheatsheet_id: &Uuid) {
        self.favorite_cheatsheets.retain(|id| id != cheatsheet_id);
        self.updated_at = Utc::now();
    }

    pub fn add_to_recent(&mut self, cheatsheet_id: Uuid) {
        // Remove if already exists to move to front
        self.recent_cheatsheets.retain(|id| id != &cheatsheet_id);
        self.recent_cheatsheets.insert(0, cheatsheet_id);

        // Keep only last 10 recent items
        if self.recent_cheatsheets.len() > 10 {
            self.recent_cheatsheets.truncate(10);
        }
        self.updated_at = Utc::now();
    }

    pub fn add_to_search_history(&mut self, query: String) {
        if !query.trim().is_empty() && !self.search_history.contains(&query) {
            self.search_history.insert(0, query);

            // Keep only last 20 searches
            if self.search_history.len() > 20 {
                self.search_history.truncate(20);
            }
            self.updated_at = Utc::now();
        }
    }
}

// Validation
impl UpdateUserPreferences {
    pub fn validate(&self) -> Result<(), ValidationError> {
        if let Some(width) = self.sidebar_width {
            if width < 200 || width > 600 {
                return Err(ValidationError::InvalidField("sidebar_width must be 200-600".into()));
            }
        }
        if let Some(lang) = &self.language {
            if !is_valid_language_code(lang) {
                return Err(ValidationError::InvalidField(format!("invalid language code: {}", lang)));
            }
        }
        if let Some(provider) = &self.llm_provider {
            if !is_valid_llm_provider(provider) {
                return Err(ValidationError::InvalidField(format!("invalid LLM provider: {}", provider)));
            }
        }
        Ok(())
    }
}

fn is_valid_language_code(code: &str) -> bool {
    matches!(code, "en" | "es" | "fr" | "de" | "it" | "pt" | "ru" | "zh" | "ja" | "ko")
}

fn is_valid_llm_provider(provider: &str) -> bool {
    matches!(provider, "openai" | "anthropic" | "local")
}

#[derive(Debug, thiserror::Error)]
pub enum ValidationError {
    #[error("Invalid field: {0}")]
    InvalidField(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preferences_creation() {
        let prefs = UserPreferences::new("test_user".to_string());
        assert_eq!(prefs.user_id, "test_user");
        assert!(matches!(prefs.theme, Theme::System));
        assert_eq!(prefs.sidebar_width, 300);
        assert!(prefs.auto_detect_app);
    }

    #[test]
    fn test_favorites_management() {
        let mut prefs = UserPreferences::new("test_user".to_string());
        let id1 = Uuid::new_v4();
        let id2 = Uuid::new_v4();

        prefs.add_to_favorites(id1);
        assert_eq!(prefs.favorite_cheatsheets.len(), 1);

        prefs.add_to_favorites(id2);
        assert_eq!(prefs.favorite_cheatsheets.len(), 2);

        prefs.add_to_favorites(id1); // Duplicate
        assert_eq!(prefs.favorite_cheatsheets.len(), 2); // Should not add duplicate

        prefs.remove_from_favorites(&id1);
        assert_eq!(prefs.favorite_cheatsheets.len(), 1);
        assert_eq!(prefs.favorite_cheatsheets[0], id2);
    }

    #[test]
    fn test_recent_cheatsheets_limit() {
        let mut prefs = UserPreferences::new("test_user".to_string());

        for i in 0..15 {
            prefs.add_to_recent(Uuid::new_v4());
        }

        assert_eq!(prefs.recent_cheatsheets.len(), 10); // Should be capped at 10
    }

    #[test]
    fn test_search_history_limit() {
        let mut prefs = UserPreferences::new("test_user".to_string());

        for i in 0..25 {
            prefs.add_to_search_history(format!("query {}", i));
        }

        assert_eq!(prefs.search_history.len(), 20); // Should be capped at 20
    }
}