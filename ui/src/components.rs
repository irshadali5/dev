use leptos::*;
use leptos_router::*;
use api::*;
use crate::utils::url_encode_query;

#[component]
pub fn ContactForm() -> impl IntoView {
    let (name, set_name) = create_signal(String::new());
    let (email, set_email) = create_signal(String::new());
    let (message, set_message) = create_signal(String::new());
    let (honeypot, set_honeypot) = create_signal(String::new());
    let (status, set_status) = create_signal(Option::<bool>::None);
    let (is_submitting, set_submitting) = create_signal(false);

    let submit_form = create_action(move |(n, e, m, hp): &(String, String, String, String)| {
        let n = n.clone();
        let e = e.clone();
        let m = m.clone();
        let hp = hp.clone();
        async move {
            set_submitting.set(true);
            let res = submit_contact_form(n, e, m, Some(hp)).await;
            set_submitting.set(false);
            set_status.set(Some(res.is_ok()));
            if res.is_ok() {
                set_name.set(String::new());
                set_email.set(String::new());
                set_message.set(String::new());
                set_honeypot.set(String::new());
            }
        }
    });

    view! {
        <section class="page-section container">
            <div class="section-header" style="text-align: center;">
                <span class="section-label">"Get In Touch"</span>
                <h2 class="section-title">"Ready to build something great?"</h2>
                <p class="section-subtitle mx-auto">"Fill out the form below or email me directly. I'll get back to you within 24 hours."</p>
            </div>
            
            <div class="contact-form-container">
                <form on:submit=move |ev| {
                    ev.prevent_default();
                    submit_form.dispatch((name.get(), email.get(), message.get(), honeypot.get()));
                }>
                    <input
                        type="text"
                        name="website"
                        tabindex="-1"
                        autocomplete="off"
                        aria-hidden="true"
                        style="position:absolute;left:-9999px;opacity:0;height:0;width:0;pointer-events:none;"
                        prop:value=honeypot
                        on:input=move |ev| set_honeypot.set(event_target_value(&ev))
                    />
                    <div class="form-field">
                        <label for="name">"Name"</label>
                        <input id="name" type="text" required
                            prop:value=name
                            on:input=move |ev| set_name.set(event_target_value(&ev)) />
                    </div>
                    
                    <div class="form-field">
                        <label for="email">"Email Address"</label>
                        <input id="email" type="email" required
                            prop:value=email
                            on:input=move |ev| set_email.set(event_target_value(&ev)) />
                    </div>
                    
                    <div class="form-field">
                        <label for="message">"Message"</label>
                        <textarea id="message" required
                            prop:value=message
                            on:input=move |ev| set_message.set(event_target_value(&ev))></textarea>
                    </div>
                    
                    <button type="submit" class="form-submit-btn" disabled=move || is_submitting.get()>
                        {move || if is_submitting.get() { "Sending..." } else { "Send Message" }}
                    </button>
                    
                    {move || match status.get() {
                        Some(true) => view! { <div class="form-feedback success">"Message sent successfully!"</div> }.into_view(),
                        Some(false) => view! { <div class="form-feedback error">"Failed to send message. Please try again."</div> }.into_view(),
                        None => view! {}.into_view(),
                    }}
                </form>
            </div>
        </section>
    }
}


#[component]
pub fn NewsletterForm() -> impl IntoView {
    let (email, set_email) = create_signal(String::new());
    let (honeypot, set_honeypot) = create_signal(String::new());
    let (submitted, set_submitted) = create_signal(false);
    let (err, set_err) = create_signal(String::new());

    let subscribe_action = create_action(move |(em, hp): &(String, String)| {
        let em = em.clone();
        let hp = hp.clone();
        async move {
            api::subscribe_newsletter(em, Some(hp)).await
        }
    });

    view! {
        <div>
            {move || if submitted.get() {
                view! {
                    <p style="color: var(--accent); font-weight: 600; padding: 0.75rem; background: rgba(59, 130, 246, 0.1); border-radius: var(--radius-md); max-width: 400px; margin: 0 auto;">
                        "&check; You're subscribed to the newsletter!"
                    </p>
                }.into_view()
            } else {
                view! {
                    <form on:submit=move |ev| {
                        ev.prevent_default();
                        let val = email.get();
                        if !val.is_empty() && val.contains('@') {
                            subscribe_action.dispatch((val, honeypot.get()));
                            set_submitted.set(true);
                            set_err.set(String::new());
                        } else {
                            set_err.set("Please enter a valid email address".to_string());
                        }
                    } style="display: flex; gap: 0.5rem; justify-content: center; max-width: 440px; margin: 0 auto; flex-wrap: wrap;">
                        <input
                            type="text"
                            name="website"
                            tabindex="-1"
                            autocomplete="off"
                            aria-hidden="true"
                            style="position:absolute;left:-9999px;opacity:0;height:0;width:0;pointer-events:none;"
                            prop:value=honeypot
                            on:input=move |ev| set_honeypot.set(event_target_value(&ev))
                        />
                        <input 
                            type="email" 
                            class="form-input" 
                            placeholder="your.email@domain.com" 
                            required=true 
                            style="flex: 1; min-width: 220px;"
                            prop:value=email
                            on:input=move |ev| set_email.set(event_target_value(&ev))
                        />
                        <button type="submit" class="btn btn-primary" style="white-space: nowrap;">"Subscribe"</button>
                    </form>
                }.into_view()
            }}
            {move || {
                let error = err.get();
                if !error.is_empty() {
                    view! { <p style="color: #ef4444; font-size: 0.85rem; margin-top: 0.5rem;">{error}</p> }.into_view()
                } else {
                    view! { <span></span> }.into_view()
                }
            }}
        </div>
    }
}


#[component]
pub fn ShareBar(title: String, url: String) -> impl IntoView {
    let (copied, set_copied) = create_signal(false);
    let url_for_copy = url.clone();
    let encoded_url = url_encode_query(&url);
    let encoded_title = url_encode_query(&title);
    let x_href = format!("https://twitter.com/intent/tweet?text={}&url={}", encoded_title, encoded_url);
    let hn_href = format!("https://news.ycombinator.com/submitlink?u={}&t={}", encoded_url, encoded_title);
    let li_href = format!("https://www.linkedin.com/sharing/share-offsite/?url={}", encoded_url);

    view! {
        <div style="display: flex; align-items: center; gap: 0.5rem; flex-wrap: wrap; margin-bottom: 1.5rem;">
            <span class="text-muted" style="font-size: 0.85rem; margin-right: 0.25rem;">"Share:"</span>
            <button
                type="button"
                class="glass-button btn-sm"
                on:click=move |_| {
                    #[cfg(target_arch = "wasm32")]
                    {
                        if let Some(win) = web_sys::window() {
                            let _ = win.navigator().clipboard().write_text(&url_for_copy);
                        }
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let _ = &url_for_copy;
                    }
                    set_copied.set(true);
                }
            >
                {move || if copied.get() { "✓ Copied Link" } else { "Copy Link" }}
            </button>
            <a href=x_href target="_blank" rel="noopener noreferrer" class="glass-button btn-sm">"X / Twitter"</a>
            <a href=hn_href target="_blank" rel="noopener noreferrer" class="glass-button btn-sm">"Hacker News"</a>
            <a href=li_href target="_blank" rel="noopener noreferrer" class="glass-button btn-sm">"LinkedIn"</a>
        </div>
    }
}


#[component]
pub fn CommandPalette(
    is_open: ReadSignal<bool>,
    set_open: WriteSignal<bool>,
) -> impl IntoView {
    let (query, set_query) = create_signal(String::new());
    let search_action = create_action(|q: &String| {
        let q = q.clone();
        async move {
            if q.trim().is_empty() {
                Vec::new()
            } else {
                api::search_content(q).await.unwrap_or_default()
            }
        }
    });

    let on_input = move |ev| {
        let val = event_target_value(&ev);
        set_query.set(val.clone());
        search_action.dispatch(val);
    };

    view! {
        {move || if is_open.get() {
            view! {
                <div class="cmd-palette-backdrop animate-fade-in" on:click=move |_| set_open.set(false)>
                    <div class="cmd-palette-modal glass-panel" on:click=move |ev| ev.stop_propagation()>
                        <div class="cmd-palette-search-bar">
                            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class="cmd-palette-icon">
                                <circle cx="11" cy="11" r="8"></circle>
                                <line x1="21" y1="21" x2="16.65" y2="16.65"></line>
                            </svg>
                            <input 
                                type="text" 
                                class="cmd-palette-input" 
                                placeholder="Type to search articles, books, projects, skills... (ESC to close)" 
                                autofocus=true 
                                prop:value=query
                                on:input=on_input
                            />
                            <kbd class="cmd-palette-kbd">"ESC"</kbd>
                        </div>
                        <div class="cmd-palette-results">
                            {move || {
                                let res = search_action.value().get();
                                match res {
                                    Some(items) if !items.is_empty() => {
                                        items.into_iter().map(|item| {
                                            let url = match item.doc_type.as_str() {
                                                "Article" => format!("/articles/{}", item.slug),
                                                "Book" => format!("/books/{}", item.slug),
                                                "Book Chapter" => format!("/books/{}", item.slug),
                                                "Project" => format!("/projects/{}", item.slug),
                                                "Skill" => "/about".to_string(),
                                                _ => format!("/articles/{}", item.slug),
                                            };
                                            let doc_type = item.doc_type.clone();
                                            let title = item.title.clone();
                                            let snippet = item.snippet.clone();
                                            view! {
                                                <A 
                                                    href=url 
                                                    class="cmd-palette-item" 
                                                    on:click=move |_| set_open.set(false)
                                                >
                                                    <div class="cmd-palette-item-header">
                                                        <span class="cmd-palette-item-type">{doc_type}</span>
                                                        <span class="cmd-palette-item-title">{title}</span>
                                                    </div>
                                                    <p class="cmd-palette-item-snippet" inner_html=snippet></p>
                                                </A>
                                            }
                                        }).collect_view()
                                    }
                                    Some(_) if !query.get().is_empty() => {
                                        view! {
                                            <div class="cmd-palette-empty">
                                                <p>"No results found for \"" {query.get()} "\""</p>
                                            </div>
                                        }.into_view()
                                    }
                                    _ => {
                                        view! {
                                            <div class="cmd-palette-quick-links">
                                                <span class="cmd-palette-section-title">"Quick Navigation"</span>
                                                <A href="/projects" class="cmd-palette-item" on:click=move |_| set_open.set(false)>
                                                    <span class="cmd-palette-item-title">"🛠 Projects & Architectural Showcases"</span>
                                                </A>
                                                <A href="/experience" class="cmd-palette-item" on:click=move |_| set_open.set(false)>
                                                    <span class="cmd-palette-item-title">"💼 Experience, Career & Credentials"</span>
                                                </A>
                                                <A href="/articles" class="cmd-palette-item" on:click=move |_| set_open.set(false)>
                                                    <span class="cmd-palette-item-title">"📝 Articles & Systems Engineering"</span>
                                                </A>
                                                <A href="/books" class="cmd-palette-item" on:click=move |_| set_open.set(false)>
                                                    <span class="cmd-palette-item-title">"📚 Books & Technical Manuals"</span>
                                                </A>
                                                <A href="/uses" class="cmd-palette-item" on:click=move |_| set_open.set(false)>
                                                    <span class="cmd-palette-item-title">"⚙️ Uses — Hardware, Linux Kernel & Toolchain"</span>
                                                </A>
                                                <A href="/tools" class="cmd-palette-item" on:click=move |_| set_open.set(false)>
                                                    <span class="cmd-palette-item-title">"⚡ Systems Benchmarks & Latency Tools"</span>
                                                </A>
                                                <A href="/resume" class="cmd-palette-item" on:click=move |_| set_open.set(false)>
                                                    <span class="cmd-palette-item-title">"📄 Resume / CV"</span>
                                                </A>
                                                <A href="/contact" class="cmd-palette-item" on:click=move |_| set_open.set(false)>
                                                    <span class="cmd-palette-item-title">"📬 Contact & Direct Dispatch"</span>
                                                </A>
                                            </div>
                                        }.into_view()
                                    }
                                }
                            }}
                        </div>
                    </div>
                </div>
            }.into_view()
        } else {
            view! { <div></div> }.into_view()
        }}
    }
}

#[component]
pub fn ReadingProgressBar() -> impl IntoView {
    let (progress, set_progress) = create_signal(0.0);
    let _ = &set_progress;

    let _ = window_event_listener(ev::scroll, move |_| {
        #[cfg(not(feature = "ssr"))]
        {
            if let Some(win) = web_sys::window() {
                if let Some(doc) = win.document() {
                    if let Some(elem) = doc.document_element() {
                        let scroll_top = elem.scroll_top() as f64;
                        let scroll_height = elem.scroll_height() as f64;
                        let client_height = elem.client_height() as f64;
                        let total = scroll_height - client_height;
                        if total > 0.0 {
                            let pct = (scroll_top / total) * 100.0;
                            set_progress.set(pct.clamp(0.0, 100.0));
                        }
                    }
                }
            }
        }
    });

    view! {
        <div 
            class="reading-progress-bar" 
            style=move || format!("width: {}%;", progress.get())
        ></div>
    }
}

#[component]
pub fn AudioReader(content_selector: &'static str) -> impl IntoView {
    let (is_playing, set_playing) = create_signal(false);
    let (is_paused, set_paused) = create_signal(false);
    let (rate, set_rate) = create_signal(1.0f32);
    let _ = (content_selector, &set_playing, &is_paused, &set_paused);

    let play = move || {
        #[cfg(not(feature = "ssr"))]
        {
            if let Some(win) = web_sys::window() {
                if let Ok(synth) = win.speech_synthesis() {
                    if is_paused.get() {
                        synth.resume();
                        set_paused.set(false);
                        set_playing.set(true);
                        return;
                    }
                    
                    synth.cancel();

                    if let Some(doc) = win.document() {
                        if let Ok(Some(elem)) = doc.query_selector(content_selector) {
                            let text = elem.text_content().unwrap_or_default();
                            if !text.is_empty() {
                                if let Ok(utterance) = web_sys::SpeechSynthesisUtterance::new_with_text(&text) {
                                    utterance.set_rate(rate.get());
                                    synth.speak(&utterance);
                                    set_playing.set(true);
                                    set_paused.set(false);
                                }
                            }
                        }
                    }
                }
            }
        }
    };

    let pause = move || {
        #[cfg(not(feature = "ssr"))]
        {
            if let Some(win) = web_sys::window() {
                if let Ok(synth) = win.speech_synthesis() {
                    synth.pause();
                    set_paused.set(true);
                    set_playing.set(false);
                }
            }
        }
    };

    let stop = move || {
        #[cfg(not(feature = "ssr"))]
        {
            if let Some(win) = web_sys::window() {
                if let Ok(synth) = win.speech_synthesis() {
                    synth.cancel();
                    set_playing.set(false);
                    set_paused.set(false);
                }
            }
        }
    };

    let set_speed = move |new_rate: f32| {
        set_rate.set(new_rate);
        #[cfg(not(feature = "ssr"))]
        {
            if is_playing.get() {
                stop();
                play();
            }
        }
    };

    view! {
        <div class="audio-reader-bar glass-panel" style="margin-bottom: 2rem; padding: 0.75rem 1.25rem; display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 1rem; border-radius: var(--radius-md);">
            <div style="display: flex; align-items: center; gap: 0.75rem;">
                <span style="font-size: 1.2rem;">"🎙️"</span>
                <div>
                    <span style="font-weight: 600; font-size: 0.9rem; color: var(--text-main);">"Listen to this Content"</span>
                    <span class="text-muted" style="display: block; font-size: 0.75rem;">"Web Speech Audio Synthesizer"</span>
                </div>
            </div>

            <div style="display: flex; align-items: center; gap: 0.5rem; flex-wrap: wrap;">
                {move || if is_playing.get() {
                    view! {
                        <button class="btn btn-secondary" style="padding: 0.35rem 0.75rem; font-size: 0.85rem;" on:click=move |_| pause()>
                            "⏸ Pause"
                        </button>
                    }.into_view()
                } else {
                    view! {
                        <button class="btn btn-primary" style="padding: 0.35rem 0.75rem; font-size: 0.85rem;" on:click=move |_| play()>
                            "▶ Play"
                        </button>
                    }.into_view()
                }}

                <button class="btn btn-secondary" style="padding: 0.35rem 0.75rem; font-size: 0.85rem;" on:click=move |_| stop()>
                    "⏹ Stop"
                </button>

                <div style="display: flex; gap: 0.25rem; margin-left: 0.5rem;">
                    {[0.8f32, 1.0f32, 1.25f32, 1.5f32, 2.0f32].into_iter().map(|r| {
                        let active = move || (rate.get() - r).abs() < 0.01;
                        view! {
                            <button 
                                class=move || format!("tag-chip {}", if active() { "active" } else { "" })
                                style="padding: 0.2rem 0.5rem; font-size: 0.75rem;"
                                on:click=move |_| set_speed(r)
                            >
                                {format!("{}x", r)}
                            </button>
                        }
                    }).collect_view()}
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn BookmarkButton(slug: String, title: String, doc_type: String, url: String) -> impl IntoView {
    let (is_bookmarked, set_bookmarked) = create_signal(false);
    let s_clone = slug.clone();
    let _ = (&slug, &title, &doc_type, &url, &set_bookmarked, &s_clone);

    create_effect(move |_| {
        #[cfg(not(feature = "ssr"))]
        {
            if let Some(win) = web_sys::window() {
                if let Ok(Some(storage)) = win.local_storage() {
                    if let Ok(Some(data)) = storage.get_item("reading_bookmarks") {
                        if let Ok(items) = serde_json::from_str::<Vec<domain::models::BookmarkItem>>(&data) {
                            if items.iter().any(|i| i.slug == s_clone) {
                                set_bookmarked.set(true);
                            }
                        }
                    }
                }
            }
        }
    });

    let toggle = move |_| {
        #[cfg(not(feature = "ssr"))]
        {
            if let Some(win) = web_sys::window() {
                if let Ok(Some(storage)) = win.local_storage() {
                    let mut items: Vec<domain::models::BookmarkItem> = storage.get_item("reading_bookmarks")
                        .ok()
                        .flatten()
                        .and_then(|d| serde_json::from_str(&d).ok())
                        .unwrap_or_default();

                    let already = items.iter().position(|i| i.slug == slug);
                    if let Some(pos) = already {
                        items.remove(pos);
                        set_bookmarked.set(false);
                    } else {
                        items.push(domain::models::BookmarkItem {
                            slug: slug.clone(),
                            title: title.clone(),
                            doc_type: doc_type.clone(),
                            url: url.clone(),
                            timestamp: "Saved".to_string(),
                        });
                        set_bookmarked.set(true);
                    }

                    if let Ok(json) = serde_json::to_string(&items) {
                        let _ = storage.set_item("reading_bookmarks", &json);
                    }
                }
            }
        }
    };

    view! {
        <button 
            class="btn btn-secondary" 
            style="display: inline-flex; align-items: center; gap: 0.4rem; padding: 0.35rem 0.75rem; font-size: 0.85rem;"
            on:click=toggle
            title="Save for Later"
        >
            {move || if is_bookmarked.get() {
                view! { <span>"🔖 Saved"</span> }.into_view()
            } else {
                view! { <span>"📑 Save for Later"</span> }.into_view()
            }}
        </button>
    }
}

#[component]
pub fn GithubActivityFeed() -> impl IntoView {
    let activity_res = create_resource(|| (), |_| async move { api::get_github_activity().await.unwrap_or_default() });

    view! {
        <section class="page-section container" style="margin-top: 60px;">
            <div class="section-header">
                <span class="section-label">"Open Source"</span>
                <h2 class="section-title">"Live GitHub Activity"</h2>
                <p class="section-subtitle">"Real-time commit telemetry and open source contributions."</p>
            </div>

            <Suspense fallback=move || view! { <div class="skeleton-loader glass-panel" style="height: 160px;"></div> }>
                {move || activity_res.get().map(|events| {
                    view! {
                        <div class="github-activity-grid" style="display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 1rem;">
                            {events.into_iter().map(|ev| {
                                view! {
                                    <div class="glass-panel" style="padding: 1.25rem; border-radius: var(--radius-md); display: flex; flex-direction: column; justify-content: space-between;">
                                        <div>
                                            <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.5rem;">
                                                <a href=ev.url target="_blank" rel="noopener noreferrer" style="font-weight: 700; color: var(--accent); text-decoration: none; font-size: 0.95rem;">
                                                    {ev.repo}
                                                </a>
                                                <span class="tag" style="font-size: 0.7rem; padding: 2px 6px;">{ev.event_type}</span>
                                            </div>
                                            <p style="font-size: 0.85rem; color: var(--text-secondary); line-height: 1.4; margin-bottom: 0.75rem;">
                                                {ev.message}
                                            </p>
                                        </div>
                                        <span style="font-size: 0.75rem; color: var(--text-tertiary); font-family: var(--font-mono);">
                                            {ev.created_at}
                                        </span>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    }
                })}
            </Suspense>
        </section>
    }
}


#[component]
pub fn ClapButton(slug: String) -> impl IntoView {
    let slug_clone = slug.clone();
    let likes_res = create_resource(move || slug_clone.clone(), |s| async move {
        get_article_likes(s).await.unwrap_or(0)
    });

    let (optimistic_likes, set_optimistic_likes) = create_signal(Option::<u64>::None);
    let (is_pulsing, set_pulsing) = create_signal(false);

    let display_count = move || {
        optimistic_likes.get().unwrap_or_else(|| likes_res.get().unwrap_or(0))
    };

    let on_clap = {
        let slug = slug.clone();
        move |_| {
            let current = display_count();
            set_optimistic_likes.set(Some(current + 1));
            set_pulsing.set(true);

            let s = slug.clone();
            spawn_local(async move {
                if let Ok(new_count) = like_article(s).await {
                    set_optimistic_likes.set(Some(new_count));
                }
                set_pulsing.set(false);
            });
        }
    };

    view! {
        <button 
            class=move || format!("clap-btn {}", if is_pulsing.get() { "pulsing" } else { "" })
            on:click=on_clap
            title="Applaud / Clap"
            type="button"
        >
            <span class="clap-icon">"👏"</span>
            <span class="clap-count">{display_count}</span>
        </button>
    }
}

