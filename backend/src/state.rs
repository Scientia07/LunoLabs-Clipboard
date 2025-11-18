use sqlx::SqlitePool;
use std::sync::Arc;

use crate::services::{
    CheatsheetService,
    CommandService,
    SearchService,
    ClipboardService,
    ApplicationDetectionService,
    PreferencesService,
    UsageTrackingService,
    GitHubService,
    LLMService,
    ContextMenuService,
};

pub struct AppState {
    pub pool: SqlitePool,
    pub cheatsheet_service: CheatsheetService,
    pub command_service: CommandService,
    pub search_service: SearchService,
    pub clipboard_service: Arc<ClipboardService>,
    pub app_detection_service: ApplicationDetectionService,
    pub preferences_service: PreferencesService,
    pub usage_service: UsageTrackingService,
    pub github_service: GitHubService,
    pub llm_service: LLMService,
    pub context_menu_service: ContextMenuService,
}

impl AppState {
    pub async fn new(pool: SqlitePool) -> anyhow::Result<Self> {
        let clipboard_service = Arc::new(ClipboardService::new()?);
        let search_service = SearchService::new(pool.clone()).await?;

        Ok(Self {
            pool: pool.clone(),
            cheatsheet_service: CheatsheetService::new(pool.clone()),
            command_service: CommandService::new(pool.clone(), clipboard_service.clone()),
            search_service,
            clipboard_service,
            app_detection_service: ApplicationDetectionService::new(),
            preferences_service: PreferencesService::new(pool.clone()),
            usage_service: UsageTrackingService::new(pool.clone()),
            github_service: GitHubService::new(None), // TODO: Get token from config
            llm_service: LLMService::new(None), // TODO: Get API key from config
            context_menu_service: ContextMenuService::new(),
        })
    }
}