use std::sync::Arc;
use stoolap::Database;

pub mod repositories;

#[derive(Clone)]
pub struct DatabaseConnection {
    db: Arc<Database>,
}

impl DatabaseConnection {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    pub fn inner(&self) -> &Database {
        &self.db
    }
}

/// Escapes a SQL string literal value by stripping NUL bytes and doubling single quotes.
pub(crate) fn sql_escape(val: &str) -> String {
    val.replace('\0', "").replace('\'', "''")
}

pub async fn get_db(
    db_path: &str,
) -> Result<DatabaseConnection, Box<dyn std::error::Error + Send + Sync>> {
    let normalized_path = db_path.trim();
    let db = if normalized_path == ":memory:"
        || normalized_path == "memory://"
        || normalized_path.is_empty()
    {
        Database::open_in_memory()?
    } else {
        // Strip legacy sqlite schemes if present
        let clean_path = if let Some(p) = normalized_path.strip_prefix("sqlite://") {
            p
        } else if let Some(p) = normalized_path.strip_prefix("sqlite:") {
            p
        } else if let Some(p) = normalized_path.strip_prefix("file://") {
            p
        } else {
            normalized_path
        };

        // Ensure target directory exists
        let path_obj = std::path::Path::new(clean_path);
        if let Some(parent) = path_obj.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }

        let dsn = format!("file://{}", clean_path);
        Database::open(&dsn)?
    };

    let conn = DatabaseConnection::new(Arc::new(db));
    init_schema(&conn)?;
    Ok(conn)
}

pub fn get_in_memory_db() -> Result<DatabaseConnection, Box<dyn std::error::Error + Send + Sync>> {
    let db = Database::open_in_memory()?;
    let conn = DatabaseConnection::new(Arc::new(db));
    init_schema(&conn)?;
    Ok(conn)
}

fn init_schema(
    conn: &DatabaseConnection,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let db = conn.inner();

    let statements = [
        "CREATE TABLE IF NOT EXISTS articles (
            row_id INTEGER PRIMARY KEY AUTO_INCREMENT,
            id TEXT NOT NULL,
            slug TEXT NOT NULL,
            title TEXT NOT NULL,
            description TEXT,
            body TEXT NOT NULL,
            published INTEGER NOT NULL,
            author_id TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            tags TEXT
        )",
        "CREATE TABLE IF NOT EXISTS projects (
            row_id INTEGER PRIMARY KEY AUTO_INCREMENT,
            id TEXT NOT NULL,
            slug TEXT NOT NULL,
            title TEXT NOT NULL,
            description TEXT NOT NULL,
            content_html TEXT NOT NULL,
            github_url TEXT,
            live_url TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS books (
            row_id INTEGER PRIMARY KEY AUTO_INCREMENT,
            id TEXT NOT NULL,
            slug TEXT NOT NULL,
            title TEXT NOT NULL,
            description TEXT,
            author_id TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS timeline_items (
            row_id INTEGER PRIMARY KEY AUTO_INCREMENT,
            id TEXT NOT NULL,
            item_type TEXT NOT NULL,
            title TEXT NOT NULL,
            organization TEXT NOT NULL,
            period TEXT NOT NULL,
            description TEXT NOT NULL,
            order_index INTEGER NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS skills (
            row_id INTEGER PRIMARY KEY AUTO_INCREMENT,
            id TEXT NOT NULL,
            category TEXT NOT NULL,
            name TEXT NOT NULL,
            order_index INTEGER NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS contact_messages (
            row_id INTEGER PRIMARY KEY AUTO_INCREMENT,
            id TEXT NOT NULL,
            name TEXT NOT NULL,
            email TEXT NOT NULL,
            message TEXT NOT NULL,
            is_read INTEGER NOT NULL,
            created_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS newsletter_subscribers (
            row_id INTEGER PRIMARY KEY AUTO_INCREMENT,
            id TEXT NOT NULL,
            email TEXT NOT NULL,
            is_active INTEGER NOT NULL,
            subscribed_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS page_views (
            row_id INTEGER PRIMARY KEY AUTO_INCREMENT,
            id TEXT NOT NULL,
            slug TEXT NOT NULL,
            view_count INTEGER NOT NULL,
            last_viewed_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS users (
            row_id INTEGER PRIMARY KEY AUTO_INCREMENT,
            id TEXT NOT NULL,
            email TEXT NOT NULL,
            password_hash TEXT NOT NULL,
            role TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS article_likes (
            row_id INTEGER PRIMARY KEY AUTO_INCREMENT,
            slug TEXT NOT NULL,
            likes_count INTEGER NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS article_comments (
            row_id INTEGER PRIMARY KEY AUTO_INCREMENT,
            id TEXT NOT NULL,
            article_slug TEXT NOT NULL,
            author_name TEXT NOT NULL,
            author_email TEXT NOT NULL,
            body TEXT NOT NULL,
            approved INTEGER NOT NULL,
            created_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS audit_logs (
            row_id INTEGER PRIMARY KEY AUTO_INCREMENT,
            id TEXT NOT NULL,
            action TEXT NOT NULL,
            target TEXT NOT NULL,
            status TEXT NOT NULL,
            created_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS webauthn_credentials (
            row_id INTEGER PRIMARY KEY AUTO_INCREMENT,
            id TEXT NOT NULL,
            user_id TEXT NOT NULL,
            credential_id TEXT NOT NULL,
            passkey_json TEXT NOT NULL,
            label TEXT NOT NULL,
            created_at TEXT NOT NULL,
            last_used_at TEXT
        )",
    ];

    for ddl in statements {
        db.execute(ddl, ())?;
    }

    // Best-effort secondary indexes on hot lookup columns (non-fatal across engine versions)
    let indexes = [
        "CREATE INDEX IF NOT EXISTS idx_articles_slug ON articles (slug)",
        "CREATE INDEX IF NOT EXISTS idx_webauthn_user_id ON webauthn_credentials (user_id)",
        "CREATE INDEX IF NOT EXISTS idx_webauthn_cred_id ON webauthn_credentials (credential_id)",
        "CREATE INDEX IF NOT EXISTS idx_page_views_slug ON page_views (slug)",
        "CREATE INDEX IF NOT EXISTS idx_article_likes_slug ON article_likes (slug)",
        "CREATE INDEX IF NOT EXISTS idx_article_comments_slug ON article_comments (article_slug)",
        "CREATE INDEX IF NOT EXISTS idx_users_email ON users (email)",
        "CREATE INDEX IF NOT EXISTS idx_newsletter_email ON newsletter_subscribers (email)",
    ];
    for idx_sql in indexes {
        let _ = db.execute(idx_sql, ());
    }

    seed_initial_data(conn)?;

    Ok(())
}

#[derive(serde::Deserialize)]
struct ResumeSeedTimelineItem {
    item_type: String,
    title: String,
    organization: String,
    period: String,
    description: String,
    order_index: i32,
}

#[derive(serde::Deserialize)]
struct ResumeSeedSkill {
    category: String,
    name: String,
    order_index: i32,
}

#[derive(serde::Deserialize)]
struct ResumeSeedData {
    #[serde(default)]
    timeline: Vec<ResumeSeedTimelineItem>,
    #[serde(default)]
    skills: Vec<ResumeSeedSkill>,
}

fn load_resume_seed() -> Option<ResumeSeedData> {
    let candidates = [
        "content/resume.ron",
        "../content/resume.ron",
        "../../content/resume.ron",
    ];
    for path in candidates {
        if let Ok(raw) = std::fs::read_to_string(path) {
            if let Ok(parsed) = ron::from_str::<ResumeSeedData>(&raw) {
                return Some(parsed);
            }
        }
    }
    None
}

fn table_row_count(db: &Database, table: &str) -> i64 {
    let sql = format!("SELECT count(*) FROM {}", table);
    match db.query(&sql, ()) {
        Ok(mut rows) => rows
            .next()
            .and_then(|r| r.ok())
            .and_then(|row| row.get::<i64>(0).ok())
            .unwrap_or(0),
        Err(_) => 0,
    }
}

fn seed_initial_data(
    conn: &DatabaseConnection,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let db = conn.inner();
    let Some(seed) = load_resume_seed() else {
        return Ok(());
    };

    if table_row_count(db, "timeline_items") == 0 {
        let now = chrono::Utc::now().to_rfc3339();
        for item in &seed.timeline {
            let id = uuid::Uuid::new_v4().to_string();
            let sql = format!(
                "INSERT INTO timeline_items (id, item_type, title, organization, period, description, order_index, created_at, updated_at) VALUES ('{}', '{}', '{}', '{}', '{}', '{}', {}, '{}', '{}')",
                id,
                sql_escape(&item.item_type),
                sql_escape(&item.title),
                sql_escape(&item.organization),
                sql_escape(&item.period),
                sql_escape(&item.description),
                item.order_index,
                now,
                now
            );
            let _ = db.execute(&sql, ());
        }
    }

    if table_row_count(db, "skills") == 0 {
        let now = chrono::Utc::now().to_rfc3339();
        for skill in &seed.skills {
            let id = uuid::Uuid::new_v4().to_string();
            let sql = format!(
                "INSERT INTO skills (id, category, name, order_index, created_at, updated_at) VALUES ('{}', '{}', '{}', {}, '{}', '{}')",
                id,
                sql_escape(&skill.category),
                sql_escape(&skill.name),
                skill.order_index,
                now,
                now
            );
            let _ = db.execute(&sql, ());
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_get_db_dsn_normalization() {
        let tmp = std::env::temp_dir().join(format!("stoolap_dsn_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).expect("create temp test dir");

        let db_mem = get_db(":memory:").await;
        assert!(db_mem.is_ok());

        let sqlite_path = format!("sqlite:{}", tmp.join("dev_site.db").display());
        assert!(get_db(&sqlite_path).await.is_ok());

        let plain_path = tmp.join("test_dsn.stoolap");
        assert!(get_db(plain_path.to_str().unwrap()).await.is_ok());

        let file_uri = format!("file://{}", tmp.join("test_dsn_uri.stoolap").display());
        assert!(get_db(&file_uri).await.is_ok());

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
