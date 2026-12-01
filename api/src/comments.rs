use leptos::*;
#[cfg(feature = "ssr")]
use crate::auth::{enforce_rate_limit, verify_admin};

#[server(GetArticleComments, "/api")]
pub async fn get_article_comments(
    slug: String,
) -> Result<Vec<domain::models::ArticleComment>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use database::repositories::CommentRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = CommentRepository::new(conn);
        let mut comments = repo
            .get_approved_comments(&slug)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        for c in &mut comments {
            c.author_email.clear();
        }
        Ok(comments)
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = slug;
        unreachable!()
    }
}

#[server(PostArticleComment, "/api")]
pub async fn post_article_comment(
    slug: String,
    author_name: String,
    author_email: String,
    body: String,
    website: String,
) -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        if !website.trim().is_empty() {
            return Ok("Comment submitted for moderation.".to_string());
        }
        if !enforce_rate_limit("comment", 5, 300) {
            return Err(ServerFnError::new(
                "Too many comments submitted. Please wait a few minutes.".to_string(),
            ));
        }
        let name = author_name.trim();
        let email = author_email.trim();
        let text = body.trim();
        if name.is_empty() || text.is_empty() {
            return Err(ServerFnError::new(
                "Name and comment body are required.".to_string(),
            ));
        }
        if name.len() > 80 || email.len() > 120 || text.len() > 2000 {
            return Err(ServerFnError::new(
                "Comment exceeds maximum allowed length.".to_string(),
            ));
        }

        use database::repositories::CommentRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = CommentRepository::new(conn);
        repo.add_comment(&slug, name, email, text)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok("Comment submitted and awaiting moderation.".to_string())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (slug, author_name, author_email, body, website);
        unreachable!()
    }
}

#[server(GetAdminComments, "/api")]
pub async fn get_admin_comments() -> Result<Vec<domain::models::ArticleComment>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::CommentRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = CommentRepository::new(conn);
        repo.get_all_comments()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(ApproveComment, "/api")]
pub async fn approve_comment(id: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::CommentRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = CommentRepository::new(conn.clone());
        repo.approve_comment(&id)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let audit = database::repositories::AuditRepository::new(conn);
        let _ = audit.record_event("approve_comment", &id, "success").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = id;
        unreachable!()
    }
}

#[server(DeleteComment, "/api")]
pub async fn delete_comment(id: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::CommentRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = CommentRepository::new(conn.clone());
        repo.delete_comment(&id)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let audit = database::repositories::AuditRepository::new(conn);
        let _ = audit.record_event("delete_comment", &id, "success").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = id;
        unreachable!()
    }
}

#[server(CreateAdminComment, "/api")]
pub async fn create_admin_comment(
    article_slug: String,
    author_name: String,
    author_email: String,
    body: String,
    approved: bool,
) -> Result<domain::models::ArticleComment, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        crate::auth::verify_admin().await?;
        if article_slug.trim().is_empty() || author_name.trim().is_empty() || body.trim().is_empty() {
            return Err(ServerFnError::new("Article slug, author name, and comment body are required."));
        }
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = database::repositories::CommentRepository::new(conn.clone());
        let mut created = repo
            .add_comment(
                article_slug.trim(),
                author_name.trim(),
                author_email.trim(),
                body.trim(),
            )
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        if approved {
            repo.approve_comment(&created.id)
                .await
                .map_err(|e| ServerFnError::new(e.to_string()))?;
            created.approved = true;
        }
        let audit = database::repositories::AuditRepository::new(conn);
        let _ = audit.record_event("create_comment", &created.article_slug, "success").await;
        Ok(created)
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (article_slug, author_name, author_email, body, approved);
        unreachable!()
    }
}

#[server(UpdateAdminComment, "/api")]
pub async fn update_admin_comment(
    id: String,
    author_name: String,
    body: String,
    approved: bool,
) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        crate::auth::verify_admin().await?;
        if author_name.trim().is_empty() || body.trim().is_empty() {
            return Err(ServerFnError::new("Author name and comment body cannot be empty."));
        }
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = database::repositories::CommentRepository::new(conn.clone());
        repo.update_comment(&id, author_name.trim(), body.trim(), approved)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let audit = database::repositories::AuditRepository::new(conn);
        let _ = audit.record_event("update_comment", &id, "success").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (id, author_name, body, approved);
        unreachable!()
    }
}
