#[cfg(not(feature = "ssr"))]
pub fn enhance_prose_dom() {
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;

    let Some(win) = web_sys::window() else { return };
    let Some(doc) = win.document() else { return };

    if let Ok(pres) = doc.query_selector_all(".prose pre") {
        for i in 0..pres.length() {
            let Some(node) = pres.item(i) else { continue };
            let Ok(pre) = node.dyn_into::<web_sys::HtmlElement>() else { continue };
            // Skip code blocks already wrapped by MarkdownService with a copy header.
            if pre.class_name().contains("highlight-code")
                || pre.dataset().get("copyAttached").is_some()
            {
                continue;
            }
            let _ = pre.dataset().set("copyAttached", "1");
            let _ = pre.style().set_property("position", "relative");

            let Ok(btn_el) = doc.create_element("button") else { continue };
            let Ok(btn) = btn_el.dyn_into::<web_sys::HtmlElement>() else { continue };
            let _ = btn.set_attribute("type", "button");
            btn.set_class_name("btn btn-secondary");
            btn.set_inner_text("Copy");
            let _ = btn.style().set_css_text(
                "position:absolute;top:0.5rem;right:0.5rem;padding:0.2rem 0.55rem;font-size:0.75rem;opacity:0.85;z-index:2;",
            );

            let pre_clone = pre.clone();
            let btn_clone = btn.clone();
            let win_clone = win.clone();
            let cb = Closure::<dyn FnMut(web_sys::Event)>::new(move |_: web_sys::Event| {
                let text = pre_clone
                    .query_selector("code")
                    .ok()
                    .flatten()
                    .and_then(|c| c.dyn_into::<web_sys::HtmlElement>().ok())
                    .map(|c| c.inner_text())
                    .unwrap_or_else(|| pre_clone.inner_text());
                let clipboard = win_clone.navigator().clipboard();
                let _ = clipboard.write_text(&text);
                btn_clone.set_inner_text("Copied!");
                let btn_reset = btn_clone.clone();
                let reset_cb = Closure::once(move || {
                    btn_reset.set_inner_text("Copy");
                });
                let _ = win_clone.set_timeout_with_callback_and_timeout_and_arguments_0(
                    reset_cb.as_ref().unchecked_ref(),
                    1500,
                );
                reset_cb.forget();
            });
            let _ = btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
            let _ = pre.append_child(&btn);
        }
    }

    if let Ok(headings) = doc.query_selector_all(".prose h2[id], .prose h3[id]") {
        for i in 0..headings.length() {
            let Some(node) = headings.item(i) else { continue };
            let Ok(h) = node.dyn_into::<web_sys::HtmlElement>() else { continue };
            if h.dataset().get("anchorAttached").is_some() {
                continue;
            }
            // Skip headings that already include a server-rendered anchor link.
            if h.query_selector(".heading-anchor")
                .ok()
                .flatten()
                .is_some()
            {
                let _ = h.dataset().set("anchorAttached", "1");
                continue;
            }
            let _ = h.dataset().set("anchorAttached", "1");
            let id = h.id();
            if id.is_empty() {
                continue;
            }
            let Ok(a_el) = doc.create_element("a") else { continue };
            let Ok(a) = a_el.dyn_into::<web_sys::HtmlElement>() else { continue };
            let _ = a.set_attribute("href", &format!("#{}", id));
            let _ = a.set_attribute("aria-label", "Link to section");
            a.set_inner_text(" #");
            let _ = a.style().set_css_text(
                "opacity:0.45;text-decoration:none;font-weight:400;margin-left:0.35rem;",
            );
            let _ = h.append_child(&a);
        }
    }
}

pub fn url_encode_query(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

pub fn estimate_html_reading_time(html: &str) -> u32 {
    let mut in_tag = false;
    let mut text = String::with_capacity(html.len());
    for ch in html.chars() {
        match ch {
            '<' => {
                in_tag = true;
                text.push(' ');
            }
            '>' => in_tag = false,
            _ if !in_tag => text.push(ch),
            _ => {}
        }
    }
    let words = text.split_whitespace().count();
    words.div_ceil(200).max(1) as u32
}

/// Extracts `<h2>` and `<h3>` headings in document order as `(level, title, id)`.
pub fn extract_toc_from_html(html: &str) -> Vec<(u8, String, String)> {
    let mut toc = Vec::new();
    let mut pos = 0;

    while pos < html.len() {
        let rest = &html[pos..];
        let next_h2 = rest.find("<h2 ");
        let next_h3 = rest.find("<h3 ");

        let (rel_start, level, tag_close) = match (next_h2, next_h3) {
            (Some(a), Some(b)) if a <= b => (a, 2u8, "</h2>"),
            (Some(_), Some(b)) => (b, 3u8, "</h3>"),
            (Some(a), None) => (a, 2u8, "</h2>"),
            (None, Some(b)) => (b, 3u8, "</h3>"),
            (None, None) => break,
        };

        let after_open = &rest[rel_start..];
        let Some(end) = after_open.find(tag_close) else {
            break;
        };
        let block = &after_open[..end];
        if let Some(id_start) = block.find("id=\"") {
            let id_rest = &block[id_start + 4..];
            if let Some(id_end) = id_rest.find('"') {
                let id = id_rest[..id_end].to_string();
                if let Some(gt) = block.find('>') {
                    let raw_text = &block[gt + 1..];
                    let title = raw_text
                        .split('<')
                        .enumerate()
                        .filter_map(|(i, s)| {
                            if i == 0 {
                                Some(s)
                            } else {
                                s.split_once('>').map(|(_, t)| t)
                            }
                        })
                        .collect::<String>()
                        .trim_start_matches('#')
                        .trim()
                        .to_string();
                    if !id.is_empty() && !title.is_empty() {
                        toc.push((level, title, id));
                    }
                }
            }
        }
        pos += rel_start + end + tag_close.len();
    }

    toc
}

pub fn render_markdown_preview(md: &str) -> String {
    use pulldown_cmark::{html, CowStr, Event, Options, Parser};

    const CALLOUTS: [(&str, &str, &str); 5] = [
        ("[!NOTE]", "callout-note", "NOTE"),
        ("[!TIP]", "callout-tip", "TIP"),
        ("[!WARNING]", "callout-warning", "WARNING"),
        ("[!CAUTION]", "callout-caution", "CAUTION"),
        ("[!IMPORTANT]", "callout-important", "IMPORTANT"),
    ];

    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_HEADING_ATTRIBUTES);

    let mut coalesced = Vec::new();
    for event in Parser::new_ext(md, options) {
        match (coalesced.last_mut(), event) {
            (Some(Event::Text(prev)), Event::Text(next)) => {
                let mut combined = prev.to_string();
                combined.push_str(&next);
                *prev = CowStr::Boxed(combined.into_boxed_str());
            }
            (_, ev) => coalesced.push(ev),
        }
    }

    let mut events = Vec::new();
    for event in coalesced {
        if let Event::Text(ref text) = event {
            let s = text.as_ref();
            if let Some((marker, class_name, label)) =
                CALLOUTS.iter().find(|(m, _, _)| s.starts_with(m))
            {
                events.push(Event::Html(CowStr::Boxed(
                    format!(
                        r#"<div class="callout {}"><span class="callout-badge">{}</span>"#,
                        class_name, label
                    )
                    .into_boxed_str(),
                )));
                events.push(Event::Text(CowStr::Boxed(
                    s.trim_start_matches(marker)
                        .trim()
                        .to_string()
                        .into_boxed_str(),
                )));
                events.push(Event::Html(CowStr::Boxed("</div>".to_string().into_boxed_str())));
                continue;
            }
        }
        events.push(event);
    }

    let mut html_out = String::new();
    html::push_html(&mut html_out, events.into_iter());
    html_out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_url_encode_query() {
        assert_eq!(url_encode_query("Rust & Systems"), "Rust%20%26%20Systems");
        assert_eq!(url_encode_query("hello-world_1.0"), "hello-world_1.0");
    }

    #[test]
    fn test_estimate_html_reading_time() {
        let html = format!("<p>{}</p>", "word ".repeat(450));
        assert_eq!(estimate_html_reading_time(&html), 3);
    }

    #[test]
    fn test_extract_toc_preserves_document_order() {
        let html = r##"<h2 id="intro"><a href="#intro">#</a>Intro</h2><h3 id="sub-a"><a href="#sub-a">#</a>Sub A</h3><h2 id="arch"><a href="#arch">#</a>Architecture</h2>"##;
        let toc = extract_toc_from_html(html);
        assert_eq!(toc.len(), 3);
        assert_eq!(toc[0], (2, "Intro".to_string(), "intro".to_string()));
        assert_eq!(toc[1], (3, "Sub A".to_string(), "sub-a".to_string()));
        assert_eq!(toc[2], (2, "Architecture".to_string(), "arch".to_string()));
    }

    #[test]
    fn test_render_markdown_preview_closes_callout_div() {
        let html = render_markdown_preview("[!NOTE] Check invariants.");
        assert!(html.contains(r#"class="callout callout-note""#));
        assert!(html.contains("</div>"));
    }
}
