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
            if pre.dataset().get("copyAttached").is_some() {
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

pub fn extract_toc_from_html(html: &str) -> Vec<(u8, String, String)> {
    let mut toc = Vec::new();
    for (level, tag_open, tag_close) in [(2u8, "<h2 ", "</h2>"), (3u8, "<h3 ", "</h3>")] {
        let mut rest = html;
        while let Some(start) = rest.find(tag_open) {
            let after_open = &rest[start..];
            let Some(end) = after_open.find(tag_close) else { break };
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
                            .filter_map(|(i, s)| if i == 0 { Some(s) } else { s.split_once('>').map(|(_, t)| t) })
                            .collect::<String>()
                            .trim()
                            .to_string();
                        if !id.is_empty() && !title.is_empty() {
                            toc.push((level, title, id));
                        }
                    }
                }
            }
            rest = &after_open[end + tag_close.len()..];
        }
    }
    toc
}


pub fn render_markdown_preview(md: &str) -> String {
    use pulldown_cmark::{html, Options, Parser};
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_HEADING_ATTRIBUTES);
    let parser = Parser::new_ext(md, options);
    let mut html_out = String::new();
    html::push_html(&mut html_out, parser);
    html_out
        .replace("<p>[!NOTE]", r#"<div class="callout callout-note"><span class="callout-badge">NOTE</span><p>"#)
        .replace("<p>[!TIP]", r#"<div class="callout callout-tip"><span class="callout-badge">TIP</span><p>"#)
        .replace("<p>[!WARNING]", r#"<div class="callout callout-warning"><span class="callout-badge">WARNING</span><p>"#)
        .replace("<p>[!CAUTION]", r#"<div class="callout callout-caution"><span class="callout-badge">CAUTION</span><p>"#)
        .replace("<p>[!IMPORTANT]", r#"<div class="callout callout-important"><span class="callout-badge">IMPORTANT</span><p>"#)
}

