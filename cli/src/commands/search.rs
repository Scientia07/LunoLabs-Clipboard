use anyhow::Result;
use crate::api::ApiClient;
use crate::display;

pub async fn execute(
    api: &ApiClient,
    query: &str,
    category: Option<String>,
    application: Option<String>,
    format: Option<String>,
) -> Result<()> {
    let response = api.search(query, category, application).await?;

    display::display_search_results(&response.results, format);

    if response.results.is_empty() {
        display::warning(&format!("No results found for '{}'", query));
    } else {
        display::info(&format!("Found {} results", response.total));
    }

    Ok(())
}