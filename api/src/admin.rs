use leptos::*;
use domain::models::Article;
#[cfg(feature = "ssr")]
use crate::auth::verify_admin;

#[cfg(feature = "ssr")]
async fn invalidate_and_reindex(conn: database::DatabaseConnection, action: &str, target: &str) {
    shared::MemoryCache::invalidate_all();
    articles::service::invalidate_fs_articles_cache();
    portfolio::service::invalidate_fs_projects_cache();
    let audit_repo = database::repositories::AuditRepository::new(conn.clone());
    let _ = audit_repo.record_event(action, target, "success").await;
    if let Some(ss) = use_context::<search::SearchService>() {
        let _ = ss.index_articles(conn).await;
    }
}

#[server(AddTimelineItem, "/api")]
pub async fn add_timeline_item(item_type: String, title: String, organization: String, period: String, description: String, order_index: i32) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::PortfolioRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = PortfolioRepository::new(conn.clone());
        repo.add_timeline_item(&item_type, &title, &organization, &period, &description, order_index)
            .await.map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn, "add_timeline_item", &title).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(DeleteTimelineItem, "/api")]
pub async fn delete_timeline_item(id: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::PortfolioRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = PortfolioRepository::new(conn.clone());
        let uuid = uuid::Uuid::parse_str(&id).map_err(|e| ServerFnError::new(e.to_string()))?;
        repo.delete_timeline_item(uuid).await.map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn, "delete_timeline_item", &id).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}


#[server(AddSkill, "/api")]
pub async fn add_skill(category: String, name: String, order_index: i32) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::PortfolioRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = PortfolioRepository::new(conn.clone());
        repo.add_skill(&category, &name, order_index)
            .await.map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn, "add_skill", &name).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(DeleteSkill, "/api")]
pub async fn delete_skill(id: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::PortfolioRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = PortfolioRepository::new(conn.clone());
        let uuid = uuid::Uuid::parse_str(&id).map_err(|e| ServerFnError::new(e.to_string()))?;
        repo.delete_skill(uuid).await.map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn, "delete_skill", &id).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(AddProject, "/api")]
pub async fn add_project(slug: String, title: String, description: String, content_html: String, github_url: Option<String>, live_url: Option<String>) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::ProjectRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = ProjectRepository::new(conn.clone());
        repo.add_project(&slug, &title, &description, &content_html, github_url, live_url)
            .await.map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn, "add_project", &slug).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(DeleteProject, "/api")]
pub async fn delete_project(id: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::ProjectRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = ProjectRepository::new(conn.clone());
        let uuid = uuid::Uuid::parse_str(&id).map_err(|e| ServerFnError::new(e.to_string()))?;
        repo.delete_project(uuid).await.map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn, "delete_project", &id).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(AddArticle, "/api")]
pub async fn add_article(slug: String, title: String, description: String, body: String, published: bool, tags: Option<String>) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::ArticleRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = ArticleRepository::new(conn.clone());
        let author_id = uuid::Uuid::nil();
        let final_slug = if slug.trim().is_empty() {
            title
                .to_lowercase()
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                .collect::<String>()
                .split('-')
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("-")
        } else {
            slug.trim().to_string()
        };
        let html_body = markdown::MarkdownService::parse_to_html(&body);
        let parsed_tags: Vec<String> = tags
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        repo.add_article_with_tags(&final_slug, &title, &description, &html_body, published, author_id, &parsed_tags)
            .await.map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn, "add_article", &final_slug).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(DeleteArticle, "/api")]
pub async fn delete_article(id: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::ArticleRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = ArticleRepository::new(conn.clone());
        let uuid = uuid::Uuid::parse_str(&id).map_err(|e| ServerFnError::new(e.to_string()))?;
        repo.delete_article(uuid).await.map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn, "delete_article", &id).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(AddBook, "/api")]
pub async fn add_book(slug: String, title: String, description: Option<String>) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::BookRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = BookRepository::new(conn.clone());
        let author_id = uuid::Uuid::nil();
        repo.add_book(&slug, &title, description, author_id)
            .await.map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn, "add_book", &slug).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(UpdateProject, "/api")]
pub async fn update_project(id: String, slug: String, title: String, description: String, content_html: String, github_url: Option<String>, live_url: Option<String>) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::ProjectRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = ProjectRepository::new(conn.clone());
        let uuid = uuid::Uuid::parse_str(&id).map_err(|e| ServerFnError::new(e.to_string()))?;
        repo.update_project(uuid, &slug, &title, &description, &content_html, github_url, live_url)
            .await.map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn, "update_project", &slug).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetAdminArticles, "/api")]
pub async fn get_admin_articles() -> Result<Vec<Article>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::ArticleRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = ArticleRepository::new(conn);
        repo.get_all_articles()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(UpdateArticle, "/api")]
pub async fn update_article(id: String, slug: String, title: String, description: String, body: String, published: bool, tags: Option<String>) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::ArticleRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = ArticleRepository::new(conn.clone());
        let uuid = uuid::Uuid::parse_str(&id).map_err(|e| ServerFnError::new(e.to_string()))?;
        let html_body = markdown::MarkdownService::parse_to_html(&body);
        let parsed_tags: Option<Vec<String>> = tags.map(|raw| {
            raw.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        });
        repo.update_article_with_tags(uuid, &slug, &title, &description, &html_body, published, parsed_tags.as_deref())
            .await.map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn, "update_article", &slug).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(UpdateBook, "/api")]
pub async fn update_book(id: String, slug: String, title: String, description: Option<String>) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::BookRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = BookRepository::new(conn.clone());
        let uuid = uuid::Uuid::parse_str(&id).map_err(|e| ServerFnError::new(e.to_string()))?;
        repo.update_book(uuid, &slug, &title, description)
            .await.map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn, "update_book", &slug).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(DeleteBook, "/api")]
pub async fn delete_book(id: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::BookRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = BookRepository::new(conn.clone());
        let uuid = uuid::Uuid::parse_str(&id).map_err(|e| ServerFnError::new(e.to_string()))?;
        repo.delete_book(uuid).await.map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn, "delete_book", &id).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}


#[cfg(feature = "ssr")]
fn decode_base64(input: &str) -> Result<Vec<u8>, ServerFnError> {
    let raw = input.split_once("base64,").map(|(_, b)| b).unwrap_or(input);
    let mut out = Vec::with_capacity(raw.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u8;
    for b in raw.bytes() {
        if b.is_ascii_whitespace() || b == b'=' {
            continue;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err(ServerFnError::new("Invalid base64 payload".to_string())),
        };
        buf = (buf << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    Ok(out)
}

#[server(UploadMedia, "/api")]
pub async fn upload_media(filename: String, data_base64: String) -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let base_name = std::path::Path::new(&filename)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("upload.bin");
        let safe_name: String = base_name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' })
            .collect();
        let ext = std::path::Path::new(&safe_name)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" | "pdf") {
            return Err(ServerFnError::new("Unsupported file extension".to_string()));
        }

        let bytes = decode_base64(&data_base64)?;
        if bytes.len() > 5 * 1024 * 1024 {
            return Err(ServerFnError::new("File exceeds 5 MB limit".to_string()));
        }

        let dir = std::path::Path::new("content/assets");
        std::fs::create_dir_all(dir).map_err(|e| ServerFnError::new(e.to_string()))?;
        std::fs::write(dir.join(&safe_name), bytes).map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(format!("/media/{}", safe_name))
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (filename, data_base64);
        unreachable!()
    }
}

#[server(ListMedia, "/api")]
pub async fn list_media() -> Result<Vec<String>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let dir = std::path::Path::new("content/assets");
        let mut urls = Vec::new();
        if dir.exists() {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() {
                        if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                            if name != "README.md" {
                                urls.push(format!("/media/{}", name));
                            }
                        }
                    }
                }
            }
        }
        urls.sort();
        Ok(urls)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(ClearCache, "/api")]
pub async fn clear_cache() -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        shared::MemoryCache::invalidate_all();
        articles::service::invalidate_fs_articles_cache();
        portfolio::service::invalidate_fs_projects_cache();
        let conn = expect_context::<database::DatabaseConnection>();
        let audit_repo = database::repositories::AuditRepository::new(conn);
        let _ = audit_repo.record_event("clear_cache", "memory_cache", "success").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetSystemOverview, "/api")]
pub async fn get_system_overview() -> Result<domain::models::SystemOverview, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use articles::service::ArticleService;
        use database::repositories::{
            AnalyticsRepository, CommentRepository, ContactRepository, NewsletterRepository,
            PortfolioRepository,
        };
        use portfolio::service::PortfolioService;

        let conn = expect_context::<database::DatabaseConnection>();
        let analytics_repo = AnalyticsRepository::new(conn.clone());
        let contact_repo = ContactRepository::new(conn.clone());
        let comment_repo = CommentRepository::new(conn.clone());
        let news_repo = NewsletterRepository::new(conn.clone());
        let portfolio_repo = PortfolioRepository::new(conn.clone());
        let article_service = ArticleService::new(conn.clone());
        let project_service = PortfolioService::new(conn.clone());
        let book_service = books::service::BookService::new(conn);

        let total_views = analytics_repo.get_total_views().await.unwrap_or(0);
        let unread_messages = contact_repo.get_unread_count().await.unwrap_or(0);
        let pending_comments = comment_repo.get_pending_count().await.unwrap_or(0);
        let subscribers = news_repo.get_subscribers().await.map(|s| s.len()).unwrap_or(0);
        let articles_count = article_service.get_all_articles().await.map(|a| a.len()).unwrap_or(0);
        let projects_count = project_service.get_all_projects().await.map(|p| p.len()).unwrap_or(0);
        let mut book_slugs: Vec<String> = book_service
            .get_reading_list()
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|b| b.slug)
            .collect();
        if let Ok(fs_books) = book_service.list_books(std::path::Path::new("content/books")) {
            for b in fs_books {
                if !book_slugs.contains(&b.slug) {
                    book_slugs.push(b.slug);
                }
            }
        }
        let skills_count = portfolio_repo.get_skills().await.map(|s| s.len()).unwrap_or(0);

        Ok(domain::models::SystemOverview {
            total_views,
            unread_messages,
            pending_comments,
            subscribers,
            articles_count,
            projects_count,
            books_count: book_slugs.len(),
            skills_count,
        })
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[cfg(feature = "ssr")]
fn escape_csv_cell(raw: &str) -> String {
    let safe = if raw.starts_with('=')
        || raw.starts_with('+')
        || raw.starts_with('-')
        || raw.starts_with('@')
    {
        format!("'{}", raw)
    } else {
        raw.to_string()
    };
    if safe.contains(',') || safe.contains('"') || safe.contains('\n') || safe.contains('\r') {
        format!("\"{}\"", safe.replace('"', "\"\""))
    } else {
        safe
    }
}

#[server(DeleteMedia, "/api")]
pub async fn delete_media(filename: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let trimmed = filename.trim().trim_start_matches("/media/");
        if trimmed.is_empty()
            || trimmed == "README.md"
            || trimmed.contains('/')
            || trimmed.contains('\\')
            || trimmed.contains("..")
            || trimmed.contains('\0')
        {
            return Err(ServerFnError::new("Invalid media filename".to_string()));
        }
        let target = std::path::Path::new("content/assets").join(trimmed);
        if !target.is_file() {
            return Err(ServerFnError::new("Media file not found".to_string()));
        }
        std::fs::remove_file(&target).map_err(|e| ServerFnError::new(e.to_string()))?;
        let conn = expect_context::<database::DatabaseConnection>();
        let audit_repo = database::repositories::AuditRepository::new(conn);
        let _ = audit_repo.record_event("delete_media", trimmed, "success").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = filename;
        unreachable!()
    }
}

#[server(GetAuditLogs, "/api")]
pub async fn get_audit_logs(
    limit: Option<usize>,
) -> Result<Vec<domain::models::AuditLogEntry>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = database::repositories::AuditRepository::new(conn);
        repo.get_recent_logs(limit.unwrap_or(20))
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = limit;
        unreachable!()
    }
}

#[server(ExportSubscribersCsv, "/api")]
pub async fn export_subscribers_csv() -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = database::repositories::NewsletterRepository::new(conn.clone());
        let subs = repo
            .get_subscribers()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        let mut csv = String::from("id,email,is_active,subscribed_at
");
        for s in &subs {
            csv.push_str(&format!(
                "{},{},{},{}
",
                escape_csv_cell(&s.id.to_string()),
                escape_csv_cell(&s.email),
                s.is_active,
                escape_csv_cell(&s.subscribed_at.to_rfc3339())
            ));
        }

        let audit_repo = database::repositories::AuditRepository::new(conn);
        let _ = audit_repo
            .record_event("export_subscribers_csv", &format!("{} rows", subs.len()), "success")
            .await;
        Ok(csv)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(ExportContentJson, "/api")]
pub async fn export_content_json() -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::{
            ArticleRepository, BookRepository, CommentRepository, ContactRepository,
            NewsletterRepository, PortfolioRepository, ProjectRepository,
        };

        let conn = expect_context::<database::DatabaseConnection>();
        let articles = ArticleRepository::new(conn.clone()).get_all_articles().await.unwrap_or_default();
        let projects = ProjectRepository::new(conn.clone()).get_all_projects().await.unwrap_or_default();
        let books = BookRepository::new(conn.clone()).get_all_books().await.unwrap_or_default();
        let skills = PortfolioRepository::new(conn.clone()).get_skills().await.unwrap_or_default();
        let timeline = PortfolioRepository::new(conn.clone()).get_timeline_items().await.unwrap_or_default();
        let comments = CommentRepository::new(conn.clone()).get_all_comments().await.unwrap_or_default();
        let messages = ContactRepository::new(conn.clone()).get_messages().await.unwrap_or_default();
        let subscribers = NewsletterRepository::new(conn.clone()).get_subscribers().await.unwrap_or_default();

        let snapshot = serde_json::json!({
            "exported_at": chrono::Utc::now().to_rfc3339(),
            "articles": articles,
            "projects": projects,
            "books": books,
            "skills": skills,
            "timeline": timeline,
            "comments": comments,
            "contact_messages": messages,
            "newsletter_subscribers": subscribers,
        });

        let audit_repo = database::repositories::AuditRepository::new(conn);
        let _ = audit_repo
            .record_event("export_content_json", "full_snapshot", "success")
            .await;

        serde_json::to_string_pretty(&snapshot).map_err(|e| ServerFnError::new(e.to_string()))
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(ToggleArticlePublished, "/api")]
pub async fn toggle_article_published(id: String, published: bool) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::ArticleRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = ArticleRepository::new(conn.clone());
        let uuid = uuid::Uuid::parse_str(&id).map_err(|e| ServerFnError::new(e.to_string()))?;
        repo.set_article_published(uuid, published)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(
            conn,
            if published { "publish_article" } else { "unpublish_article" },
            &id,
        )
        .await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (id, published);
        unreachable!()
    }
}

#[cfg(feature = "ssr")]
#[derive(serde::Serialize)]
struct ContentSnapshot {
    exported_at: String,
    articles: Vec<domain::models::Article>,
    projects: Vec<domain::models::Project>,
    books: Vec<domain::models::Book>,
    skills: Vec<domain::models::Skill>,
    timeline: Vec<domain::models::TimelineItem>,
    comments: Vec<domain::models::ArticleComment>,
    contact_messages: Vec<domain::models::ContactMessage>,
    newsletter_subscribers: Vec<domain::models::NewsletterSubscriber>,
}

#[server(ExportContentRon, "/api")]
pub async fn export_content_ron() -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::{
            ArticleRepository, BookRepository, CommentRepository, ContactRepository,
            NewsletterRepository, PortfolioRepository, ProjectRepository,
        };

        let conn = expect_context::<database::DatabaseConnection>();
        let snapshot = ContentSnapshot {
            exported_at: chrono::Utc::now().to_rfc3339(),
            articles: ArticleRepository::new(conn.clone()).get_all_articles().await.unwrap_or_default(),
            projects: ProjectRepository::new(conn.clone()).get_all_projects().await.unwrap_or_default(),
            books: BookRepository::new(conn.clone()).get_all_books().await.unwrap_or_default(),
            skills: PortfolioRepository::new(conn.clone()).get_skills().await.unwrap_or_default(),
            timeline: PortfolioRepository::new(conn.clone()).get_timeline_items().await.unwrap_or_default(),
            comments: CommentRepository::new(conn.clone()).get_all_comments().await.unwrap_or_default(),
            contact_messages: ContactRepository::new(conn.clone()).get_messages().await.unwrap_or_default(),
            newsletter_subscribers: NewsletterRepository::new(conn.clone()).get_subscribers().await.unwrap_or_default(),
        };

        let audit_repo = database::repositories::AuditRepository::new(conn);
        let _ = audit_repo
            .record_event("export_content_ron", "full_snapshot", "success")
            .await;

        ron::ser::to_string_pretty(&snapshot, ron::ser::PrettyConfig::default())
            .map_err(|e| ServerFnError::new(e.to_string()))
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(UpdateTimelineItem, "/api")]
pub async fn update_timeline_item(
    id: String,
    item_type: String,
    title: String,
    organization: String,
    period: String,
    description: String,
    order_index: i32,
) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::PortfolioRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = PortfolioRepository::new(conn.clone());
        let uuid = uuid::Uuid::parse_str(&id).map_err(|e| ServerFnError::new(e.to_string()))?;
        repo.update_timeline_item(
            uuid,
            &item_type,
            &title,
            &organization,
            &period,
            &description,
            order_index,
        )
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn, "update_timeline_item", &title).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (id, item_type, title, organization, period, description, order_index);
        unreachable!()
    }
}

#[server(UpdateSkill, "/api")]
pub async fn update_skill(
    id: String,
    category: String,
    name: String,
    order_index: i32,
) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::PortfolioRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = PortfolioRepository::new(conn.clone());
        let uuid = uuid::Uuid::parse_str(&id).map_err(|e| ServerFnError::new(e.to_string()))?;
        repo.update_skill(uuid, &category, &name, order_index)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn, "update_skill", &name).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (id, category, name, order_index);
        unreachable!()
    }
}

#[server(GetSiteConfigRon, "/api")]
pub async fn get_site_config_ron() -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let path = std::path::Path::new("content/site_config.ron");
        if path.exists() {
            std::fs::read_to_string(path).map_err(|e| ServerFnError::new(e.to_string()))
        } else {
            let cfg = config::SiteConfig::default();
            ron::ser::to_string_pretty(&cfg, ron::ser::PrettyConfig::default())
                .map_err(|e| ServerFnError::new(e.to_string()))
        }
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(UpdateSiteConfigRon, "/api")]
pub async fn update_site_config_ron(ron_content: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        // Validate RON against SiteConfig schema before writing so malformed edits never break the site.
        let parsed: config::SiteConfig = ron::from_str(&ron_content)
            .map_err(|e| ServerFnError::new(format!("Invalid SiteConfig RON: {}", e)))?;
        let pretty = ron::ser::to_string_pretty(&parsed, ron::ser::PrettyConfig::default())
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        std::fs::create_dir_all("content").map_err(|e| ServerFnError::new(e.to_string()))?;
        std::fs::write("content/site_config.ron", pretty)
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let conn = expect_context::<database::DatabaseConnection>();
        invalidate_and_reindex(conn, "update_site_config", "content/site_config.ron").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = ron_content;
        unreachable!()
    }
}

#[server(GetAboutMarkdown, "/api")]
pub async fn get_about_markdown() -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let path = std::path::Path::new("content/about.md");
        if path.exists() {
            std::fs::read_to_string(path).map_err(|e| ServerFnError::new(e.to_string()))
        } else {
            Ok(String::new())
        }
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(UpdateAboutMarkdown, "/api")]
pub async fn update_about_markdown(markdown_content: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        std::fs::create_dir_all("content").map_err(|e| ServerFnError::new(e.to_string()))?;
        std::fs::write("content/about.md", &markdown_content)
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let conn = expect_context::<database::DatabaseConnection>();
        invalidate_and_reindex(conn, "update_about_markdown", "content/about.md").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = markdown_content;
        unreachable!()
    }
}

#[server(GetHomeConfigRon, "/api")]
pub async fn get_home_config_ron() -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let path = std::path::Path::new("content/home.ron");
        if path.exists() {
            std::fs::read_to_string(path).map_err(|e| ServerFnError::new(e.to_string()))
        } else {
            let cfg = domain::models::HomeConfig::default();
            ron::ser::to_string_pretty(&cfg, ron::ser::PrettyConfig::default())
                .map_err(|e| ServerFnError::new(e.to_string()))
        }
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(UpdateHomeConfigRon, "/api")]
pub async fn update_home_config_ron(ron_content: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let parsed: domain::models::HomeConfig = ron::from_str(&ron_content)
            .map_err(|e| ServerFnError::new(format!("Invalid HomeConfig RON: {}", e)))?;
        let pretty = ron::ser::to_string_pretty(&parsed, ron::ser::PrettyConfig::default())
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        std::fs::create_dir_all("content").map_err(|e| ServerFnError::new(e.to_string()))?;
        std::fs::write("content/home.ron", pretty)
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let conn = expect_context::<database::DatabaseConnection>();
        invalidate_and_reindex(conn, "update_home_config", "content/home.ron").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = ron_content;
        unreachable!()
    }
}

#[server(GetUsesConfigRon, "/api")]
pub async fn get_uses_config_ron() -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let path = std::path::Path::new("content/uses.ron");
        if path.exists() {
            std::fs::read_to_string(path).map_err(|e| ServerFnError::new(e.to_string()))
        } else {
            let cfg = domain::models::UsesConfig::default();
            ron::ser::to_string_pretty(&cfg, ron::ser::PrettyConfig::default())
                .map_err(|e| ServerFnError::new(e.to_string()))
        }
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(UpdateUsesConfigRon, "/api")]
pub async fn update_uses_config_ron(ron_content: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let parsed: domain::models::UsesConfig = ron::from_str(&ron_content)
            .map_err(|e| ServerFnError::new(format!("Invalid UsesConfig RON: {}", e)))?;
        let pretty = ron::ser::to_string_pretty(&parsed, ron::ser::PrettyConfig::default())
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        std::fs::create_dir_all("content").map_err(|e| ServerFnError::new(e.to_string()))?;
        std::fs::write("content/uses.ron", pretty)
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let conn = expect_context::<database::DatabaseConnection>();
        invalidate_and_reindex(conn, "update_uses_config", "content/uses.ron").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = ron_content;
        unreachable!()
    }
}

#[server(GetThemeConfigRon, "/api")]
pub async fn get_theme_config_ron() -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let path = std::path::Path::new("content/theme.ron");
        if path.exists() {
            std::fs::read_to_string(path).map_err(|e| ServerFnError::new(e.to_string()))
        } else {
            let cfg = domain::models::ThemeConfig::default();
            ron::ser::to_string_pretty(&cfg, ron::ser::PrettyConfig::default())
                .map_err(|e| ServerFnError::new(e.to_string()))
        }
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(UpdateThemeConfigRon, "/api")]
pub async fn update_theme_config_ron(ron_content: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let parsed: domain::models::ThemeConfig = ron::from_str(&ron_content)
            .map_err(|e| ServerFnError::new(format!("Invalid ThemeConfig RON: {}", e)))?;
        if parsed.presets.is_empty() {
            return Err(ServerFnError::new("ThemeConfig must include at least one preset."));
        }
        let pretty = ron::ser::to_string_pretty(&parsed, ron::ser::PrettyConfig::default())
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        std::fs::create_dir_all("content").map_err(|e| ServerFnError::new(e.to_string()))?;
        std::fs::write("content/theme.ron", pretty)
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let conn = expect_context::<database::DatabaseConnection>();
        invalidate_and_reindex(conn, "update_theme_config", "content/theme.ron").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = ron_content;
        unreachable!()
    }
}

#[server(UpdateThemeStructured, "/api")]
pub async fn update_theme_structured(config: domain::models::ThemeConfig) -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        if config.presets.is_empty() {
            return Err(ServerFnError::new("ThemeConfig must include at least one preset."));
        }
        let pretty = ron::ser::to_string_pretty(&config, ron::ser::PrettyConfig::default())
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        std::fs::create_dir_all("content").map_err(|e| ServerFnError::new(e.to_string()))?;
        std::fs::write("content/theme.ron", &pretty)
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let conn = expect_context::<database::DatabaseConnection>();
        invalidate_and_reindex(conn, "update_theme_studio", "content/theme.ron").await;
        Ok(pretty)
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = config;
        unreachable!()
    }
}

#[server(ResetThemeConfig, "/api")]
pub async fn reset_theme_config() -> Result<domain::models::ThemeConfig, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let defaults = domain::models::ThemeConfig::default();
        let pretty = ron::ser::to_string_pretty(&defaults, ron::ser::PrettyConfig::default())
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        std::fs::create_dir_all("content").map_err(|e| ServerFnError::new(e.to_string()))?;
        std::fs::write("content/theme.ron", pretty)
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let conn = expect_context::<database::DatabaseConnection>();
        invalidate_and_reindex(conn, "reset_theme_config", "content/theme.ron").await;
        Ok(defaults)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetResumeConfigRon, "/api")]
pub async fn get_resume_config_ron() -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let path = std::path::Path::new("content/resume.ron");
        if path.exists() {
            std::fs::read_to_string(path).map_err(|e| ServerFnError::new(e.to_string()))
        } else {
            Ok("Resume(\n    summary: \"\",\n)".to_string())
        }
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(UpdateResumeConfigRon, "/api")]
pub async fn update_resume_config_ron(ron_content: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let _: ron::Value = ron::from_str(&ron_content)
            .map_err(|e| ServerFnError::new(format!("Invalid Resume RON syntax: {}", e)))?;
        std::fs::create_dir_all("content").map_err(|e| ServerFnError::new(e.to_string()))?;
        std::fs::write("content/resume.ron", &ron_content)
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let conn = expect_context::<database::DatabaseConnection>();
        invalidate_and_reindex(conn, "update_resume_config", "content/resume.ron").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = ron_content;
        unreachable!()
    }
}

#[cfg(feature = "ssr")]
fn validate_safe_slug(input: &str, label: &str) -> Result<(), ServerFnError> {
    if input.is_empty()
        || input.contains("..")
        || input.contains('/')
        || input.contains('\\')
        || !input
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(ServerFnError::new(format!(
            "Invalid {}: use only letters, digits, hyphens, and underscores.",
            label
        )));
    }
    Ok(())
}

#[server(GetBookChapterMarkdown, "/api")]
pub async fn get_book_chapter_markdown(
    book_slug: String,
    chapter_slug: String,
) -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        validate_safe_slug(&book_slug, "book slug")?;
        validate_safe_slug(&chapter_slug, "chapter slug")?;
        let path = std::path::PathBuf::from("content/books")
            .join(&book_slug)
            .join(format!("{}.md", chapter_slug));
        if !path.exists() {
            return Err(ServerFnError::new("Chapter markdown file not found."));
        }
        std::fs::read_to_string(&path).map_err(|e| ServerFnError::new(e.to_string()))
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (book_slug, chapter_slug);
        unreachable!()
    }
}

#[server(SaveBookChapterMarkdown, "/api")]
pub async fn save_book_chapter_markdown(
    book_slug: String,
    chapter_slug: String,
    markdown_content: String,
) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        validate_safe_slug(&book_slug, "book slug")?;
        validate_safe_slug(&chapter_slug, "chapter slug")?;
        let dir = std::path::PathBuf::from("content/books").join(&book_slug);
        std::fs::create_dir_all(&dir).map_err(|e| ServerFnError::new(e.to_string()))?;
        let chapter_path = dir.join(format!("{}.md", chapter_slug));
        std::fs::write(&chapter_path, &markdown_content)
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        // Ensure chapter is listed in book.ron if book.ron exists
        let meta_path = dir.join("book.ron");
        if meta_path.exists() {
            if let Ok(raw) = std::fs::read_to_string(&meta_path) {
                if let Ok(mut meta) = ron::from_str::<domain::models::BookMeta>(&raw) {
                    if !meta.chapters.iter().any(|c| c == &chapter_slug) {
                        meta.chapters.push(chapter_slug.clone());
                        if let Ok(pretty) =
                            ron::ser::to_string_pretty(&meta, ron::ser::PrettyConfig::default())
                        {
                            let _ = std::fs::write(&meta_path, pretty);
                        }
                    }
                }
            }
        }
        let conn = expect_context::<database::DatabaseConnection>();
        invalidate_and_reindex(
            conn,
            "save_book_chapter",
            &format!("{}/{}", book_slug, chapter_slug),
        )
        .await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (book_slug, chapter_slug, markdown_content);
        unreachable!()
    }
}

#[server(DeleteBookChapter, "/api")]
pub async fn delete_book_chapter(
    book_slug: String,
    chapter_slug: String,
) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        validate_safe_slug(&book_slug, "book slug")?;
        validate_safe_slug(&chapter_slug, "chapter slug")?;
        let dir = std::path::PathBuf::from("content/books").join(&book_slug);
        let chapter_path = dir.join(format!("{}.md", chapter_slug));
        if chapter_path.exists() {
            std::fs::remove_file(&chapter_path).map_err(|e| ServerFnError::new(e.to_string()))?;
        }
        let meta_path = dir.join("book.ron");
        if meta_path.exists() {
            if let Ok(raw) = std::fs::read_to_string(&meta_path) {
                if let Ok(mut meta) = ron::from_str::<domain::models::BookMeta>(&raw) {
                    meta.chapters.retain(|c| c != &chapter_slug);
                    if let Ok(pretty) =
                        ron::ser::to_string_pretty(&meta, ron::ser::PrettyConfig::default())
                    {
                        let _ = std::fs::write(&meta_path, pretty);
                    }
                }
            }
        }
        let conn = expect_context::<database::DatabaseConnection>();
        invalidate_and_reindex(
            conn,
            "delete_book_chapter",
            &format!("{}/{}", book_slug, chapter_slug),
        )
        .await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (book_slug, chapter_slug);
        unreachable!()
    }
}

#[server(GetAdminUsers, "/api")]
pub async fn get_admin_users() -> Result<Vec<domain::models::AdminUserSummary>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = database::repositories::UserRepository::new(conn);
        let users = repo
            .get_all_users()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(users
            .into_iter()
            .map(|u| domain::models::AdminUserSummary {
                id: u.id,
                email: u.email,
                role: u.role,
                created_at: u.created_at,
                updated_at: u.updated_at,
            })
            .collect())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(CreateAdminUser, "/api")]
pub async fn create_admin_user(
    email: String,
    password: String,
    role: String,
) -> Result<domain::models::AdminUserSummary, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let clean_email = email.trim().to_lowercase();
        if clean_email.is_empty() || !clean_email.contains('@') {
            return Err(ServerFnError::new("Please enter a valid email address."));
        }
        if password.len() < 8 {
            return Err(ServerFnError::new("Password must be at least 8 characters."));
        }
        let clean_role = match role.trim().to_lowercase().as_str() {
            "admin" => "admin",
            "editor" => "editor",
            "viewer" => "viewer",
            _ => return Err(ServerFnError::new("Role must be admin, editor, or viewer.")),
        };
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = database::repositories::UserRepository::new(conn.clone());
        if repo
            .get_user_by_email(&clean_email)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?
            .is_some()
        {
            return Err(ServerFnError::new("A user with this email already exists."));
        }
        let hash = auth::crypto::hash_password(&password)
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let created = repo
            .add_user(&clean_email, &hash, clean_role)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let audit = database::repositories::AuditRepository::new(conn);
        let _ = audit.record_event("create_user", &clean_email, "success").await;
        Ok(domain::models::AdminUserSummary {
            id: created.id,
            email: created.email,
            role: created.role,
            created_at: created.created_at,
            updated_at: created.updated_at,
        })
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (email, password, role);
        unreachable!()
    }
}

#[server(UpdateAdminUser, "/api")]
pub async fn update_admin_user(
    id: String,
    email: String,
    role: String,
    new_password: Option<String>,
) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let uid = uuid::Uuid::parse_str(id.trim())
            .map_err(|_| ServerFnError::new("Invalid user ID."))?;
        let clean_email = email.trim().to_lowercase();
        if clean_email.is_empty() || !clean_email.contains('@') {
            return Err(ServerFnError::new("Please enter a valid email address."));
        }
        let clean_role = match role.trim().to_lowercase().as_str() {
            "admin" => "admin",
            "editor" => "editor",
            "viewer" => "viewer",
            _ => return Err(ServerFnError::new("Role must be admin, editor, or viewer.")),
        };
        let hash_opt = match new_password.as_deref().map(str::trim) {
            Some(pw) if !pw.is_empty() => {
                if pw.len() < 8 {
                    return Err(ServerFnError::new("New password must be at least 8 characters."));
                }
                Some(
                    auth::crypto::hash_password(pw)
                        .map_err(|e| ServerFnError::new(e.to_string()))?,
                )
            }
            _ => None,
        };
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = database::repositories::UserRepository::new(conn.clone());
        repo.update_user(uid, &clean_email, clean_role, hash_opt.as_deref())
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let audit = database::repositories::AuditRepository::new(conn);
        let _ = audit.record_event("update_user", &clean_email, "success").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (id, email, role, new_password);
        unreachable!()
    }
}

#[server(DeleteAdminUser, "/api")]
pub async fn delete_admin_user(id: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let current_admin = crate::auth::verify_admin_claims().await?;
        let uid = uuid::Uuid::parse_str(id.trim())
            .map_err(|_| ServerFnError::new("Invalid user ID."))?;
        if current_admin.sub == uid.to_string() {
            return Err(ServerFnError::new("You cannot delete your own active admin account."));
        }
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = database::repositories::UserRepository::new(conn.clone());
        let all_users = repo
            .get_all_users()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let target_is_admin = all_users
            .iter()
            .any(|u| u.id == uid && u.role.eq_ignore_ascii_case("admin"));
        let admin_count = all_users
            .iter()
            .filter(|u| u.role.eq_ignore_ascii_case("admin"))
            .count();
        if target_is_admin && admin_count <= 1 {
            return Err(ServerFnError::new("Cannot delete the last remaining admin account."));
        }
        repo.delete_user(uid)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let audit = database::repositories::AuditRepository::new(conn);
        let _ = audit.record_event("delete_user", &id, "success").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = id;
        unreachable!()
    }
}

#[server(DeleteAuditLog, "/api")]
pub async fn delete_audit_log(id: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = database::repositories::AuditRepository::new(conn);
        repo.delete_log(&id)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = id;
        unreachable!()
    }
}

#[server(ClearAuditLogs, "/api")]
pub async fn clear_audit_logs() -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = database::repositories::AuditRepository::new(conn);
        repo.clear_logs()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}
