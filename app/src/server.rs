use axum::{
    body::Body,
    extract::State,
    http::{Request, Response, StatusCode, Uri},
    response::{IntoResponse, Response as AxumResponse},
};
use leptos::{LeptosOptions, view};
use tower::ServiceExt;
use tower_http::services::ServeDir;
use axum::extract::Extension;
use database::DatabaseConnection;
use serde::{Deserialize, Serialize};

pub async fn file_and_error_handler(
    uri: Uri,
    State(options): State<LeptosOptions>,
    Extension(conn): Extension<DatabaseConnection>,
    req: Request<Body>,
) -> AxumResponse {
    let root = options.site_root.clone();
    
    let res = get_static_file(uri.clone(), &root).await.unwrap();

    if res.status() == StatusCode::OK {
        res.into_response()
    } else {
        let handler = leptos_axum::render_app_to_stream_with_context(
            options.to_owned(),
            move || {
                leptos::provide_context(conn.clone());
            },
            move || view! { <ui::App/> },
        );
        handler(req).await.into_response()
    }
}

async fn get_static_file(
    uri: Uri,
    root: &str,
) -> Result<Response<Body>, (StatusCode, String)> {
    let req = Request::builder()
        .uri(uri.clone())
        .body(Body::empty())
        .unwrap();
    match ServeDir::new(root).oneshot(req).await {
        Ok(res) => Ok(res.into_response()),
        Err(err) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Something went wrong: {err}"),
        )),
    }
}

#[derive(Deserialize)]
pub struct FeedParams {
    pub tag: Option<String>,
}

pub async fn rss_handler(
    Extension(conn): Extension<DatabaseConnection>,
    axum::extract::Query(params): axum::extract::Query<FeedParams>,
) -> impl axum::response::IntoResponse {
    use rss::{ChannelBuilder, ItemBuilder, GuidBuilder};
    use articles::service::ArticleService;
    
    let cfg = config::SiteConfig::load();
    let base_url = cfg.site_url.trim_end_matches('/');
    let service = ArticleService::new(conn);
    let mut articles = service.get_all_articles().await.unwrap_or_default();
    if let Some(ref tag) = params.tag {
        let t_lower = tag.to_lowercase();
        articles.retain(|a| a.tags.iter().any(|t| t.to_lowercase() == t_lower));
    }
    
    let mut items = Vec::new();
    for article in articles {
        let url = format!("{}/articles/{}", base_url, article.slug);
        let pub_date = article.created_at.to_rfc2822();
        
        let guid = GuidBuilder::default()
            .value(url.clone())
            .permalink(true)
            .build();

        let item = ItemBuilder::default()
            .title(Some(article.title))
            .link(Some(url))
            .description(article.description)
            .pub_date(Some(pub_date))
            .guid(Some(guid))
            .build();
            
        items.push(item);
    }
    
    let channel = ChannelBuilder::default()
        .title(cfg.title)
        .link(base_url.to_string())
        .description(cfg.tagline)
        .language(Some("en-us".to_string()))
        .items(items)
        .build();
    
    axum::response::Response::builder()
        .header("Content-Type", "application/rss+xml; charset=utf-8")
        .header("Cache-Control", "public, max-age=1800")
        .body(channel.to_string())
        .unwrap()
}

pub async fn atom_handler(
    Extension(conn): Extension<DatabaseConnection>,
    axum::extract::Query(params): axum::extract::Query<FeedParams>,
) -> impl axum::response::IntoResponse {
    use articles::service::ArticleService;
    
    let cfg = config::SiteConfig::load();
    let base_url = cfg.site_url.trim_end_matches('/');
    let service = ArticleService::new(conn);
    let mut articles = service.get_all_articles().await.unwrap_or_default();
    if let Some(ref tag) = params.tag {
        let t_lower = tag.to_lowercase();
        articles.retain(|a| a.tags.iter().any(|t| t.to_lowercase() == t_lower));
    }
    let updated = chrono::Utc::now().to_rfc3339();
    let author_escaped = cfg.author.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let title_cfg_escaped = cfg.title.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    
    let mut entries = String::new();
    for a in articles {
        let url = format!("{}/articles/{}", base_url, a.slug);
        let title_escaped = a.title.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        let desc_escaped = a.description.unwrap_or_default().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        let item_updated = a.updated_at.to_rfc3339();
        
        entries.push_str(&format!(
            r#"  <entry>
    <title>{}</title>
    <link href="{}" />
    <id>{}</id>
    <updated>{}</updated>
    <summary>{}</summary>
    <author><name>{}</name></author>
  </entry>
"#,
            title_escaped, url, url, item_updated, desc_escaped, author_escaped
        ));
    }
    
    let atom = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>{}</title>
  <link href="{}/atom.xml" rel="self" />
  <link href="{}/" />
  <id>{}/</id>
  <updated>{}</updated>
  <author><name>{}</name></author>
{}</feed>"#,
        title_cfg_escaped, base_url, base_url, base_url, updated, author_escaped, entries
    );
    
    axum::response::Response::builder()
        .header("Content-Type", "application/atom+xml; charset=utf-8")
        .header("Cache-Control", "public, max-age=1800")
        .body(atom)
        .unwrap()
}

#[derive(Serialize)]
struct JsonFeedItem {
    id: String,
    url: String,
    title: String,
    summary: Option<String>,
    date_published: String,
    date_modified: String,
}

#[derive(Serialize)]
struct JsonFeed {
    version: String,
    title: String,
    home_page_url: String,
    feed_url: String,
    description: String,
    items: Vec<JsonFeedItem>,
}

pub async fn feed_json_handler(Extension(conn): Extension<DatabaseConnection>) -> impl axum::response::IntoResponse {
    use articles::service::ArticleService;
    
    let cfg = config::SiteConfig::load();
    let base_url = cfg.site_url.trim_end_matches('/');
    let service = ArticleService::new(conn);
    let articles = service.get_all_articles().await.unwrap_or_default();
    
    let items = articles.into_iter().map(|a| {
        let url = format!("{}/articles/{}", base_url, a.slug);
        JsonFeedItem {
            id: url.clone(),
            url,
            title: a.title,
            summary: a.description,
            date_published: a.created_at.to_rfc3339(),
            date_modified: a.updated_at.to_rfc3339(),
        }
    }).collect();
    
    let feed = JsonFeed {
        version: "https://jsonfeed.org/version/1.1".to_string(),
        title: cfg.title,
        home_page_url: base_url.to_string(),
        feed_url: format!("{}/feed.json", base_url),
        description: cfg.tagline,
        items,
    };
    
    let json_body = serde_json::to_string_pretty(&feed).unwrap_or_default();
    
    axum::response::Response::builder()
        .header("Content-Type", "application/feed+json; charset=utf-8")
        .header("Cache-Control", "public, max-age=1800")
        .body(json_body)
        .unwrap()
}

pub async fn sitemap_handler(Extension(conn): Extension<DatabaseConnection>) -> impl axum::response::IntoResponse {
    use articles::service::ArticleService;
    use portfolio::service::PortfolioService;
    use database::repositories::BookRepository;
    
    let cfg = config::SiteConfig::load();
    let base_url = cfg.site_url.trim_end_matches('/');
    let art_service = ArticleService::new(conn.clone());
    let proj_service = PortfolioService::new(conn.clone());
    let book_repo = BookRepository::new(conn);
    
    let articles = art_service.get_all_articles().await.unwrap_or_default();
    let projects = proj_service.get_all_projects().await.unwrap_or_default();
    let books = book_repo.get_all_books().await.unwrap_or_default();
    
    let mut urls = String::new();
    
    // Static core pages
    let static_pages = [
        ("/", "1.0", "daily"),
        ("/about", "0.8", "monthly"),
        ("/resume", "0.8", "monthly"),
        ("/experience", "0.9", "monthly"),
        ("/projects", "0.9", "weekly"),
        ("/articles", "0.9", "daily"),
        ("/books", "0.9", "weekly"),
        ("/contact", "0.7", "monthly"),
        ("/tools", "0.8", "monthly"),
    ];
    
    for (path, priority, freq) in static_pages {
        urls.push_str(&format!(
            "  <url>\n    <loc>{}{}</loc>\n    <changefreq>{}</changefreq>\n    <priority>{}</priority>\n  </url>\n",
            base_url, path, freq, priority
        ));
    }
    
    for a in articles {
        urls.push_str(&format!(
            "  <url>\n    <loc>{}/articles/{}</loc>\n    <lastmod>{}</lastmod>\n    <changefreq>weekly</changefreq>\n    <priority>0.8</priority>\n  </url>\n",
            base_url,
            a.slug,
            a.updated_at.format("%Y-%m-%d")
        ));
    }
    
    for p in projects {
        urls.push_str(&format!(
            "  <url>\n    <loc>{}/projects/{}</loc>\n    <lastmod>{}</lastmod>\n    <changefreq>monthly</changefreq>\n    <priority>0.8</priority>\n  </url>\n",
            base_url,
            p.slug,
            p.updated_at.format("%Y-%m-%d")
        ));
    }
    
    for b in books {
        urls.push_str(&format!(
            "  <url>\n    <loc>{}/books/{}</loc>\n    <lastmod>{}</lastmod>\n    <changefreq>weekly</changefreq>\n    <priority>0.8</priority>\n  </url>\n",
            base_url,
            b.slug,
            b.updated_at.format("%Y-%m-%d")
        ));
    }
    
    if let Ok(entries) = std::fs::read_dir("content/books") {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let book_slug = path.file_name().and_then(|s| s.to_str()).unwrap_or_default();
                let ron_path = path.join("book.ron");
                if ron_path.exists() {
                    if let Ok(ron_content) = std::fs::read_to_string(&ron_path) {
                        if let Ok(meta) = ron::from_str::<domain::models::BookMeta>(&ron_content) {
                            for chapter in meta.chapters {
                                urls.push_str(&format!(
                                    "  <url>\n    <loc>{}/books/{}/{}</loc>\n    <changefreq>monthly</changefreq>\n    <priority>0.7</priority>\n  </url>\n",
                                    base_url, book_slug, chapter
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    
    let sitemap = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
{}</urlset>"#,
        urls
    );

    axum::response::Response::builder()
        .header("Content-Type", "application/xml; charset=utf-8")
        .header("Cache-Control", "public, max-age=1800")
        .body(sitemap)
        .unwrap()
}

pub async fn robots_handler() -> impl axum::response::IntoResponse {
    let cfg = config::SiteConfig::load();
    let base_url = cfg.site_url.trim_end_matches('/');
    let robots = format!(
        "User-agent: *\nAllow: /\nDisallow: /admin\nDisallow: /login\n\nSitemap: {}/sitemap.xml\n",
        base_url
    );

    axum::response::Response::builder()
        .header("Content-Type", "text/plain; charset=utf-8")
        .header("Cache-Control", "public, max-age=3600")
        .body(robots)
        .unwrap()
}

#[derive(Deserialize)]
pub struct OgParams {
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub tag: Option<String>,
}

pub async fn og_image_handler(
    axum::extract::Query(params): axum::extract::Query<OgParams>,
) -> impl axum::response::IntoResponse {
    let cfg = config::SiteConfig::load();
    let title = params.title.unwrap_or_else(|| cfg.author.clone());
    let subtitle = params.subtitle.unwrap_or_else(|| cfg.role.clone());
    let tag = params.tag.unwrap_or_else(|| "Rust & Systems".to_string());
    let host_label = cfg.site_url.trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/');

    let title_escaped = title.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let subtitle_escaped = subtitle.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let tag_escaped = tag.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let author_escaped = cfg.author.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let host_escaped = host_label.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");

    let svg = format!(
        r##"<svg width="1200" height="630" viewBox="0 0 1200 630" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <linearGradient id="bg" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="#0f172a" />
      <stop offset="50%" stop-color="#1e293b" />
      <stop offset="100%" stop-color="#090d16" />
    </linearGradient>
  </defs>
  
  <rect width="1200" height="630" fill="url(#bg)" />
  <rect x="40" y="40" width="1120" height="550" rx="24" fill="none" stroke="#334155" stroke-width="2" />
  
  <text x="90" y="120" font-family="system-ui, -apple-system, BlinkMacSystemFont, Roboto, sans-serif" font-size="32" font-weight="bold" fill="#60a5fa">&lt;{} /&gt;</text>
  <rect x="900" y="88" width="210" height="42" rx="21" fill="#1e293b" stroke="#475569" stroke-width="1.5" />
  <text x="1005" y="115" font-family="system-ui, -apple-system, BlinkMacSystemFont, Roboto, sans-serif" font-size="15" font-weight="600" fill="#94a3b8" text-anchor="middle">{}</text>
  
  <text x="90" y="290" font-family="system-ui, -apple-system, BlinkMacSystemFont, Roboto, sans-serif" font-size="56" font-weight="800" fill="#f8fafc">
    {}
  </text>
  
  <text x="90" y="380" font-family="system-ui, -apple-system, BlinkMacSystemFont, Roboto, sans-serif" font-size="26" font-weight="400" fill="#94a3b8">
    {}
  </text>
  
  <line x1="90" y1="470" x2="1110" y2="470" stroke="#334155" stroke-width="1.5" />
  <text x="90" y="525" font-family="system-ui, -apple-system, BlinkMacSystemFont, Roboto, sans-serif" font-size="22" font-weight="600" fill="#64748b">{}</text>
  <text x="1110" y="525" font-family="system-ui, -apple-system, BlinkMacSystemFont, Roboto, sans-serif" font-size="22" font-weight="500" fill="#64748b" text-anchor="end">{}</text>
</svg>"##,
        cfg.short_name, tag_escaped, title_escaped, subtitle_escaped, host_escaped, author_escaped
    );

    axum::response::Response::builder()
        .header("Content-Type", "image/svg+xml; charset=utf-8")
        .header("Cache-Control", "public, max-age=86400")
        .body(svg)
        .unwrap()
}

pub async fn manifest_handler() -> impl axum::response::IntoResponse {
    let cfg = config::SiteConfig::load();
    let manifest = serde_json::json!({
        "name": cfg.title,
        "short_name": cfg.short_name,
        "description": cfg.tagline,
        "start_url": "/",
        "display": "standalone",
        "background_color": "#0f172a",
        "theme_color": "#0f172a",
        "icons": [
            {
                "src": format!("/api/og?title={}&subtitle=Dev", cfg.short_name),
                "sizes": "192x192 512x512",
                "type": "image/svg+xml"
            }
        ]
    });

    axum::response::Response::builder()
        .header("Content-Type", "application/manifest+json; charset=utf-8")
        .header("Cache-Control", "public, max-age=86400")
        .body(serde_json::to_string_pretty(&manifest).unwrap_or_default())
        .unwrap()
}

static START_TIME: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

pub fn init_start_time() {
    START_TIME.get_or_init(std::time::Instant::now);
}

pub fn get_uptime_secs() -> u64 {
    START_TIME.get().map(|t| t.elapsed().as_secs()).unwrap_or(0)
}

#[derive(Deserialize)]
pub struct UnsubscribeParams {
    pub email: Option<String>,
}

pub async fn unsubscribe_handler(
    Extension(conn): Extension<DatabaseConnection>,
    axum::extract::Query(params): axum::extract::Query<UnsubscribeParams>,
) -> impl axum::response::IntoResponse {
    use database::repositories::NewsletterRepository;

    let Some(email) = params.email.filter(|e| e.contains('@')) else {
        return (
            axum::http::StatusCode::BAD_REQUEST,
            [("Content-Type", "text/html; charset=utf-8")],
            "<h1>Invalid unsubscribe link</h1><p>Missing valid email parameter.</p>".to_string(),
        );
    };

    let repo = NewsletterRepository::new(conn);
    match repo.unsubscribe(&email).await {
        Ok(_) => (
            axum::http::StatusCode::OK,
            [("Content-Type", "text/html; charset=utf-8")],
            format!("<h1>Unsubscribed</h1><p>{} has been unsubscribed from future updates.</p>", email.replace('<', "&lt;").replace('>', "&gt;")),
        ),
        Err(_) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            [("Content-Type", "text/html; charset=utf-8")],
            "<h1>Error</h1><p>Unable to process unsubscribe request.</p>".to_string(),
        ),
    }
}

pub async fn health_check_handler(
    axum::extract::State(conn): axum::extract::State<database::DatabaseConnection>,
) -> impl axum::response::IntoResponse {
    let db_ok = conn.inner().execute("SELECT 1", ()).is_ok();
    let uptime = get_uptime_secs();
    let search_index_exists = std::path::Path::new("content/.search_index").exists();

    let status = if db_ok { "ok" } else { "degraded" };

    let body = serde_json::json!({
        "status": status,
        "uptime_seconds": uptime,
        "database": {
            "engine": "stoolap",
            "status": if db_ok { "connected" } else { "disconnected" },
            "mvcc": true,
            "pure_rust": true
        },
        "search_index": {
            "persistent": search_index_exists,
            "path": "content/.search_index"
        },
        "version": env!("CARGO_PKG_VERSION")
    });

    let status_code = if db_ok {
        axum::http::StatusCode::OK
    } else {
        axum::http::StatusCode::SERVICE_UNAVAILABLE
    };

    (
        status_code,
        [("Content-Type", "application/json; charset=utf-8")],
        body.to_string(),
    )
}

static HTTP_REQUESTS_TOTAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static HTTP_REQUESTS_5XX_TOTAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static HTTP_DURATION_MICROS_SUM: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub async fn http_metrics_middleware(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    use std::sync::atomic::Ordering;
    let start = std::time::Instant::now();
    let req_id = req
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            let seq = HTTP_REQUESTS_TOTAL.load(Ordering::Relaxed) + 1;
            format!("req-{}-{}", get_uptime_secs(), seq)
        });

    let mut resp = next.run(req).await;
    let elapsed_us = start.elapsed().as_micros() as u64;

    HTTP_REQUESTS_TOTAL.fetch_add(1, Ordering::Relaxed);
    HTTP_DURATION_MICROS_SUM.fetch_add(elapsed_us, Ordering::Relaxed);
    if resp.status().is_server_error() {
        HTTP_REQUESTS_5XX_TOTAL.fetch_add(1, Ordering::Relaxed);
    }

    if let Ok(val) = axum::http::HeaderValue::from_str(&req_id) {
        resp.headers_mut().insert("x-request-id", val);
    }
    resp
}

pub async fn metrics_handler(
    axum::extract::State(conn): axum::extract::State<database::DatabaseConnection>,
) -> impl axum::response::IntoResponse {
    use std::sync::atomic::Ordering;
    let uptime = get_uptime_secs();
    let db_status = if conn.inner().execute("SELECT 1", ()).is_ok() { 1 } else { 0 };
    let total_reqs = HTTP_REQUESTS_TOTAL.load(Ordering::Relaxed);
    let total_5xx = HTTP_REQUESTS_5XX_TOTAL.load(Ordering::Relaxed);
    let duration_us = HTTP_DURATION_MICROS_SUM.load(Ordering::Relaxed);

    let metrics = format!(
        "# HELP app_uptime_seconds Total application uptime in seconds.\n\
         # TYPE app_uptime_seconds counter\n\
         app_uptime_seconds {}\n\n\
         # HELP db_engine_status Stoolap embedded database engine status (1=up, 0=down).\n\
         # TYPE db_engine_status gauge\n\
         db_engine_status{{engine=\"stoolap\"}} {}\n\n\
         # HELP http_requests_total Total HTTP requests handled.\n\
         # TYPE http_requests_total counter\n\
         http_requests_total {}\n\n\
         # HELP http_requests_5xx_total Total HTTP 5xx responses.\n\
         # TYPE http_requests_5xx_total counter\n\
         http_requests_5xx_total {}\n\n\
         # HELP http_request_duration_micros_sum Cumulative HTTP request latency in microseconds.\n\
         # TYPE http_request_duration_micros_sum counter\n\
         http_request_duration_micros_sum {}\n",
        uptime, db_status, total_reqs, total_5xx, duration_us
    );

    (
        axum::http::StatusCode::OK,
        [("Content-Type", "text/plain; version=0.0.4; charset=utf-8")],
        metrics,
    )
}

// ==========================================
// Public REST JSON API v1 Endpoints
// ==========================================

#[derive(Deserialize)]
pub struct PaginationParams {
    pub limit: Option<usize>,
    pub offset: Option<usize>,
    pub tag: Option<String>,
}

pub async fn api_v1_articles_handler(
    Extension(conn): Extension<database::DatabaseConnection>,
    axum::extract::Query(params): axum::extract::Query<PaginationParams>,
) -> impl axum::response::IntoResponse {
    use articles::service::ArticleService;
    let service = ArticleService::new(conn);
    let mut articles = service.get_all_articles().await.unwrap_or_default();
    if let Some(ref tag) = params.tag {
        let t_lower = tag.to_lowercase();
        articles.retain(|a| a.tags.iter().any(|t| t.to_lowercase() == t_lower));
    }
    let offset = params.offset.unwrap_or(0);
    let limit = params.limit.unwrap_or(50).min(100);
    let paged = articles.into_iter().skip(offset).take(limit);
    
    let json_articles: Vec<serde_json::Value> = paged.map(|a| {
        serde_json::json!({
            "id": a.id.to_string(),
            "slug": a.slug,
            "title": a.title,
            "description": a.description,
            "published": a.published,
            "created_at": a.created_at.to_rfc3339(),
            "updated_at": a.updated_at.to_rfc3339(),
            "tags": a.tags,
            "url": format!("/articles/{}", a.slug),
        })
    }).collect();

    (
        axum::http::StatusCode::OK,
        [
            ("Content-Type", "application/json; charset=utf-8"),
            ("Access-Control-Allow-Origin", "*"),
            ("Cache-Control", "public, max-age=300"),
        ],
        serde_json::to_string(&json_articles).unwrap_or_default(),
    )
}

pub async fn api_v1_article_detail_handler(
    axum::extract::Path(slug): axum::extract::Path<String>,
    Extension(conn): Extension<database::DatabaseConnection>,
) -> impl axum::response::IntoResponse {
    use database::repositories::ArticleRepository;
    let repo = ArticleRepository::new(conn.clone());
    
    if let Ok(Some(article)) = repo.get_article_by_slug(&slug).await {
        let likes = repo.get_likes(&slug).await.unwrap_or(0);
        let reading_time = markdown::MarkdownService::estimate_reading_time(&article.body);
        let parsed_html = markdown::MarkdownService::parse_to_html(&article.body);

        let body = serde_json::json!({
            "id": article.id.to_string(),
            "slug": article.slug,
            "title": article.title,
            "description": article.description,
            "html": parsed_html,
            "raw_markdown": article.body,
            "reading_time_minutes": reading_time,
            "likes": likes,
            "tags": article.tags,
            "created_at": article.created_at.to_rfc3339(),
            "updated_at": article.updated_at.to_rfc3339(),
        });

        (
            axum::http::StatusCode::OK,
            [
                ("Content-Type", "application/json; charset=utf-8"),
                ("Access-Control-Allow-Origin", "*"),
            ],
            body.to_string(),
        )
    } else {
        (
            axum::http::StatusCode::NOT_FOUND,
            [
                ("Content-Type", "application/json; charset=utf-8"),
                ("Access-Control-Allow-Origin", "*"),
            ],
            serde_json::json!({"error": "Article not found", "slug": slug}).to_string(),
        )
    }
}

pub async fn api_v1_projects_handler(
    Extension(conn): Extension<database::DatabaseConnection>,
    axum::extract::Query(params): axum::extract::Query<PaginationParams>,
) -> impl axum::response::IntoResponse {
    use portfolio::service::PortfolioService;
    let service = PortfolioService::new(conn);
    let mut projects = service.get_all_projects().await.unwrap_or_default();
    if let Some(ref tag) = params.tag {
        let t_lower = tag.to_lowercase();
        projects.retain(|p| p.tags.iter().any(|t| t.to_lowercase() == t_lower));
    }
    let offset = params.offset.unwrap_or(0);
    let limit = params.limit.unwrap_or(50).min(100);
    let paged = projects.into_iter().skip(offset).take(limit);

    let json_projs: Vec<serde_json::Value> = paged.map(|p| {
        serde_json::json!({
            "id": p.id.to_string(),
            "slug": p.slug,
            "title": p.title,
            "description": p.description,
            "github_url": p.github_url,
            "live_url": p.live_url,
            "tags": p.tags,
            "url": format!("/projects/{}", p.slug),
        })
    }).collect();

    (
        axum::http::StatusCode::OK,
        [
            ("Content-Type", "application/json; charset=utf-8"),
            ("Access-Control-Allow-Origin", "*"),
            ("Cache-Control", "public, max-age=300"),
        ],
        serde_json::to_string(&json_projs).unwrap_or_default(),
    )
}

pub async fn api_v1_books_handler(
    Extension(conn): Extension<database::DatabaseConnection>,
) -> impl axum::response::IntoResponse {
    use database::repositories::BookRepository;
    let repo = BookRepository::new(conn);
    let books = repo.get_all_books().await.unwrap_or_default();

    let json_books: Vec<serde_json::Value> = books.into_iter().map(|b| {
        serde_json::json!({
            "id": b.id.to_string(),
            "slug": b.slug,
            "title": b.title,
            "description": b.description,
            "url": format!("/books/{}", b.slug),
        })
    }).collect();

    (
        axum::http::StatusCode::OK,
        [
            ("Content-Type", "application/json; charset=utf-8"),
            ("Access-Control-Allow-Origin", "*"),
            ("Cache-Control", "public, max-age=300"),
        ],
        serde_json::to_string(&json_books).unwrap_or_default(),
    )
}

pub async fn api_v1_skills_handler(
    Extension(conn): Extension<database::DatabaseConnection>,
) -> impl axum::response::IntoResponse {
    use database::repositories::PortfolioRepository;
    let repo = PortfolioRepository::new(conn);
    let skills = repo.get_skills().await.unwrap_or_default();

    let json_skills: Vec<serde_json::Value> = skills.into_iter().map(|s| {
        serde_json::json!({
            "id": s.id.to_string(),
            "category": s.category,
            "name": s.name,
            "order": s.order_index,
        })
    }).collect();

    (
        axum::http::StatusCode::OK,
        [
            ("Content-Type", "application/json; charset=utf-8"),
            ("Access-Control-Allow-Origin", "*"),
            ("Cache-Control", "public, max-age=300"),
        ],
        serde_json::to_string(&json_skills).unwrap_or_default(),
    )
}

pub async fn api_v1_stats_handler(
    Extension(conn): Extension<database::DatabaseConnection>,
) -> impl axum::response::IntoResponse {
    use database::repositories::{AnalyticsRepository, ArticleRepository, ProjectRepository, BookRepository, PortfolioRepository};
    
    let analytics_repo = AnalyticsRepository::new(conn.clone());
    let article_repo = ArticleRepository::new(conn.clone());
    let project_repo = ProjectRepository::new(conn.clone());
    let book_repo = BookRepository::new(conn.clone());
    let portfolio_repo = PortfolioRepository::new(conn);

    let total_views = analytics_repo.get_total_views().await.unwrap_or(0);
    let articles_count = article_repo.get_published_articles().await.map(|a| a.len()).unwrap_or(0);
    let projects_count = project_repo.get_all_projects().await.map(|p| p.len()).unwrap_or(0);
    let books_count = book_repo.get_all_books().await.map(|b| b.len()).unwrap_or(0);
    let skills_count = portfolio_repo.get_skills().await.map(|s| s.len()).unwrap_or(0);
    let uptime = get_uptime_secs();

    let stats = serde_json::json!({
        "uptime_seconds": uptime,
        "total_page_views": total_views,
        "articles_count": articles_count,
        "projects_count": projects_count,
        "books_count": books_count,
        "skills_count": skills_count,
        "engine": "stoolap",
        "container_runtime": std::env::var("CONTAINER_RUNTIME").unwrap_or_else(|_| "oci".to_string()),
        "framework": "leptos_ssr_axum",
        "pure_rust": true
    });

    (
        axum::http::StatusCode::OK,
        [
            ("Content-Type", "application/json; charset=utf-8"),
            ("Access-Control-Allow-Origin", "*"),
            ("Cache-Control", "public, max-age=300"),
        ],
        stats.to_string(),
    )
}

pub async fn api_v1_openapi_handler() -> impl axum::response::IntoResponse {
    let cfg = config::SiteConfig::load();
    let spec = serde_json::json!({
        "openapi": "3.0.3",
        "info": {
            "title": format!("{} - Developer Platform Public API", cfg.author),
            "version": "1.0.0",
            "description": "Public REST API providing access to articles, technical projects, books, skills, and system telemetry."
        },
        "paths": {
            "/api/v1/articles": {
                "get": {
                    "summary": "List all published articles",
                    "responses": { "200": { "description": "JSON array of articles" } }
                }
            },
            "/api/v1/articles/{slug}": {
                "get": {
                    "summary": "Get full article content and metadata",
                    "responses": { "200": { "description": "Full article with rendered HTML and TOC" } }
                }
            },
            "/api/v1/projects": {
                "get": {
                    "summary": "List technical portfolio projects",
                    "responses": { "200": { "description": "JSON array of projects" } }
                }
            },
            "/api/v1/books": {
                "get": {
                    "summary": "List technical books and guides",
                    "responses": { "200": { "description": "JSON array of books" } }
                }
            },
            "/api/v1/skills": {
                "get": {
                    "summary": "List technical skills by category",
                    "responses": { "200": { "description": "JSON array of categorized skills" } }
                }
            },
            "/api/v1/stats": {
                "get": {
                    "summary": "Get platform telemetry and content statistics",
                    "responses": { "200": { "description": "Platform statistics JSON" } }
                }
            }
        }
    });

    (
        axum::http::StatusCode::OK,
        [
            ("Content-Type", "application/json; charset=utf-8"),
            ("Access-Control-Allow-Origin", "*"),
            ("Cache-Control", "public, max-age=300"),
        ],
        spec.to_string(),
    )
}
