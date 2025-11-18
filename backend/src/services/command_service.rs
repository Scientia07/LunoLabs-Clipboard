use anyhow::Result;
use sqlx::SqlitePool;
use std::sync::Arc;
use uuid::Uuid;
use chrono::Utc;

use crate::models::{
    Command, CreateCommand, UpdateCommand,
    UsageHistory, CreateUsageHistory, UsageSource,
};
use super::clipboard_service::ClipboardService;
use super::usage_service::UsageTrackingService;

#[derive(Clone)]
pub struct CommandService {
    pool: Arc<SqlitePool>,
    clipboard_service: ClipboardService,
    usage_service: UsageTrackingService,
}

impl CommandService {
    pub fn new(pool: SqlitePool) -> Self {
        let pool = Arc::new(pool);
        Self {
            pool: pool.clone(),
            clipboard_service: ClipboardService::new(),
            usage_service: UsageTrackingService::new((*pool).clone()),
        }
    }

    // Get a command by ID
    pub async fn get_command(&self, id: Uuid) -> Result<Option<Command>> {
        let command = sqlx::query_as!(
            Command,
            r#"
            SELECT
                id, cheatsheet_id, name, description, command,
                keyboard_shortcut, context, category, tags,
                usage_count, "order", is_favorite, created_at, updated_at
            FROM commands
            WHERE id = ?
            "#,
            id
        )
        .fetch_optional(&*self.pool)
        .await?;

        Ok(command)
    }

    // List commands for a cheatsheet
    pub async fn list_commands(
        &self,
        cheatsheet_id: Uuid,
        search: Option<String>,
    ) -> Result<Vec<Command>> {
        let mut query = format!(
            r#"
            SELECT
                id, cheatsheet_id, name, description, command,
                keyboard_shortcut, context, category, tags,
                usage_count, "order", is_favorite, created_at, updated_at
            FROM commands
            WHERE cheatsheet_id = '{}'
            "#,
            cheatsheet_id
        );

        if let Some(search_term) = search {
            query.push_str(&format!(
                " AND (LOWER(name) LIKE '%{}%' OR LOWER(command) LIKE '%{}%' OR LOWER(description) LIKE '%{}%')",
                search_term.to_lowercase(),
                search_term.to_lowercase(),
                search_term.to_lowercase()
            ));
        }

        query.push_str(r#" ORDER BY "order""#);

        let commands = sqlx::query_as::<_, Command>(&query)
            .fetch_all(&*self.pool)
            .await?;

        Ok(commands)
    }

    // Add a command to a cheatsheet
    pub async fn add_command(
        &self,
        cheatsheet_id: Uuid,
        create: CreateCommand,
    ) -> Result<Command> {
        create.validate()?;

        // Get the next order value
        let max_order: Option<(i32,)> = sqlx::query_as(
            r#"SELECT MAX("order") FROM commands WHERE cheatsheet_id = ?"#
        )
        .bind(cheatsheet_id)
        .fetch_optional(&*self.pool)
        .await?;

        let order = max_order.and_then(|(o,)| o).unwrap_or(-1) + 1;

        let command = Command::new(cheatsheet_id, create, order);

        sqlx::query!(
            r#"
            INSERT INTO commands (
                id, cheatsheet_id, name, description, command,
                keyboard_shortcut, context, category, tags,
                usage_count, "order", is_favorite, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
            command.id,
            command.cheatsheet_id,
            command.name,
            command.description,
            command.command,
            command.keyboard_shortcut,
            command.context,
            command.category,
            command.tags,
            command.usage_count,
            command.order,
            command.is_favorite,
            command.created_at,
            command.updated_at
        )
        .execute(&*self.pool)
        .await?;

        Ok(command)
    }

    // Update a command
    pub async fn update_command(&self, id: Uuid, update: UpdateCommand) -> Result<Option<Command>> {
        let mut command = match self.get_command(id).await? {
            Some(c) => c,
            None => return Ok(None),
        };

        command.update(update);

        sqlx::query!(
            r#"
            UPDATE commands
            SET name = ?, description = ?, command = ?,
                keyboard_shortcut = ?, context = ?, category = ?,
                tags = ?, "order" = ?, is_favorite = ?, updated_at = ?
            WHERE id = ?
            "#,
            command.name,
            command.description,
            command.command,
            command.keyboard_shortcut,
            command.context,
            command.category,
            command.tags,
            command.order,
            command.is_favorite,
            command.updated_at,
            id
        )
        .execute(&*self.pool)
        .await?;

        Ok(Some(command))
    }

    // Delete a command
    pub async fn delete_command(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!("DELETE FROM commands WHERE id = ?", id)
            .execute(&*self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    // Copy command to clipboard and track usage
    pub async fn copy_command(
        &self,
        id: Uuid,
        user_id: String,
        context: Option<String>,
        search_query: Option<String>,
    ) -> Result<String> {
        let command = self.get_command(id).await?
            .ok_or_else(|| anyhow::anyhow!("Command not found"))?;

        // Copy to clipboard
        self.clipboard_service.copy_to_clipboard(&command.command).await?;

        // Track usage
        let usage = CreateUsageHistory {
            command_id: id,
            source: UsageSource::ContextMenu,
            application_context: context,
            search_query,
        };

        self.usage_service.track_usage(
            user_id,
            command.cheatsheet_id,
            usage,
        ).await?;

        // Increment command usage count
        sqlx::query!(
            "UPDATE commands SET usage_count = usage_count + 1 WHERE id = ?",
            id
        )
        .execute(&*self.pool)
        .await?;

        Ok(command.command)
    }

    // Toggle favorite status
    pub async fn toggle_favorite(&self, id: Uuid) -> Result<bool> {
        let mut command = self.get_command(id).await?
            .ok_or_else(|| anyhow::anyhow!("Command not found"))?;

        command.toggle_favorite();

        sqlx::query!(
            "UPDATE commands SET is_favorite = ?, updated_at = ? WHERE id = ?",
            command.is_favorite,
            command.updated_at,
            id
        )
        .execute(&*self.pool)
        .await?;

        Ok(command.is_favorite)
    }

    // Get favorite commands for a user
    pub async fn get_favorite_commands(&self, user_id: &str) -> Result<Vec<Command>> {
        // First get user's favorite cheatsheets from preferences
        let prefs = sqlx::query!(
            "SELECT favorite_cheatsheets FROM user_preferences WHERE user_id = ?",
            user_id
        )
        .fetch_optional(&*self.pool)
        .await?;

        let favorite_cheatsheets: Vec<Uuid> = prefs
            .and_then(|p| p.favorite_cheatsheets)
            .and_then(|json| serde_json::from_value(json).ok())
            .unwrap_or_default();

        if favorite_cheatsheets.is_empty() {
            return Ok(Vec::new());
        }

        // Convert UUIDs to string for SQL IN clause
        let placeholders = favorite_cheatsheets
            .iter()
            .map(|_| "?")
            .collect::<Vec<_>>()
            .join(",");

        let query = format!(
            r#"
            SELECT
                id, cheatsheet_id, name, description, command,
                keyboard_shortcut, context, category, tags,
                usage_count, "order", is_favorite, created_at, updated_at
            FROM commands
            WHERE cheatsheet_id IN ({}) OR is_favorite = true
            ORDER BY is_favorite DESC, usage_count DESC
            LIMIT 50
            "#,
            placeholders
        );

        let mut q = sqlx::query_as::<_, Command>(&query);
        for id in favorite_cheatsheets {
            q = q.bind(id);
        }

        let commands = q.fetch_all(&*self.pool).await?;

        Ok(commands)
    }

    // Get most used commands
    pub async fn get_most_used_commands(&self, limit: i32) -> Result<Vec<Command>> {
        let commands = sqlx::query_as!(
            Command,
            r#"
            SELECT
                id, cheatsheet_id, name, description, command,
                keyboard_shortcut, context, category, tags,
                usage_count, "order", is_favorite, created_at, updated_at
            FROM commands
            ORDER BY usage_count DESC
            LIMIT ?
            "#,
            limit
        )
        .fetch_all(&*self.pool)
        .await?;

        Ok(commands)
    }

    // Reorder commands within a cheatsheet
    pub async fn reorder_commands(
        &self,
        cheatsheet_id: Uuid,
        command_ids: Vec<Uuid>,
    ) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        for (index, command_id) in command_ids.iter().enumerate() {
            sqlx::query!(
                r#"UPDATE commands SET "order" = ? WHERE id = ? AND cheatsheet_id = ?"#,
                index as i32,
                command_id,
                cheatsheet_id
            )
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;

        Ok(())
    }
}