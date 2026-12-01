use leptos::*;
use leptos_router::*;
use crate::components::{ContactForm, GithubActivityFeed};

#[component]
pub fn TimelineSection(
    label: &'static str,
    title: &'static str,
    item_type_filter: &'static str,
    timeline_res: leptos::Resource<(), Vec<domain::models::TimelineItem>>,
) -> impl IntoView {
    view! {
        <section class="page-section container" style="margin-top: 80px;">
            <div class="section-header">
                <span class="section-label">{label}</span>
                <h2 class="section-title">{title}</h2>
            </div>
            
            <div class="timeline-container">
                <Suspense fallback=move || view! { <div class="timeline-item"><div class="timeline-content">"Loading..."</div></div> }>
                    {move || timeline_res.get().map(|items| {
                        let filtered: Vec<_> = items.into_iter().filter(|i| i.item_type == item_type_filter).collect();
                        if filtered.is_empty() {
                            view! {
                                <div class="timeline-item">
                                    <div class="timeline-content">
                                        <p class="timeline-desc" style="text-align: center; font-style: italic;">"Details are currently being updated."</p>
                                    </div>
                                </div>
                            }.into_view()
                        } else {
                            filtered.into_iter().map(|item| {
                                view! {
                                    <div class="timeline-item">
                                        <div class="timeline-content">
                                            <span class="timeline-date">{item.period}</span>
                                            <h3 class="timeline-title">{item.title}</h3>
                                            <div class="timeline-company">{item.organization}</div>
                                            <p class="timeline-desc">{item.description}</p>
                                        </div>
                                    </div>
                                }
                            }).collect_view()
                        }
                    })}
                </Suspense>
            </div>
        </section>
    }
}


#[component]
pub fn SkillsSection() -> impl IntoView {
    let skills_res = create_resource(|| (), |_| async move { api::get_skills().await.unwrap_or_default() });

    view! {
        <section class="page-section container" style="margin-top: 80px;">
            <div class="section-header">
                <span class="section-label">"Expertise"</span>
                <h2 class="section-title">"Technical Skills"</h2>
            </div>
            
            <Suspense fallback=move || view! { <div class="skills-grid"><div class="skill-category">"Loading skills..."</div></div> }>
                {move || skills_res.get().map(|skills| {
                    if skills.is_empty() {
                        view! {
                            <div class="skills-grid">
                                <div class="skill-category" style="background-color: var(--bg-card); padding: 2rem; border-radius: var(--radius-lg); border: 1px solid var(--border); box-shadow: var(--shadow-sm); text-align: center; color: var(--text-tertiary); font-style: italic;">
                                    "Skills are currently being updated."
                                </div>
                            </div>
                        }.into_view()
                    } else {
                        let mut categories: Vec<(String, Vec<domain::models::Skill>)> = Vec::new();
                        for skill in skills {
                            if let Some(pos) = categories.iter().position(|(c, _)| c == &skill.category) {
                                categories[pos].1.push(skill);
                            } else {
                                categories.push((skill.category.clone(), vec![skill]));
                            }
                        }
                        
                        view! {
                            <div class="skills-grid" style="display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: 2rem;">
                                {categories.into_iter().map(|(category, cat_skills)| {
                                    view! {
                                        <div class="skill-category" style="background-color: var(--bg-card); padding: 2rem; border-radius: var(--radius-lg); border: 1px solid var(--border); box-shadow: var(--shadow-sm);">
                                            <h3 style="color: var(--text-primary); font-size: 1.25rem; margin-bottom: 1.5rem; font-weight: 600;">{category}</h3>
                                            <ul style="list-style: none; padding: 0; margin: 0; color: var(--text-tertiary);">
                                                {cat_skills.into_iter().map(|skill| {
                                                    view! {
                                                        <li style="margin-bottom: 0.5rem; display: flex; align-items: center; gap: 0.5rem;"><span>"▹"</span> {skill.name}</li>
                                                    }
                                                }).collect_view()}
                                            </ul>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_view()
                    }
                })}
            </Suspense>
        </section>
    }
}


#[component]
pub fn FeaturedProjectsSection() -> impl IntoView {
    let projects_res = create_resource(|| (), |_| async move { api::get_projects().await.unwrap_or_default() });

    view! {
        <section class="page-section container" style="margin-top: 80px;">
            <div class="section-header" style="display: flex; justify-content: space-between; align-items: flex-end; flex-wrap: wrap; gap: 1rem;">
                <div>
                    <span class="section-label">"Selected Engineering Systems"</span>
                    <h2 class="section-title">"Featured Architecture & Projects"</h2>
                    <p class="section-subtitle">"Deep-dive into production-grade distributed consensus, embedded database engines, and zero-copy Linux networking."</p>
                </div>
                <A href="/projects" class="btn btn-secondary">
                    "View All Projects &rarr;"
                </A>
            </div>

            <Suspense fallback=move || view! { <div class="projects-grid"><div class="skeleton-loader project-card" style="height: 260px;"></div><div class="skeleton-loader project-card" style="height: 260px;"></div></div> }>
                {move || projects_res.get().map(|projs| {
                    let featured: Vec<_> = projs.into_iter().take(3).collect();
                    view! {
                        <div class="projects-grid">
                            {featured.into_iter().map(|p| {
                                let case_study_url = format!("/projects/{}", p.slug);
                                view! {
                                    <div class="project-card glass-panel" style="display: flex; flex-direction: column; justify-content: space-between;">
                                        <div>
                                            <div style="display: flex; justify-content: space-between; align-items: flex-start; gap: 0.5rem; margin-bottom: 0.75rem;">
                                                <h3 class="project-title" style="margin: 0; font-size: 1.3rem;">
                                                    <A href=case_study_url.clone()>{p.title}</A>
                                                </h3>
                                            </div>
                                            <p class="project-desc" style="color: var(--text-secondary); line-height: 1.6; margin-bottom: 1.25rem; font-size: 0.95rem;">
                                                {p.description}
                                            </p>

                                            {p.benchmarks.as_ref().map(|bench| view! {
                                                <div class="project-spec-card" style="margin-bottom: 1.25rem; padding: 0.85rem 1rem;">
                                                    <div class="project-spec-title">"⚡ Key Benchmark"</div>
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
                                            <A href=case_study_url class="btn btn-primary">
                                                "Case Study &rarr;"
                                            </A>
                                            {p.github_url.map(|url| view! { <a href=url target="_blank" rel="noopener noreferrer" class="project-link" style="font-size: 0.85rem;">"GitHub &nearr;"</a> })}
                                        </div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    }.into_view()
                })}
            </Suspense>
        </section>
    }
}

#[component]
pub fn ArchitecturePillarsSection() -> impl IntoView {
    let home_res = use_context::<Resource<(), domain::models::HomeConfig>>();
    let home = move || home_res.and_then(|r| r.get()).unwrap_or_default();

    view! {
        <section class="page-section container" style="margin-top: 80px;">
            <div class="section-header">
                <span class="section-label">{move || home().pillars_label}</span>
                <h2 class="section-title">{move || home().pillars_title}</h2>
                <p class="section-subtitle">{move || home().pillars_subtitle}</p>
            </div>

            <div class="architecture-bento">
                {move || home().pillars.into_iter().map(|pillar| view! {
                    <div class="bento-card">
                        <div>
                            <div class="bento-icon">{pillar.icon}</div>
                            <h3 class="bento-title">{pillar.title}</h3>
                            <p class="bento-desc">{pillar.description}</p>
                        </div>
                        <ul class="bento-features">
                            {pillar.features.into_iter().map(|feat| view! {
                                <li><span>"▹"</span> " " {feat}</li>
                            }).collect_view()}
                        </ul>
                    </div>
                }).collect_view()}
            </div>
        </section>
    }
}

#[component]
pub fn PublicationsPreviewSection() -> impl IntoView {
    view! {
        <section class="page-section container" style="margin-top: 80px;">
            <div class="section-header" style="display: flex; justify-content: space-between; align-items: flex-end; flex-wrap: wrap; gap: 1rem;">
                <div>
                    <span class="section-label">"Written Guides & Books"</span>
                    <h2 class="section-title">"Engineering Manuals & Publications"</h2>
                    <p class="section-subtitle">"Deep-dive technical books and long-form publications on production Rust architecture."</p>
                </div>
                <div style="display: flex; gap: 0.75rem;">
                    <A href="/articles" class="btn btn-secondary">"All Articles &rarr;"</A>
                    <A href="/books" class="btn btn-secondary">"All Books &rarr;"</A>
                </div>
            </div>

            <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(320px, 1fr)); gap: 1.5rem;">
                <div class="glass-panel" style="padding: 2rem; border-radius: var(--radius-lg); display: flex; flex-direction: column; justify-content: space-between;">
                    <div>
                        <span class="experience-badge" style="margin-bottom: 1rem; display: inline-block;">"📖 Technical Book"</span>
                        <h3 style="font-size: 1.3rem; font-weight: 700; color: var(--text-primary); margin-bottom: 0.75rem;">
                            <A href="/books/production-grade-rust">"Production-Grade Rust"</A>
                        </h3>
                        <p style="color: var(--text-secondary); font-size: 0.95rem; line-height: 1.6; margin-bottom: 1.5rem;">
                            "An extensive 30-chapter architectural guide to engineering mission-critical, high-throughput web backends, distributed consensus engines, and cloud infrastructure with modern Rust."
                        </p>
                    </div>
                    <A href="/books/production-grade-rust" class="btn btn-primary">
                        "Read Book Chapters &rarr;"
                    </A>
                </div>

                <div class="glass-panel" style="padding: 2rem; border-radius: var(--radius-lg); display: flex; flex-direction: column; justify-content: space-between;">
                    <div>
                        <span class="experience-badge" style="margin-bottom: 1rem; display: inline-block;">"📖 Technical Book"</span>
                        <h3 style="font-size: 1.3rem; font-weight: 700; color: var(--text-primary); margin-bottom: 0.75rem;">
                            <A href="/books/zero-to-production">"Zero to Production in Rust"</A>
                        </h3>
                        <p style="color: var(--text-secondary); font-size: 0.95rem; line-height: 1.6; margin-bottom: 1.5rem;">
                            "Comprehensive foundations on cloud deployments, Hexagonal Architecture, type-driven state machines, structured logging with tracing, and CI/CD pipelines."
                        </p>
                    </div>
                    <A href="/books/zero-to-production" class="btn btn-primary">
                        "Read Book Chapters &rarr;"
                    </A>
                </div>
            </div>
        </section>
    }
}

#[component]
pub fn HomePage() -> impl IntoView {
    let home_res = use_context::<Resource<(), domain::models::HomeConfig>>();
    let home = move || home_res.and_then(|r| r.get()).unwrap_or_default();

    view! {
        <section class="hero page-section container animate-slide-up">
            <div class="hero-content">
                <div class="hero-focus-pills">
                    <span class="hero-focus-pill"><span class="dot"></span> " " {move || home().hero_status}</span>
                    {move || home().hero_pills.into_iter().map(|pill| view! {
                        <span class="hero-focus-pill">{pill}</span>
                    }).collect_view()}
                </div>
                <span class="section-label" style="display: inline-block;">"Hi, my name is"</span>
                <h1 class="hero-title">
                    <span class="gradient-text">{move || {
                        let profile_res = use_context::<Resource<(), domain::models::SiteProfile>>();
                        let author = profile_res.and_then(|r| r.get()).map(|p| p.author).unwrap_or_default();
                        if author.is_empty() { "Developer.".to_string() } else { format!("{}.", author) }
                    }}</span>
                </h1>
                <h2 class="hero-subtitle" style="font-size: clamp(2rem, 5vw, 4rem); font-weight: 700; color: var(--text-secondary); margin-bottom: 1.5rem;">
                    {move || {
                        let profile_res = use_context::<Resource<(), domain::models::SiteProfile>>();
                        let role = profile_res.and_then(|r| r.get()).map(|p| p.role).unwrap_or_default();
                        if role.is_empty() { "I engineer reliable distributed systems.".to_string() } else { role }
                    }}
                </h2>
                <p class="hero-subtitle" style="font-size: 1.2rem; line-height: 1.7; max-width: 760px;">
                    {move || {
                        let profile_res = use_context::<Resource<(), domain::models::SiteProfile>>();
                        profile_res.and_then(|r| r.get()).map(|p| p.bio).unwrap_or_default()
                    }}
                </p>
                <div class="hero-actions" style="margin-top: 2rem;">
                    <A href="/projects" class="btn btn-primary">
                        "Explore Systems & Projects &rarr;"
                    </A>
                    <A href="/experience" class="btn btn-secondary">
                        "Career & Experience"
                    </A>
                    <A href="/tools" class="btn btn-secondary">
                        "⚡ Systems Latency Tools"
                    </A>
                </div>
            </div>
        </section>
        
        <FeaturedProjectsSection />
        <ArchitecturePillarsSection />
        <SkillsSection />
        <PublicationsPreviewSection />
        <GithubActivityFeed />
        <ContactForm />
    }
}

