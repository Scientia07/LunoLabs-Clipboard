use anyhow::Result;
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;
use tantivy::{
    collector::TopDocs,
    directory::MmapDirectory,
    doc,
    query::QueryParser,
    schema::*,
    Index, IndexReader, IndexWriter, ReloadPolicy,
};
use std::path::Path;

use crate::models::{
    Cheatsheet, Command, CommandSearchResult,
};

#[derive(Clone)]
pub struct SearchService {
    pool: Arc<SqlitePool>,
    index: Arc<Index>,
    reader: IndexReader,
}

impl SearchService {
    pub fn new(pool: SqlitePool, index_path: &Path) -> Result<Self> {
        let pool = Arc::new(pool);

        // Create or open the search index
        let directory = MmapDirectory::open(index_path)?;
        let index = if Index::exists(&directory)? {
            Index::open(directory)?
        } else {
            // Create new index with schema
            let schema = Self::build_schema();
            Index::create(directory, schema)?
        };

        let reader = index
            .reader_builder()
            .reload_policy(ReloadPolicy::OnCommit)
            .try_into()?;

        let service = Self {
            pool,
            index: Arc::new(index),
            reader,
        };

        // Build initial index
        tokio::spawn(async move {
            let _ = service.rebuild_index().await;
        });

        Ok(service)
    }

    fn build_schema() -> Schema {
        let mut schema_builder = Schema::builder();

        // Fields for commands
        schema_builder.add_text_field("command_id", STRING | STORED);
        schema_builder.add_text_field("command_name", TEXT | STORED);
        schema_builder.add_text_field("command_description", TEXT | STORED);
        schema_builder.add_text_field("command_text", TEXT | STORED);
        schema_builder.add_text_field("command_tags", TEXT);
        schema_builder.add_text_field("command_context", TEXT);

        // Fields for cheatsheets
        schema_builder.add_text_field("cheatsheet_id", STRING | STORED);
        schema_builder.add_text_field("cheatsheet_name", TEXT | STORED);
        schema_builder.add_text_field("cheatsheet_description", TEXT | STORED);
        schema_builder.add_text_field("cheatsheet_category", TEXT);
        schema_builder.add_text_field("cheatsheet_application", TEXT);

        schema_builder.build()
    }

    // Rebuild the entire search index
    pub async fn rebuild_index(&self) -> Result<()> {
        let schema = self.index.schema();
        let mut index_writer: IndexWriter = self.index.writer(50_000_000)?;

        // Clear existing index
        index_writer.delete_all_documents()?;

        // Index all commands
        let commands = sqlx::query!(
            r#"
            SELECT c.*, cs.name as cheatsheet_name
            FROM commands c
            JOIN cheatsheets cs ON c.cheatsheet_id = cs.id
            "#
        )
        .fetch_all(&*self.pool)
        .await?;

        for cmd in commands {
            let mut doc = Document::new();
            doc.add_text(schema.get_field("command_id").unwrap(), &cmd.id.to_string());
            doc.add_text(schema.get_field("command_name").unwrap(), &cmd.name);
            doc.add_text(schema.get_field("command_description").unwrap(), &cmd.description);
            doc.add_text(schema.get_field("command_text").unwrap(), &cmd.command);

            if let Some(tags) = cmd.tags {
                if let Ok(tags_vec) = serde_json::from_value::<Vec<String>>(tags) {
                    doc.add_text(schema.get_field("command_tags").unwrap(), &tags_vec.join(" "));
                }
            }

            if let Some(context) = cmd.context {
                if let Ok(context_vec) = serde_json::from_value::<Vec<String>>(context) {
                    doc.add_text(schema.get_field("command_context").unwrap(), &context_vec.join(" "));
                }
            }

            doc.add_text(schema.get_field("cheatsheet_name").unwrap(), &cmd.cheatsheet_name);

            index_writer.add_document(doc)?;
        }

        // Index all cheatsheets
        let cheatsheets = sqlx::query!(
            "SELECT * FROM cheatsheets WHERE is_public = true"
        )
        .fetch_all(&*self.pool)
        .await?;

        for cs in cheatsheets {
            let mut doc = Document::new();
            doc.add_text(schema.get_field("cheatsheet_id").unwrap(), &cs.id.to_string());
            doc.add_text(schema.get_field("cheatsheet_name").unwrap(), &cs.name);
            doc.add_text(schema.get_field("cheatsheet_description").unwrap(), &cs.description);
            doc.add_text(schema.get_field("cheatsheet_category").unwrap(), &cs.category);

            if let Some(app) = cs.application {
                doc.add_text(schema.get_field("cheatsheet_application").unwrap(), &app);
            }

            index_writer.add_document(doc)?;
        }

        index_writer.commit()?;
        Ok(())
    }

    // Search for commands and cheatsheets
    pub async fn search(
        &self,
        query: &str,
        context: Option<String>,
        filters: Option<SearchFilters>,
        limit: usize,
    ) -> Result<SearchResults> {
        if query.trim().is_empty() {
            return Err(anyhow::anyhow!("Search query cannot be empty"));
        }

        let start_time = std::time::Instant::now();
        let schema = self.index.schema();
        let searcher = self.reader.searcher();

        // Build query for commands
        let command_fields = vec![
            schema.get_field("command_name").unwrap(),
            schema.get_field("command_description").unwrap(),
            schema.get_field("command_text").unwrap(),
            schema.get_field("command_tags").unwrap(),
        ];

        let mut query_parser = QueryParser::for_index(&self.index, command_fields);
        query_parser.set_field_boost(schema.get_field("command_name").unwrap(), 2.0);

        // Add context boost if provided
        let mut search_query = query.to_string();
        if let Some(ctx) = &context {
            search_query.push_str(&format!(" {}", ctx));
            query_parser.set_field_boost(schema.get_field("command_context").unwrap(), 1.5);
        }

        let parsed_query = query_parser.parse_query(&search_query)?;
        let top_commands = searcher.search(&parsed_query, &TopDocs::with_limit(limit))?;

        let mut command_results = Vec::new();
        for (score, doc_address) in top_commands {
            let doc = searcher.doc(doc_address)?;

            if let Some(id_field) = doc.get_first(schema.get_field("command_id").unwrap()) {
                if let Some(id_str) = id_field.as_text() {
                    if let Ok(id) = Uuid::parse_str(id_str) {
                        // Fetch full command from database
                        if let Ok(Some(cmd)) = self.get_command(id).await {
                            let cheatsheet_name = doc
                                .get_first(schema.get_field("cheatsheet_name").unwrap())
                                .and_then(|f| f.as_text())
                                .unwrap_or("")
                                .to_string();

                            command_results.push(CommandSearchResult::new(
                                cmd,
                                score,
                                cheatsheet_name,
                            ));
                        }
                    }
                }
            }
        }

        // Search for cheatsheets
        let cheatsheet_fields = vec![
            schema.get_field("cheatsheet_name").unwrap(),
            schema.get_field("cheatsheet_description").unwrap(),
        ];

        let cs_query_parser = QueryParser::for_index(&self.index, cheatsheet_fields);
        let cs_parsed_query = cs_query_parser.parse_query(query)?;
        let top_cheatsheets = searcher.search(&cs_parsed_query, &TopDocs::with_limit(limit))?;

        let mut cheatsheet_results = Vec::new();
        for (score, doc_address) in top_cheatsheets {
            let doc = searcher.doc(doc_address)?;

            if let Some(id_field) = doc.get_first(schema.get_field("cheatsheet_id").unwrap()) {
                if let Some(id_str) = id_field.as_text() {
                    if let Ok(id) = Uuid::parse_str(id_str) {
                        if let Ok(Some(cs)) = self.get_cheatsheet(id).await {
                            cheatsheet_results.push((cs, score));
                        }
                    }
                }
            }
        }

        // Apply filters if provided
        if let Some(filters) = filters {
            if !filters.categories.is_empty() {
                cheatsheet_results.retain(|(cs, _)| filters.categories.contains(&cs.category));
            }
            if !filters.applications.is_empty() {
                cheatsheet_results.retain(|(cs, _)| {
                    cs.application
                        .as_ref()
                        .map(|app| filters.applications.contains(app))
                        .unwrap_or(false)
                });
            }
        }

        let query_time = start_time.elapsed().as_millis() as f64;

        Ok(SearchResults {
            commands: command_results,
            cheatsheets: cheatsheet_results,
            total_results: command_results.len() + cheatsheet_results.len(),
            query_time,
        })
    }

    // Helper to get command from database
    async fn get_command(&self, id: Uuid) -> Result<Option<Command>> {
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

    // Helper to get cheatsheet from database
    async fn get_cheatsheet(&self, id: Uuid) -> Result<Option<Cheatsheet>> {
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
        .fetch_optional(&*self.pool)
        .await?;

        Ok(cheatsheet)
    }

    // Fuzzy search with typo tolerance
    pub async fn fuzzy_search(&self, query: &str, max_distance: u8) -> Result<SearchResults> {
        // Build fuzzy query
        let fuzzy_query = format!("{}~{}", query, max_distance);
        self.search(&fuzzy_query, None, None, 20).await
    }

    // Get search suggestions (autocomplete)
    pub async fn get_suggestions(&self, prefix: &str, limit: usize) -> Result<Vec<String>> {
        let suggestions = sqlx::query!(
            r#"
            SELECT DISTINCT name
            FROM (
                SELECT name FROM commands WHERE LOWER(name) LIKE LOWER(? || '%')
                UNION
                SELECT name FROM cheatsheets WHERE LOWER(name) LIKE LOWER(? || '%')
            )
            LIMIT ?
            "#,
            prefix,
            prefix,
            limit as i32
        )
        .fetch_all(&*self.pool)
        .await?;

        Ok(suggestions.into_iter().map(|r| r.name).collect())
    }
}

#[derive(Debug)]
pub struct SearchFilters {
    pub categories: Vec<String>,
    pub applications: Vec<String>,
}

#[derive(Debug)]
pub struct SearchResults {
    pub commands: Vec<CommandSearchResult>,
    pub cheatsheets: Vec<(Cheatsheet, f32)>,
    pub total_results: usize,
    pub query_time: f64,
}