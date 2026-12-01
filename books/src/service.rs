use crate::models::{BookError, BookMeta, Chapter, ChapterMeta, FullBook};
use database::repositories::BookRepository;
use database::DatabaseConnection;
use domain::models::Book;
use markdown::MarkdownService;
use std::fs;
use std::path::Path;

pub struct BookService {
    repo: Option<BookRepository>,
}

impl BookService {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self {
            repo: Some(BookRepository::new(conn)),
        }
    }

    pub fn new_offline() -> Self {
        Self { repo: None }
    }

    pub async fn get_reading_list(&self) -> Result<Vec<Book>, Box<dyn std::error::Error + Send + Sync>> {
        if let Some(ref repo) = self.repo {
            repo.get_all_books().await
        } else {
            Ok(vec![])
        }
    }

    /// Load book metadata and chapters from a local directory (e.g. `content/books/production-grade-rust`)
    pub fn load_book_from_dir(&self, book_dir: &Path) -> Result<FullBook, BookError> {
        let ron_path = book_dir.join("book.ron");
        if !ron_path.exists() {
            return Err(BookError::NotFound(format!(
                "book.ron not found in {}",
                book_dir.display()
            )));
        }

        let ron_content = fs::read_to_string(&ron_path)?;
        let meta: BookMeta = ron::from_str(&ron_content)?;

        let mut chapters = Vec::new();
        for chapter_file in &meta.chapters {
            let chapter_path = book_dir.join(chapter_file);
            if chapter_path.exists() {
                let markdown_raw = fs::read_to_string(&chapter_path)?;
                let (ch_meta, body) = parse_chapter_markdown(&markdown_raw, chapter_file)?;
                let html = MarkdownService::parse_to_html(&body);
                chapters.push(Chapter {
                    slug: chapter_file.trim_end_matches(".md").to_string(),
                    meta: ch_meta,
                    markdown: body,
                    html,
                });
            }
        }

        Ok(FullBook { meta, chapters })
    }

    /// List all available books from `content/books/` directory
    pub fn list_books(&self, books_dir: &Path) -> Result<Vec<BookMeta>, BookError> {
        if !books_dir.exists() {
            return Ok(vec![]);
        }

        let mut books = Vec::new();
        for entry in fs::read_dir(books_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                let ron_path = path.join("book.ron");
                if ron_path.exists() {
                    let ron_content = fs::read_to_string(&ron_path)?;
                    if let Ok(meta) = ron::from_str::<BookMeta>(&ron_content) {
                        books.push(meta);
                    }
                }
            }
        }

        books.sort_by(|a, b| a.title.cmp(&b.title));
        Ok(books)
    }
}

fn parse_chapter_markdown(content: &str, filename: &str) -> Result<(ChapterMeta, String), BookError> {
    if let Some(stripped) = content.strip_prefix("---") {
        if let Some(end_idx) = stripped.find("---") {
            let fm_str = &stripped[..end_idx];
            let body = &stripped[end_idx + 3..];

            let mut title = filename.replace(".md", "");
            let mut description = None;
            let mut order = 0u32;

            for line in fm_str.lines() {
                let l = line.trim();
                if let Some(val) = l.strip_prefix("title:") {
                    title = val.trim().trim_matches('"').to_string();
                } else if let Some(val) = l.strip_prefix("description:") {
                    let desc = val.trim().trim_matches('"').to_string();
                    if !desc.is_empty() {
                        description = Some(desc);
                    }
                } else if let Some(val) = l.strip_prefix("order:") {
                    if let Ok(ord) = val.trim().parse::<u32>() {
                        order = ord;
                    }
                }
            }

            return Ok((
                ChapterMeta {
                    title,
                    description,
                    order,
                },
                body.trim().to_string(),
            ));
        }
    }

    Ok((
        ChapterMeta {
            title: filename.replace(".md", ""),
            description: None,
            order: 0,
        },
        content.trim().to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_chapter_markdown_with_frontmatter() {
        let raw = r#"---
title: "Zero-Copy I/O"
description: "io_uring deep dive"
order: 4
---
# Body
Hello"#;
        let (meta, body) = parse_chapter_markdown(raw, "04-io.md").unwrap();
        assert_eq!(meta.title, "Zero-Copy I/O");
        assert_eq!(meta.description.as_deref(), Some("io_uring deep dive"));
        assert_eq!(meta.order, 4);
        assert_eq!(body, "# Body\nHello");
    }

    #[test]
    fn test_parse_chapter_markdown_without_frontmatter() {
        let raw = "# Plain Chapter\nContent here.";
        let (meta, body) = parse_chapter_markdown(raw, "01-intro.md").unwrap();
        assert_eq!(meta.title, "01-intro");
        assert_eq!(meta.description, None);
        assert_eq!(meta.order, 0);
        assert_eq!(body, raw);
    }
}
