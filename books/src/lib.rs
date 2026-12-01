pub mod models;
pub mod service;

pub use models::*;
pub use service::*;

use regex::Regex;
use std::sync::OnceLock;

struct HtmlToMdRegexes {
    pre: Regex,
    headings: Vec<(Regex, &'static str)>,
    link: Regex,
    inline: Vec<(Regex, &'static str)>,
    strip_tags: Regex,
}

static HTML_TO_MD_RE: OnceLock<HtmlToMdRegexes> = OnceLock::new();

fn regexes() -> &'static HtmlToMdRegexes {
    HTML_TO_MD_RE.get_or_init(|| {
        let pre = Regex::new(
            r#"(?is)<pre[^>]*>\s*<code(?:\s+class="language-([^"]*)")?[^>]*>(.*?)</code>\s*</pre>"#,
        )
        .expect("valid pre regex");

        let headings = [("h1", "# "), ("h2", "## "), ("h3", "### "), ("h4", "#### ")]
            .into_iter()
            .map(|(tag, prefix)| {
                let re = Regex::new(&format!(r#"(?is)<{tag}[^>]*>(.*?)</{tag}>"#))
                    .expect("valid heading regex");
                (re, prefix)
            })
            .collect();

        let link = Regex::new(r#"(?is)<a\s+[^>]*href="([^"]*)"[^>]*>(.*?)</a>"#)
            .expect("valid link regex");

        let inline = [
            (r#"(?is)<code[^>]*>(.*?)</code>"#, "`$1`"),
            (r#"(?is)<(?:strong|b)[^>]*>(.*?)</(?:strong|b)>"#, "**$1**"),
            (r#"(?is)<(?:em|i)[^>]*>(.*?)</(?:em|i)>"#, "*$1*"),
            (r#"(?is)<li[^>]*>(.*?)</li>"#, "- $1\n"),
            (r#"(?is)<p[^>]*>(.*?)</p>"#, "$1\n\n"),
            (r#"(?is)<br\s*/?>"#, "\n"),
        ]
        .into_iter()
        .map(|(pat, rep)| (Regex::new(pat).expect("valid inline regex"), rep))
        .collect();

        let strip_tags = Regex::new(r#"(?is)<[^>]+>"#).expect("valid strip_tags regex");

        HtmlToMdRegexes {
            pre,
            headings,
            link,
            inline,
            strip_tags,
        }
    })
}

/// Pure-Rust HTML to GitHub-Flavored Markdown converter used by offline book importers.
pub fn html_to_markdown(html: &str) -> String {
    let re = regexes();
    let mut out = html.to_string();

    // Preformatted code blocks first
    out = re
        .pre
        .replace_all(&out, |caps: &regex::Captures| {
            let lang = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            let code = unescape_html(caps.get(2).map(|m| m.as_str()).unwrap_or(""));
            format!("\n```{}\n{}\n```\n\n", lang, code.trim_matches('\n'))
        })
        .into_owned();

    // Headings
    for (heading_re, prefix) in &re.headings {
        out = heading_re
            .replace_all(&out, |caps: &regex::Captures| {
                format!("\n{prefix}{}\n\n", caps[1].trim())
            })
            .into_owned();
    }

    // Links
    out = re
        .link
        .replace_all(&out, |caps: &regex::Captures| {
            format!("[{}]({})", caps[2].trim(), &caps[1])
        })
        .into_owned();

    // Inline formatting & lists
    for (inline_re, rep) in &re.inline {
        out = inline_re.replace_all(&out, *rep).into_owned();
    }

    // Strip any remaining HTML tags
    out = re.strip_tags.replace_all(&out, "").into_owned();

    unescape_html(&out).trim().to_string()
}

fn unescape_html(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_html_to_markdown() {
        let html = r#"<h1>Title</h1><p>Hello <strong>world</strong> and <code>rust</code>.</p><pre><code class="language-rust">fn main() {}</code></pre>"#;
        let md = html_to_markdown(html);
        assert!(md.contains("# Title"));
        assert!(md.contains("Hello **world** and `rust`."));
        assert!(md.contains("```rust\nfn main() {}\n```"));
    }

    #[test]
    fn fuzz_html_to_markdown_never_panics() {
        let mut state = 0x517c_c1b7_2722_0a95u64;
        let frags = [
            "<h1>", "</h1>", "<p>", "</p>", "<strong>", "</strong>", "<code>", "</code>",
            "<pre><code class=\"language-rust\">", "</code></pre>", "<a href=\"x\">", "</a>",
            "<ul><li>", "</li></ul>", "<br/>", "<div>", "</div>", "hello ", "\n", "<>",
        ];
        for _ in 0..1000 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let len = (state % 32) as usize;
            let mut html = String::new();
            for _ in 0..len {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                html.push_str(frags[(state as usize) % frags.len()]);
            }
            let _ = html_to_markdown(&html);
        }
    }
}
