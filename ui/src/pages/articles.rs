use leptos::*;
use leptos_meta::*;
use leptos_router::*;
use api::*;
use crate::components::{AudioReader, BookmarkButton, ClapButton, NewsletterForm, ReadingProgressBar, ShareBar};
use crate::pages::about::NotFound;
use crate::utils::{estimate_html_reading_time, extract_toc_from_html, url_encode_query};

#[component]
pub fn ArticlesPage() -> impl IntoView {
    let articles = create_resource(|| (), |_| async move { get_articles().await.unwrap_or_default() });
    let (selected_tag, set_selected_tag) = create_signal(Option::<String>::None);
    let (page, set_page) = create_signal(1usize);
    const PAGE_SIZE: usize = 10;

    let profile_res = use_context::<Resource<(), domain::models::SiteProfile>>();

    view! {
        <Title text=move || {
            let name = profile_res.and_then(|r| r.get()).map(|p| p.short_name).unwrap_or_else(|| "Dev".to_string());
            format!("Articles - {}", name)
        }/>
        <Meta name="description" content="Thoughts on Rust, Systems Engineering, and software architecture."/>
        <div class="page-section animate-fade-in container">
            <div class="articles-header">
                <div>
                    <h1 class="section-title">"Articles"</h1>
                    <p class="section-subtitle">"Thoughts on Rust, Systems Engineering, and software architecture."</p>
                </div>
            </div>
            <Transition fallback=move || view! { 
                <div class="articles-grid">
                    <div class="skeleton-loader article-card" style="height: 120px;"></div>
                    <div class="skeleton-loader article-card" style="height: 120px;"></div>
                </div> 
            }>
                {move || {
                    articles.get().map(|all_articles| {
                        if all_articles.is_empty() {
                            view! { <p class="text-muted">"No articles found."</p> }.into_view()
                        } else {
                            let mut tags_set = std::collections::BTreeSet::new();
                            for a in &all_articles {
                                for t in &a.tags {
                                    tags_set.insert(t.clone());
                                }
                            }
                            let tags_list: Vec<String> = tags_set.into_iter().collect();

                            let active_tag = selected_tag.get();
                            let filtered: Vec<_> = all_articles.into_iter().filter(|a| {
                                match &active_tag {
                                    Some(tag) => a.tags.contains(tag),
                                    None => true,
                                }
                            }).collect();

                            view! {
                                <div>
                                    <div class="tag-filter-bar">
                                        <button 
                                            class=move || format!("tag-chip {}", if selected_tag.get().is_none() { "active" } else { "" })
                                            on:click=move |_| { set_selected_tag.set(None); set_page.set(1); }
                                        >
                                            "All Articles"
                                        </button>
                                        {tags_list.into_iter().map(|tag| {
                                            let tag_for_click = tag.clone();
                                            let tag_for_active = tag.clone();
                                            view! {
                                                <button 
                                                    class=move || format!("tag-chip {}", if selected_tag.get().as_deref() == Some(&tag_for_active) { "active" } else { "" })
                                                    on:click=move |_| { set_selected_tag.set(Some(tag_for_click.clone())); set_page.set(1); }
                                                >
                                                    {tag}
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>

                                    {if filtered.is_empty() {
                                        view! { <p class="text-muted" style="padding: 2rem 0;">"No articles found matching this tag."</p> }.into_view()
                                    } else {
                                        let total_items = filtered.len();
                                        let total_pages = total_items.div_ceil(PAGE_SIZE).max(1);
                                        let current_page = page.get().clamp(1, total_pages);
                                        let paged: Vec<_> = filtered.into_iter().skip((current_page - 1) * PAGE_SIZE).take(PAGE_SIZE).collect();
                                        view! {
                                            <div>
                                                <div class="articles-list">
                                                    {paged.into_iter().map(|a| {
                                                        let slug = a.slug.clone();
                                                        let read_mins = estimate_html_reading_time(&a.body);
                                                        view! {
                                                            <article class="article-card animate-slide-up">
                                                                <div class="article-meta">
                                                                    <span>"Article"</span>
                                                                    <span class="dot">"•"</span>
                                                                    <span><time>{a.created_at.to_rfc3339()}</time></span>
                                                                    <span class="dot">"•"</span>
                                                                    <span>{format!("{} min read", read_mins)}</span>
                                                                </div>
                                                                <h2 class="article-title"><A href=format!("/articles/{}", slug)>
                                                                    {a.title}
                                                                </A></h2>
                                                                <p class="article-excerpt">{a.description}</p>
                                                                <div class="article-tags">
                                                                    {a.tags.into_iter().map(|t| view! {
                                                                        <span class="tag">{t}</span>
                                                                    }).collect_view()}
                                                                </div>
                                                            </article>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                                {if total_pages > 1 {
                                                    view! {
                                                        <div style="display: flex; justify-content: center; align-items: center; gap: 1rem; margin-top: 2rem;">
                                                            <button
                                                                class="btn btn-secondary"
                                                                disabled=move || current_page <= 1
                                                                on:click=move |_| set_page.set(current_page.saturating_sub(1).max(1))
                                                            >"← Previous"</button>
                                                            <span class="text-muted" style="font-size: 0.9rem;">{format!("Page {} of {}", current_page, total_pages)}</span>
                                                            <button
                                                                class="btn btn-secondary"
                                                                disabled=move || current_page >= total_pages
                                                                on:click=move |_| set_page.set((current_page + 1).min(total_pages))
                                                            >"Next →"</button>
                                                        </div>
                                                    }.into_view()
                                                } else {
                                                    view! { <span></span> }.into_view()
                                                }}
                                            </div>
                                        }.into_view()
                                    }}
                                </div>
                            }.into_view()
                        }
                    })
                }}
            </Transition>

            <div class="newsletter-card glass-panel" style="margin-top: 3.5rem; padding: 2.5rem; text-align: center; border-radius: var(--radius-lg);">
                <h3 style="font-size: 1.4rem; font-weight: 700; margin-bottom: 0.5rem;">"Subscribe to Systems & Rust Dispatch"</h3>
                <p class="text-muted" style="max-width: 520px; margin: 0 auto 1.5rem auto; line-height: 1.6;">"Receive occasional deep dives on Rust systems engineering, performance optimization, and architectural blueprints. Zero spam."</p>
                <NewsletterForm/>
            </div>
        </div>
    }
}


#[component]
pub fn ArticleCommentsSection(slug: String) -> impl IntoView {
    let slug_stored = store_value(slug.clone());
    let comments_res = create_resource(
        move || slug_stored.get_value(),
        |s| async move { api::get_article_comments(s).await.unwrap_or_default() },
    );
    let (author_name, set_author_name) = create_signal(String::new());
    let (author_email, set_author_email) = create_signal(String::new());
    let (body, set_body) = create_signal(String::new());
    let (website, set_website) = create_signal(String::new());
    let (status_msg, set_status_msg) = create_signal(Option::<Result<String, String>>::None);
    let (submitting, set_submitting) = create_signal(false);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get() {
            return;
        }
        let s = slug_stored.get_value();
        let name = author_name.get();
        let email = author_email.get();
        let text = body.get();
        let honeypot = website.get();
        set_submitting.set(true);
        set_status_msg.set(None);
        spawn_local(async move {
            match api::post_article_comment(s, name, email, text, honeypot).await {
                Ok(msg) => {
                    set_author_name.set(String::new());
                    set_author_email.set(String::new());
                    set_body.set(String::new());
                    set_website.set(String::new());
                    set_status_msg.set(Some(Ok(msg)));
                }
                Err(e) => {
                    set_status_msg.set(Some(Err(e.to_string())));
                }
            }
            set_submitting.set(false);
        });
    };

    view! {
        <section class="glass-panel" style="margin-top: 3rem; padding: 2rem; border-radius: var(--radius-lg);">
            <h2 style="font-size: 1.4rem; font-weight: 700; margin-bottom: 1.25rem;">"Reader Comments"</h2>
            <Suspense fallback=move || view! { <p class="text-muted">"Loading comments..."</p> }>
                {move || comments_res.get().map(|items| {
                    if items.is_empty() {
                        view! {
                            <p class="text-muted" style="margin-bottom: 1.5rem;">"No comments yet. Be the first to share your thoughts!"</p>
                        }.into_view()
                    } else {
                        view! {
                            <div style="display: flex; flex-direction: column; gap: 1rem; margin-bottom: 2rem;">
                                {items.into_iter().map(|c| {
                                    view! {
                                        <div style="padding: 1rem 1.25rem; border-radius: 0.75rem; background: rgba(255,255,255,0.03); border: 1px solid rgba(255,255,255,0.08);">
                                            <div style="display: flex; justify-content: space-between; align-items: baseline; margin-bottom: 0.4rem; gap: 0.5rem; flex-wrap: wrap;">
                                                <strong style="font-size: 0.95rem;">{c.author_name}</strong>
                                                <span class="text-muted font-mono" style="font-size: 0.78rem;">
                                                    {c.created_at.format("%b %d, %Y").to_string()}
                                                </span>
                                            </div>
                                            <p style="margin: 0; line-height: 1.6; white-space: pre-wrap;">{c.body}</p>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_view()
                    }
                })}
            </Suspense>

            <form on:submit=on_submit class="auth-form" style="margin-top: 1rem;">
                <h3 style="font-size: 1.05rem; font-weight: 600; margin-bottom: 1rem;">"Leave a Comment"</h3>
                <div style="position: absolute; left: -9999px; width: 1px; height: 1px; opacity: 0;" aria-hidden="true">
                    <label>"Website"</label>
                    <input
                        type="text"
                        tabindex="-1"
                        autocomplete="off"
                        prop:value=website
                        on:input=move |ev| set_website.set(event_target_value(&ev))
                    />
                </div>
                <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 1rem; margin-bottom: 1rem;">
                    <div class="form-group">
                        <label class="form-label">"Name *"</label>
                        <input
                            type="text"
                            class="form-input"
                            required=true
                            maxlength="80"
                            placeholder="Your name"
                            prop:value=author_name
                            on:input=move |ev| set_author_name.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="form-group">
                        <label class="form-label">"Email (optional, never published)"</label>
                        <input
                            type="email"
                            class="form-input"
                            maxlength="120"
                            placeholder="you@example.com"
                            prop:value=author_email
                            on:input=move |ev| set_author_email.set(event_target_value(&ev))
                        />
                    </div>
                </div>
                <div class="form-group" style="margin-bottom: 1rem;">
                    <label class="form-label">"Comment *"</label>
                    <textarea
                        class="form-input"
                        rows="4"
                        required=true
                        maxlength="2000"
                        placeholder="Share your thoughts..."
                        prop:value=body
                        on:input=move |ev| set_body.set(event_target_value(&ev))
                    ></textarea>
                </div>
                <button type="submit" class="btn btn-primary" disabled=submitting>
                    {move || if submitting.get() { "Submitting..." } else { "Post Comment" }}
                </button>
                {move || status_msg.get().map(|res| match res {
                    Ok(msg) => view! { <p class="text-green-400 text-sm" style="margin-top: 0.75rem;">{msg}</p> }.into_view(),
                    Err(err) => view! { <p class="text-red-400 text-sm" style="margin-top: 0.75rem;">{err}</p> }.into_view(),
                })}
            </form>
        </section>
    }
}

#[component]
pub fn ArticlePage() -> impl IntoView {
    let params = use_params_map();
    let slug = move || params.with(|p| p.get("slug").cloned().unwrap_or_default());
    
    // We get a tuple: (Article, views)
    let article = create_resource(slug, |s| async move { get_article(s).await.ok() });
    let all_articles_res = create_resource(|| (), |_| async move {
        api::get_articles().await.unwrap_or_default()
    });
    
    view! {
        <ReadingProgressBar/>
        <div class="page-section max-w-3xl animate-fade-in">
            <Transition fallback=move || view! { 
                <div class="max-w-3xl mx-auto">
                    <div class="skeleton-loader skeleton-title" style="width: 70%; height: 3.5rem; margin-bottom: 2rem;"></div>
                    <div class="skeleton-loader skeleton-text" style="height: 1.5rem; margin-bottom: 1rem;"></div>
                    <div class="skeleton-loader skeleton-text" style="height: 1.5rem; margin-bottom: 1rem;"></div>
                    <div class="skeleton-loader skeleton-text short" style="height: 1.5rem; margin-bottom: 1rem;"></div>
                </div> 
            }>
                {move || {
                    article.get().map(|opt| {
                        match opt {
                            Some((art, views)) => {
                                // Now record view when loaded
                                create_effect(move |_| {
                                    let slug_val = slug();
                                    if !slug_val.is_empty() {
                                        spawn_local(async move {
                                            let _ = record_view(slug_val).await;
                                        });
                                    }
                                });
                
                                let art_title = art.title.clone();
                                let art_desc = art.description.clone().unwrap_or_default();
                                let og_url = format!(
                                    "/api/og?title={}&subtitle={}&tag=Article",
                                    url_encode_query(&art_title),
                                    url_encode_query(&art_desc)
                                );
                                let profile_res = use_context::<Resource<(), domain::models::SiteProfile>>();
                                let author_name = profile_res
                                    .and_then(|r| r.get())
                                    .map(|p| p.author)
                                    .unwrap_or_else(|| "Author".to_string());
                                let ld_json = serde_json::json!({
                                    "@context": "https://schema.org",
                                    "@type": "BlogPosting",
                                    "headline": art_title,
                                    "description": art_desc,
                                    "datePublished": art.created_at.to_rfc3339(),
                                    "dateModified": art.updated_at.to_rfc3339(),
                                    "author": { "@type": "Person", "name": author_name },
                                }).to_string();
                                view! {
                                    <Title text=move || {
                                        let name = profile_res.and_then(|r| r.get()).map(|p| p.short_name).unwrap_or_else(|| "Dev".to_string());
                                        format!("{} - {}", art_title, name)
                                    }/>
                                    <Meta name="description" content=art_desc.clone() />
                                    <Meta property="og:type" content="article" />
                                    <Meta property="og:title" content=art.title.clone() />
                                    <Meta property="og:description" content=art_desc.clone() />
                                    <Meta property="og:image" content=og_url.clone() />
                                    <Meta name="twitter:title" content=art.title.clone() />
                                    <Meta name="twitter:description" content=art_desc />
                                    <Meta name="twitter:image" content=og_url />
                                    <script type="application/ld+json">{ld_json}</script>
                                    <article class="article-full container">
                                        <header class="article-header">
                                            <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 1.25rem; flex-wrap: wrap; gap: 0.5rem;">
                                                <A href="/articles" class="btn btn-secondary">"&larr; All Articles"</A>
                                                <div style="display: flex; gap: 0.5rem; align-items: center;">
                                                    <ClapButton slug=art.slug.clone()/>
                                                    <BookmarkButton 
                                                        slug=art.slug.clone() 
                                                        title=art.title.clone() 
                                                        doc_type="Article".to_string() 
                                                        url=format!("/articles/{}", art.slug) 
                                                    />
                                                </div>
                                            </div>
                                            <h1 class="article-main-title">{art.title.clone()}</h1>
                                            <div class="article-meta-row">
                                                <time>{art.created_at.to_rfc3339()}</time>
                                                <span class="dot">"•"</span>
                                                <span>{format!("{} min read", estimate_html_reading_time(&art.body))}</span>
                                                <span class="dot">"•"</span>
                                                <span>{views} " views"</span>
                                            </div>
                                        </header>

                                        <AudioReader content_selector=".article-content"/>

                                        {
                                            let toc_items = extract_toc_from_html(&art.body);
                                            if !toc_items.is_empty() {
                                                view! {
                                                    <nav class="glass-panel" aria-label="Table of Contents" style="padding: 1rem 1.25rem; margin-bottom: 1.5rem; border-radius: var(--radius-md);">
                                                        <div style="font-size: 0.8rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-tertiary); margin-bottom: 0.5rem;">"On this page"</div>
                                                        <ul style="list-style: none; padding: 0; margin: 0; display: flex; flex-direction: column; gap: 0.35rem;">
                                                            {toc_items.into_iter().map(|(lvl, title, id)| {
                                                                let indent = if lvl == 3 { "padding-left: 1rem; font-size: 0.85rem;" } else { "font-size: 0.9rem;" };
                                                                view! {
                                                                    <li style=indent>
                                                                        <a href=format!("#{}", id) style="color: var(--text-secondary); text-decoration: none;">{title}</a>
                                                                    </li>
                                                                }
                                                            }).collect_view()}
                                                        </ul>
                                                    </nav>
                                                }.into_view()
                                            } else {
                                                view! { <span></span> }.into_view()
                                            }
                                        }

                                        <div class="article-content prose" inner_html=art.body></div>
                                        
                                        <footer class="article-footer">
                                            {
                                                let current_tags = art.tags.clone();
                                                let current_slug = art.slug.clone();
                                                let share_base = profile_res
                                                    .and_then(|r| r.get())
                                                    .map(|p| p.site_url.trim_end_matches('/').to_string())
                                                    .unwrap_or_else(|| "https://irshadali.org".to_string());
                                                let share_url = format!("{}/articles/{}", share_base, current_slug);
                                                let share_title = art.title.clone();
                                                let list = all_articles_res.get().unwrap_or_default();
                                                let pos = list.iter().position(|a| a.slug == current_slug);
                                                let prev_art = pos.and_then(|i| if i + 1 < list.len() { Some(list[i + 1].clone()) } else { None });
                                                let next_art = pos.and_then(|i| if i > 0 { Some(list[i - 1].clone()) } else { None });

                                                let mut related: Vec<(usize, domain::models::Article)> = list
                                                    .iter()
                                                    .filter(|a| a.slug != current_slug)
                                                    .map(|a| {
                                                        let overlap = a.tags.iter().filter(|t| current_tags.contains(t)).count();
                                                        (overlap, a.clone())
                                                    })
                                                    .collect();
                                                related.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.created_at.cmp(&a.1.created_at)));
                                                let related_articles: Vec<domain::models::Article> = related
                                                    .into_iter()
                                                    .take(3)
                                                    .map(|(_, a)| a)
                                                    .collect();

                                                view! {
                                                    <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 1.5rem; flex-wrap: wrap; gap: 1rem;">
                                                        <div class="article-tags">
                                                            {current_tags.into_iter().map(|t| view! {
                                                                <span class="tag">{t}</span>
                                                            }).collect_view()}
                                                        </div>
                                                        <ClapButton slug=current_slug.clone()/>
                                                    </div>

                                                    <ShareBar title=share_title url=share_url/>

                                                    <div class="article-nav" style="display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 1rem;">
                                                        {prev_art.map(|p| view! {
                                                            <A href=format!("/articles/{}", p.slug) class="back-link">{format!("← {}", p.title)}</A>
                                                        }).unwrap_or_else(|| view! {
                                                            <A href="/articles" class="back-link">"← All Articles"</A>
                                                        })}
                                                        {next_art.map(|n| view! {
                                                            <A href=format!("/articles/{}", n.slug) class="back-link">{format!("{} →", n.title)}</A>
                                                        })}
                                                    </div>

                                                    {(!related_articles.is_empty()).then(|| view! {
                                                        <section style="margin-top: 2.5rem; padding-top: 2rem; border-top: 1px solid var(--border);">
                                                            <h2 style="font-size: 1.25rem; font-weight: 700; margin-bottom: 1rem;">"Related Articles"</h2>
                                                            <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 1rem;">
                                                                {related_articles.into_iter().map(|rel| view! {
                                                                    <A href=format!("/articles/{}", rel.slug) class="glass-panel">
                                                                        <div style="padding: 1rem 1.25rem; border-radius: var(--radius-md); display: flex; flex-direction: column; gap: 0.4rem;">
                                                                            <span class="text-muted font-mono" style="font-size: 0.78rem;">{rel.created_at.format("%b %d, %Y").to_string()}</span>
                                                                            <strong style="font-size: 0.98rem; line-height: 1.35;">{rel.title}</strong>
                                                                            {rel.description.map(|d| view! {
                                                                                <p class="text-muted" style="font-size: 0.85rem; margin: 0; line-height: 1.45;">{d}</p>
                                                                            })}
                                                                        </div>
                                                                    </A>
                                                                }).collect_view()}
                                                            </div>
                                                        </section>
                                                    })}
                                                }
                                            }
                                        </footer>
                                    </article>
                                    <ArticleCommentsSection slug=art.slug.clone()/>
                                }.into_view()
                            },
                            None => view! { <NotFound/> }.into_view()
                        }
                    })
                }}
            </Transition>
        </div>
    }
}

