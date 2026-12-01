use leptos::*;
use leptos_meta::*;
use leptos_router::*;
use crate::components::ContactForm;

#[component]
pub fn ExperiencePage() -> impl IntoView {
    let timeline_res = create_resource(|| (), |_| async move { api::get_timeline().await.unwrap_or_default() });
    let (selected_filter, set_selected_filter) = create_signal("all".to_string());

    let profile_res = use_context::<Resource<(), domain::models::SiteProfile>>();
    let profile = move || profile_res.and_then(|r| r.get()).unwrap_or_default();

    view! {
        <Title text=move || format!("Experience & Career - {} | {}", profile().author, profile().role)/>
        <Meta name="description" content=move || format!("Professional engineering background, roles, certifications, and academic degrees of {}.", profile().author)/>

        <div class="page-section container animate-fade-in">
            <div class="section-header">
                <span class="section-label">"Career & Credentials"</span>
                <h1 class="section-title">"Experience, Certifications & Education"</h1>
                <p class="section-subtitle">
                    "Track record architecting fault-tolerant distributed engines, low-latency microservices, and high-performance computing infrastructure."
                </p>
            </div>

            <div style="display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 1rem; margin-bottom: 2rem;">
                <div class="tag-filter-bar" style="margin-bottom: 0;">
                    <button 
                        class=move || format!("tag-chip {}", if selected_filter.get() == "all" { "active" } else { "" })
                        on:click=move |_| set_selected_filter.set("all".to_string())
                    >
                        "All Records"
                    </button>
                    <button 
                        class=move || format!("tag-chip {}", if selected_filter.get() == "experience" { "active" } else { "" })
                        on:click=move |_| set_selected_filter.set("experience".to_string())
                    >
                        "💼 Work Experience"
                    </button>
                    <button 
                        class=move || format!("tag-chip {}", if selected_filter.get() == "certification" { "active" } else { "" })
                        on:click=move |_| set_selected_filter.set("certification".to_string())
                    >
                        "🏆 Certifications & Licenses"
                    </button>
                    <button 
                        class=move || format!("tag-chip {}", if selected_filter.get() == "education" { "active" } else { "" })
                        on:click=move |_| set_selected_filter.set("education".to_string())
                    >
                        "🎓 Education & Academics"
                    </button>
                </div>

                <A href="/resume" class="btn btn-secondary">
                    "📄 View Full Resume / CV &rarr;"
                </A>
            </div>

            <Suspense fallback=move || view! { <div class="skeleton-loader glass-panel" style="height: 350px;"></div> }>
                {move || timeline_res.get().map(|items| {
                    let filter = selected_filter.get();
                    let filtered: Vec<_> = items.into_iter().filter(|i| {
                        if filter == "all" { true } else { i.item_type == filter }
                    }).collect();

                    if filtered.is_empty() {
                        view! {
                            <div class="glass-panel" style="padding: 3rem; text-align: center; color: var(--text-tertiary);">
                                <p>"No records found matching this category."</p>
                            </div>
                        }.into_view()
                    } else {
                        view! {
                            <div class="experience-timeline">
                                {filtered.into_iter().map(|item| {
                                    let badge_label = match item.item_type.as_str() {
                                        "experience" => "Work Experience",
                                        "certification" => "Certification",
                                        "education" => "Academic Degree",
                                        _ => "Credential",
                                    };
                                    view! {
                                        <div class="experience-card">
                                            <div class="experience-dot"></div>
                                            <div class="experience-header">
                                                <div>
                                                    <h2 class="experience-org">{item.organization}</h2>
                                                    <div class="experience-role">{item.title}</div>
                                                </div>
                                                <div style="display: flex; align-items: center; gap: 0.5rem; flex-wrap: wrap;">
                                                    <span class="experience-badge">{badge_label}</span>
                                                    <span style="font-size: 0.85rem; font-weight: 600; color: var(--text-tertiary); font-family: var(--font-mono);">{item.period}</span>
                                                </div>
                                            </div>
                                            <p style="color: var(--text-secondary); line-height: 1.7; font-size: 0.95rem; margin-top: 1rem;">
                                                {item.description}
                                            </p>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_view()
                    }
                })}
            </Suspense>
        </div>
    }
}

#[component]
pub fn AboutPage() -> impl IntoView {
    let about_res = create_resource(|| (), |_| async move {
        api::get_about_html().await.unwrap_or_default()
    });
    let profile_res = use_context::<Resource<(), domain::models::SiteProfile>>();

    view! {
        <Title text=move || {
            let name = profile_res.and_then(|r| r.get()).map(|p| p.short_name).unwrap_or_else(|| "Dev".to_string());
            format!("About - {}", name)
        }/>
        <div class="page-section container animate-slide-up">
            <h1 class="page-title">"About Me"</h1>
            <Suspense fallback=move || view! { <p class="text-muted">"Loading..."</p> }>
                {move || about_res.get().map(|html| view! {
                    <div class="content-prose prose" inner_html=html></div>
                })}
            </Suspense>
        </div>
    }
}

#[component]
pub fn ResumePage() -> impl IntoView {
    let timeline_res = create_resource(|| (), |_| async move { api::get_timeline().await.unwrap_or_default() });
    let skills_res = create_resource(|| (), |_| async move { api::get_skills().await.unwrap_or_default() });
    let projects_res = create_resource(|| (), |_| async move { api::get_projects().await.unwrap_or_default() });
    let summary_res = create_resource(|| (), |_| async move { api::get_resume_summary().await.unwrap_or_default() });
    let profile_res = use_context::<Resource<(), domain::models::SiteProfile>>();
    let profile = move || profile_res.and_then(|r| r.get()).unwrap_or_default();

    view! {
        <Title text=move || format!("Resume - {} | {}", profile().author, profile().role)/>
        <Meta name="description" content=move || format!("Resume and Curriculum Vitae of {} - {}", profile().author, profile().tagline)/>
        
        <div class="page-section container animate-slide-up" style="max-width: 900px;">
            <div class="resume-card glass-panel" style="padding: 3rem;">
                <div style="display: flex; justify-content: space-between; align-items: flex-start; flex-wrap: wrap; gap: 1.5rem; border-bottom: 2px solid var(--border); padding-bottom: 2rem; margin-bottom: 2rem;">
                    <div>
                        <h1 class="page-title" style="margin-bottom: 0.5rem; font-size: 2.75rem;">{move || profile().author}</h1>
                        <h2 style="font-size: 1.25rem; font-weight: 600; color: var(--accent); margin-bottom: 1rem;">{move || profile().role}</h2>
                        <div style="display: flex; gap: 1rem; flex-wrap: wrap; font-size: 0.95rem; color: var(--text-secondary);">
                            <span>{move || format!("📧 {}", profile().email)}</span>
                            <span>"•"</span>
                            <span>{move || format!("🌐 {}", profile().site_url.trim_start_matches("https://").trim_start_matches("http://"))}</span>
                            <span>"•"</span>
                            <a href=move || profile().github_url target="_blank" rel="noopener noreferrer" style="color: var(--accent);">"🐙 GitHub"</a>
                            <span>"•"</span>
                            <a href=move || profile().linkedin_url target="_blank" rel="noopener noreferrer" style="color: var(--accent);">"💼 LinkedIn"</a>
                        </div>
                    </div>
                    <button
                        type="button"
                        class="btn btn-secondary no-print"
                        on:click=move |_| {
                            #[cfg(target_arch = "wasm32")]
                            {
                                if let Some(win) = web_sys::window() {
                                    let _ = win.print();
                                }
                            }
                        }
                    >"🖨️ Print / Save PDF"</button>
                </div>

                <section style="margin-bottom: 2.5rem;">
                    <h3 style="font-size: 1.25rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-primary); border-bottom: 1px solid var(--border); padding-bottom: 0.5rem; margin-bottom: 1rem;">"Summary"</h3>
                    <Suspense fallback=move || view! { <p class="text-muted">"Loading summary..."</p> }>
                        {move || summary_res.get().map(|summary| view! {
                            <p style="color: var(--text-secondary); line-height: 1.7;">{summary}</p>
                        })}
                    </Suspense>
                </section>

                <section style="margin-bottom: 2.5rem;">
                    <h3 style="font-size: 1.25rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-primary); border-bottom: 1px solid var(--border); padding-bottom: 0.5rem; margin-bottom: 1rem;">"Technical Skills"</h3>
                    <Suspense fallback=move || view! { <p class="text-muted">"Loading skills..."</p> }>
                        {move || skills_res.get().map(|skills| {
                            let mut categories: Vec<(String, Vec<domain::models::Skill>)> = Vec::new();
                            for skill in skills {
                                if let Some(pos) = categories.iter().position(|(c, _)| c == &skill.category) {
                                    categories[pos].1.push(skill);
                                } else {
                                    categories.push((skill.category.clone(), vec![skill]));
                                }
                            }
                            view! {
                                <div style="display: flex; flex-direction: column; gap: 0.75rem;">
                                    {categories.into_iter().map(|(cat, cat_skills)| {
                                        let skill_names = cat_skills.into_iter().map(|s| s.name).collect::<Vec<_>>().join(", ");
                                        view! {
                                            <div style="font-size: 0.95rem;">
                                                <strong style="color: var(--text-primary);">{cat}": "</strong>
                                                <span style="color: var(--text-secondary);">{skill_names}</span>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }
                        })}
                    </Suspense>
                </section>

                <section style="margin-bottom: 2.5rem;">
                    <h3 style="font-size: 1.25rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-primary); border-bottom: 1px solid var(--border); padding-bottom: 0.5rem; margin-bottom: 1rem;">"Experience"</h3>
                    <Suspense fallback=move || view! { <p class="text-muted">"Loading experience..."</p> }>
                        {move || timeline_res.get().map(|items| {
                            let exp: Vec<_> = items.into_iter().filter(|i| i.item_type == "experience").collect();
                            view! {
                                <div style="display: flex; flex-direction: column; gap: 1.5rem;">
                                    {exp.into_iter().map(|item| {
                                        view! {
                                            <div>
                                                <div style="display: flex; justify-content: space-between; align-items: baseline; flex-wrap: wrap; margin-bottom: 0.25rem;">
                                                    <h4 style="font-size: 1.1rem; font-weight: 700; color: var(--text-primary);">{item.title} " — " <span style="color: var(--accent); font-weight: 600;">{item.organization}</span></h4>
                                                    <span style="font-size: 0.85rem; color: var(--text-tertiary); font-weight: 600;">{item.period}</span>
                                                </div>
                                                <p style="color: var(--text-secondary); font-size: 0.95rem; line-height: 1.6;">{item.description}</p>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }
                        })}
                    </Suspense>
                </section>

                <section style="margin-bottom: 2.5rem;">
                    <h3 style="font-size: 1.25rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-primary); border-bottom: 1px solid var(--border); padding-bottom: 0.5rem; margin-bottom: 1rem;">"Featured Projects"</h3>
                    <Suspense fallback=move || view! { <p class="text-muted">"Loading projects..."</p> }>
                        {move || projects_res.get().map(|projs| {
                            view! {
                                <div style="display: flex; flex-direction: column; gap: 1.25rem;">
                                    {projs.into_iter().map(|p| {
                                        view! {
                                            <div>
                                                <div style="display: flex; justify-content: space-between; align-items: baseline; flex-wrap: wrap;">
                                                    <h4 style="font-size: 1.05rem; font-weight: 700; color: var(--text-primary);">{p.title}</h4>
                                                    <div style="display: flex; gap: 0.75rem; font-size: 0.85rem;">
                                                        {p.github_url.map(|url| view! { <a href=url target="_blank" rel="noopener noreferrer" style="color: var(--accent); font-weight: 600;">"GitHub"</a> })}
                                                        {p.live_url.map(|url| view! { <a href=url target="_blank" rel="noopener noreferrer" style="color: var(--accent); font-weight: 600;">"Live Demo"</a> })}
                                                    </div>
                                                </div>
                                                <p style="color: var(--text-secondary); font-size: 0.95rem; line-height: 1.5; margin-top: 0.25rem;">{p.description}</p>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }
                        })}
                    </Suspense>
                </section>

                <section>
                    <h3 style="font-size: 1.25rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-primary); border-bottom: 1px solid var(--border); padding-bottom: 0.5rem; margin-bottom: 1rem;">"Education & Certifications"</h3>
                    <Suspense fallback=move || view! { <p class="text-muted">"Loading education..."</p> }>
                        {move || timeline_res.get().map(|items| {
                            let edu: Vec<_> = items.into_iter().filter(|i| i.item_type == "education" || i.item_type == "certification").collect();
                            view! {
                                <div style="display: flex; flex-direction: column; gap: 1.25rem;">
                                    {edu.into_iter().map(|item| {
                                        view! {
                                            <div>
                                                <div style="display: flex; justify-content: space-between; align-items: baseline; flex-wrap: wrap;">
                                                    <h4 style="font-size: 1rem; font-weight: 700; color: var(--text-primary);">{item.title} " — " <span style="color: var(--accent);">{item.organization}</span></h4>
                                                    <span style="font-size: 0.85rem; color: var(--text-tertiary);">{item.period}</span>
                                                </div>
                                                <p style="color: var(--text-secondary); font-size: 0.9rem;">{item.description}</p>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }
                        })}
                    </Suspense>
                </section>
            </div>
        </div>
    }
}


#[component]
pub fn NotFound() -> impl IntoView {
    #[cfg(feature = "ssr")]
    {
        let resp = expect_context::<leptos_axum::ResponseOptions>();
        resp.set_status(axum::http::StatusCode::NOT_FOUND);
    }

    view! {
        <div class="hero-section animate-fade-in">
            <h1 class="error-title">"404"</h1>
            <h2 class="error-subtitle">"Page Not Found"</h2>
            <p class="page-subtitle">"The page you are looking for does not exist or has been moved."</p>
            <div style="display: flex; gap: 0.75rem; justify-content: center; flex-wrap: wrap; margin-top: 1.5rem;">
                <A href="/" class="btn btn-primary">"Return Home"</A>
                <A href="/articles" class="btn btn-secondary">"Articles"</A>
                <A href="/projects" class="btn btn-secondary">"Projects"</A>
                <A href="/books" class="btn btn-secondary">"Books"</A>
                <A href="/search" class="btn btn-secondary">"Search"</A>
            </div>
        </div>
    }
}

// Login function moved to api


#[component]
pub fn ContactPage() -> impl IntoView {
    let profile_res = use_context::<Resource<(), domain::models::SiteProfile>>();
    view! {
        <Title text=move || {
            let author = profile_res.and_then(|r| r.get()).map(|p| p.author).unwrap_or_else(|| "Contact".to_string());
            format!("Contact - {}", author)
        }/>
        <Meta name="description" content="Get in touch for systems engineering, consulting, Rust development, or technical inquiries."/>
        <div class="page-section animate-fade-in container" style="max-width: 800px; padding-top: 2rem;">
            <ContactForm/>
        </div>
    }
}


#[component]
pub fn UsesPage() -> impl IntoView {
    let uses_res = create_resource(|| (), |_| async move { api::get_uses_config().await.unwrap_or_default() });
    let profile_res = use_context::<Resource<(), domain::models::SiteProfile>>();
    let profile = move || profile_res.and_then(|r| r.get()).unwrap_or_default();

    view! {
        <Title text=move || format!("Uses & Rig - {}", profile().author)/>
        <Meta name="description" content=move || format!("Development workstation, OS configuration, and systems toolchain used by {}.", profile().author)/>
        
        <div class="page-section max-w-4xl animate-fade-in container">
            <Suspense fallback=move || view! { <p class="text-muted">"Loading setup..."</p> }>
                {move || uses_res.get().map(|cfg| view! {
                    <header style="margin-bottom: 2.5rem;">
                        <div class="tag" style="margin-bottom: 0.75rem;">{cfg.badge}</div>
                        <h1 class="section-title">{cfg.heading}</h1>
                        <p class="text-muted" style="font-size: 1.15rem; line-height: 1.7; max-width: 720px;">
                            {cfg.intro}
                        </p>
                    </header>

                    <div class="uses-grid">
                        {cfg.categories.into_iter().map(|cat| view! {
                            <div class="uses-card">
                                <div class="uses-card-header">
                                    <span class="uses-card-icon">{cat.icon}</span>
                                    <h2 class="uses-card-title">{cat.title}</h2>
                                </div>
                                <ul class="uses-item-list">
                                    {cat.items.into_iter().map(|item| view! {
                                        <li class="uses-item">
                                            <span class="uses-item-label">{item.label}</span>
                                            <span class="uses-item-desc">{item.description}</span>
                                        </li>
                                    }).collect_view()}
                                </ul>
                            </div>
                        }).collect_view()}
                    </div>
                })}
            </Suspense>
        </div>
    }
}
