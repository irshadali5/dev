use axum::{
    body::Body,
    extract::{Extension, State},
    http::{Request, Response, StatusCode, Uri},
    response::{IntoResponse, Response as AxumResponse},
};
use database::DatabaseConnection;
use leptos::{view, LeptosOptions};
use serde::{Deserialize, Serialize};
use tower::ServiceExt;
use tower_http::services::ServeDir;

fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

pub async fn file_and_error_handler(
    uri: Uri,
    State(options): State<LeptosOptions>,
    Extension(conn): Extension<DatabaseConnection>,
    Extension(search_service): Extension<search::SearchService>,
    req: Request<Body>,
) -> AxumResponse {
    let root = options.site_root.clone();

    let res = match get_static_file(uri.clone(), &root).await {
        Ok(res) => res,
        Err((status, msg)) => return (status, msg).into_response(),
    };

    if res.status() == StatusCode::OK {
        res.into_response()
    } else {
        let handler = leptos_axum::render_app_to_stream_with_context(
            options.to_owned(),
            move || {
                leptos::provide_context(conn.clone());
                leptos::provide_context(search_service.clone());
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
        .uri(uri)
        .body(Body::empty())
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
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
    use articles::service::ArticleService;
    use rss::{ChannelBuilder, GuidBuilder, ItemBuilder};

    let cache_key = format!("feed:rss:{}", params.tag.as_deref().unwrap_or(""));
    if let Some(cached) = shared::MemoryCache::get(&cache_key) {
        return axum::response::Response::builder()
            .header("Content-Type", "application/rss+xml; charset=utf-8")
            .header("Cache-Control", "public, max-age=1800")
            .body(cached)
            .unwrap();
    }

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

    let xml = channel.to_string();
    shared::MemoryCache::insert(cache_key, xml.clone());

    axum::response::Response::builder()
        .header("Content-Type", "application/rss+xml; charset=utf-8")
        .header("Cache-Control", "public, max-age=1800")
        .body(xml)
        .unwrap()
}

pub async fn atom_handler(
    Extension(conn): Extension<DatabaseConnection>,
    axum::extract::Query(params): axum::extract::Query<FeedParams>,
) -> impl axum::response::IntoResponse {
    use articles::service::ArticleService;

    let cache_key = format!("feed:atom:{}", params.tag.as_deref().unwrap_or(""));
    if let Some(cached) = shared::MemoryCache::get(&cache_key) {
        return axum::response::Response::builder()
            .header("Content-Type", "application/atom+xml; charset=utf-8")
            .header("Cache-Control", "public, max-age=1800")
            .body(cached)
            .unwrap();
    }

    let cfg = config::SiteConfig::load();
    let base_url = cfg.site_url.trim_end_matches('/');
    let base_escaped = escape_xml(base_url);
    let service = ArticleService::new(conn);
    let mut articles = service.get_all_articles().await.unwrap_or_default();
    if let Some(ref tag) = params.tag {
        let t_lower = tag.to_lowercase();
        articles.retain(|a| a.tags.iter().any(|t| t.to_lowercase() == t_lower));
    }
    let updated = chrono::Utc::now().to_rfc3339();
    let author_escaped = escape_xml(&cfg.author);
    let title_cfg_escaped = escape_xml(&cfg.title);

    let mut entries = String::new();
    for a in articles {
        let url_escaped = escape_xml(&format!("{}/articles/{}", base_url, a.slug));
        let title_escaped = escape_xml(&a.title);
        let desc_escaped = escape_xml(a.description.as_deref().unwrap_or(""));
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
            title_escaped, url_escaped, url_escaped, item_updated, desc_escaped, author_escaped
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
        title_cfg_escaped,
        base_escaped,
        base_escaped,
        base_escaped,
        updated,
        author_escaped,
        entries
    );

    shared::MemoryCache::insert(cache_key, atom.clone());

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

pub async fn feed_json_handler(
    Extension(conn): Extension<DatabaseConnection>,
) -> impl axum::response::IntoResponse {
    if let Some(cached) = shared::MemoryCache::get("feed:json") {
        return axum::response::Response::builder()
            .header("Content-Type", "application/feed+json; charset=utf-8")
            .header("Cache-Control", "public, max-age=1800")
            .body(cached)
            .unwrap();
    }

    use articles::service::ArticleService;

    let cfg = config::SiteConfig::load();
    let base_url = cfg.site_url.trim_end_matches('/');
    let service = ArticleService::new(conn);
    let articles = service.get_all_articles().await.unwrap_or_default();

    let items = articles
        .into_iter()
        .map(|a| {
            let url = format!("{}/articles/{}", base_url, a.slug);
            JsonFeedItem {
                id: url.clone(),
                url,
                title: a.title,
                summary: a.description,
                date_published: a.created_at.to_rfc3339(),
                date_modified: a.updated_at.to_rfc3339(),
            }
        })
        .collect();

    let feed = JsonFeed {
        version: "https://jsonfeed.org/version/1.1".to_string(),
        title: cfg.title,
        home_page_url: base_url.to_string(),
        feed_url: format!("{}/feed.json", base_url),
        description: cfg.tagline,
        items,
    };

    let json_body = serde_json::to_string_pretty(&feed).unwrap_or_default();

    shared::MemoryCache::insert("feed:json".to_string(), json_body.clone());

    axum::response::Response::builder()
        .header("Content-Type", "application/feed+json; charset=utf-8")
        .header("Cache-Control", "public, max-age=1800")
        .body(json_body)
        .unwrap()
}

pub async fn sitemap_handler(
    Extension(conn): Extension<DatabaseConnection>,
) -> impl axum::response::IntoResponse {
    if let Some(cached) = shared::MemoryCache::get("feed:sitemap") {
        return axum::response::Response::builder()
            .header("Content-Type", "application/xml; charset=utf-8")
            .header("Cache-Control", "public, max-age=1800")
            .body(cached)
            .unwrap();
    }

    use articles::service::ArticleService;
    use database::repositories::BookRepository;
    use portfolio::service::PortfolioService;

    let cfg = config::SiteConfig::load();
    let base_url = escape_xml(cfg.site_url.trim_end_matches('/'));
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
            escape_xml(&a.slug),
            a.updated_at.format("%Y-%m-%d")
        ));
    }

    for p in projects {
        urls.push_str(&format!(
            "  <url>\n    <loc>{}/projects/{}</loc>\n    <lastmod>{}</lastmod>\n    <changefreq>monthly</changefreq>\n    <priority>0.8</priority>\n  </url>\n",
            base_url,
            escape_xml(&p.slug),
            p.updated_at.format("%Y-%m-%d")
        ));
    }

    for b in books {
        urls.push_str(&format!(
            "  <url>\n    <loc>{}/books/{}</loc>\n    <lastmod>{}</lastmod>\n    <changefreq>weekly</changefreq>\n    <priority>0.8</priority>\n  </url>\n",
            base_url,
            escape_xml(&b.slug),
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
                            let safe_book_slug = escape_xml(book_slug);
                            for chapter in meta.chapters {
                                urls.push_str(&format!(
                                    "  <url>\n    <loc>{}/books/{}/{}</loc>\n    <changefreq>monthly</changefreq>\n    <priority>0.7</priority>\n  </url>\n",
                                    base_url,
                                    safe_book_slug,
                                    escape_xml(&chapter)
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

    shared::MemoryCache::insert("feed:sitemap".to_string(), sitemap.clone());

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


pub async fn llms_txt_handler(
    Extension(conn): Extension<DatabaseConnection>,
) -> impl axum::response::IntoResponse {
    if let Some(cached) = shared::MemoryCache::get("discovery:llms_txt") {
        return axum::response::Response::builder()
            .header("Content-Type", "text/plain; charset=utf-8")
            .header("Cache-Control", "public, max-age=1800")
            .body(cached)
            .unwrap();
    }

    use articles::service::ArticleService;
    use portfolio::service::PortfolioService;

    let cfg = config::SiteConfig::load();
    let base_url = cfg.site_url.trim_end_matches('/');
    let articles = ArticleService::new(conn.clone())
        .get_all_articles()
        .await
        .unwrap_or_default();
    let projects = PortfolioService::new(conn.clone())
        .get_all_projects()
        .await
        .unwrap_or_default();
    let all_books = load_all_books(conn).await;

    let mut out = format!(
        "# {}

> {}

Author: {} ({})
Website: {}
OpenAPI: {}/api/v1/openapi.json

## Projects
",
        cfg.title, cfg.tagline, cfg.author, cfg.role, base_url, base_url
    );
    for p in projects.iter().take(20) {
        out.push_str(&format!("- [{}]({}/projects/{}): {}
", p.title, base_url, p.slug, p.description));
    }
    out.push_str("
## Books
");
    for b in all_books.iter().take(20) {
        out.push_str(&format!(
            "- [{}]({}/books/{}): {}
",
            b.title,
            base_url,
            b.slug,
            b.description.as_deref().unwrap_or("")
        ));
    }
    out.push_str("
## Articles
");
    for a in articles.iter().take(30) {
        out.push_str(&format!(
            "- [{}]({}/articles/{}): {}
",
            a.title,
            base_url,
            a.slug,
            a.description.as_deref().unwrap_or("")
        ));
    }

    shared::MemoryCache::insert("discovery:llms_txt".to_string(), out.clone());

    axum::response::Response::builder()
        .header("Content-Type", "text/plain; charset=utf-8")
        .header("Cache-Control", "public, max-age=1800")
        .body(out)
        .unwrap()
}

pub async fn humans_txt_handler() -> impl axum::response::IntoResponse {
    let cfg = config::SiteConfig::load();
    let body = format!(
        "/* TEAM */
Author: {}
Role: {}
Contact: {}
GitHub: {}

/* SITE */
Stack: Rust, Leptos SSR, Axum, Stoolap MVCC, Tantivy
",
        cfg.author, cfg.role, cfg.email, cfg.github_url
    );
    axum::response::Response::builder()
        .header("Content-Type", "text/plain; charset=utf-8")
        .header("Cache-Control", "public, max-age=86400")
        .body(body)
        .unwrap()
}

pub async fn security_txt_handler() -> impl axum::response::IntoResponse {
    let cfg = config::SiteConfig::load();
    let base_url = cfg.site_url.trim_end_matches('/');
    let body = format!(
        "Contact: mailto:{}
Canonical: {}/.well-known/security.txt
Preferred-Languages: en
",
        cfg.email, base_url
    );
    axum::response::Response::builder()
        .header("Content-Type", "text/plain; charset=utf-8")
        .header("Cache-Control", "public, max-age=86400")
        .body(body)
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
    let host_label = cfg
        .site_url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_end_matches('/');

    let short_name_escaped = escape_xml(&cfg.short_name);
    let title_escaped = escape_xml(&title);
    let subtitle_escaped = escape_xml(&subtitle);
    let tag_escaped = escape_xml(&tag);
    let author_escaped = escape_xml(&cfg.author);
    let host_escaped = escape_xml(host_label);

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
        short_name_escaped, tag_escaped, title_escaped, subtitle_escaped, host_escaped, author_escaped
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
                "src": format!("/api/og?title={}&subtitle=Dev", percent_encode(&cfg.short_name)),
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
            format!(
                "<h1>Unsubscribed</h1><p>{} has been unsubscribed from future updates.</p>",
                escape_xml(&email)
            ),
        ),
        Err(_) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            [("Content-Type", "text/html; charset=utf-8")],
            "<h1>Error</h1><p>Unable to process unsubscribe request.</p>".to_string(),
        ),
    }
}

pub async fn health_check_handler(
    uri: Uri,
    headers: axum::http::HeaderMap,
    axum::extract::State(conn): axum::extract::State<database::DatabaseConnection>,
) -> AxumResponse {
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

    respond_status_serialized(status_code, &headers, &uri, &body)
}


pub async fn readiness_check_handler(
    uri: Uri,
    headers: axum::http::HeaderMap,
    axum::extract::State(conn): axum::extract::State<database::DatabaseConnection>,
) -> AxumResponse {
    let db_ok = conn.inner().execute("SELECT 1", ()).is_ok();
    let content_ok = std::path::Path::new("content").is_dir();
    let ready = db_ok && content_ok;

    let body = serde_json::json!({
        "ready": ready,
        "checks": {
            "database": db_ok,
            "content_dir": content_ok,
        }
    });

    let status = if ready {
        axum::http::StatusCode::OK
    } else {
        axum::http::StatusCode::SERVICE_UNAVAILABLE
    };

    respond_status_serialized(status, &headers, &uri, &body)
}

static HTTP_REQUESTS_TOTAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static HTTP_REQUESTS_IN_FLIGHT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static HTTP_REQUESTS_2XX_TOTAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static HTTP_REQUESTS_4XX_TOTAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static HTTP_REQUESTS_5XX_TOTAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static HTTP_DURATION_MICROS_SUM: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static IS_HTTPS_SITE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

struct InFlightGuard;
impl Drop for InFlightGuard {
    fn drop(&mut self) {
        HTTP_REQUESTS_IN_FLIGHT.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    }
}

pub async fn http_metrics_middleware(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    use std::sync::atomic::Ordering;
    let start = std::time::Instant::now();
    HTTP_REQUESTS_IN_FLIGHT.fetch_add(1, Ordering::Relaxed);
    let _in_flight_guard = InFlightGuard;

    let req_id = req
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            let seq = HTTP_REQUESTS_TOTAL.load(Ordering::Relaxed) + 1;
            format!("req-{}-{}", get_uptime_secs(), seq)
        });

    let req_path = req.uri().path().to_string();
    let mut resp = match tokio::time::timeout(std::time::Duration::from_secs(30), next.run(req)).await {
        Ok(r) => r,
        Err(_) => {
            HTTP_REQUESTS_TOTAL.fetch_add(1, Ordering::Relaxed);
            HTTP_REQUESTS_5XX_TOTAL.fetch_add(1, Ordering::Relaxed);
            return (
                axum::http::StatusCode::GATEWAY_TIMEOUT,
                [("Content-Type", "application/json; charset=utf-8")],
                r#"{"error":"Request timed out"}"#,
            )
                .into_response();
        }
    };
    if req_path.starts_with("/admin") || req_path == "/login" {
        resp.headers_mut().insert(
            axum::http::header::HeaderName::from_static("x-robots-tag"),
            axum::http::HeaderValue::from_static("noindex, nofollow"),
        );
    }
    let elapsed_us = start.elapsed().as_micros() as u64;

    HTTP_REQUESTS_TOTAL.fetch_add(1, Ordering::Relaxed);
    HTTP_DURATION_MICROS_SUM.fetch_add(elapsed_us, Ordering::Relaxed);
    if resp.status().is_success() {
        HTTP_REQUESTS_2XX_TOTAL.fetch_add(1, Ordering::Relaxed);
    } else if resp.status().is_client_error() {
        HTTP_REQUESTS_4XX_TOTAL.fetch_add(1, Ordering::Relaxed);
    } else if resp.status().is_server_error() {
        HTTP_REQUESTS_5XX_TOTAL.fetch_add(1, Ordering::Relaxed);
    }

    if let Ok(val) = axum::http::HeaderValue::from_str(&req_id) {
        resp.headers_mut().insert("x-request-id", val);
    }
    resp.headers_mut().insert(
        axum::http::header::HeaderName::from_static("cross-origin-opener-policy"),
        axum::http::HeaderValue::from_static("same-origin"),
    );
    let is_https = *IS_HTTPS_SITE
        .get_or_init(|| config::SiteConfig::load().site_url.starts_with("https://"));
    if is_https {
        resp.headers_mut().insert(
            axum::http::header::STRICT_TRANSPORT_SECURITY,
            axum::http::HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        );
    }
    resp
}

pub async fn metrics_handler(
    axum::extract::State(conn): axum::extract::State<database::DatabaseConnection>,
) -> impl axum::response::IntoResponse {
    use std::sync::atomic::Ordering;
    let uptime = get_uptime_secs();
    let db_status = if conn.inner().execute("SELECT 1", ()).is_ok() {
        1
    } else {
        0
    };
    let total_reqs = HTTP_REQUESTS_TOTAL.load(Ordering::Relaxed);
    let in_flight = HTTP_REQUESTS_IN_FLIGHT.load(Ordering::Relaxed);
    let total_2xx = HTTP_REQUESTS_2XX_TOTAL.load(Ordering::Relaxed);
    let total_4xx = HTTP_REQUESTS_4XX_TOTAL.load(Ordering::Relaxed);
    let total_5xx = HTTP_REQUESTS_5XX_TOTAL.load(Ordering::Relaxed);
    let duration_us = HTTP_DURATION_MICROS_SUM.load(Ordering::Relaxed);
    let (cache_hits, cache_misses) = shared::MemoryCache::stats();

    let metrics = format!(
        "# HELP app_uptime_seconds Total application uptime in seconds.\n\
         # TYPE app_uptime_seconds counter\n\
         app_uptime_seconds {}\n\n\
         # HELP db_engine_status Stoolap embedded database engine status (1=up, 0=down).\n\
         # TYPE db_engine_status gauge\n\
         db_engine_status{{engine=\"stoolap\"}} {}\n\n\
         # HELP http_requests_in_flight Current number of active in-flight HTTP requests.\n\
         # TYPE http_requests_in_flight gauge\n\
         http_requests_in_flight {}\n\n\
         # HELP http_requests_total Total HTTP requests handled.\n\
         # TYPE http_requests_total counter\n\
         http_requests_total {}\n\n\
         # HELP http_requests_2xx_total Total HTTP 2xx responses.\n\
         # TYPE http_requests_2xx_total counter\n\
         http_requests_2xx_total {}\n\n\
         # HELP http_requests_4xx_total Total HTTP 4xx responses.\n\
         # TYPE http_requests_4xx_total counter\n\
         http_requests_4xx_total {}\n\n\
         # HELP http_requests_5xx_total Total HTTP 5xx responses.\n\
         # TYPE http_requests_5xx_total counter\n\
         http_requests_5xx_total {}\n\n\
         # HELP http_request_duration_micros_sum Cumulative HTTP request latency in microseconds.\n\
         # TYPE http_request_duration_micros_sum counter\n\
         http_request_duration_micros_sum {}\n\n\
         # HELP memory_cache_hits_total Total in-memory cache hits.\n\
         # TYPE memory_cache_hits_total counter\n\
         memory_cache_hits_total {}\n\n\
         # HELP memory_cache_misses_total Total in-memory cache misses.\n\
         # TYPE memory_cache_misses_total counter\n\
         memory_cache_misses_total {}\n",
        uptime, db_status, in_flight, total_reqs, total_2xx, total_4xx, total_5xx, duration_us, cache_hits, cache_misses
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

fn compute_etag(body: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in body.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("W/\"{:016x}\"", hash)
}

fn wants_ron(headers: &axum::http::HeaderMap, uri: &Uri) -> bool {
    if let Some(q) = uri.query() {
        for pair in q.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                if k == "format" && v.eq_ignore_ascii_case("ron") {
                    return true;
                }
            }
        }
    }
    headers
        .get(axum::http::header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .map(|a| {
            let lower = a.to_ascii_lowercase();
            lower.contains("application/ron") || lower.contains("text/x-ron")
        })
        .unwrap_or(false)
}


fn respond_status_serialized<T: Serialize>(
    status: axum::http::StatusCode,
    headers: &axum::http::HeaderMap,
    uri: &Uri,
    payload: &T,
) -> AxumResponse {
    let (content_type, body) = if wants_ron(headers, uri) {
        (
            "application/ron; charset=utf-8",
            ron::ser::to_string_pretty(payload, ron::ser::PrettyConfig::default())
                .unwrap_or_default(),
        )
    } else {
        (
            "application/json; charset=utf-8",
            serde_json::to_string(payload).unwrap_or_default(),
        )
    };
    axum::response::Response::builder()
        .status(status)
        .header("Content-Type", content_type)
        .header("Vary", "Accept")
        .header("Access-Control-Allow-Origin", "*")
        .body(Body::from(body))
        .unwrap()
}

fn respond_with_etag<T: Serialize>(
    headers: &axum::http::HeaderMap,
    uri: &Uri,
    payload: &T,
) -> AxumResponse {
    let use_ron = wants_ron(headers, uri);
    let (content_type, body) = if use_ron {
        let ron_body = ron::ser::to_string_pretty(payload, ron::ser::PrettyConfig::default())
            .unwrap_or_default();
        ("application/ron; charset=utf-8", ron_body)
    } else {
        (
            "application/json; charset=utf-8",
            serde_json::to_string(payload).unwrap_or_default(),
        )
    };

    let etag = compute_etag(&body);
    if headers
        .get(axum::http::header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        == Some(etag.as_str())
    {
        return axum::response::Response::builder()
            .status(axum::http::StatusCode::NOT_MODIFIED)
            .header("ETag", etag)
            .header("Vary", "Accept")
            .header("Access-Control-Allow-Origin", "*")
            .header("Cache-Control", "public, max-age=300")
            .body(Body::empty())
            .unwrap();
    }
    axum::response::Response::builder()
        .status(axum::http::StatusCode::OK)
        .header("Content-Type", content_type)
        .header("ETag", etag)
        .header("Vary", "Accept")
        .header("Access-Control-Allow-Origin", "*")
        .header("Cache-Control", "public, max-age=300")
        .body(Body::from(body))
        .unwrap()
}

// ==========================================

#[derive(Deserialize)]
pub struct PaginationParams {
    pub limit: Option<usize>,
    pub offset: Option<usize>,
    pub tag: Option<String>,
}

pub async fn api_v1_articles_handler(
    uri: Uri,
    headers: axum::http::HeaderMap,
    Extension(conn): Extension<database::DatabaseConnection>,
    axum::extract::Query(params): axum::extract::Query<PaginationParams>,
) -> AxumResponse {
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

    let json_articles: Vec<serde_json::Value> = paged
        .map(|a| {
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
        })
        .collect();

    respond_with_etag(&headers, &uri, &json_articles)
}

pub async fn api_v1_article_detail_handler(
    uri: Uri,
    headers: axum::http::HeaderMap,
    axum::extract::Path(slug): axum::extract::Path<String>,
    Extension(conn): Extension<database::DatabaseConnection>,
) -> AxumResponse {
    use articles::service::ArticleService;
    use database::repositories::ArticleRepository;

    let service = ArticleService::new(conn.clone());
    let repo = ArticleRepository::new(conn);

    if let Ok(article) = service.get_article(&slug).await {
        let likes = repo.get_likes(&slug).await.unwrap_or(0);
        let reading_time = markdown::MarkdownService::estimate_reading_time(&article.body);

        let body = serde_json::json!({
            "id": article.id.to_string(),
            "slug": article.slug,
            "title": article.title,
            "description": article.description,
            "html": article.body,
            "reading_time_minutes": reading_time,
            "likes": likes,
            "tags": article.tags,
            "created_at": article.created_at.to_rfc3339(),
            "updated_at": article.updated_at.to_rfc3339(),
        });

        respond_with_etag(&headers, &uri, &body)
    } else {
        respond_status_serialized(
            axum::http::StatusCode::NOT_FOUND,
            &headers,
            &uri,
            &serde_json::json!({"error": "Article not found", "slug": slug}),
        )
    }
}

pub async fn api_v1_projects_handler(
    uri: Uri,
    headers: axum::http::HeaderMap,
    Extension(conn): Extension<database::DatabaseConnection>,
    axum::extract::Query(params): axum::extract::Query<PaginationParams>,
) -> AxumResponse {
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

    let json_projs: Vec<serde_json::Value> = paged
        .map(|p| {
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
        })
        .collect();

    respond_with_etag(&headers, &uri, &json_projs)
}

async fn load_all_books(conn: DatabaseConnection) -> Vec<domain::models::Book> {
    let service = books::service::BookService::new(conn);
    let mut all = service.get_reading_list().await.unwrap_or_default();
    if let Ok(fs_books) = service.list_books(std::path::Path::new("content/books")) {
        for b in fs_books {
            if !all.iter().any(|existing| existing.slug == b.slug) {
                all.push(domain::models::Book {
                    id: uuid::Uuid::new_v4(),
                    slug: b.slug,
                    title: b.title,
                    description: Some(b.description),
                    author_id: uuid::Uuid::nil(),
                    created_at: chrono::Utc::now(),
                    updated_at: chrono::Utc::now(),
                });
            }
        }
    }
    all
}

pub async fn api_v1_books_handler(
    uri: Uri,
    headers: axum::http::HeaderMap,
    Extension(conn): Extension<database::DatabaseConnection>,
) -> AxumResponse {
    let all_books = load_all_books(conn).await;

    let json_books: Vec<serde_json::Value> = all_books
        .into_iter()
        .map(|b| {
            serde_json::json!({
                "id": b.id.to_string(),
                "slug": b.slug,
                "title": b.title,
                "description": b.description,
                "url": format!("/books/{}", b.slug),
            })
        })
        .collect();

    respond_with_etag(&headers, &uri, &json_books)
}


pub async fn api_v1_profile_handler(
    uri: Uri,
    headers: axum::http::HeaderMap,
) -> AxumResponse {
    let cfg = config::SiteConfig::load();
    let body = serde_json::json!({
        "title": cfg.title,
        "short_name": cfg.short_name,
        "tagline": cfg.tagline,
        "author": cfg.author,
        "handle": cfg.handle,
        "role": cfg.role,
        "bio": cfg.bio,
        "site_url": cfg.site_url,
        "github_url": cfg.github_url,
        "linkedin_url": cfg.linkedin_url,
        "twitter_url": cfg.twitter_url,
        "twitter_handle": cfg.twitter_handle,
    });
    respond_with_etag(&headers, &uri, &body)
}

pub async fn api_v1_timeline_handler(
    uri: Uri,
    headers: axum::http::HeaderMap,
    Extension(conn): Extension<database::DatabaseConnection>,
) -> AxumResponse {
    use database::repositories::PortfolioRepository;
    let repo = PortfolioRepository::new(conn);
    let items = repo.get_timeline_items().await.unwrap_or_default();
    let json_items: Vec<serde_json::Value> = items
        .into_iter()
        .map(|t| {
            serde_json::json!({
                "id": t.id.to_string(),
                "type": t.item_type,
                "title": t.title,
                "organization": t.organization,
                "period": t.period,
                "description": t.description,
                "order": t.order_index,
            })
        })
        .collect();
    respond_with_etag(&headers, &uri, &json_items)
}

pub async fn api_v1_skills_handler(
    uri: Uri,
    headers: axum::http::HeaderMap,
    Extension(conn): Extension<database::DatabaseConnection>,
) -> AxumResponse {
    use database::repositories::PortfolioRepository;
    let repo = PortfolioRepository::new(conn);
    let skills = repo.get_skills().await.unwrap_or_default();

    let json_skills: Vec<serde_json::Value> = skills
        .into_iter()
        .map(|s| {
            serde_json::json!({
                "id": s.id.to_string(),
                "category": s.category,
                "name": s.name,
                "order": s.order_index,
            })
        })
        .collect();

    respond_with_etag(&headers, &uri, &json_skills)
}

pub async fn api_v1_stats_handler(
    uri: Uri,
    headers: axum::http::HeaderMap,
    Extension(conn): Extension<database::DatabaseConnection>,
) -> AxumResponse {
    use articles::service::ArticleService;
    use database::repositories::{AnalyticsRepository, PortfolioRepository};
    use portfolio::service::PortfolioService;

    let analytics_repo = AnalyticsRepository::new(conn.clone());
    let article_service = ArticleService::new(conn.clone());
    let project_service = PortfolioService::new(conn.clone());
    let portfolio_repo = PortfolioRepository::new(conn.clone());

    let total_views = analytics_repo.get_total_views().await.unwrap_or(0);
    let articles_count = article_service
        .get_all_articles()
        .await
        .map(|a| a.len())
        .unwrap_or(0);
    let projects_count = project_service
        .get_all_projects()
        .await
        .map(|p| p.len())
        .unwrap_or(0);
    let books_count = load_all_books(conn).await.len();
    let skills_count = portfolio_repo
        .get_skills()
        .await
        .map(|s| s.len())
        .unwrap_or(0);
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

    respond_with_etag(&headers, &uri, &stats)
}


fn is_safe_slug(slug: &str) -> bool {
    let trimmed = slug.trim();
    !trimmed.is_empty()
        && !trimmed.contains('/')
        && !trimmed.contains('\\')
        && !trimmed.contains('\0')
        && trimmed != "."
        && trimmed != ".."
}

pub async fn api_v1_project_detail_handler(
    uri: Uri,
    headers: axum::http::HeaderMap,
    axum::extract::Path(slug): axum::extract::Path<String>,
    Extension(conn): Extension<database::DatabaseConnection>,
) -> AxumResponse {
    use portfolio::service::PortfolioService;
    let service = PortfolioService::new(conn);

    if let Ok(Some(p)) = service.get_project_by_slug(&slug).await {
        let body = serde_json::json!({
            "id": p.id.to_string(),
            "slug": p.slug,
            "title": p.title,
            "description": p.description,
            "content_html": p.content_html,
            "github_url": p.github_url,
            "live_url": p.live_url,
            "tags": p.tags,
            "architecture": p.architecture,
            "benchmarks": p.benchmarks,
            "lessons_learned": p.lessons_learned,
            "created_at": p.created_at.to_rfc3339(),
            "updated_at": p.updated_at.to_rfc3339(),
        });
        respond_with_etag(&headers, &uri, &body)
    } else {
        respond_status_serialized(
            axum::http::StatusCode::NOT_FOUND,
            &headers,
            &uri,
            &serde_json::json!({"error": "Project not found", "slug": slug}),
        )
    }
}

pub async fn api_v1_book_detail_handler(
    uri: Uri,
    headers: axum::http::HeaderMap,
    axum::extract::Path(slug): axum::extract::Path<String>,
) -> AxumResponse {
    if !is_safe_slug(&slug) {
        return respond_status_serialized(
            axum::http::StatusCode::BAD_REQUEST,
            &headers,
            &uri,
            &serde_json::json!({"error": "Invalid book slug"}),
        );
    }

    let manifest_path = std::path::Path::new("content/books")
        .join(&slug)
        .join("book.ron");
    if let Ok(raw) = std::fs::read_to_string(&manifest_path) {
        if let Ok(meta) = ron::from_str::<domain::models::BookMeta>(&raw) {
            return respond_with_etag(&headers, &uri, &meta);
        }
    }

    respond_status_serialized(
        axum::http::StatusCode::NOT_FOUND,
        &headers,
        &uri,
        &serde_json::json!({"error": "Book not found", "slug": slug}),
    )
}


pub async fn api_v1_book_chapter_handler(
    uri: Uri,
    headers: axum::http::HeaderMap,
    axum::extract::Path((slug, chapter)): axum::extract::Path<(String, String)>,
) -> AxumResponse {
    if !is_safe_slug(&slug) || !is_safe_slug(&chapter) || !chapter.ends_with(".md") {
        return respond_status_serialized(
            axum::http::StatusCode::BAD_REQUEST,
            &headers,
            &uri,
            &serde_json::json!({"error": "Invalid book slug or chapter filename"}),
        );
    }

    let chapter_path = std::path::Path::new("content/books")
        .join(&slug)
        .join(&chapter);
    if let Ok(md_raw) = std::fs::read_to_string(&chapter_path) {
        let content = if let Some(stripped) = md_raw.strip_prefix("---") {
            if let Some(end_idx) = stripped.find("---") {
                &stripped[end_idx + 3..]
            } else {
                &md_raw
            }
        } else {
            &md_raw
        };
        let trimmed = content.trim();
        let (html, toc, reading_time_minutes) = markdown::MarkdownService::parse_with_toc(trimmed);
        let body = serde_json::json!({
            "book_slug": slug,
            "chapter": chapter,
            "reading_time_minutes": reading_time_minutes,
            "toc": toc,
            "html": html,
        });
        return respond_with_etag(&headers, &uri, &body);
    }

    respond_status_serialized(
        axum::http::StatusCode::NOT_FOUND,
        &headers,
        &uri,
        &serde_json::json!({"error": "Chapter not found", "book_slug": slug, "chapter": chapter}),
    )
}

pub async fn api_v1_tags_handler(
    uri: Uri,
    headers: axum::http::HeaderMap,
    Extension(conn): Extension<database::DatabaseConnection>,
) -> AxumResponse {
    use articles::service::ArticleService;
    use portfolio::service::PortfolioService;
    use std::collections::BTreeMap;

    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let art_service = ArticleService::new(conn.clone());
    if let Ok(articles) = art_service.get_all_articles().await {
        for a in articles {
            for t in a.tags {
                *counts.entry(t).or_insert(0) += 1;
            }
        }
    }
    let proj_service = PortfolioService::new(conn);
    if let Ok(projects) = proj_service.get_all_projects().await {
        for p in projects {
            for t in p.tags {
                *counts.entry(t).or_insert(0) += 1;
            }
        }
    }

    let mut items: Vec<serde_json::Value> = counts
        .into_iter()
        .map(|(tag, count)| serde_json::json!({ "tag": tag, "count": count }))
        .collect();
    items.sort_by(|a, b| {
        b["count"]
            .as_u64()
            .unwrap_or(0)
            .cmp(&a["count"].as_u64().unwrap_or(0))
    });

    respond_with_etag(&headers, &uri, &items)
}

#[derive(Deserialize)]
pub struct SearchQueryParams {
    pub q: Option<String>,
    pub limit: Option<usize>,
}

pub async fn api_v1_search_handler(
    uri: Uri,
    headers: axum::http::HeaderMap,
    Extension(search_service): Extension<search::SearchService>,
    axum::extract::Query(params): axum::extract::Query<SearchQueryParams>,
) -> AxumResponse {
    let query = params.q.unwrap_or_default();
    let limit = params.limit.unwrap_or(15).min(50);

    let results: Vec<serde_json::Value> = search_service
        .search(&query)
        .unwrap_or_default()
        .into_iter()
        .take(limit)
        .map(|r| {
            serde_json::json!({
                "title": r.title,
                "slug": r.slug,
                "doc_type": r.doc_type,
                "snippet": r.snippet,
                "url": format!("/{}", r.slug),
            })
        })
        .collect();

    respond_status_serialized(axum::http::StatusCode::OK, &headers, &uri, &results)
}


pub async fn api_v1_article_comments_handler(
    uri: Uri,
    headers: axum::http::HeaderMap,
    axum::extract::Path(slug): axum::extract::Path<String>,
    Extension(conn): Extension<database::DatabaseConnection>,
) -> AxumResponse {
    use database::repositories::CommentRepository;
    let repo = CommentRepository::new(conn);
    let comments = repo.get_approved_comments(&slug).await.unwrap_or_default();
    let json_comments: Vec<serde_json::Value> = comments
        .into_iter()
        .map(|c| {
            serde_json::json!({
                "id": c.id,
                "article_slug": c.article_slug,
                "author_name": c.author_name,
                "body": c.body,
                "created_at": c.created_at.to_rfc3339(),
            })
        })
        .collect();
    respond_with_etag(&headers, &uri, &json_comments)
}

pub async fn api_v1_uses_handler(uri: Uri, headers: axum::http::HeaderMap) -> AxumResponse {
    let uses = std::fs::read_to_string("content/uses.ron")
        .ok()
        .and_then(|raw| ron::from_str::<domain::models::UsesConfig>(&raw).ok())
        .unwrap_or_default();
    respond_with_etag(&headers, &uri, &uses)
}

pub async fn api_v1_theme_handler(uri: Uri, headers: axum::http::HeaderMap) -> AxumResponse {
    let theme = std::fs::read_to_string("content/theme.ron")
        .ok()
        .and_then(|raw| ron::from_str::<domain::models::ThemeConfig>(&raw).ok())
        .unwrap_or_default();
    respond_with_etag(&headers, &uri, &theme)
}

pub async fn theme_css_handler() -> impl axum::response::IntoResponse {
    let theme = std::fs::read_to_string("content/theme.ron")
        .ok()
        .and_then(|raw| ron::from_str::<domain::models::ThemeConfig>(&raw).ok())
        .unwrap_or_default();
    (
        [
            (axum::http::header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (axum::http::header::CACHE_CONTROL, "public, max-age=60"),
        ],
        theme.to_css(),
    )
}

pub async fn api_v1_not_found_handler(uri: Uri, headers: axum::http::HeaderMap) -> AxumResponse {
    respond_status_serialized(
        axum::http::StatusCode::NOT_FOUND,
        &headers,
        &uri,
        &serde_json::json!({
            "error": "API endpoint not found",
            "path": uri.path(),
            "docs": "/api/v1/openapi.json"
        }),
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
                    "responses": { "200": { "description": "Full article with rendered HTML" } }
                }
            },
            "/api/v1/articles/{slug}/comments": {
                "get": {
                    "summary": "List approved comments for an article",
                    "responses": { "200": { "description": "JSON array of approved comments" } }
                }
            },
            "/api/v1/uses": {
                "get": {
                    "summary": "Get developer workstation, software, and tooling setup",
                    "responses": { "200": { "description": "Uses configuration JSON" } }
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
            "/api/v1/profile": {
                "get": {
                    "summary": "Get public developer profile and social metadata",
                    "responses": { "200": { "description": "Site profile JSON" } }
                }
            },
            "/api/v1/timeline": {
                "get": {
                    "summary": "List experience and education timeline items",
                    "responses": { "200": { "description": "JSON array of timeline entries" } }
                }
            },
            "/api/v1/skills": {
                "get": {
                    "summary": "List technical skills by category",
                    "responses": { "200": { "description": "JSON array of categorized skills" } }
                }
            },
            "/api/v1/projects/{slug}": {
                "get": {
                    "summary": "Get full project case study, architecture, and benchmarks",
                    "responses": { "200": { "description": "Project detail JSON" } }
                }
            },
            "/api/v1/books/{slug}": {
                "get": {
                    "summary": "Get book manifest and chapter index",
                    "responses": { "200": { "description": "Book manifest JSON" } }
                }
            },
            "/api/v1/books/{slug}/{chapter}": {
                "get": {
                    "summary": "Get rendered book chapter HTML, TOC, and reading time",
                    "responses": { "200": { "description": "Chapter JSON payload" } }
                }
            },
            "/api/v1/tags": {
                "get": {
                    "summary": "List aggregated content tags with occurrence counts",
                    "responses": { "200": { "description": "JSON array of tag counts" } }
                }
            },
            "/api/v1/search": {
                "get": {
                    "summary": "Full-text search across articles, projects, books, and skills",
                    "responses": { "200": { "description": "JSON array of search results" } }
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
