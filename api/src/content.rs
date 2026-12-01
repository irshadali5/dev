use leptos::*;
use domain::models::{Article, Book, Project, Skill, TimelineItem};
#[cfg(feature = "ssr")]
use crate::auth::enforce_rate_limit;

#[cfg(feature = "ssr")]
fn validate_path_segment<'a>(segment: &'a str, label: &str) -> Result<&'a str, ServerFnError> {
    use std::path::{Component, Path};

    let trimmed = segment.trim();
    if trimmed.is_empty()
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('\0')
        || trimmed == "."
        || trimmed == ".."
    {
        return Err(ServerFnError::new(format!("Invalid {}", label)));
    }

    let mut components = Path::new(trimmed).components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(_)), None) => Ok(trimmed),
        _ => Err(ServerFnError::new(format!("Invalid {}", label))),
    }
}

#[server(GetProjects, "/api")]
pub async fn get_projects() -> Result<Vec<Project>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use portfolio::service::PortfolioService;

        let conn = expect_context::<database::DatabaseConnection>();
        let service = PortfolioService::new(conn);

        let projects = service
            .get_all_projects()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(projects)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetProject, "/api")]
pub async fn get_project(slug: String) -> Result<Project, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use portfolio::service::PortfolioService;

        let conn = expect_context::<database::DatabaseConnection>();
        let service = PortfolioService::new(conn);

        let project = service
            .get_project_by_slug(&slug)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?
            .ok_or_else(|| ServerFnError::new("Project not found".to_string()))?;

        Ok(project)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetBooks, "/api")]
pub async fn get_books() -> Result<Vec<Book>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let conn = expect_context::<database::DatabaseConnection>();
        let service = books::service::BookService::new(conn);
        let mut books = service.get_reading_list().await.unwrap_or_default();

        // Merge filesystem books in content/books/
        if let Ok(fs_books) = service.list_books(std::path::Path::new("content/books")) {
            for b in fs_books {
                if !books.iter().any(|existing| existing.slug == b.slug) {
                    books.push(Book {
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

        Ok(books)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetBookManifest, "/api")]
pub async fn get_book_manifest(slug: String) -> Result<domain::models::BookMeta, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let safe_slug = validate_path_segment(&slug, "book slug")?;
        let file_path = std::path::Path::new("content/books")
            .join(safe_slug)
            .join("book.ron");
        if !file_path.is_file() {
            return Err(ServerFnError::new("Book manifest not found"));
        }
        let ron_content =
            std::fs::read_to_string(file_path).map_err(|e| ServerFnError::new(e.to_string()))?;
        let metadata: domain::models::BookMeta =
            ron::de::from_str(&ron_content).map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(metadata)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetBookChapter, "/api")]
pub async fn get_book_chapter(
    book_slug: String,
    chapter_file: String,
) -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let safe_slug = validate_path_segment(&book_slug, "book slug")?;
        let safe_chapter = validate_path_segment(&chapter_file, "chapter filename")?;
        if !safe_chapter.ends_with(".md") {
            return Err(ServerFnError::new("Invalid chapter filename"));
        }

        let file_path = std::path::Path::new("content/books")
            .join(safe_slug)
            .join(safe_chapter);
        if !file_path.is_file() {
            return Err(ServerFnError::new("Chapter not found"));
        }
        let md_content =
            std::fs::read_to_string(file_path).map_err(|e| ServerFnError::new(e.to_string()))?;

        // Strip frontmatter
        let content = if let Some(stripped) = md_content.strip_prefix("---") {
            if let Some(end_idx) = stripped.find("---") {
                &stripped[end_idx + 3..]
            } else {
                &md_content
            }
        } else {
            &md_content
        };

        let html_output = markdown::MarkdownService::parse_to_html(content.trim());
        Ok(html_output)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetArticles, "/api")]
pub async fn get_articles() -> Result<Vec<Article>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use articles::service::ArticleService;

        let conn = expect_context::<database::DatabaseConnection>();
        let service = ArticleService::new(conn);
        let articles = service
            .get_all_articles()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(articles)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetArticle, "/api")]
pub async fn get_article(slug: String) -> Result<(Article, i64), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use articles::service::ArticleService;

        let conn = expect_context::<database::DatabaseConnection>();
        let service = ArticleService::new(conn.clone());
        let article = service
            .get_article(&slug)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        let analytics = analytics::AnalyticsService::new(conn);
        let views = analytics.get_view_count(&slug).await.unwrap_or(0);

        Ok((article, views))
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetArticleLikes, "/api")]
pub async fn get_article_likes(slug: String) -> Result<u64, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use database::repositories::ArticleRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = ArticleRepository::new(conn);
        repo.get_likes(&slug)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = slug;
        unreachable!()
    }
}

#[server(LikeArticle, "/api")]
pub async fn like_article(slug: String) -> Result<u64, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        if !enforce_rate_limit("like", 30, 60) {
            return Err(ServerFnError::new(
                "Rate limit exceeded. Please slow down.".to_string(),
            ));
        }
        use database::repositories::ArticleRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = ArticleRepository::new(conn);
        repo.increment_likes(&slug)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = slug;
        unreachable!()
    }
}

#[server(GetTimeline, "/api")]
pub async fn get_timeline() -> Result<Vec<TimelineItem>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use database::repositories::PortfolioRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = PortfolioRepository::new(conn);
        let items = repo
            .get_timeline_items()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(items)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetSkills, "/api")]
pub async fn get_skills() -> Result<Vec<Skill>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use database::repositories::PortfolioRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = PortfolioRepository::new(conn);
        let skills = repo
            .get_skills()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(skills)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetSiteProfile, "/api")]
pub async fn get_site_profile() -> Result<domain::models::SiteProfile, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let cfg = config::SiteConfig::load();
        Ok(domain::models::SiteProfile {
            title: cfg.title,
            short_name: cfg.short_name,
            tagline: cfg.tagline,
            author: cfg.author,
            handle: cfg.handle,
            role: cfg.role,
            email: cfg.email,
            bio: cfg.bio,
            site_url: cfg.site_url,
            github_url: cfg.github_url,
            linkedin_url: cfg.linkedin_url,
            twitter_url: cfg.twitter_url,
            twitter_handle: cfg.twitter_handle,
        })
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetAboutHtml, "/api")]
pub async fn get_about_html() -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let path = std::path::Path::new("content/about.md");
        if path.exists() {
            let md =
                std::fs::read_to_string(path).map_err(|e| ServerFnError::new(e.to_string()))?;
            Ok(markdown::MarkdownService::parse_to_html(&md))
        } else {
            Ok(
                "<p>About content not configured yet. Add <code>content/about.md</code>.</p>"
                    .to_string(),
            )
        }
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetResumeSummary, "/api")]
pub async fn get_resume_summary() -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        #[derive(serde::Deserialize)]
        struct ResumeSummaryOnly {
            #[serde(default)]
            summary: String,
        }
        let path = std::path::Path::new("content/resume.ron");
        if path.exists() {
            let raw =
                std::fs::read_to_string(path).map_err(|e| ServerFnError::new(e.to_string()))?;
            if let Ok(parsed) = ron::from_str::<ResumeSummaryOnly>(&raw) {
                return Ok(parsed.summary);
            }
        }
        Ok(String::new())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetUsesConfig, "/api")]
pub async fn get_uses_config() -> Result<domain::models::UsesConfig, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let path = std::path::Path::new("content/uses.ron");
        if path.exists() {
            let raw =
                std::fs::read_to_string(path).map_err(|e| ServerFnError::new(e.to_string()))?;
            let parsed: domain::models::UsesConfig =
                ron::from_str(&raw).map_err(|e| ServerFnError::new(e.to_string()))?;
            return Ok(parsed);
        }
        Ok(domain::models::UsesConfig::default())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetHomeConfig, "/api")]
pub async fn get_home_config() -> Result<domain::models::HomeConfig, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let path = std::path::Path::new("content/home.ron");
        if path.exists() {
            let raw =
                std::fs::read_to_string(path).map_err(|e| ServerFnError::new(e.to_string()))?;
            let parsed: domain::models::HomeConfig =
                ron::from_str(&raw).map_err(|e| ServerFnError::new(e.to_string()))?;
            return Ok(parsed);
        }
        Ok(domain::models::HomeConfig::default())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetThemeConfig, "/api")]
pub async fn get_theme_config() -> Result<domain::models::ThemeConfig, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let path = std::path::Path::new("content/theme.ron");
        if path.exists() {
            let raw =
                std::fs::read_to_string(path).map_err(|e| ServerFnError::new(e.to_string()))?;
            let parsed: domain::models::ThemeConfig =
                ron::from_str(&raw).map_err(|e| ServerFnError::new(e.to_string()))?;
            return Ok(parsed);
        }
        Ok(domain::models::ThemeConfig::default())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}
