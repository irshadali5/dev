use leptos::*;
use leptos_meta::*;
use leptos_router::*;
use crate::components::ClapButton;
use crate::utils::url_encode_query;

#[component]
pub fn ProjectsPage() -> impl IntoView {
    let projects = create_resource(|| (), |_| async move { api::get_projects().await.unwrap_or_default() });
    let (selected_tag, set_selected_tag) = create_signal(Option::<String>::None);

    let profile_res = use_context::<Resource<(), domain::models::SiteProfile>>();

    view! {
        <Title text=move || {
            let author = profile_res.and_then(|r| r.get()).map(|p| p.author).unwrap_or_else(|| "Portfolio".to_string());
            format!("Portfolio & Systems - {}", author)
        }/>
        <Meta name="description" content="Production distributed systems, embedded database engines, WebAssembly sandboxes, and low-latency benchmarks."/>
        <div class="page-section animate-fade-in container">
            <div class="section-header">
                <span class="section-label">"Systems Engineering & Architecture"</span>
                <h1 class="section-title">"Featured Work & Systems"</h1>
                <p class="section-subtitle">"Production engineering, distributed consensus, embedded database engines, and performance benchmarks."</p>
            </div>
            
            <Transition fallback=move || view! { 
                <div class="projects-grid">
                    <div class="skeleton-loader project-card" style="height: 220px;"></div>
                    <div class="skeleton-loader project-card" style="height: 220px;"></div>
                </div> 
            }>
                {move || {
                    projects.get().map(|projs| {
                        if projs.is_empty() {
                            view! { <p class="text-muted">"No projects found."</p> }.into_view()
                        } else {
                            let mut tags_set = std::collections::BTreeSet::new();
                            for p in &projs {
                                for t in &p.tags {
                                    tags_set.insert(t.clone());
                                }
                            }
                            let tags_list: Vec<String> = tags_set.into_iter().collect();

                            let active_tag = selected_tag.get();
                            let filtered: Vec<_> = projs.into_iter().filter(|p| {
                                match &active_tag {
                                    Some(tag) => p.tags.contains(tag),
                                    None => true,
                                }
                            }).collect();

                            view! {
                                <div>
                                    <div class="tag-filter-bar">
                                        <button 
                                             class=move || format!("tag-chip {}", if selected_tag.get().is_none() { "active" } else { "" })
                                            on:click=move |_| set_selected_tag.set(None)
                                        >
                                            "All Projects"
                                        </button>
                                        {tags_list.into_iter().map(|tag| {
                                            let tag_for_click = tag.clone();
                                            let tag_for_active = tag.clone();
                                            view! {
                                                <button 
                                                    class=move || format!("tag-chip {}", if selected_tag.get().as_deref() == Some(&tag_for_active) { "active" } else { "" })
                                                    on:click=move |_| set_selected_tag.set(Some(tag_for_click.clone()))
                                                >
                                                    {tag}
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>

                                    {if filtered.is_empty() {
                                        view! { <p class="text-muted" style="padding: 2rem 0;">"No projects found matching this tag."</p> }.into_view()
                                    } else {
                                        view! {
                                            <div class="projects-grid">
                                                {filtered.into_iter().map(|p| {
                                                    let has_case_study = !p.content_html.is_empty();
                                                    let case_study_url = format!("/projects/{}", p.slug);
                                                    view! {
                                                        <div class="project-card glass-panel" style="display: flex; flex-direction: column; justify-content: space-between;">
                                                            <div class="project-content">
                                                                <div style="display: flex; justify-content: space-between; align-items: flex-start; gap: 0.5rem; margin-bottom: 0.75rem;">
                                                                    <h2 class="project-title" style="margin: 0; font-size: 1.3rem;">
                                                                        {if has_case_study {
                                                                            view! { <A href=case_study_url.clone()>{p.title}</A> }.into_view()
                                                                        } else {
                                                                            view! { <span>{p.title}</span> }.into_view()
                                                                        }}
                                                                    </h2>
                                                                </div>
                                                                <p class="project-desc" style="color: var(--text-secondary); line-height: 1.6; margin-bottom: 1.25rem; font-size: 0.95rem;">{p.description}</p>
                                                                
                                                                {p.benchmarks.as_ref().map(|bench| view! {
                                                                    <div class="project-spec-card" style="margin-bottom: 1.25rem; padding: 0.85rem 1rem;">
                                                                        <div class="project-spec-title">"⚡ Verified Benchmark"</div>
                                                                        <div class="project-spec-value" style="font-size: 0.85rem; font-weight: 600; color: var(--accent);">{bench.clone()}</div>
                                                                    </div>
                                                                })}

                                                                <div class="project-tags" style="display: flex; flex-wrap: wrap; gap: 0.4rem; margin-bottom: 1.5rem;">
                                                                    {p.tags.into_iter().map(|t| view! {
                                                                        <span class="tag">{t}</span>
                                                                    }).collect_view()}
                                                                </div>
                                                            </div>
                                                            <div class="project-links" style="display: flex; gap: 0.75rem; align-items: center; border-top: 1px solid var(--border); padding-top: 1rem; flex-wrap: wrap;">
                                                                {if has_case_study {
                                                                    Some(view! { <A href=case_study_url class="btn btn-primary">"Case Study &rarr;"</A> })
                                                                } else { None }}
                                                                {p.github_url.map(|url| view! { <a href=url target="_blank" rel="noopener noreferrer" class="project-link" style="font-size: 0.85rem;">"GitHub &nearr;"</a> })}
                                                                {p.live_url.map(|url| view! { <a href=url target="_blank" rel="noopener noreferrer" class="project-link" style="font-size: 0.85rem;">"Live Demo &nearr;"</a> })}
                                                            </div>
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        }.into_view()
                                    }}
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
pub fn ProjectDetailPage() -> impl IntoView {
    let params = use_params_map();
    let slug = move || params.with(|p| p.get("slug").cloned().unwrap_or_default());
    
    let project = create_resource(slug, |s| async move {
        if s.is_empty() { return None; }
        api::get_project(s).await.ok()
    });

    view! {
        <div class="page-section animate-fade-in container" style="max-width: 960px;">
            <div style="margin-bottom: 1.5rem;">
                <A href="/projects" class="btn btn-secondary">
                    "&larr; Back to Projects"
                </A>
            </div>

            <Transition fallback=move || view! { <div class="skeleton-loader glass-panel" style="height: 300px;"></div> }>
                {move || project.get().flatten().map(|p| {
                    view! {
                        <div class="project-case-study">
                            <Title text=format!("{} - Architecture & Case Study", p.title)/>
                            <Meta name="description" content=p.description.clone()/>
                            <Meta property="og:title" content=p.title.clone()/>
                            <Meta property="og:description" content=p.description.clone()/>
                            <Meta property="og:image" content=format!("/api/og?title={}&tag=Project", url_encode_query(&p.title))/>
                            <Meta name="twitter:image" content=format!("/api/og?title={}&tag=Project", url_encode_query(&p.title))/>
                            <div class="glass-panel" style="padding: 2.5rem; margin-bottom: 2rem;">
                                <div style="display: flex; gap: 0.5rem; flex-wrap: wrap; margin-bottom: 1rem;">
                                    {p.tags.into_iter().map(|t| view! { <span class="tag">{t}</span> }).collect_view()}
                                </div>
                                <h1 class="section-title" style="margin-bottom: 0.75rem;">{p.title}</h1>
                                <p class="text-muted" style="font-size: 1.15rem; line-height: 1.7; margin-bottom: 1.5rem;">{p.description}</p>
                                
                                <div class="project-spec-grid">
                                    {p.architecture.as_ref().map(|arch| view! {
                                        <div class="project-spec-card">
                                            <div class="project-spec-title">"🏛️ Architecture Model"</div>
                                            <div class="project-spec-value" style="font-size: 0.95rem; font-weight: 500; font-family: var(--font-sans);">{arch.clone()}</div>
                                        </div>
                                    })}

                                    {p.benchmarks.as_ref().map(|bench| view! {
                                        <div class="project-spec-card">
                                            <div class="project-spec-title">"⚡ Performance & Benchmarks"</div>
                                            <div class="project-spec-value" style="font-size: 0.95rem; font-weight: 500; font-family: var(--font-sans); color: var(--accent);">{bench.clone()}</div>
                                        </div>
                                    })}

                                    {p.lessons_learned.as_ref().map(|lessons| view! {
                                        <div class="project-spec-card">
                                            <div class="project-spec-title">"💡 Invariants & Lessons"</div>
                                            <div class="project-spec-value" style="font-size: 0.95rem; font-weight: 500; font-family: var(--font-sans);">{lessons.clone()}</div>
                                        </div>
                                    })}
                                </div>

                                <div class="architecture-topology-card" style="margin-top: 1.25rem; padding: 1.25rem 1.5rem; border: 1px solid var(--border); border-radius: var(--radius-md); background: rgba(15, 23, 42, 0.4);">
                                    <div style="display: flex; align-items: center; justify-content: space-between; margin-bottom: 0.5rem; flex-wrap: wrap; gap: 0.5rem;">
                                        <span style="font-size: 0.85rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--accent);">"System Architecture Topology"</span>
                                        <span class="tag" style="font-size: 0.75rem; padding: 2px 8px;">"Pure-Rust SSR & MVCC"</span>
                                    </div>
                                    <div style="font-family: var(--font-mono); font-size: 0.85rem; color: var(--text-secondary); line-height: 1.6;">
                                        "Client (Browser / WASM Hydrated) ──[HTTP/2 TLS]──> Edge Gateway (Axum 0.7) ──> In-Memory MVCC Store (Stoolap v0.5.1) + Full-Text Inverted Index (Tantivy)"
                                    </div>
                                </div>

                                <div style="display: flex; gap: 1rem; flex-wrap: wrap; margin-top: 1.5rem; border-top: 1px solid var(--border); padding-top: 1.25rem; align-items: center;">
                                    {p.github_url.map(|url| view! { <a href=url target="_blank" rel="noopener noreferrer" class="btn btn-primary">"View on GitHub &nearr;"</a> })}
                                    {p.live_url.map(|url| view! { <a href=url target="_blank" rel="noopener noreferrer" class="btn btn-secondary">"Live Demo &nearr;"</a> })}
                                    <ClapButton slug=p.slug.clone()/>
                                </div>
                            </div>

                            {if !p.content_html.is_empty() {
                                view! {
                                    <article class="markdown-body glass-panel" style="padding: 3rem;" inner_html=p.content_html/>
                                }.into_view()
                            } else {
                                view! { <div></div> }.into_view()
                            }}
                        </div>
                    }
                })}
            </Transition>
        </div>
    }
}

