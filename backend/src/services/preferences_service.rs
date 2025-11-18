use anyhow::Result;
use sqlx::SqlitePool;
use std::sync::Arc;
use uuid::Uuid;

use crate::models::{UserPreferences, UpdateUserPreferences};

#[derive(Clone)]
pub struct PreferencesService {
    pool: Arc<SqlitePool>,
}

impl PreferencesService {
    pub fn new(pool: SqlitePool) -> Self {
        Self {
            pool: Arc::new(pool),
        }
    }

    pub async fn get_preferences(&self, user_id: &str) -> Result<UserPreferences> {
        let prefs = sqlx::query_as!(
            UserPreferences,
            r#"
            SELECT * FROM user_preferences WHERE user_id = ?
            "#,
            user_id
        )
        .fetch_optional(&*self.pool)
        .await?;

        match prefs {
            Some(p) => Ok(p),
            None => {
                let new_prefs = UserPreferences::new(user_id.to_string());
                self.create_preferences(&new_prefs).await?;
                Ok(new_prefs)
            }
        }
    }

    async fn create_preferences(&self, prefs: &UserPreferences) -> Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO user_preferences (
                id, user_id, theme, sidebar_position, sidebar_width,
                keyboard_shortcuts, favorite_cheatsheets, recent_cheatsheets,
                search_history, auto_detect_app, show_tooltips, copy_notification,
                startup_with_windows, llm_provider, llm_api_key, language,
                created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
            prefs.id,
            prefs.user_id,
            prefs.theme as i32,
            prefs.sidebar_position as i32,
            prefs.sidebar_width,
            prefs.keyboard_shortcuts,
            prefs.favorite_cheatsheets,
            prefs.recent_cheatsheets,
            prefs.search_history,
            prefs.auto_detect_app,
            prefs.show_tooltips,
            prefs.copy_notification,
            prefs.startup_with_windows,
            prefs.llm_provider,
            prefs.llm_api_key,
            prefs.language,
            prefs.created_at,
            prefs.updated_at
        )
        .execute(&*self.pool)
        .await?;

        Ok(())
    }

    pub async fn update_preferences(
        &self,
        user_id: &str,
        update: UpdateUserPreferences,
    ) -> Result<UserPreferences> {
        update.validate()?;

        let mut prefs = self.get_preferences(user_id).await?;
        prefs.update(update);

        sqlx::query!(
            r#"
            UPDATE user_preferences
            SET theme = ?, sidebar_position = ?, sidebar_width = ?,
                keyboard_shortcuts = ?, favorite_cheatsheets = ?,
                auto_detect_app = ?, show_tooltips = ?, copy_notification = ?,
                startup_with_windows = ?, llm_provider = ?, llm_api_key = ?,
                language = ?, updated_at = ?
            WHERE user_id = ?
            "#,
            prefs.theme as i32,
            prefs.sidebar_position as i32,
            prefs.sidebar_width,
            prefs.keyboard_shortcuts,
            prefs.favorite_cheatsheets,
            prefs.auto_detect_app,
            prefs.show_tooltips,
            prefs.copy_notification,
            prefs.startup_with_windows,
            prefs.llm_provider,
            prefs.llm_api_key,
            prefs.language,
            prefs.updated_at,
            user_id
        )
        .execute(&*self.pool)
        .await?;

        Ok(prefs)
    }

    pub async fn add_to_favorites(
        &self,
        user_id: &str,
        cheatsheet_id: Uuid,
    ) -> Result<()> {
        let mut prefs = self.get_preferences(user_id).await?;
        prefs.add_to_favorites(cheatsheet_id);

        sqlx::query!(
            r#"
            UPDATE user_preferences
            SET favorite_cheatsheets = ?, updated_at = ?
            WHERE user_id = ?
            "#,
            prefs.favorite_cheatsheets,
            prefs.updated_at,
            user_id
        )
        .execute(&*self.pool)
        .await?;

        Ok(())
    }

    pub async fn add_to_recent(
        &self,
        user_id: &str,
        cheatsheet_id: Uuid,
    ) -> Result<()> {
        let mut prefs = self.get_preferences(user_id).await?;
        prefs.add_to_recent(cheatsheet_id);

        sqlx::query!(
            r#"
            UPDATE user_preferences
            SET recent_cheatsheets = ?, updated_at = ?
            WHERE user_id = ?
            "#,
            prefs.recent_cheatsheets,
            prefs.updated_at,
            user_id
        )
        .execute(&*self.pool)
        .await?;

        Ok(())
    }

    pub async fn add_search_history(
        &self,
        user_id: &str,
        query: String,
    ) -> Result<()> {
        let mut prefs = self.get_preferences(user_id).await?;
        prefs.add_to_search_history(query);

        sqlx::query!(
            r#"
            UPDATE user_preferences
            SET search_history = ?, updated_at = ?
            WHERE user_id = ?
            "#,
            prefs.search_history,
            prefs.updated_at,
            user_id
        )
        .execute(&*self.pool)
        .await?;

        Ok(())
    }
}