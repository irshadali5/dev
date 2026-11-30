use leptos::*;
use leptos_meta::*;
use api::*;

#[component]
pub fn SearchPage() -> impl IntoView {
    let (query, set_query) = create_signal("".to_string());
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

