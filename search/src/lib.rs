use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::snippet::SnippetGenerator;
use tantivy::{schema::*, Index, TantivyDocument};
use thiserror::Error;

/// Cap indexed document body size to 256 KiB so multi-megabyte files cannot stall startup or OOM.
const MAX_INDEXED_BODY_BYTES: usize = 256 * 1024;

#[derive(Error, Debug)]
pub enum SearchError {
    #[error("Tantivy error: {0}")]
    Tantivy(#[from] tantivy::TantivyError),
    #[error("Query parsing error: {0}")]
    Query(#[from] tantivy::query::QueryParserError),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SearchResult {
    pub title: String,
    pub slug: String,
    pub doc_type: String,
    pub snippet: String,
}

/// Strips HTML tags so search matches prose instead of markup attributes like `div` or `class`.
fn strip_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len().min(MAX_INDEXED_BODY_BYTES));
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => {
                in_tag = true;
                out.push(' ');
            }
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
        if out.len() >= MAX_INDEXED_BODY_BYTES {
            break;
        }
    }
    out
}

/// UTF-8 safe prefix truncation to `max_bytes`.
fn truncate_utf8(input: &str, max_bytes: usize) -> &str {
    if input.len() <= max_bytes {
        return input;
    }
    let mut idx = max_bytes;
    while idx > 0 && !input.is_char_boundary(idx) {
        idx -= 1;
    }
    &input[..idx]
}

#[derive(Clone)]
pub struct SearchService {
    index: Index,
    _schema: Schema,
    title_field: Field,
    body_field: Field,
    tags_field: Field,
    slug_field: Field,
    type_field: Field,
}

impl SearchService {
    pub fn new() -> Result<Self, SearchError> {
        let mut schema_builder = Schema::builder();

        let text_options = TextOptions::default()
            .set_indexing_options(
                TextFieldIndexing::default()
                    .set_tokenizer("en_stem")
                    .set_index_option(IndexRecordOption::WithFreqsAndPositions),
            )
            .set_stored();

        let title_field = schema_builder.add_text_field("title", text_options.clone());
        let body_field = schema_builder.add_text_field("body", text_options.clone());
        let tags_field = schema_builder.add_text_field("tags", text_options);
        let slug_field = schema_builder.add_text_field("slug", STRING | STORED);
        let type_field = schema_builder.add_text_field("doc_type", STRING | STORED);

        let schema = schema_builder.build();

        let index_dir = Path::new("content/.search_index");
        let index = Self::open_or_create_index(index_dir, &schema);

        Ok(Self {
            index,
            _schema: schema,
            title_field,
            body_field,
            tags_field,
            slug_field,
            type_field,
        })
    }

    fn open_or_create_index(index_dir: &Path, schema: &Schema) -> Index {
        if index_dir.exists() {
            if let Ok(idx) = Index::open_in_dir(index_dir) {
                return idx;
            }
            tracing::warn!(
                path = %index_dir.display(),
                "Existing search index could not be opened; recreating"
            );
            let _ = fs::remove_dir_all(index_dir);
        }

        if fs::create_dir_all(index_dir).is_ok() {
            if let Ok(idx) = Index::create_in_dir(index_dir, schema.clone()) {
                return idx;
            }
        }

        tracing::warn!("Falling back to in-memory Tantivy search index");
        Index::create_in_ram(schema.clone())
    }

    pub async fn index_articles(&self, conn: database::DatabaseConnection) -> Result<(), SearchError> {
        self.index_all(conn).await
    }

    pub async fn index_all(&self, conn: database::DatabaseConnection) -> Result<(), SearchError> {
        let mut index_writer = self.index.writer(50_000_000)?;
        index_writer.delete_all_documents()?;

        use database::repositories::{BookRepository, PortfolioRepository};

        // 1. Index Articles (Database + content/articles/)
        let article_service = articles::service::ArticleService::new(conn.clone());
        match article_service.get_all_articles().await {
            Ok(articles) => {
                for article in articles {
                    let mut doc = TantivyDocument::default();
                    let clean_body = strip_html_tags(&article.body);
                    doc.add_text(self.title_field, &article.title);
                    doc.add_text(self.body_field, &clean_body);
                    doc.add_text(self.tags_field, &article.tags.join(" "));
                    doc.add_text(self.slug_field, format!("articles/{}", article.slug));
                    doc.add_text(self.type_field, "Article");
                    index_writer.add_document(doc)?;
                }
            }
            Err(err) => tracing::warn!(error = %err, "Failed to load articles for search indexing"),
        }

        // 2. Index Projects (Database + content/projects/)
        let portfolio_service = portfolio::service::PortfolioService::new(conn.clone());
        match portfolio_service.get_all_projects().await {
            Ok(projects) => {
                for p in projects {
                    let mut doc = TantivyDocument::default();
                    let body = format!("{} {}", p.description, strip_html_tags(&p.content_html));
                    doc.add_text(self.title_field, &p.title);
                    doc.add_text(self.body_field, truncate_utf8(&body, MAX_INDEXED_BODY_BYTES));
                    doc.add_text(self.tags_field, &p.tags.join(" "));
                    doc.add_text(self.slug_field, format!("projects/{}", p.slug));
                    doc.add_text(self.type_field, "Project");
                    index_writer.add_document(doc)?;
                }
            }
            Err(err) => tracing::warn!(error = %err, "Failed to load projects for search indexing"),
        }

        // 3. Index Books & Chapters
        let book_repo = BookRepository::new(conn.clone());
        match book_repo.get_all_books().await {
            Ok(books) => {
                for b in books {
                    let mut doc = TantivyDocument::default();
                    doc.add_text(self.title_field, &b.title);
                    doc.add_text(self.body_field, b.description.unwrap_or_default());
                    doc.add_text(self.slug_field, format!("books/{}", b.slug));
                    doc.add_text(self.type_field, "Book");
                    index_writer.add_document(doc)?;
                }
            }
            Err(err) => tracing::warn!(error = %err, "Failed to load books for search indexing"),
        }

        // 4. Index local book chapters from content/books/
        if let Ok(entries) = fs::read_dir("content/books") {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let book_slug = path.file_name().and_then(|s| s.to_str()).unwrap_or_default();
                    if let Ok(ch_entries) = fs::read_dir(&path) {
                        for ch in ch_entries.flatten() {
                            let ch_path = ch.path();
                            if ch_path.extension().and_then(|s| s.to_str()) == Some("md") {
                                if let Ok(md_content) = fs::read_to_string(&ch_path) {
                                    let filename = ch_path
                                        .file_name()
                                        .and_then(|s| s.to_str())
                                        .unwrap_or_default();
                                    let title = filename.replace(".md", "").replace('-', " ");

                                    let mut doc = TantivyDocument::default();
                                    doc.add_text(self.title_field, &title);
                                    doc.add_text(
                                        self.body_field,
                                        truncate_utf8(&md_content, MAX_INDEXED_BODY_BYTES),
                                    );
                                    doc.add_text(
                                        self.slug_field,
                                        format!("books/{}/{}", book_slug, filename),
                                    );
                                    doc.add_text(self.type_field, "Book Chapter");
                                    index_writer.add_document(doc)?;
                                }
                            }
                        }
                    }
                }
            }
        }

        // 5. Index Skills & Experience
        let portfolio_repo = PortfolioRepository::new(conn);
        match portfolio_repo.get_skills().await {
            Ok(skills) => {
                for s in skills {
                    let mut doc = TantivyDocument::default();
                    doc.add_text(self.title_field, &s.name);
                    doc.add_text(self.body_field, format!("Technical Skill in {}", s.category));
                    doc.add_text(self.slug_field, "resume");
                    doc.add_text(self.type_field, "Skill");
                    index_writer.add_document(doc)?;
                }
            }
            Err(err) => tracing::warn!(error = %err, "Failed to load skills for search indexing"),
        }

        index_writer.commit()?;
        Ok(())
    }

    pub fn search(&self, query_str: &str) -> Result<Vec<SearchResult>, SearchError> {
        let trimmed = query_str.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }

        let reader = self.index.reader_builder().try_into()?;
        let searcher = reader.searcher();

        let query_parser = QueryParser::for_index(
            &self.index,
            vec![self.title_field, self.body_field, self.tags_field],
        );

        let (query, _errors) = query_parser.parse_query_lenient(trimmed);
        let top_docs = searcher.search(&query, &TopDocs::with_limit(15))?;

        let mut snippet_generator = SnippetGenerator::create(&searcher, &*query, self.body_field)?;
        snippet_generator.set_max_num_chars(160);

        let mut results = Vec::new();
        for (_score, doc_address) in top_docs {
            let retrieved_doc: TantivyDocument = searcher.doc(doc_address)?;

            let title = retrieved_doc
                .get_first(self.title_field)
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();

            let slug = retrieved_doc
                .get_first(self.slug_field)
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();

            let doc_type = retrieved_doc
                .get_first(self.type_field)
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();

            let snippet_html = snippet_generator.snippet_from_doc(&retrieved_doc).to_html();
            let snippet = if snippet_html.trim().is_empty() {
                title.clone()
            } else {
                snippet_html
            };

            results.push(SearchResult {
                title,
                slug,
                doc_type,
                snippet,
            });
        }

        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_html_tags() {
        let html = r#"<div class="prose"><h1>Rust Systems</h1><p>Zero-copy <code>io_uring</code></p></div>"#;
        let plain = strip_html_tags(html);
        assert!(plain.contains("Rust Systems"));
        assert!(plain.contains("Zero-copy"));
        assert!(!plain.contains("<div"));
        assert!(!plain.contains("class="));
    }

    #[test]
    fn test_truncate_utf8_boundary_safe() {
        let s = "hello 🚀 world";
        let t = truncate_utf8(s, 8);
        assert!(t.len() <= 8);
        assert!(std::str::from_utf8(t.as_bytes()).is_ok());
    }
}
