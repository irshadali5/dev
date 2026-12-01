CREATE TABLE IF NOT EXISTS article_likes (
    row_id INTEGER PRIMARY KEY AUTO_INCREMENT,
    slug TEXT NOT NULL,
    likes_count INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS article_comments (
    row_id INTEGER PRIMARY KEY AUTO_INCREMENT,
    id TEXT NOT NULL,
    article_slug TEXT NOT NULL,
    author_name TEXT NOT NULL,
    author_email TEXT NOT NULL,
    body TEXT NOT NULL,
    approved INTEGER NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS audit_logs (
    row_id INTEGER PRIMARY KEY AUTO_INCREMENT,
    id TEXT NOT NULL,
    action TEXT NOT NULL,
    target TEXT NOT NULL,
    status TEXT NOT NULL,
    created_at TEXT NOT NULL
);
