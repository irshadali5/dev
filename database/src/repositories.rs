use crate::{sql_escape, DatabaseConnection};
use chrono::{DateTime, Utc};
use domain::models::{
    Article, ArticleComment, AuditLogEntry, Book, ContactMessage, NewsletterSubscriber,
    PasskeyRecord, Project, Skill, TimelineItem, User,
};
use std::error::Error;
use uuid::Uuid;

type DbResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

fn parse_uuid(raw: &str) -> Uuid {
    Uuid::parse_str(raw).unwrap_or_else(|_| Uuid::new_v4())
}

fn parse_dt(raw: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(raw)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

fn non_empty(opt: Option<String>) -> Option<String> {
    opt.filter(|s| !s.is_empty())
}

pub struct UserRepository {
    conn: DatabaseConnection,
}

impl UserRepository {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }

    fn parse_user_row(row: &stoolap::ResultRow, fallback_id: Option<Uuid>) -> DbResult<User> {
        let id_str: String = row.get(0)?;
        let email: String = row.get(1)?;
        let password_hash: String = row.get(2)?;
        let role: String = row.get(3)?;
        let created_at_str: String = row.get(4)?;
        let updated_at_str: String = row.get(5)?;

        let id = Uuid::parse_str(&id_str).unwrap_or_else(|_| fallback_id.unwrap_or_else(Uuid::new_v4));

        Ok(User {
            id,
            email,
            password_hash,
            role,
            created_at: parse_dt(&created_at_str),
            updated_at: parse_dt(&updated_at_str),
        })
    }

    pub async fn get_user_by_email(&self, email: &str) -> DbResult<Option<User>> {
        let db = self.conn.inner();
        let query_sql = format!(
            "SELECT id, email, password_hash, role, created_at, updated_at FROM users WHERE email = '{}' LIMIT 1",
            sql_escape(email)
        );
        let mut rows = db.query(&query_sql, ())?;
        if let Some(row_res) = rows.next() {
            let row = row_res?;
            return Ok(Some(Self::parse_user_row(&row, None)?));
        }
        Ok(None)
    }

    pub async fn add_user(&self, email: &str, password_hash: &str, role: &str) -> DbResult<User> {
        let db = self.conn.inner();
        let id = Uuid::new_v4();
        let now = Utc::now();
        let now_str = now.to_rfc3339();

        let sql = format!(
            "INSERT INTO users (id, email, password_hash, role, created_at, updated_at) VALUES ('{}', '{}', '{}', '{}', '{}', '{}')",
            id,
            sql_escape(email),
            sql_escape(password_hash),
            sql_escape(role),
            now_str,
            now_str
        );
        db.execute(&sql, ())?;

        Ok(User {
            id,
            email: email.to_string(),
            password_hash: password_hash.to_string(),
            role: role.to_string(),
            created_at: now,
            updated_at: now,
        })
    }

    pub async fn get_user_by_id(&self, id: Uuid) -> DbResult<Option<User>> {
        let db = self.conn.inner();
        let query_sql = format!(
            "SELECT id, email, password_hash, role, created_at, updated_at FROM users WHERE id = '{}' LIMIT 1",
            id
        );
        let mut rows = db.query(&query_sql, ())?;
        if let Some(row_res) = rows.next() {
            let row = row_res?;
            return Ok(Some(Self::parse_user_row(&row, Some(id))?));
        }
        Ok(None)
    }

    pub async fn update_password_hash(&self, id: Uuid, password_hash: &str) -> DbResult<()> {
        let db = self.conn.inner();
        let now_str = Utc::now().to_rfc3339();
        let sql = format!(
            "UPDATE users SET password_hash = '{}', updated_at = '{}' WHERE id = '{}'",
            sql_escape(password_hash),
            now_str,
            id
        );
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn get_all_users(&self) -> DbResult<Vec<User>> {
        let db = self.conn.inner();
        let rows = db.query(
            "SELECT id, email, password_hash, role, created_at, updated_at FROM users ORDER BY created_at DESC",
            (),
        )?;
        let mut users = Vec::new();
        for row_res in rows {
            let row = row_res?;
            users.push(Self::parse_user_row(&row, None)?);
        }
        Ok(users)
    }

    pub async fn update_user(
        &self,
        id: Uuid,
        email: &str,
        role: &str,
        new_password_hash: Option<&str>,
    ) -> DbResult<()> {
        let db = self.conn.inner();
        let now_str = Utc::now().to_rfc3339();
        let sql = if let Some(hash) = new_password_hash {
            format!(
                "UPDATE users SET email = '{}', role = '{}', password_hash = '{}', updated_at = '{}' WHERE id = '{}'",
                sql_escape(email.trim()),
                sql_escape(role.trim()),
                sql_escape(hash),
                now_str,
                id
            )
        } else {
            format!(
                "UPDATE users SET email = '{}', role = '{}', updated_at = '{}' WHERE id = '{}'",
                sql_escape(email.trim()),
                sql_escape(role.trim()),
                now_str,
                id
            )
        };
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn delete_user(&self, id: Uuid) -> DbResult<()> {
        let db = self.conn.inner();
        let sql = format!("DELETE FROM users WHERE id = '{}'", id);
        db.execute(&sql, ())?;
        Ok(())
    }
}

pub struct ArticleRepository {
    conn: DatabaseConnection,
}

impl ArticleRepository {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }

    fn parse_article_row(row: &stoolap::ResultRow) -> DbResult<Article> {
        let id_str: String = row.get(0)?;
        let slug: String = row.get(1)?;
        let title: String = row.get(2)?;
        let description = non_empty(row.get(3).ok());
        let body: String = row.get(4)?;
        let published: i64 = row.get(5)?;
        let author_id_str: String = row.get(6)?;
        let created_at_str: String = row.get(7)?;
        let updated_at_str: String = row.get(8)?;
        let tags_str: Option<String> = row.get(9).ok();

        let tags = tags_str
            .and_then(|s| {
                ron::from_str::<Vec<String>>(&s)
                    .ok()
                    .or_else(|| serde_json::from_str::<Vec<String>>(&s).ok())
            })
            .unwrap_or_default();

        Ok(Article {
            id: parse_uuid(&id_str),
            slug,
            title,
            description,
            body,
            published: published != 0,
            author_id: parse_uuid(&author_id_str),
            created_at: parse_dt(&created_at_str),
            updated_at: parse_dt(&updated_at_str),
            tags,
        })
    }

    pub async fn get_published_articles(&self) -> DbResult<Vec<Article>> {
        self.get_articles_filtered(true).await
    }

    pub async fn get_all_articles(&self) -> DbResult<Vec<Article>> {
        self.get_articles_filtered(false).await
    }

    async fn get_articles_filtered(&self, published_only: bool) -> DbResult<Vec<Article>> {
        let db = self.conn.inner();
        let sql = if published_only {
            "SELECT id, slug, title, description, body, published, author_id, created_at, updated_at, tags FROM articles WHERE published = 1 ORDER BY created_at DESC"
        } else {
            "SELECT id, slug, title, description, body, published, author_id, created_at, updated_at, tags FROM articles ORDER BY created_at DESC"
        };
        let rows = db.query(sql, ())?;

        let mut articles = Vec::new();
        for row_res in rows {
            let row = row_res?;
            articles.push(Self::parse_article_row(&row)?);
        }

        Ok(articles)
    }

    pub async fn get_article_by_slug(&self, slug: &str) -> DbResult<Option<Article>> {
        let db = self.conn.inner();
        let sql = format!(
            "SELECT id, slug, title, description, body, published, author_id, created_at, updated_at, tags FROM articles WHERE slug = '{}' LIMIT 1",
            sql_escape(slug)
        );
        let mut rows = db.query(&sql, ())?;

        if let Some(row_res) = rows.next() {
            let row = row_res?;
            return Ok(Some(Self::parse_article_row(&row)?));
        }

        Ok(None)
    }

    pub async fn add_article(
        &self,
        slug: &str,
        title: &str,
        description: &str,
        body: &str,
        published: bool,
        author_id: Uuid,
    ) -> DbResult<Article> {
        self.add_article_with_tags(slug, title, description, body, published, author_id, &[])
            .await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn add_article_with_tags(
        &self,
        slug: &str,
        title: &str,
        description: &str,
        body: &str,
        published: bool,
        author_id: Uuid,
        tags: &[String],
    ) -> DbResult<Article> {
        let db = self.conn.inner();
        let id = Uuid::new_v4();
        let now = Utc::now();
        let now_str = now.to_rfc3339();
        let pub_int = if published { 1 } else { 0 };
        let tags_ron = ron::to_string(tags).unwrap_or_else(|_| "[]".to_string());

        let sql = format!(
            "INSERT INTO articles (id, slug, title, description, body, published, author_id, created_at, updated_at, tags) VALUES ('{}', '{}', '{}', '{}', '{}', {}, '{}', '{}', '{}', '{}')",
            id,
            sql_escape(slug),
            sql_escape(title),
            sql_escape(description),
            sql_escape(body),
            pub_int,
            author_id,
            now_str,
            now_str,
            sql_escape(&tags_ron)
        );
        db.execute(&sql, ())?;

        Ok(Article {
            id,
            slug: slug.to_string(),
            title: title.to_string(),
            description: non_empty(Some(description.to_string())),
            body: body.to_string(),
            published,
            author_id,
            created_at: now,
            updated_at: now,
            tags: tags.to_vec(),
        })
    }

    pub async fn update_article(
        &self,
        id: Uuid,
        slug: &str,
        title: &str,
        description: &str,
        body: &str,
        published: bool,
    ) -> DbResult<()> {
        self.update_article_with_tags(id, slug, title, description, body, published, None)
            .await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn update_article_with_tags(
        &self,
        id: Uuid,
        slug: &str,
        title: &str,
        description: &str,
        body: &str,
        published: bool,
        tags: Option<&[String]>,
    ) -> DbResult<()> {
        let db = self.conn.inner();
        let now_str = Utc::now().to_rfc3339();
        let pub_int = if published { 1 } else { 0 };

        let sql = if let Some(t) = tags {
            let tags_ron = ron::to_string(t).unwrap_or_else(|_| "[]".to_string());
            format!(
                "UPDATE articles SET slug = '{}', title = '{}', description = '{}', body = '{}', published = {}, tags = '{}', updated_at = '{}' WHERE id = '{}'",
                sql_escape(slug),
                sql_escape(title),
                sql_escape(description),
                sql_escape(body),
                pub_int,
                sql_escape(&tags_ron),
                now_str,
                id
            )
        } else {
            format!(
                "UPDATE articles SET slug = '{}', title = '{}', description = '{}', body = '{}', published = {}, updated_at = '{}' WHERE id = '{}'",
                sql_escape(slug),
                sql_escape(title),
                sql_escape(description),
                sql_escape(body),
                pub_int,
                now_str,
                id
            )
        };
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn set_article_published(&self, id: Uuid, published: bool) -> DbResult<()> {
        let db = self.conn.inner();
        let now_str = Utc::now().to_rfc3339();
        let pub_int = if published { 1 } else { 0 };
        let sql = format!(
            "UPDATE articles SET published = {}, updated_at = '{}' WHERE id = '{}'",
            pub_int, now_str, id
        );
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn delete_article(&self, id: Uuid) -> DbResult<()> {
        let db = self.conn.inner();
        let sql = format!("DELETE FROM articles WHERE id = '{}'", id);
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn get_likes(&self, slug: &str) -> DbResult<u64> {
        let db = self.conn.inner();
        let sql = format!(
            "SELECT likes_count FROM article_likes WHERE slug = '{}' LIMIT 1",
            sql_escape(slug)
        );
        let mut rows = db.query(&sql, ())?;
        if let Some(row_res) = rows.next() {
            let row = row_res?;
            let count: i64 = row.get(0)?;
            return Ok(count.max(0) as u64);
        }
        Ok(0)
    }

    pub async fn increment_likes(&self, slug: &str) -> DbResult<u64> {
        let db = self.conn.inner();
        let escaped_slug = sql_escape(slug);
        let check_sql = format!(
            "SELECT row_id FROM article_likes WHERE slug = '{}' LIMIT 1",
            escaped_slug
        );
        let mut existing = db.query(&check_sql, ())?;
        if let Some(row_res) = existing.next() {
            let row = row_res?;
            let row_id: i64 = row.get(0)?;
            let update_sql = format!(
                "UPDATE article_likes SET likes_count = likes_count + 1 WHERE row_id = {}",
                row_id
            );
            db.execute(&update_sql, ())?;
            return self.get_likes(slug).await;
        }

        let insert_sql = format!(
            "INSERT INTO article_likes (slug, likes_count) VALUES ('{}', 1)",
            escaped_slug
        );
        db.execute(&insert_sql, ())?;
        Ok(1)
    }
}

pub struct ProjectRepository {
    conn: DatabaseConnection,
}

impl ProjectRepository {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }

    pub async fn get_all_projects(&self) -> DbResult<Vec<Project>> {
        let db = self.conn.inner();
        let rows = db.query(
            "SELECT id, slug, title, description, content_html, github_url, live_url, created_at, updated_at FROM projects ORDER BY created_at DESC",
            (),
        )?;

        let mut projects = Vec::new();
        for row_res in rows {
            let row = row_res?;
            let id_str: String = row.get(0)?;
            let slug: String = row.get(1)?;
            let title: String = row.get(2)?;
            let description: String = row.get(3)?;
            let content_html: String = row.get(4)?;
            let github_url = non_empty(row.get(5).ok());
            let live_url = non_empty(row.get(6).ok());
            let created_at_str: String = row.get(7)?;
            let updated_at_str: String = row.get(8)?;

            projects.push(Project {
                id: parse_uuid(&id_str),
                slug,
                title,
                description,
                content_html,
                github_url,
                live_url,
                created_at: parse_dt(&created_at_str),
                updated_at: parse_dt(&updated_at_str),
                tags: vec![],
                architecture: None,
                benchmarks: None,
                lessons_learned: None,
            });
        }

        Ok(projects)
    }

    pub async fn add_project(
        &self,
        slug: &str,
        title: &str,
        description: &str,
        content_html: &str,
        github_url: Option<String>,
        live_url: Option<String>,
    ) -> DbResult<Project> {
        let db = self.conn.inner();
        let id = Uuid::new_v4();
        let now = Utc::now();
        let now_str = now.to_rfc3339();

        let github_url = non_empty(github_url);
        let live_url = non_empty(live_url);
        let gh_val = github_url.as_deref().unwrap_or("");
        let live_val = live_url.as_deref().unwrap_or("");

        let sql = format!(
            "INSERT INTO projects (id, slug, title, description, content_html, github_url, live_url, created_at, updated_at) VALUES ('{}', '{}', '{}', '{}', '{}', '{}', '{}', '{}', '{}')",
            id,
            sql_escape(slug),
            sql_escape(title),
            sql_escape(description),
            sql_escape(content_html),
            sql_escape(gh_val),
            sql_escape(live_val),
            now_str,
            now_str
        );
        db.execute(&sql, ())?;

        Ok(Project {
            id,
            slug: slug.to_string(),
            title: title.to_string(),
            description: description.to_string(),
            content_html: content_html.to_string(),
            github_url,
            live_url,
            created_at: now,
            updated_at: now,
            tags: vec![],
            architecture: None,
            benchmarks: None,
            lessons_learned: None,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn update_project(
        &self,
        id: Uuid,
        slug: &str,
        title: &str,
        description: &str,
        content_html: &str,
        github_url: Option<String>,
        live_url: Option<String>,
    ) -> DbResult<()> {
        let db = self.conn.inner();
        let now_str = Utc::now().to_rfc3339();
        let gh_val = github_url.as_deref().unwrap_or("");
        let live_val = live_url.as_deref().unwrap_or("");

        let sql = format!(
            "UPDATE projects SET slug = '{}', title = '{}', description = '{}', content_html = '{}', github_url = '{}', live_url = '{}', updated_at = '{}' WHERE id = '{}'",
            sql_escape(slug),
            sql_escape(title),
            sql_escape(description),
            sql_escape(content_html),
            sql_escape(gh_val),
            sql_escape(live_val),
            now_str,
            id
        );
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn delete_project(&self, id: Uuid) -> DbResult<()> {
        let db = self.conn.inner();
        let sql = format!("DELETE FROM projects WHERE id = '{}'", id);
        db.execute(&sql, ())?;
        Ok(())
    }
}

pub struct BookRepository {
    conn: DatabaseConnection,
}

impl BookRepository {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }

    pub async fn get_all_books(&self) -> DbResult<Vec<Book>> {
        let db = self.conn.inner();
        let rows = db.query(
            "SELECT id, slug, title, description, author_id, created_at, updated_at FROM books ORDER BY created_at DESC",
            (),
        )?;

        let mut books = Vec::new();
        for row_res in rows {
            let row = row_res?;
            let id_str: String = row.get(0)?;
            let slug: String = row.get(1)?;
            let title: String = row.get(2)?;
            let description = non_empty(row.get(3).ok());
            let author_id_str: String = row.get(4)?;
            let created_at_str: String = row.get(5)?;
            let updated_at_str: String = row.get(6)?;

            books.push(Book {
                id: parse_uuid(&id_str),
                slug,
                title,
                description,
                author_id: parse_uuid(&author_id_str),
                created_at: parse_dt(&created_at_str),
                updated_at: parse_dt(&updated_at_str),
            });
        }

        Ok(books)
    }

    pub async fn add_book(
        &self,
        slug: &str,
        title: &str,
        description: Option<String>,
        author_id: Uuid,
    ) -> DbResult<Book> {
        let db = self.conn.inner();
        let id = Uuid::new_v4();
        let now = Utc::now();
        let now_str = now.to_rfc3339();
        let description = non_empty(description);
        let desc_val = description.as_deref().unwrap_or("");

        let sql = format!(
            "INSERT INTO books (id, slug, title, description, author_id, created_at, updated_at) VALUES ('{}', '{}', '{}', '{}', '{}', '{}', '{}')",
            id,
            sql_escape(slug),
            sql_escape(title),
            sql_escape(desc_val),
            author_id,
            now_str,
            now_str
        );
        db.execute(&sql, ())?;

        Ok(Book {
            id,
            slug: slug.to_string(),
            title: title.to_string(),
            description,
            author_id,
            created_at: now,
            updated_at: now,
        })
    }

    pub async fn update_book(
        &self,
        id: Uuid,
        slug: &str,
        title: &str,
        description: Option<String>,
    ) -> DbResult<()> {
        let db = self.conn.inner();
        let now_str = Utc::now().to_rfc3339();
        let desc_val = description.as_deref().unwrap_or("");

        let sql = format!(
            "UPDATE books SET slug = '{}', title = '{}', description = '{}', updated_at = '{}' WHERE id = '{}'",
            sql_escape(slug),
            sql_escape(title),
            sql_escape(desc_val),
            now_str,
            id
        );
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn delete_book(&self, id: Uuid) -> DbResult<()> {
        let db = self.conn.inner();
        let sql = format!("DELETE FROM books WHERE id = '{}'", id);
        db.execute(&sql, ())?;
        Ok(())
    }
}

pub struct PortfolioRepository {
    conn: DatabaseConnection,
}

impl PortfolioRepository {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }

    pub async fn get_timeline_items(&self) -> DbResult<Vec<TimelineItem>> {
        let db = self.conn.inner();
        let rows = db.query(
            "SELECT id, item_type, title, organization, period, description, order_index, created_at, updated_at FROM timeline_items ORDER BY order_index ASC",
            (),
        )?;

        let mut items = Vec::new();
        for row_res in rows {
            let row = row_res?;
            let id_str: String = row.get(0)?;
            let item_type: String = row.get(1)?;
            let title: String = row.get(2)?;
            let organization: String = row.get(3)?;
            let period: String = row.get(4)?;
            let description: String = row.get(5)?;
            let order_index: i64 = row.get(6)?;
            let created_at_str: String = row.get(7)?;
            let updated_at_str: String = row.get(8)?;

            items.push(TimelineItem {
                id: parse_uuid(&id_str),
                item_type,
                title,
                organization,
                period,
                description,
                order_index: order_index as i32,
                created_at: parse_dt(&created_at_str),
                updated_at: parse_dt(&updated_at_str),
            });
        }

        Ok(items)
    }

    pub async fn add_timeline_item(
        &self,
        item_type: &str,
        title: &str,
        organization: &str,
        period: &str,
        description: &str,
        order_index: i32,
    ) -> DbResult<TimelineItem> {
        let db = self.conn.inner();
        let id = Uuid::new_v4();
        let now = Utc::now();
        let now_str = now.to_rfc3339();

        let sql = format!(
            "INSERT INTO timeline_items (id, item_type, title, organization, period, description, order_index, created_at, updated_at) VALUES ('{}', '{}', '{}', '{}', '{}', '{}', {}, '{}', '{}')",
            id,
            sql_escape(item_type),
            sql_escape(title),
            sql_escape(organization),
            sql_escape(period),
            sql_escape(description),
            order_index,
            now_str,
            now_str
        );
        db.execute(&sql, ())?;

        Ok(TimelineItem {
            id,
            item_type: item_type.to_string(),
            title: title.to_string(),
            organization: organization.to_string(),
            period: period.to_string(),
            description: description.to_string(),
            order_index,
            created_at: now,
            updated_at: now,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn update_timeline_item(
        &self,
        id: Uuid,
        item_type: &str,
        title: &str,
        organization: &str,
        period: &str,
        description: &str,
        order_index: i32,
    ) -> DbResult<()> {
        let db = self.conn.inner();
        let now_str = Utc::now().to_rfc3339();
        let sql = format!(
            "UPDATE timeline_items SET item_type = '{}', title = '{}', organization = '{}', period = '{}', description = '{}', order_index = {}, updated_at = '{}' WHERE id = '{}'",
            sql_escape(item_type),
            sql_escape(title),
            sql_escape(organization),
            sql_escape(period),
            sql_escape(description),
            order_index,
            now_str,
            id
        );
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn delete_timeline_item(&self, id: Uuid) -> DbResult<()> {
        let db = self.conn.inner();
        let sql = format!("DELETE FROM timeline_items WHERE id = '{}'", id);
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn get_skills(&self) -> DbResult<Vec<Skill>> {
        let db = self.conn.inner();
        let rows = db.query(
            "SELECT id, category, name, order_index, created_at, updated_at FROM skills ORDER BY category ASC, order_index ASC",
            (),
        )?;

        let mut skills = Vec::new();
        for row_res in rows {
            let row = row_res?;
            let id_str: String = row.get(0)?;
            let category: String = row.get(1)?;
            let name: String = row.get(2)?;
            let order_index: i64 = row.get(3)?;
            let created_at_str: String = row.get(4)?;
            let updated_at_str: String = row.get(5)?;

            skills.push(Skill {
                id: parse_uuid(&id_str),
                category,
                name,
                order_index: order_index as i32,
                created_at: parse_dt(&created_at_str),
                updated_at: parse_dt(&updated_at_str),
            });
        }

        Ok(skills)
    }

    pub async fn add_skill(&self, category: &str, name: &str, order_index: i32) -> DbResult<Skill> {
        let db = self.conn.inner();
        let id = Uuid::new_v4();
        let now = Utc::now();
        let now_str = now.to_rfc3339();

        let sql = format!(
            "INSERT INTO skills (id, category, name, order_index, created_at, updated_at) VALUES ('{}', '{}', '{}', {}, '{}', '{}')",
            id,
            sql_escape(category),
            sql_escape(name),
            order_index,
            now_str,
            now_str
        );
        db.execute(&sql, ())?;

        Ok(Skill {
            id,
            category: category.to_string(),
            name: name.to_string(),
            order_index,
            created_at: now,
            updated_at: now,
        })
    }

    pub async fn update_skill(
        &self,
        id: Uuid,
        category: &str,
        name: &str,
        order_index: i32,
    ) -> DbResult<()> {
        let db = self.conn.inner();
        let now_str = Utc::now().to_rfc3339();
        let sql = format!(
            "UPDATE skills SET category = '{}', name = '{}', order_index = {}, updated_at = '{}' WHERE id = '{}'",
            sql_escape(category),
            sql_escape(name),
            order_index,
            now_str,
            id
        );
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn delete_skill(&self, id: Uuid) -> DbResult<()> {
        let db = self.conn.inner();
        let sql = format!("DELETE FROM skills WHERE id = '{}'", id);
        db.execute(&sql, ())?;
        Ok(())
    }
}

pub struct ContactRepository {
    conn: DatabaseConnection,
}

impl ContactRepository {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }

    pub async fn save_message(
        &self,
        name: &str,
        email: &str,
        message: &str,
    ) -> DbResult<ContactMessage> {
        let db = self.conn.inner();
        let id = Uuid::new_v4();
        let now = Utc::now();
        let now_str = now.to_rfc3339();

        let sql = format!(
            "INSERT INTO contact_messages (id, name, email, message, is_read, created_at) VALUES ('{}', '{}', '{}', '{}', 0, '{}')",
            id,
            sql_escape(name),
            sql_escape(email),
            sql_escape(message),
            now_str
        );
        db.execute(&sql, ())?;

        Ok(ContactMessage {
            id,
            name: name.to_string(),
            email: email.to_string(),
            message: message.to_string(),
            is_read: false,
            created_at: now,
        })
    }

    pub async fn get_messages(&self) -> DbResult<Vec<ContactMessage>> {
        let db = self.conn.inner();
        let rows = db.query(
            "SELECT id, name, email, message, is_read, created_at FROM contact_messages ORDER BY created_at DESC",
            (),
        )?;

        let mut messages = Vec::new();
        for row_res in rows {
            let row = row_res?;
            let id_str: String = row.get(0)?;
            let name: String = row.get(1)?;
            let email: String = row.get(2)?;
            let message: String = row.get(3)?;
            let is_read: i64 = row.get(4)?;
            let created_at_str: String = row.get(5)?;

            messages.push(ContactMessage {
                id: parse_uuid(&id_str),
                name,
                email,
                message,
                is_read: is_read != 0,
                created_at: parse_dt(&created_at_str),
            });
        }

        Ok(messages)
    }

    pub async fn mark_as_read(&self, id: Uuid) -> DbResult<()> {
        let db = self.conn.inner();
        let sql = format!("UPDATE contact_messages SET is_read = 1 WHERE id = '{}'", id);
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn delete_message(&self, id: Uuid) -> DbResult<()> {
        let db = self.conn.inner();
        let sql = format!("DELETE FROM contact_messages WHERE id = '{}'", id);
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn get_unread_count(&self) -> DbResult<usize> {
        let db = self.conn.inner();
        let mut rows = db.query("SELECT count(*) FROM contact_messages WHERE is_read = 0", ())?;
        if let Some(row_res) = rows.next() {
            let row = row_res?;
            let count: i64 = row.get(0)?;
            return Ok(count.max(0) as usize);
        }
        Ok(0)
    }
}

pub struct NewsletterRepository {
    conn: DatabaseConnection,
}

impl NewsletterRepository {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }

    pub async fn subscribe(&self, email: &str) -> DbResult<NewsletterSubscriber> {
        let db = self.conn.inner();
        let clean_email = email.trim().to_lowercase();
        let escaped_email = sql_escape(&clean_email);
        let now = Utc::now();
        let now_str = now.to_rfc3339();

        let check_sql = format!(
            "SELECT id, email, is_active, subscribed_at FROM newsletter_subscribers WHERE email = '{}' LIMIT 1",
            escaped_email
        );
        let mut existing = db.query(&check_sql, ())?;
        if let Some(row_res) = existing.next() {
            let row = row_res?;
            let id_str: String = row.get(0)?;
            let id = parse_uuid(&id_str);

            let update_sql = format!(
                "UPDATE newsletter_subscribers SET is_active = 1 WHERE id = '{}'",
                sql_escape(&id_str)
            );
            db.execute(&update_sql, ())?;

            return Ok(NewsletterSubscriber {
                id,
                email: clean_email,
                is_active: true,
                subscribed_at: now,
            });
        }

        let id = Uuid::new_v4();
        let insert_sql = format!(
            "INSERT INTO newsletter_subscribers (id, email, is_active, subscribed_at) VALUES ('{}', '{}', 1, '{}')",
            id, escaped_email, now_str
        );
        db.execute(&insert_sql, ())?;

        Ok(NewsletterSubscriber {
            id,
            email: clean_email,
            is_active: true,
            subscribed_at: now,
        })
    }

    pub async fn unsubscribe(&self, email: &str) -> DbResult<bool> {
        let db = self.conn.inner();
        let clean_email = email.trim().to_lowercase();
        let sql = format!(
            "UPDATE newsletter_subscribers SET is_active = 0 WHERE email = '{}'",
            sql_escape(&clean_email)
        );
        db.execute(&sql, ())?;
        Ok(true)
    }

    pub async fn get_subscribers(&self) -> DbResult<Vec<NewsletterSubscriber>> {
        let db = self.conn.inner();
        let rows = db.query(
            "SELECT id, email, is_active, subscribed_at FROM newsletter_subscribers WHERE is_active = 1 ORDER BY subscribed_at DESC",
            (),
        )?;

        let mut subs = Vec::new();
        for row_res in rows {
            let row = row_res?;
            let id_str: String = row.get(0)?;
            let email: String = row.get(1)?;
            let is_active: i64 = row.get(2)?;
            let subscribed_at_str: String = row.get(3)?;

            subs.push(NewsletterSubscriber {
                id: parse_uuid(&id_str),
                email,
                is_active: is_active != 0,
                subscribed_at: parse_dt(&subscribed_at_str),
            });
        }

        Ok(subs)
    }

    pub async fn get_all_subscribers(&self) -> DbResult<Vec<NewsletterSubscriber>> {
        let db = self.conn.inner();
        let rows = db.query(
            "SELECT id, email, is_active, subscribed_at FROM newsletter_subscribers ORDER BY subscribed_at DESC",
            (),
        )?;
        let mut subs = Vec::new();
        for row_res in rows {
            let row = row_res?;
            let id_str: String = row.get(0)?;
            let email: String = row.get(1)?;
            let is_active: i64 = row.get(2)?;
            let subscribed_at_str: String = row.get(3)?;
            subs.push(NewsletterSubscriber {
                id: parse_uuid(&id_str),
                email,
                is_active: is_active != 0,
                subscribed_at: parse_dt(&subscribed_at_str),
            });
        }
        Ok(subs)
    }

    pub async fn update_subscriber(
        &self,
        id: Uuid,
        email: &str,
        is_active: bool,
    ) -> DbResult<()> {
        let db = self.conn.inner();
        let clean_email = email.trim().to_lowercase();
        let active_int = if is_active { 1 } else { 0 };
        let sql = format!(
            "UPDATE newsletter_subscribers SET email = '{}', is_active = {} WHERE id = '{}'",
            sql_escape(&clean_email),
            active_int,
            id
        );
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn delete_subscriber_by_id(&self, id: Uuid) -> DbResult<()> {
        let db = self.conn.inner();
        let sql = format!("DELETE FROM newsletter_subscribers WHERE id = '{}'", id);
        db.execute(&sql, ())?;
        Ok(())
    }
}

pub struct AnalyticsRepository {
    conn: DatabaseConnection,
}

impl AnalyticsRepository {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }

    pub async fn record_view(&self, slug: &str) -> DbResult<()> {
        let db = self.conn.inner();
        let now_str = Utc::now().to_rfc3339();
        let escaped_slug = sql_escape(slug);
        let check_sql = format!(
            "SELECT id FROM page_views WHERE slug = '{}' LIMIT 1",
            escaped_slug
        );
        let mut existing = db.query(&check_sql, ())?;
        if let Some(row_res) = existing.next() {
            let row = row_res?;
            let id_str: String = row.get(0)?;
            let update_sql = format!(
                "UPDATE page_views SET view_count = view_count + 1, last_viewed_at = '{}' WHERE id = '{}'",
                now_str,
                sql_escape(&id_str)
            );
            db.execute(&update_sql, ())?;
            return Ok(());
        }

        let id = Uuid::new_v4();
        let insert_sql = format!(
            "INSERT INTO page_views (id, slug, view_count, last_viewed_at) VALUES ('{}', '{}', 1, '{}')",
            id, escaped_slug, now_str
        );
        db.execute(&insert_sql, ())?;
        Ok(())
    }

    pub async fn get_view_count(&self, slug: &str) -> DbResult<u64> {
        let db = self.conn.inner();
        let sql = format!(
            "SELECT view_count FROM page_views WHERE slug = '{}' LIMIT 1",
            sql_escape(slug)
        );
        let mut rows = db.query(&sql, ())?;
        if let Some(row_res) = rows.next() {
            let row = row_res?;
            let count: i64 = row.get(0)?;
            return Ok(count.max(0) as u64);
        }
        Ok(0)
    }

    pub async fn get_total_views(&self) -> DbResult<u64> {
        let db = self.conn.inner();
        let rows = db.query("SELECT view_count FROM page_views", ())?;
        let mut total = 0u64;
        for row_res in rows {
            let row = row_res?;
            let count: i64 = row.get(0)?;
            total = total.saturating_add(count.max(0) as u64);
        }
        Ok(total)
    }

    pub async fn get_all_page_views(&self) -> DbResult<Vec<(String, i64)>> {
        let db = self.conn.inner();
        let rows = db.query(
            "SELECT slug, view_count FROM page_views ORDER BY view_count DESC",
            (),
        )?;
        let mut items = Vec::new();
        for row_res in rows {
            let row = row_res?;
            let slug: String = row.get(0)?;
            let count: i64 = row.get(1)?;
            items.push((slug, count.max(0)));
        }
        Ok(items)
    }
}

pub struct CommentRepository {
    conn: DatabaseConnection,
}

impl CommentRepository {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }

    pub async fn add_comment(
        &self,
        article_slug: &str,
        author_name: &str,
        author_email: &str,
        body: &str,
    ) -> DbResult<ArticleComment> {
        let db = self.conn.inner();
        let id = Uuid::new_v4().to_string();
        let created_at = Utc::now();
        let created_str = created_at.to_rfc3339();
        let sql = format!(
            "INSERT INTO article_comments (id, article_slug, author_name, author_email, body, approved, created_at) VALUES ('{}', '{}', '{}', '{}', '{}', 0, '{}')",
            id,
            sql_escape(article_slug),
            sql_escape(author_name),
            sql_escape(author_email),
            sql_escape(body),
            created_str
        );
        db.execute(&sql, ())?;
        Ok(ArticleComment {
            id,
            article_slug: article_slug.to_string(),
            author_name: author_name.to_string(),
            author_email: author_email.to_string(),
            body: body.to_string(),
            approved: false,
            created_at,
        })
    }

    fn parse_comment_row(row: &stoolap::ResultRow) -> DbResult<ArticleComment> {
        let id: String = row.get(0)?;
        let article_slug: String = row.get(1)?;
        let author_name: String = row.get(2)?;
        let author_email: String = row.get(3)?;
        let body: String = row.get(4)?;
        let approved_int: i64 = row.get(5)?;
        let created_str: String = row.get(6)?;
        Ok(ArticleComment {
            id,
            article_slug,
            author_name,
            author_email,
            body,
            approved: approved_int != 0,
            created_at: parse_dt(&created_str),
        })
    }

    pub async fn get_approved_comments(&self, article_slug: &str) -> DbResult<Vec<ArticleComment>> {
        let db = self.conn.inner();
        let sql = format!(
            "SELECT id, article_slug, author_name, author_email, body, approved, created_at FROM article_comments WHERE article_slug = '{}' AND approved = 1 ORDER BY row_id ASC",
            sql_escape(article_slug)
        );
        let rows = db.query(&sql, ())?;
        let mut comments = Vec::new();
        for row_res in rows {
            let row = row_res?;
            comments.push(Self::parse_comment_row(&row)?);
        }
        Ok(comments)
    }

    pub async fn get_all_comments(&self) -> DbResult<Vec<ArticleComment>> {
        let db = self.conn.inner();
        let rows = db.query(
            "SELECT id, article_slug, author_name, author_email, body, approved, created_at FROM article_comments ORDER BY row_id DESC",
            (),
        )?;
        let mut comments = Vec::new();
        for row_res in rows {
            let row = row_res?;
            comments.push(Self::parse_comment_row(&row)?);
        }
        Ok(comments)
    }

    pub async fn approve_comment(&self, id: &str) -> DbResult<()> {
        let db = self.conn.inner();
        let sql = format!(
            "UPDATE article_comments SET approved = 1 WHERE id = '{}'",
            sql_escape(id)
        );
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn update_comment(
        &self,
        id: &str,
        author_name: &str,
        body: &str,
        approved: bool,
    ) -> DbResult<()> {
        let db = self.conn.inner();
        let approved_int = if approved { 1 } else { 0 };
        let sql = format!(
            "UPDATE article_comments SET author_name = '{}', body = '{}', approved = {} WHERE id = '{}'",
            sql_escape(author_name.trim()),
            sql_escape(body.trim()),
            approved_int,
            sql_escape(id)
        );
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn delete_comment(&self, id: &str) -> DbResult<()> {
        let db = self.conn.inner();
        let sql = format!(
            "DELETE FROM article_comments WHERE id = '{}'",
            sql_escape(id)
        );
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn get_pending_count(&self) -> DbResult<usize> {
        let db = self.conn.inner();
        let mut rows = db.query("SELECT count(*) FROM article_comments WHERE approved = 0", ())?;
        if let Some(row_res) = rows.next() {
            let row = row_res?;
            let count: i64 = row.get(0)?;
            return Ok(count.max(0) as usize);
        }
        Ok(0)
    }
}


pub struct AuditRepository {
    conn: DatabaseConnection,
}

impl AuditRepository {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }

    pub async fn record_event(&self, action: &str, target: &str, status: &str) -> DbResult<()> {
        let db = self.conn.inner();
        let id = Uuid::new_v4().to_string();
        let now_str = Utc::now().to_rfc3339();
        let sql = format!(
            "INSERT INTO audit_logs (id, action, target, status, created_at) VALUES ('{}', '{}', '{}', '{}', '{}')",
            id,
            sql_escape(action),
            sql_escape(target),
            sql_escape(status),
            now_str
        );
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn get_recent_logs(&self, limit: usize) -> DbResult<Vec<AuditLogEntry>> {
        let db = self.conn.inner();
        let cap = limit.clamp(1, 200);
        let sql = format!(
            "SELECT id, action, target, status, created_at FROM audit_logs ORDER BY row_id DESC LIMIT {}",
            cap
        );
        let rows = db.query(&sql, ())?;
        let mut entries = Vec::new();
        for row_res in rows {
            let row = row_res?;
            let id: String = row.get(0)?;
            let action: String = row.get(1)?;
            let target: String = row.get(2)?;
            let status: String = row.get(3)?;
            let created_str: String = row.get(4)?;
            entries.push(AuditLogEntry {
                id,
                action,
                target,
                status,
                created_at: parse_dt(&created_str),
            });
        }
        Ok(entries)
    }

    pub async fn delete_log(&self, id: &str) -> DbResult<()> {
        let db = self.conn.inner();
        let sql = format!("DELETE FROM audit_logs WHERE id = '{}'", sql_escape(id));
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn clear_logs(&self) -> DbResult<()> {
        let db = self.conn.inner();
        db.execute("DELETE FROM audit_logs", ())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::get_in_memory_db;

    #[tokio::test]
    async fn test_stoolap_repositories_crud() {
        let conn = get_in_memory_db().expect("Failed to create in-memory Stoolap DB");

        // Test Contact
        let contact_repo = ContactRepository::new(conn.clone());
        let msg = contact_repo
            .save_message("Alice", "alice@example.com", "Hello from Stoolap!")
            .await
            .unwrap();
        assert_eq!(msg.name, "Alice");
        let messages = contact_repo.get_messages().await.unwrap();
        assert_eq!(messages.len(), 1);

        // Test Newsletter
        let news_repo = NewsletterRepository::new(conn.clone());
        let sub = news_repo.subscribe("alice@example.com").await.unwrap();
        assert_eq!(sub.email, "alice@example.com");
        let subs = news_repo.get_subscribers().await.unwrap();
        assert_eq!(subs.len(), 1);

        // Test Articles & Likes
        let article_repo = ArticleRepository::new(conn.clone());
        let author_id = Uuid::new_v4();
        let art = article_repo
            .add_article(
                "test-post",
                "Test Post",
                "A test description",
                "# Heading",
                true,
                author_id,
            )
            .await
            .unwrap();
        assert_eq!(art.slug, "test-post");

        let fetched = article_repo.get_article_by_slug("test-post").await.unwrap();
        assert!(fetched.is_some());
        assert_eq!(fetched.unwrap().title, "Test Post");

        assert_eq!(article_repo.increment_likes("test-post").await.unwrap(), 1);
        assert_eq!(article_repo.increment_likes("test-post").await.unwrap(), 2);

        // Test Analytics
        let analytics_repo = AnalyticsRepository::new(conn.clone());
        analytics_repo.record_view("test-post").await.unwrap();
        analytics_repo.record_view("test-post").await.unwrap();
        let count = analytics_repo.get_view_count("test-post").await.unwrap();
        assert_eq!(count, 2);
        let all_views = analytics_repo.get_all_page_views().await.unwrap();
        assert_eq!(all_views.len(), 1);
        assert_eq!(all_views[0].0, "test-post");

        // Test Contact unread count + delete
        assert_eq!(contact_repo.get_unread_count().await.unwrap(), 1);
        contact_repo.mark_as_read(msg.id).await.unwrap();
        assert_eq!(contact_repo.get_unread_count().await.unwrap(), 0);
        contact_repo.delete_message(msg.id).await.unwrap();
        assert!(contact_repo.get_messages().await.unwrap().is_empty());

        // Test Audit Logs
        let audit_repo = AuditRepository::new(conn);
        audit_repo.record_event("login", "admin@example.com", "success").await.unwrap();
        let logs = audit_repo.get_recent_logs(10).await.unwrap();
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].action, "login");
    }
}


pub struct PasskeyRepository {
    conn: DatabaseConnection,
}

impl PasskeyRepository {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }

    fn parse_passkey_row(row: &stoolap::ResultRow) -> DbResult<PasskeyRecord> {
        let id_str: String = row.get(0)?;
        let user_id_str: String = row.get(1)?;
        let credential_id: String = row.get(2)?;
        let passkey_json: String = row.get(3)?;
        let label: String = row.get(4)?;
        let created_str: String = row.get(5)?;
        let last_used_opt: Option<String> = row.get::<String>(6).ok();
        let last_used_at = last_used_opt
            .filter(|s| !s.trim().is_empty())
            .map(|s| parse_dt(&s));

        Ok(PasskeyRecord {
            id: parse_uuid(&id_str),
            user_id: parse_uuid(&user_id_str),
            credential_id,
            passkey_json,
            label,
            created_at: parse_dt(&created_str),
            last_used_at,
        })
    }

    pub async fn list_for_user(&self, user_id: Uuid) -> DbResult<Vec<PasskeyRecord>> {
        let db = self.conn.inner();
        let sql = format!(
            "SELECT id, user_id, credential_id, passkey_json, label, created_at, last_used_at FROM webauthn_credentials WHERE user_id = '{}' ORDER BY created_at DESC",
            user_id
        );
        let rows = db.query(&sql, ())?;
        let mut out = Vec::new();
        for row_res in rows {
            let row = row_res?;
            out.push(Self::parse_passkey_row(&row)?);
        }
        Ok(out)
    }

    pub async fn list_all(&self) -> DbResult<Vec<PasskeyRecord>> {
        let db = self.conn.inner();
        let rows = db.query(
            "SELECT id, user_id, credential_id, passkey_json, label, created_at, last_used_at FROM webauthn_credentials ORDER BY created_at DESC",
            (),
        )?;
        let mut out = Vec::new();
        for row_res in rows {
            let row = row_res?;
            out.push(Self::parse_passkey_row(&row)?);
        }
        Ok(out)
    }

    pub async fn get_by_credential_id(&self, credential_id: &str) -> DbResult<Option<PasskeyRecord>> {
        let db = self.conn.inner();
        let sql = format!(
            "SELECT id, user_id, credential_id, passkey_json, label, created_at, last_used_at FROM webauthn_credentials WHERE credential_id = '{}' LIMIT 1",
            sql_escape(credential_id)
        );
        let mut rows = db.query(&sql, ())?;
        if let Some(row_res) = rows.next() {
            let row = row_res?;
            return Ok(Some(Self::parse_passkey_row(&row)?));
        }
        Ok(None)
    }

    pub async fn insert_passkey(
        &self,
        user_id: Uuid,
        credential_id: &str,
        passkey_json: &str,
        label: &str,
    ) -> DbResult<PasskeyRecord> {
        let db = self.conn.inner();
        let id = Uuid::new_v4();
        let now = Utc::now();
        let now_str = now.to_rfc3339();
        let clean_label = if label.trim().is_empty() {
            "Admin Passkey"
        } else {
            label.trim()
        };
        let sql = format!(
            "INSERT INTO webauthn_credentials (id, user_id, credential_id, passkey_json, label, created_at, last_used_at) VALUES ('{}', '{}', '{}', '{}', '{}', '{}', '')",
            id,
            user_id,
            sql_escape(credential_id),
            sql_escape(passkey_json),
            sql_escape(clean_label),
            now_str
        );
        db.execute(&sql, ())?;
        Ok(PasskeyRecord {
            id,
            user_id,
            credential_id: credential_id.to_string(),
            passkey_json: passkey_json.to_string(),
            label: clean_label.to_string(),
            created_at: now,
            last_used_at: None,
        })
    }

    pub async fn update_passkey_after_auth(
        &self,
        credential_id: &str,
        passkey_json: &str,
    ) -> DbResult<()> {
        let db = self.conn.inner();
        let now_str = Utc::now().to_rfc3339();
        let sql = format!(
            "UPDATE webauthn_credentials SET passkey_json = '{}', last_used_at = '{}' WHERE credential_id = '{}'",
            sql_escape(passkey_json),
            now_str,
            sql_escape(credential_id)
        );
        db.execute(&sql, ())?;
        Ok(())
    }

    pub async fn delete_for_user(&self, id: Uuid, user_id: Uuid) -> DbResult<()> {
        let db = self.conn.inner();
        let sql = format!(
            "DELETE FROM webauthn_credentials WHERE id = '{}' AND user_id = '{}'",
            id, user_id
        );
        db.execute(&sql, ())?;
        Ok(())
    }
}

#[cfg(test)]
mod passkey_repo_tests {
    use super::*;

    #[tokio::test]
    async fn test_passkey_repository_crud() {
        let conn = crate::get_in_memory_db().expect("in-memory db");
        let repo = PasskeyRepository::new(conn);
        let user_id = Uuid::new_v4();
        let other_user = Uuid::new_v4();

        let rec = repo
            .insert_passkey(user_id, "cred-abc-123", r#"{"mock":true}"#, "MacBook Touch ID")
            .await
            .expect("insert passkey");
        assert_eq!(rec.user_id, user_id);
        assert_eq!(rec.label, "MacBook Touch ID");

        let list = repo.list_for_user(user_id).await.expect("list");
        assert_eq!(list.len(), 1);

        let found = repo
            .get_by_credential_id("cred-abc-123")
            .await
            .expect("lookup")
            .expect("exists");
        assert_eq!(found.id, rec.id);

        repo.update_passkey_after_auth("cred-abc-123", r#"{"mock":true,"count":2}"#)
            .await
            .expect("update after auth");
        let updated = repo
            .get_by_credential_id("cred-abc-123")
            .await
            .expect("lookup")
            .expect("exists");
        assert!(updated.last_used_at.is_some());
        assert!(updated.passkey_json.contains("count"));

        // Scoped delete: wrong user must NOT delete it
        repo.delete_for_user(rec.id, other_user).await.expect("noop delete");
        assert_eq!(repo.list_for_user(user_id).await.expect("list").len(), 1);

        // Correct user deletes it
        repo.delete_for_user(rec.id, user_id).await.expect("delete");
        assert!(repo.list_for_user(user_id).await.expect("list").is_empty());
    }
}
