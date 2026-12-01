use leptos::*;
use serde::{Deserialize, Serialize};
#[cfg(feature = "ssr")]
use crate::auth::verify_admin;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UiSearchResult {
    pub title: String,
    pub slug: String,
    pub doc_type: String,
    pub snippet: String,
}

#[server(SearchContent, "/api")]
pub async fn search_content(query: String) -> Result<Vec<UiSearchResult>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let search_service = expect_context::<search::SearchService>();
        let results = search_service.search(&query).unwrap_or_default();

        let ui_results = results
            .into_iter()
            .map(|r| UiSearchResult {
                title: r.title,
                slug: r.slug,
                doc_type: r.doc_type,
                snippet: r.snippet,
            })
            .collect();

        Ok(ui_results)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(RebuildSearchIndex, "/api")]
pub async fn rebuild_search_index() -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let search_service = expect_context::<search::SearchService>();
        let conn = expect_context::<database::DatabaseConnection>();
        search_service
            .index_articles(conn.clone())
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let audit_repo = database::repositories::AuditRepository::new(conn);
        let _ = audit_repo
            .record_event("rebuild_search_index", "tantivy", "success")
            .await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}
