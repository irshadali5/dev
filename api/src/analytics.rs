use leptos::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UiPageView {
    pub slug: String,
    pub view_count: i64,
}

#[server(RecordView, "/api")]
pub async fn record_view(slug: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let conn = expect_context::<database::DatabaseConnection>();
        let analytics = analytics::AnalyticsService::new(conn);
        let _ = analytics.record_view(&slug).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetAnalytics, "/api")]
pub async fn get_analytics() -> Result<Vec<UiPageView>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let conn = expect_context::<database::DatabaseConnection>();
        let analytics_service = analytics::AnalyticsService::new(conn);
        let total = analytics_service.get_total_views().await.unwrap_or(0);
        
        let ui_views = vec![UiPageView {
            slug: "total_views".to_string(),
            view_count: total as i64,
        }];
        
        Ok(ui_views)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

