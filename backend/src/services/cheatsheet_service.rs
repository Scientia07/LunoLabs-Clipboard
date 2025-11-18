use anyhow::Result;
use sqlx::{PgPool, SqlitePool};
use std::sync::Arc;
use uuid::Uuid;

use crate::models::{
    Cheatsheet, CheatsheetSource, CreateCheatsheet, UpdateCheatsheet,
    Command, CreateCommand,
};

#[derive(Clone)]
pub struct CheatsheetService {
    sqlite_pool: Arc<SqlitePool>,
    postgres_pool: Option<Arc<PgPool>>,
}

impl CheatsheetService {
    pub fn new(sqlite_pool: SqlitePool, postgres_pool: Option<PgPool>) -> Self {
        Self {
            sqlite_pool: Arc::new(sqlite_pool),
            postgres_pool: postgres_pool.map(Arc::new),
        }
    }

    // Create a new cheatsheet
    pub async fn create_cheatsheet(
        &self,
        create: CreateCheatsheet,
        author: String,
    ) -> Result<Cheatsheet> {
        create.validate()?;

        // Check for duplicate name
        let existing = sqlx::query!(
            "SELECT id FROM cheatsheets WHERE name = ? AND author = ?",
            create.name,
            author
        )
        .fetch_optional(&*self.sqlite_pool)
        .await?;

        if existing.is_some() {
            return Err(anyhow::anyhow!("Cheatsheet with this name already exists"));
        }

        let cheatsheet = Cheatsheet::new(create.clone(), author);

        // Insert into database
        sqlx::query!(
            r#"
            INSERT INTO cheatsheets (
                id, name, description, category, application, author,
                source, schema_version, icon, is_public, download_count,
                fork_count, parent_id, created_at, updated_at, metadata
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
            cheatsheet.id,
            cheatsheet.name,
            cheatsheet.description,
            cheatsheet.category,
            cheatsheet.application,
            cheatsheet.author,
            cheatsheet.source as i32,
            cheatsheet.schema_version,
            cheatsheet.icon,
            cheatsheet.is_public,
            cheatsheet.download_count,
            cheatsheet.fork_count,
            cheatsheet.parent_id,
            cheatsheet.created_at,
            cheatsheet.updated_at,
            cheatsheet.metadata
        )
        .execute(&*self.sqlite_pool)
        .await?;

        // Create commands if provided
        if let Some(commands) = create.commands {
            for (index, cmd) in commands.iter().enumerate() {
                let command = Command::new(cheatsheet.id, cmd.clone(), index as i32);
                self.create_command(command).await?;
            }
        }

        Ok(cheatsheet)
    }

    // Get a cheatsheet by ID
    pub async fn get_cheatsheet(&self, id: Uuid) -> Result<Option<Cheatsheet>> {
        let cheatsheet = sqlx::query_as!(
            Cheatsheet,
            r#"
            SELECT
                id, name, description, category, application, author,
                source as "source: CheatsheetSource", schema_version, icon, is_public,
                download_count, fork_count, parent_id, created_at, updated_at, metadata
            FROM cheatsheets
            WHERE id = ?
            "#,
            id
        )
        .fetch_optional(&*self.sqlite_pool)
        .await?;

        Ok(cheatsheet)
    }

    // List cheatsheets with optional filters
    pub async fn list_cheatsheets(
        &self,
        category: Option<String>,
        application: Option<String>,
        search: Option<String>,
        page: i32,
        limit: i32,
    ) -> Result<(Vec<Cheatsheet>, i64)> {
        let offset = (page - 1) * limit;

        let mut query = String::from(
            r#"
            SELECT
                id, name, description, category, application, author,
                source, schema_version, icon, is_public,
                download_count, fork_count, parent_id, created_at, updated_at, metadata
            FROM cheatsheets
            WHERE 1=1
            "#
        );

        let mut count_query = String::from("SELECT COUNT(*) FROM cheatsheets WHERE 1=1");

        // Add filters
        if let Some(cat) = &category {
            let filter = format!(" AND category = '{}'", cat);
            query.push_str(&filter);
            count_query.push_str(&filter);
        }

        if let Some(app) = &application {
            let filter = format!(" AND application = '{}'", app);
            query.push_str(&filter);
            count_query.push_str(&filter);
        }

        if let Some(search_term) = &search {
            let filter = format!(
                " AND (LOWER(name) LIKE '%{}%' OR LOWER(description) LIKE '%{}%')",
                search_term.to_lowercase(),
                search_term.to_lowercase()
            );
            query.push_str(&filter);
            count_query.push_str(&filter);
        }

        query.push_str(&format!(" ORDER BY created_at DESC LIMIT {} OFFSET {}", limit, offset));

        // Get total count
        let total: (i64,) = sqlx::query_as(&count_query)
            .fetch_one(&*self.sqlite_pool)
            .await?;

        // Get cheatsheets
        let cheatsheets = sqlx::query_as::<_, Cheatsheet>(&query)
            .fetch_all(&*self.sqlite_pool)
            .await?;

        Ok((cheatsheets, total.0))
    }

    // Update a cheatsheet
    pub async fn update_cheatsheet(
        &self,
        id: Uuid,
        update: UpdateCheatsheet,
    ) -> Result<Option<Cheatsheet>> {
        let mut cheatsheet = match self.get_cheatsheet(id).await? {
            Some(c) => c,
            None => return Ok(None),
        };

        cheatsheet.update(update);

        sqlx::query!(
            r#"
            UPDATE cheatsheets
            SET name = ?, description = ?, category = ?, application = ?,
                icon = ?, is_public = ?, updated_at = ?
            WHERE id = ?
            "#,
            cheatsheet.name,
            cheatsheet.description,
            cheatsheet.category,
            cheatsheet.application,
            cheatsheet.icon,
            cheatsheet.is_public,
            cheatsheet.updated_at,
            id
        )
        .execute(&*self.sqlite_pool)
        .await?;

        Ok(Some(cheatsheet))
    }

    // Delete a cheatsheet
    pub async fn delete_cheatsheet(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!("DELETE FROM cheatsheets WHERE id = ?", id)
            .execute(&*self.sqlite_pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    // Fork a cheatsheet
    pub async fn fork_cheatsheet(&self, id: Uuid, new_author: String) -> Result<Option<Cheatsheet>> {
        let original = match self.get_cheatsheet(id).await? {
            Some(c) => c,
            None => return Ok(None),
        };

        let forked = original.fork(new_author);

        // Insert forked cheatsheet
        sqlx::query!(
            r#"
            INSERT INTO cheatsheets (
                id, name, description, category, application, author,
                source, schema_version, icon, is_public, download_count,
                fork_count, parent_id, created_at, updated_at, metadata
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
            forked.id,
            forked.name,
            forked.description,
            forked.category,
            forked.application,
            forked.author,
            forked.source as i32,
            forked.schema_version,
            forked.icon,
            forked.is_public,
            forked.download_count,
            forked.fork_count,
            forked.parent_id,
            forked.created_at,
            forked.updated_at,
            forked.metadata
        )
        .execute(&*self.sqlite_pool)
        .await?;

        // Copy commands
        let commands = self.get_commands(id).await?;
        for cmd in commands {
            let mut new_cmd = cmd.clone();
            new_cmd.id = Uuid::new_v4();
            new_cmd.cheatsheet_id = forked.id;
            self.create_command(new_cmd).await?;
        }

        // Update fork count on original
        sqlx::query!(
            "UPDATE cheatsheets SET fork_count = fork_count + 1 WHERE id = ?",
            id
        )
        .execute(&*self.sqlite_pool)
        .await?;

        Ok(Some(forked))
    }

    // Get commands for a cheatsheet
    pub async fn get_commands(&self, cheatsheet_id: Uuid) -> Result<Vec<Command>> {
        let commands = sqlx::query_as!(
            Command,
            r#"
            SELECT
                id, cheatsheet_id, name, description, command,
                keyboard_shortcut, context, category, tags,
                usage_count, "order", is_favorite, created_at, updated_at
            FROM commands
            WHERE cheatsheet_id = ?
            ORDER BY "order"
            "#,
            cheatsheet_id
        )
        .fetch_all(&*self.sqlite_pool)
        .await?;

        Ok(commands)
    }

    // Create a command
    async fn create_command(&self, command: Command) -> Result<()> {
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
        .execute(&*self.sqlite_pool)
        .await?;

        Ok(())
    }

    // Increment download count
    pub async fn increment_download_count(&self, id: Uuid) -> Result<()> {
        sqlx::query!(
            "UPDATE cheatsheets SET download_count = download_count + 1 WHERE id = ?",
            id
        )
        .execute(&*self.sqlite_pool)
        .await?;

        Ok(())
    }

    // Get popular cheatsheets
    pub async fn get_popular_cheatsheets(&self, limit: i32) -> Result<Vec<Cheatsheet>> {
        let cheatsheets = sqlx::query_as!(
            Cheatsheet,
            r#"
            SELECT
                id, name, description, category, application, author,
                source as "source: CheatsheetSource", schema_version, icon, is_public,
                download_count, fork_count, parent_id, created_at, updated_at, metadata
            FROM cheatsheets
            WHERE is_public = true
            ORDER BY download_count DESC
            LIMIT ?
            "#,
            limit
        )
        .fetch_all(&*self.sqlite_pool)
        .await?;

        Ok(cheatsheets)
    }
}