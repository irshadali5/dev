use leptos::*;
use domain::models::Article;
#[cfg(feature = "ssr")]
use crate::auth::verify_admin;

#[cfg(feature = "ssr")]
async fn invalidate_and_reindex(conn: database::DatabaseConnection) {
    shared::MemoryCache::invalidate_all();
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
        let repo = PortfolioRepository::new(conn);
        repo.add_timeline_item(&item_type, &title, &organization, &period, &description, order_index)
            .await.map_err(|e| ServerFnError::new(e.to_string()))?;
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
        let repo = PortfolioRepository::new(conn);
        let uuid = uuid::Uuid::parse_str(&id).map_err(|e| ServerFnError::new(e.to_string()))?;
        repo.delete_timeline_item(uuid).await.map_err(|e| ServerFnError::new(e.to_string()))?;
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
        let repo = PortfolioRepository::new(conn);
        repo.add_skill(&category, &name, order_index)
            .await.map_err(|e| ServerFnError::new(e.to_string()))?;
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
        let repo = PortfolioRepository::new(conn);
        let uuid = uuid::Uuid::parse_str(&id).map_err(|e| ServerFnError::new(e.to_string()))?;
        repo.delete_skill(uuid).await.map_err(|e| ServerFnError::new(e.to_string()))?;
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
        invalidate_and_reindex(conn).await;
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
        invalidate_and_reindex(conn).await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(AddArticle, "/api")]
pub async fn add_article(slug: String, title: String, description: String, body: String, published: bool) -> Result<(), ServerFnError> {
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
        repo.add_article(&final_slug, &title, &description, &html_body, published, author_id)
            .await.map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn).await;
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
        invalidate_and_reindex(conn).await;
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
        invalidate_and_reindex(conn).await;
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
        invalidate_and_reindex(conn).await;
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
pub async fn update_article(id: String, slug: String, title: String, description: String, body: String, published: bool) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::ArticleRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = ArticleRepository::new(conn.clone());
        let uuid = uuid::Uuid::parse_str(&id).map_err(|e| ServerFnError::new(e.to_string()))?;
        let html_body = markdown::MarkdownService::parse_to_html(&body);
        repo.update_article(uuid, &slug, &title, &description, &html_body, published)
            .await.map_err(|e| ServerFnError::new(e.to_string()))?;
        invalidate_and_reindex(conn).await;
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
        invalidate_and_reindex(conn).await;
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
        invalidate_and_reindex(conn).await;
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
