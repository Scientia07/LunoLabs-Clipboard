use anyhow::Result;
use chrono::{DateTime, Utc, Duration};
use sqlx::SqlitePool;
use std::sync::Arc;
use uuid::Uuid;

use crate::models::{
    UsageHistory, CreateUsageHistory, UsageStats, UsageBySource,
    CommandUsage, CheatsheetUsage, HourlyUsage,
};

#[derive(Clone)]
pub struct UsageTrackingService {
    pool: Arc<SqlitePool>,
}

impl UsageTrackingService {
    pub fn new(pool: SqlitePool) -> Self {
        Self {
            pool: Arc::new(pool),
        }
    }

    pub async fn track_usage(
        &self,
        user_id: String,
        cheatsheet_id: Uuid,
        create: CreateUsageHistory,
    ) -> Result<()> {
        let history = UsageHistory::new(
            user_id,
            create.command_id,
            cheatsheet_id,
            create,
        );

        sqlx::query!(
            r#"
            INSERT INTO usage_history (
                id, user_id, command_id, cheatsheet_id,
                application_context, search_query, timestamp, source
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#,
            history.id,
            history.user_id,
            history.command_id,
            history.cheatsheet_id,
            history.application_context,
            history.search_query,
            history.timestamp,
            history.source as i32
        )
        .execute(&*self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_usage_stats(
        &self,
        user_id: &str,
        period: &str,
    ) -> Result<UsageStats> {
        let duration = match period {
            "day" => Duration::days(1),
            "week" => Duration::weeks(1),
            "month" => Duration::days(30),
            _ => Duration::weeks(1),
        };

        let since = Utc::now() - duration;

        // Total usage count
        let total: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM usage_history WHERE user_id = ? AND timestamp > ?"
        )
        .bind(user_id)
        .bind(since)
        .fetch_one(&*self.pool)
        .await?;

        // Top commands
        let top_commands = sqlx::query!(
            r#"
            SELECT c.id, c.name, COUNT(*) as count
            FROM usage_history h
            JOIN commands c ON h.command_id = c.id
            WHERE h.user_id = ? AND h.timestamp > ?
            GROUP BY c.id, c.name
            ORDER BY count DESC
            LIMIT 10
            "#,
            user_id,
            since
        )
        .fetch_all(&*self.pool)
        .await?;

        let command_usage: Vec<CommandUsage> = top_commands
            .into_iter()
            .map(|r| CommandUsage {
                command_id: r.id,
                name: r.name,
                count: r.count,
            })
            .collect();

        // Top cheatsheets
        let top_cheatsheets = sqlx::query!(
            r#"
            SELECT cs.id, cs.name, COUNT(*) as count
            FROM usage_history h
            JOIN cheatsheets cs ON h.cheatsheet_id = cs.id
            WHERE h.user_id = ? AND h.timestamp > ?
            GROUP BY cs.id, cs.name
            ORDER BY count DESC
            LIMIT 10
            "#,
            user_id,
            since
        )
        .fetch_all(&*self.pool)
        .await?;

        let cheatsheet_usage: Vec<CheatsheetUsage> = top_cheatsheets
            .into_iter()
            .map(|r| CheatsheetUsage {
                cheatsheet_id: r.id,
                name: r.name,
                count: r.count,
            })
            .collect();

        // Usage by source
        let by_source = sqlx::query!(
            r#"
            SELECT source, COUNT(*) as count
            FROM usage_history
            WHERE user_id = ? AND timestamp > ?
            GROUP BY source
            "#,
            user_id,
            since
        )
        .fetch_all(&*self.pool)
        .await?;

        let mut usage_by_source = UsageBySource::default();
        for row in by_source {
            let count = row.count;
            match row.source {
                0 => usage_by_source.context_menu = count,
                1 => usage_by_source.sidebar = count,
                2 => usage_by_source.search = count,
                3 => usage_by_source.keyboard = count,
                4 => usage_by_source.favorite = count,
                _ => {}
            }
        }

        // Usage by hour
        let hourly = sqlx::query!(
            r#"
            SELECT strftime('%H', timestamp) as hour, COUNT(*) as count
            FROM usage_history
            WHERE user_id = ? AND timestamp > ?
            GROUP BY hour
            ORDER BY hour
            "#,
            user_id,
            since
        )
        .fetch_all(&*self.pool)
        .await?;

        let usage_by_hour: Vec<HourlyUsage> = hourly
            .into_iter()
            .map(|r| HourlyUsage {
                hour: r.hour.parse().unwrap_or(0),
                count: r.count,
            })
            .collect();

        Ok(UsageStats {
            period: period.to_string(),
            total_usage: total.0,
            top_commands: command_usage,
            top_cheatsheets: cheatsheet_usage,
            usage_by_source,
            usage_by_hour,
        })
    }

    pub async fn get_context_suggestions(
        &self,
        user_id: &str,
        application: &str,
    ) -> Result<Vec<Uuid>> {
        let suggestions = sqlx::query!(
            r#"
            SELECT command_id, COUNT(*) as count
            FROM usage_history
            WHERE user_id = ? AND application_context = ?
            GROUP BY command_id
            ORDER BY count DESC
            LIMIT 10
            "#,
            user_id,
            application
        )
        .fetch_all(&*self.pool)
        .await?;

        Ok(suggestions.into_iter().map(|r| r.command_id).collect())
    }

    pub async fn cleanup_old_history(&self, days: i64) -> Result<u64> {
        let cutoff = Utc::now() - Duration::days(days);

        let result = sqlx::query!(
            "DELETE FROM usage_history WHERE timestamp < ?",
            cutoff
        )
        .execute(&*self.pool)
        .await?;

        Ok(result.rows_affected())
    }
}