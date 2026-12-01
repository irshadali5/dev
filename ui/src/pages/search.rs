use leptos::*;
use leptos_meta::*;
use leptos_router::*;
use api::*;

#[component]
pub fn SearchPage() -> impl IntoView {
    let query_map = use_query_map();
    let initial_q = query_map.with_untracked(|m| m.get("q").cloned().unwrap_or_default());
    let (query, set_query) = create_signal(initial_q);

    create_effect(move |_| {
        if let Some(q_param) = query_map.with(|m| m.get("q").cloned()) {
            if query.get_untracked() != q_param {
                set_query.set(q_param);
            }
        }
    });
    let (selected_filter, set_selected_filter) = create_signal("All".to_string());
    
    let search_results = create_resource(move || query.get(), |q| async move { 
        if q.is_empty() {
            Ok(vec![])
        } else {
            search_content(q).await 
        }
    });

    let filtered_results = move || {
        search_results.get().and_then(|res| res.ok()).map(|results| {
            let filter = selected_filter.get();
            if filter == "All" {
                results
            } else if filter == "Book" {
                results.into_iter().filter(|r| r.doc_type == "Book" || r.doc_type == "Book Chapter").collect::<Vec<_>>()
            } else {
                results.into_iter().filter(|r| r.doc_type.eq_ignore_ascii_case(&filter)).collect::<Vec<_>>()
            }
        })
    };

    let profile_res = use_context::<Resource<(), domain::models::SiteProfile>>();

    view! {
        <Title text=move || {
            let name = profile_res.and_then(|r| r.get()).map(|p| p.short_name).unwrap_or_else(|| "Dev".to_string());
            format!("Search - {}", name)
        }/>
        <Meta name="description" content="Search across articles, projects, books, and systems architecture."/>
        
        <div class="page-section max-w-3xl animate-fade-in">
            <h1 class="page-title">"Search"</h1>
            <div class="search-container">
                <input 
                    type="text" 
                    class="input-field search-input-large"
                    placeholder="Type to search articles, projects, and books..."
                    on:input=move |ev| {
                        set_query.set(event_target_value(&ev));
                    }
                    prop:value=query
                />
                <svg xmlns="http://www.w3.org/2000/svg" class="search-icon" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
                </svg>
            </div>
            
            <div class="search-filter-chips">
                {["All", "Article", "Project", "Book", "Skill"].into_iter().map(|f| {
                    let f_str = f.to_string();
                    let is_active = move || selected_filter.get() == f_str;
                    let f_click = f.to_string();
                    view! {
                        <button 
                            type="button"
                            class=move || format!("filter-chip {}", if is_active() { "active" } else { "" })
                            on:click=move |_| set_selected_filter.set(f_click.clone())
                        >
                            {f}
                        </button>
                    }
                }).collect_view()}
            </div>

            <div class="search-results-wrap">
                <Transition fallback=move || view! { 
                    <div class="search-results-list mt-8">
                        <div class="skeleton-loader glass-panel" style="height: 100px;"></div>
                        <div class="skeleton-loader glass-panel" style="height: 100px;"></div>
                    </div> 
                }>
                    {move || {
                        filtered_results().map(|results| {
                            if results.is_empty() {
                                if query.get().is_empty() {
                                    view! { <p class="search-empty-state">"Enter a search term above to find content."</p> }.into_view()
                                } else {
                                    view! { <p class="search-empty-state">"No results found matching \"" {query.get()} "\" for filter \"" {selected_filter.get()} "\"."</p> }.into_view()
                                }
                            } else {
                                view! {
                                    <div style="margin-bottom: 0.75rem; font-size: 0.85rem; color: var(--text-muted);">
                                        {format!("Found {} result{}", results.len(), if results.len() == 1 { "" } else { "s" })}
                                    </div>
                                    <ul class="search-results-list">
                                        {results.into_iter().map(|r| {
                                            let url = if r.slug.starts_with('/') {
                                                r.slug
                                            } else {
                                                format!("/{}", r.slug)
                                            };
                                            view! {
                                                <li class="search-result-card glass-panel" style="margin-bottom: 1rem;">
                                                    <a href=url class="search-result-layout" style="display: flex; justify-content: space-between; align-items: flex-start; padding: 1.5rem; gap: 1rem;">
                                                        <div style="flex: 1;">
                                                            <div style="display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.5rem;">
                                                                <span class="tag" style="font-size: 0.75rem; padding: 2px 8px;">{r.doc_type}</span>
                                                                <h3 class="search-result-title" style="margin: 0; font-size: 1.2rem;">{r.title}</h3>
                                                            </div>
                                                            <p class="search-result-snippet" inner_html=r.snippet style="color: var(--text-secondary); font-size: 0.95rem; line-height: 1.6;"></p>
                                                        </div>
                                                        <span style="color: var(--accent); font-weight: 700;">"&rarr;"</span>
                                                    </a>
                                                </li>
                                            }
                                        }).collect_view()}
                                    </ul>
                                }.into_view()
                            }
                        })
                    }}
                </Transition>
            </div>
        </div>
    }
}

#[component]
pub fn BookmarksPage() -> impl IntoView {
    let (items, set_items) = create_signal(Vec::<domain::models::BookmarkItem>::new());

    create_effect(move |_| {
        #[cfg(not(feature = "ssr"))]
        {
            if let Some(win) = web_sys::window() {
                if let Ok(Some(storage)) = win.local_storage() {
                    if let Ok(Some(raw)) = storage.get_item("dev_bookmarks") {
                        if let Ok(parsed) =
                            serde_json::from_str::<Vec<domain::models::BookmarkItem>>(&raw)
                        {
                            set_items.set(parsed);
                        }
                    }
                }
            }
        }
    });

    let persist = move |next: &Vec<domain::models::BookmarkItem>| {
        #[cfg(not(feature = "ssr"))]
        {
            if let Some(win) = web_sys::window() {
                if let Ok(Some(storage)) = win.local_storage() {
                    if let Ok(json) = serde_json::to_string(next) {
                        let _ = storage.set_item("dev_bookmarks", &json);
                    }
                }
            }
        }
        #[cfg(feature = "ssr")]
        {
            let _ = next;
        }
    };

    view! {
        <Title text="Saved Reading Bookmarks"/>
        <div class="page-section container animate-fade-in" style="max-width: 860px;">
            <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 1.5rem; flex-wrap: wrap; gap: 1rem;">
                <div>
                    <h1 class="page-title" style="margin-bottom: 0.25rem;">"Saved Bookmarks"</h1>
                    <p class="text-muted" style="margin: 0;">"Articles and book chapters saved locally in your browser."</p>
                </div>
                {move || (!items.get().is_empty()).then(|| view! {
                    <button
                        type="button"
                        class="btn btn-secondary"
                        on:click=move |_| {
                            let empty = Vec::new();
                            persist(&empty);
                            set_items.set(empty);
                        }
                    >"Clear All"</button>
                })}
            </div>

            {move || {
                let list = items.get();
                if list.is_empty() {
                    view! {
                        <div class="glass-panel" style="padding: 2.5rem; text-align: center;">
                            <p class="text-muted">"No bookmarks saved yet. Click the bookmark button on any article or book chapter to save it here."</p>
                            <div style="display: flex; gap: 0.75rem; justify-content: center; margin-top: 1.25rem;">
                                <A href="/articles" class="btn btn-primary">"Browse Articles"</A>
                                <A href="/books" class="btn btn-secondary">"Browse Books"</A>
                            </div>
                        </div>
                    }.into_view()
                } else {
                    view! {
                        <div style="display: flex; flex-direction: column; gap: 0.85rem;">
                            {list.into_iter().map(|b| {
                                let rm_slug = b.slug.clone();
                                view! {
                                    <div class="glass-panel" style="padding: 1.25rem 1.5rem; display: flex; justify-content: space-between; align-items: center; gap: 1rem; flex-wrap: wrap;">
                                        <div>
                                            <span class="tag" style="font-size: 0.75rem; margin-right: 0.5rem;">{b.doc_type}</span>
                                            <A href=b.url class="text-link" attr:style="font-weight: 600; font-size: 1.05rem;">{b.title}</A>
                                        </div>
                                        <button
                                            type="button"
                                            class="btn btn-secondary"
                                            style="font-size: 0.8rem;"
                                            on:click=move |_| {
                                                let target = rm_slug.clone();
                                                set_items.update(|v| {
                                                    v.retain(|item| item.slug != target);
                                                    persist(v);
                                                });
                                            }
                                        >"Remove"</button>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    }.into_view()
                }
            }}
        </div>
    }
}
