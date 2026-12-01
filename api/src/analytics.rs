use leptos::*;
use serde::{Deserialize, Serialize};
#[cfg(feature = "ssr")]
use crate::auth::verify_admin;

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
        let _ = slug;
        unreachable!()
    }
}

#[server(GetAnalytics, "/api")]
pub async fn get_analytics() -> Result<Vec<UiPageView>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let conn = expect_context::<database::DatabaseConnection>();
        let analytics_service = analytics::AnalyticsService::new(conn);
        let per_page = analytics_service
            .get_all_page_views()
            .await
            .unwrap_or_default();
        let total: i64 = per_page.iter().map(|v| v.view_count).sum();

        let mut ui_views = Vec::with_capacity(per_page.len() + 1);
        ui_views.push(UiPageView {
            slug: "total_views".to_string(),
            view_count: total,
        });
        for v in per_page {
            ui_views.push(UiPageView {
                slug: v.slug,
                view_count: v.view_count,
            });
        }

        Ok(ui_views)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}
