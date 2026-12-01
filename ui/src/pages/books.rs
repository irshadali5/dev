use crate::components::{AudioReader, BookmarkButton, ReadingProgressBar};
use crate::utils::{estimate_html_reading_time, extract_toc_from_html, url_encode_query};
use api::*;
use leptos::*;
use leptos_meta::*;
use leptos_router::*;

#[component]
pub fn BooksPage() -> impl IntoView {
    let books = create_resource(|| (), |_| async move { get_books().await.unwrap_or_default() });
    let profile_res = use_context::<Resource<(), domain::models::SiteProfile>>();

    view! {
        <Title text=move || {
            let name = profile_res
                .and_then(|r| r.get())
                .map(|p| p.short_name)
                .unwrap_or_else(|| "Dev".to_string());
            format!("Books & Technical Guides - {}", name)
        }/>
        <Meta name="description" content="Technical manuals, systems engineering books, and long-form Rust guides."/>

        <div class="page-section animate-fade-in container">
            <h1 class="section-title">"Reading List"</h1>
            <p class="section-subtitle">"Books I've written, curated, and recommend."</p>
            <Transition fallback=move || view! {
                <div class="books-grid">
                    <div class="skeleton-loader book-card" style="height: 140px;"></div>
                    <div class="skeleton-loader book-card" style="height: 140px;"></div>
                    <div class="skeleton-loader book-card" style="height: 140px;"></div>
                </div>
            }>
                {move || {
                    books.get().map(|bs| {
                        if bs.is_empty() {
                            view! { <p class="text-muted">"No books found."</p> }.into_view()
                        } else {
                            view! {
                                <div class="books-grid">
                                    {bs.into_iter().map(|b| view! {
                                        <div class="book-card-wrapper" style="text-decoration: none; color: inherit; display: block;">
                                            <A href=format!("/books/{}", b.slug) class="book-card-link">
                                                <div class="book-card">
                                                    <div class="book-cover">"📚"</div>
                                                    <div class="book-info">
                                                        <h3>{b.title}</h3>
                                                        {if let Some(desc) = b.description {
                                                            view! { <p>{desc}</p> }.into_view()
                                                        } else { view! {}.into_view() }}
                                                    </div>
                                                </div>
                                            </A>
                                        </div>
                                    }).collect_view()}
                                </div>
                            }.into_view()
                        }
                    })
                }}
            </Transition>
        </div>
    }
}

#[component]
pub fn BookIndexPage() -> impl IntoView {
    let params = use_params_map();
    let slug = move || params.with(|p| p.get("slug").cloned().unwrap_or_default());

    let manifest = create_resource(slug, |s| async move {
        if s.is_empty() {
            return None;
        }
        api::get_book_manifest(s).await.ok()
    });

    view! {
        <div class="page-section animate-fade-in container" style="max-width: 900px;">
            <div style="margin-bottom: 1.5rem;">
                <A href="/books" class="btn btn-secondary">
                    "&larr; Back to Books"
                </A>
            </div>

            <Transition fallback=move || view! { <div class="skeleton-loader glass-panel" style="height: 200px;"></div> }>
                {move || {
                    match manifest.get() {
                        Some(Some(m)) => {
                            let slug_val = slug();
                            let total_chapters = m.chapters.len();
                            let og_url = format!("/api/og?title={}&tag=Book", url_encode_query(&m.title));
                            view! {
                                <Title text=m.title.clone()/>
                                <Meta name="description" content=m.description.clone()/>
                                <Meta property="og:image" content=og_url.clone()/>
                                <Meta name="twitter:image" content=og_url/>
                                <div class="book-index glass-panel" style="padding: 3rem;">
                                    <div style="display: flex; gap: 0.5rem; flex-wrap: wrap; margin-bottom: 1rem;">
                                        {m.tags.into_iter().map(|t| view! { <span class="tag">{t}</span> }).collect_view()}
                                        <span class="tag" style="background: var(--bg-tertiary); color: var(--text-tertiary);">{total_chapters} " Chapters"</span>
                                    </div>
                                    <h1 class="section-title" style="margin-bottom: 0.5rem;">{m.title}</h1>
                                    {if let Some(subtitle) = m.subtitle {
                                        view! { <h3 class="section-subtitle" style="margin-bottom: 1.5rem;">{subtitle}</h3> }.into_view()
                                    } else { view! {}.into_view() }}
                                    <p class="text-muted" style="margin-bottom: 2.5rem; line-height: 1.7; font-size: 1.05rem;">{m.description}</p>

                                    <h2 style="font-size: 1.4rem; font-weight: 700; margin-bottom: 1.25rem; border-bottom: 2px solid var(--border); padding-bottom: 0.75rem;">"Table of Contents"</h2>
                                    <ol class="chapter-list" style="margin-top: 1rem; line-height: 1.8; list-style-position: inside;">
                                        {m.chapters.into_iter().enumerate().map(|(idx, chap)| {
                                            let display_name = chap.replace(".md", "").replace(".mdx", "").replace('-', " ");
                                            view! {
                                                <li style="margin-bottom: 0.5rem;">
                                                    <A href=format!("/books/{}/{}", slug_val, chap) class="chapter-link">
                                                        <span style="font-weight: 700; color: var(--accent); margin-right: 0.75rem;">{format!("{:02}.", idx + 1)}</span>
                                                        <span>{display_name}</span>
                                                    </A>
                                                </li>
                                            }
                                        }).collect_view()}
                                    </ol>
                                </div>
                            }.into_view()
                        }
                        Some(None) => view! {
                            <div class="glass-panel" style="padding: 2.5rem; text-align: center;">
                                <h2>"Book Not Found"</h2>
                                <p class="text-muted">"We couldn't locate a manifest for this book."</p>
                                <A href="/books" class="btn btn-primary" attr:style="margin-top: 1rem;">"Browse All Books"</A>
                            </div>
                        }.into_view(),
                        None => view! { <div></div> }.into_view(),
                    }
                }}
            </Transition>
        </div>
    }
}

#[component]
pub fn BookChapterPage() -> impl IntoView {
    let params = use_params_map();
    let slug = move || params.with(|p| p.get("slug").cloned().unwrap_or_default());
    let chapter = move || params.with(|p| p.get("chapter").cloned().unwrap_or_default());

    let manifest = create_resource(slug, |s| async move {
        if s.is_empty() {
            return None;
        }
        api::get_book_manifest(s).await.ok()
    });

    let content = create_resource(
        move || (slug(), chapter()),
        |(s, c)| async move {
            if s.is_empty() || c.is_empty() {
                return None;
            }
            api::get_book_chapter(s, c).await.ok()
        },
    );

    // Track chapter page views
    create_effect(move |_| {
        let s = slug();
        let c = chapter();
        if !s.is_empty() && !c.is_empty() {
            let key = format!("books/{}/{}", s, c);
            spawn_local(async move {
                let _ = api::record_view(key).await;
            });
        }
    });

    view! {
        <Title text=move || format!("{} — {}", chapter().replace(".md", "").replace('-', " "), slug())/>
        <ReadingProgressBar/>
        <div class="page-section animate-fade-in container" style="max-width: 860px;">
            <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 1.5rem; flex-wrap: wrap; gap: 1rem;">
                <A href=move || format!("/books/{}", slug()) class="btn btn-secondary">
                    "&larr; Table of Contents"
                </A>
                <BookmarkButton
                    slug=format!("{}/{}", slug(), chapter())
                    title=format!("{} — Chapter {}", slug(), chapter().replace(".md", ""))
                    doc_type="Book Chapter".to_string()
                    url=format!("/books/{}/{}", slug(), chapter())
                />
            </div>

            <AudioReader content_selector=".markdown-body"/>

            <Transition fallback=move || view! { <div class="skeleton-loader glass-panel" style="height: 300px;"></div> }>
                {move || match content.get() {
                    Some(Some(c)) => {
                        let read_mins = estimate_html_reading_time(&c);
                        let toc_items = extract_toc_from_html(&c);
                        view! {
                            <div style="margin-bottom: 1rem; font-size: 0.85rem; color: var(--text-tertiary); font-family: var(--font-mono);">
                                {format!("⏱️ ~{} min read", read_mins)}
                            </div>
                            {(!toc_items.is_empty()).then(|| view! {
                                <nav class="glass-panel" aria-label="Chapter Table of Contents" style="padding: 1rem 1.25rem; margin-bottom: 1.5rem; border-radius: var(--radius-md);">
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
                            })}
                            <article class="markdown-body prose glass-panel" style="padding: 3rem; margin-bottom: 2rem;" inner_html=c/>
                        }.into_view()
                    }
                    Some(None) => view! {
                        <div class="glass-panel" style="padding: 2.5rem; text-align: center; margin-bottom: 2rem;">
                            <h2>"Chapter Not Found"</h2>
                            <p class="text-muted">"This chapter could not be loaded."</p>
                        </div>
                    }.into_view(),
                    None => view! { <div></div> }.into_view(),
                }}
            </Transition>

            <Transition fallback=move || view! { <div></div> }>
                {move || {
                    let cur_chap = chapter();
                    let slug_val = slug();
                    manifest.get().flatten().map(move |m| {
                        let chapters = m.chapters;
                        let cur_idx = chapters.iter().position(|ch| ch == &cur_chap);
                        let prev_chap = cur_idx.and_then(|idx| if idx > 0 { chapters.get(idx - 1) } else { None });
                        let next_chap = cur_idx.and_then(|idx| chapters.get(idx + 1));

                        view! {
                            <div style="display: flex; justify-content: space-between; align-items: center; margin-top: 2rem; padding-top: 1.5rem; border-top: 1px solid var(--border); gap: 1rem; flex-wrap: wrap;">
                                {if let Some(prev) = prev_chap {
                                    let prev_url = format!("/books/{}/{}", slug_val, prev);
                                    let prev_name = prev.replace(".md", "").replace('-', " ");
                                    view! {
                                        <A href=prev_url class="btn btn-secondary">
                                            "&larr; Previous: " {prev_name}
                                        </A>
                                    }.into_view()
                                } else {
                                    view! { <div></div> }.into_view()
                                }}

                                {if let Some(next) = next_chap {
                                    let next_url = format!("/books/{}/{}", slug_val, next);
                                    let next_name = next.replace(".md", "").replace('-', " ");
                                    view! {
                                        <A href=next_url class="btn btn-primary">
                                            "Next: " {next_name} " &rarr;"
                                        </A>
                                    }.into_view()
                                } else {
                                    view! { <div></div> }.into_view()
                                }}
                            </div>
                        }
                    })
                }}
            </Transition>
        </div>
    }
}
