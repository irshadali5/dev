pub mod admin;
pub mod components;
pub mod pages;
pub mod utils;
pub mod webauthn;

use leptos::*;
use leptos_meta::*;
use leptos_router::*;

use crate::admin::*;
use crate::components::*;
use crate::pages::*;
#[cfg(not(feature = "ssr"))]
use crate::utils::enhance_prose_dom;

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();
    
    let (theme, set_theme) = create_signal("dark".to_string());
    let (theme_preset, set_theme_preset) = create_signal(String::new());
    let (is_preset_open, set_preset_open) = create_signal(false);

    let theme_res = create_resource(|| (), |_| async move {
        api::get_theme_config().await.unwrap_or_default()
    });
    provide_context(theme_res);
    let theme_cfg = move || theme_res.get().unwrap_or_default();

    // Theme & color preset initialization & sync on client
    create_effect(move |_| {
        #[cfg(not(feature = "ssr"))]
        {
            if let Some(win) = web_sys::window() {
                if let Ok(Some(storage)) = win.local_storage() {
                    if let Ok(Some(saved)) = storage.get_item("theme") {
                        set_theme.set(saved);
                    }
                    if let Ok(Some(saved_preset)) = storage.get_item("theme_preset") {
                        set_theme_preset.set(saved_preset);
                    }
                }
            }
        }
    });

    let select_preset = move |preset_id: String| {
        #[cfg(not(feature = "ssr"))]
        {
            if let Some(win) = web_sys::window() {
                if let Ok(Some(storage)) = win.local_storage() {
                    let _ = storage.set_item("theme_preset", &preset_id);
                }
            }
        }
        set_theme_preset.set(preset_id);
        set_preset_open.set(false);
    };

    let toggle_theme = move |_| {
        set_theme.update(|t| {
            let next = if t == "dark" { "light".to_string() } else { "dark".to_string() };
            #[cfg(not(feature = "ssr"))]
            {
                if let Some(win) = web_sys::window() {
                    if let Ok(Some(storage)) = win.local_storage() {
                        let _ = storage.set_item("theme", &next);
                    }
                }
            }
            *t = next;
        });
    };

    let (is_menu_open, set_menu_open) = create_signal(false);
    let toggle_menu = move |_| {
        set_menu_open.update(|open| *open = !*open);
    };

    let (is_palette_open, set_palette_open) = create_signal(false);

    let profile_res = create_resource(|| (), |_| async move {
        api::get_site_profile().await.unwrap_or_default()
    });
    provide_context(profile_res);
    let profile = move || profile_res.get().unwrap_or_default();

    let home_res = create_resource(|| (), |_| async move {
        api::get_home_config().await.unwrap_or_default()
    });
    provide_context(home_res);
    let home_cfg = move || home_res.get().unwrap_or_default();

    // Pure-Rust WASM prose enhancement: Copy buttons on <pre> and # anchors on headings
    #[cfg(not(feature = "ssr"))]
    {
        let location = use_location();
        create_effect(move |_| {
            let _path = location.pathname.get();
            request_animation_frame(move || {
                enhance_prose_dom();
            });
        });
    }

    // Global keyboard shortcut: Cmd+K / Ctrl+K / Escape
    let _ = window_event_listener(ev::keydown, move |ev: web_sys::KeyboardEvent| {
        let key = ev.key();
        if (ev.meta_key() || ev.ctrl_key()) && (key == "k" || key == "K") {
            ev.prevent_default();
            set_palette_open.update(|open| *open = !*open);
        } else if key == "Escape" {
            set_palette_open.set(false);
            set_preset_open.set(false);
        }
    });

    view! {
        <Html
            lang="en"
            attr:data-theme=move || theme.get()
            attr:data-preset=move || {
                let chosen = theme_preset.get();
                if chosen.is_empty() {
                    theme_cfg().active_preset
                } else {
                    chosen
                }
            }
        />
        <Stylesheet id="leptos" href="/pkg/dev-site.css"/>
        <Style id="ron-theme-vars">{move || theme_cfg().to_css()}</Style>
        <Title text=move || {
            let p = profile();
            if p.title.is_empty() { "Developer Portfolio".to_string() } else { p.title }
        }/>
        <Meta name="description" content=move || {
            let p = profile();
            if p.tagline.is_empty() { p.bio } else { format!("{} — {}", p.author, p.tagline) }
        }/>
        <Meta property="og:site_name" content=move || profile().author/>
        <Meta property="og:type" content="website"/>
        <Meta property="og:title" content=move || profile().title/>
        <Meta property="og:description" content=move || profile().tagline/>
        <Meta property="og:image" content="/api/og"/>
        <Meta name="twitter:card" content="summary_large_image"/>
        <Meta name="twitter:creator" content=move || profile().twitter_handle.unwrap_or_default()/>
        <Meta name="twitter:title" content=move || profile().title/>
        <Meta name="twitter:description" content=move || profile().tagline/>
        <Meta name="twitter:image" content="/api/og"/>
        <Link rel="alternate" type_="application/rss+xml" title="RSS Feed" href="/rss.xml"/>
        <Link rel="alternate" type_="application/atom+xml" title="Atom Feed" href="/atom.xml"/>
        <Link rel="alternate" type_="application/feed+json" title="JSON Feed" href="/feed.json"/>
        <Link rel="manifest" href="/manifest.json"/>
        
        // Zero-FOUC inline theme script
        <Script>
            "try { const t = localStorage.getItem('theme') || (window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'); document.documentElement.setAttribute('data-theme', t); const p = localStorage.getItem('theme_preset'); if (p) { document.documentElement.setAttribute('data-preset', p); } } catch(e) {}"
        </Script>
        
        // Highlight.js
        <Link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.9.0/styles/atom-one-dark.min.css"/>
        <Script src="https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.9.0/highlight.min.js"/>
        <Script>"document.addEventListener('DOMContentLoaded', () => { document.querySelectorAll('pre code').forEach((block) => { hljs.highlightElement(block); }); });"</Script>

        // KaTeX Math
        <Link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.css"/>
        <Script src="https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.js"/>
        <Script src="https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/contrib/auto-render.min.js"/>
        <Script>"document.addEventListener('DOMContentLoaded', () => { if (window.renderMathInElement) { renderMathInElement(document.body, { delimiters: [ {left: '$$', right: '$$', display: true}, {left: '$', right: '$', display: false} ] }); } });"</Script>

        // Mermaid Diagrams
        <Script src="https://cdn.jsdelivr.net/npm/mermaid@10/dist/mermaid.min.js"/>
        <Script>"document.addEventListener('DOMContentLoaded', () => { if (window.mermaid) { mermaid.initialize({ startOnLoad: true, theme: 'dark' }); } });"</Script>

        <Router>
            {move || {
                let p = profile();
                let base = p.site_url.trim_end_matches('/').to_string();
                let path = use_location().pathname.get();
                let canonical = format!("{}{}", base, path);
                let ld = serde_json::json!({
                    "@context": "https://schema.org",
                    "@type": "Person",
                    "name": p.author,
                    "url": p.site_url,
                    "jobTitle": p.role,
                    "description": p.bio,
                    "sameAs": [p.github_url, p.linkedin_url],
                }).to_string();
                view! {
                    <link rel="canonical" href=canonical/>
                    <script type="application/ld+json">{ld}</script>
                }
            }}
            <CommandPalette is_open=is_palette_open set_open=set_palette_open/>
            <a href="#app" class="sr-only focus:not-sr-only" style="position:absolute;left:-9999px;top:auto;width:1px;height:1px;overflow:hidden;">"Skip to main content"</a>
            <nav class="navbar" id="navbar">
                <div class="nav-container">
                    <A href="/" class="nav-logo">
                        <span class="logo-bracket">"<"</span>"IA"<span class="logo-bracket">"/>"</span>
                    </A>
                    <div class=move || format!("nav-links {}", if is_menu_open.get() { "open" } else { "" }) id="navLinks">
                        <A href="/" class="nav-link" active_class="active" exact=true on:click=move |_| set_menu_open.set(false)>"Home"</A>
                        <A href="/projects" class="nav-link" active_class="active" on:click=move |_| set_menu_open.set(false)>"Portfolio"</A>
                        <A href="/experience" class="nav-link" active_class="active" on:click=move |_| set_menu_open.set(false)>"Experience"</A>
                        <A href="/articles" class="nav-link" active_class="active" on:click=move |_| set_menu_open.set(false)>"Articles"</A>
                        <A href="/books" class="nav-link" active_class="active" on:click=move |_| set_menu_open.set(false)>"Books"</A>
                        <A href="/uses" class="nav-link" active_class="active" on:click=move |_| set_menu_open.set(false)>"Uses"</A>
                        <A href="/tools" class="nav-link" active_class="active" on:click=move |_| set_menu_open.set(false)>"Tools"</A>
                        <A href="/about" class="nav-link" active_class="active" on:click=move |_| set_menu_open.set(false)>"About"</A>
                        <A href="/contact" class="nav-link" active_class="active" on:click=move |_| set_menu_open.set(false)>"Contact"</A>
                        <A href="/resume" class="nav-link" active_class="active" on:click=move |_| set_menu_open.set(false)>"Resume"</A>
                    </div>
                    <div class="nav-actions">
                        <button class="theme-toggle" aria-label="Search Palette (Cmd+K)" style="margin-right: 4px; display: inline-flex; align-items: center; gap: 4px;" on:click=move |_| set_palette_open.set(true)>
                            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <circle cx="11" cy="11" r="8"></circle>
                                <line x1="21" y1="21" x2="16.65" y2="16.65"></line>
                            </svg>
                            <span class="cmd-palette-kbd" style="font-size: 0.65rem; padding: 1px 4px;">"⌘K"</span>
                        </button>
                        <div class="preset-switcher">
                            <button
                                type="button"
                                class="preset-trigger"
                                aria-label="Choose color palette"
                                aria-expanded=move || is_preset_open.get().to_string()
                                on:click=move |_| set_preset_open.update(|v| *v = !*v)
                            >
                                <span class="preset-dot"></span>
                                <span>"Colors"</span>
                            </button>
                            <Show when=move || is_preset_open.get()>
                                <div class="preset-menu" role="menu">
                                    {move || {
                                        let cfg = theme_cfg();
                                        let current = {
                                            let c = theme_preset.get();
                                            if c.is_empty() { cfg.active_preset.clone() } else { c }
                                        };
                                        cfg.presets.into_iter().map(|preset| {
                                            let pid = preset.id.clone();
                                            let is_active = pid == current;
                                            let accent_l = preset.light.accent.clone();
                                            let accent_d = preset.dark.accent.clone();
                                            let bg_d = preset.dark.bg_primary.clone();
                                            view! {
                                                <button
                                                    type="button"
                                                    role="menuitem"
                                                    class=if is_active { "preset-option active" } else { "preset-option" }
                                                    on:click=move |_| select_preset(pid.clone())
                                                >
                                                    <span>{preset.label}</span>
                                                    <span class="preset-swatches">
                                                        <span class="preset-swatch" style=format!("background: {};", accent_l)></span>
                                                        <span class="preset-swatch" style=format!("background: {};", accent_d)></span>
                                                        <span class="preset-swatch" style=format!("background: {};", bg_d)></span>
                                                    </span>
                                                </button>
                                            }
                                        }).collect_view()
                                    }}
                                </div>
                            </Show>
                        </div>
                        <button class="theme-toggle" id="themeToggle" aria-label="Toggle theme" on:click=toggle_theme>
                            <svg class="icon-sun" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <circle cx="12" cy="12" r="5"></circle>
                                <path d="M12 1v2M12 21v2M4.22 4.22l1.42 1.42M18.36 18.36l1.42 1.42M1 12h2M21 12h2M4.22 19.78l1.42-1.42M18.36 5.64l1.42-1.42"></path>
                            </svg>
                            <svg class="icon-moon" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"></path>
                            </svg>
                        </button>
                        <button class="mobile-menu-btn" id="mobileMenuBtn" aria-label="Menu" aria-expanded=move || is_menu_open.get().to_string() on:click=toggle_menu>
                            <span class=move || if is_menu_open.get() { "open" } else { "" }></span>
                            <span class=move || if is_menu_open.get() { "open" } else { "" }></span>
                            <span class=move || if is_menu_open.get() { "open" } else { "" }></span>
                        </button>
                    </div>
                </div>
            </nav>
            <main id="app">
                <Routes>
                    <Route path="" view=HomePage/>
                    <Route path="about" view=AboutPage/>
                    <Route path="contact" view=ContactPage/>
                    <Route path="tools" view=ToolsPage/>
                    <Route path="resume" view=ResumePage/>
                    <Route path="experience" view=ExperiencePage/>
                    <Route path="career" view=ExperiencePage/>
                    <Route path="credentials" view=ExperiencePage/>
                    <Route path="search" view=SearchPage/>
                    <Route path="bookmarks" view=BookmarksPage/>
                    <Route path="projects" view=ProjectsPage/>
                    <Route path="projects/:slug" view=ProjectDetailPage/>
                    <Route path="books" view=BooksPage/>
                    <Route path="books/:slug" view=BookIndexPage/>
                    <Route path="books/:slug/:chapter" view=BookChapterPage/>
                    <Route path="uses" view=UsesPage/>
                    <Route path="articles" view=ArticlesPage/>
                    <Route path="articles/:slug" view=ArticlePage/>
                    <Route path="writing" view=ArticlesPage/>
                    <Route path="writing/:slug" view=ArticlePage/>
                    <Route path="blog" view=ArticlesPage/>
                    <Route path="blog/:slug" view=ArticlePage/>
                    <Route path="login" view=LoginPage/>
                    <Route path="admin" view=AdminDashboard>
                        <Route path="" view=AdminOverview/>
                        <Route path="analytics" view=AdminAnalytics/>
                        <Route path="messages" view=AdminMessages/>
                        <Route path="portfolio" view=AdminPortfolio/>
                        <Route path="projects" view=AdminProjects/>
                        <Route path="articles" view=AdminArticles/>
                        <Route path="books" view=AdminBooks/>
                        <Route path="media" view=AdminMedia/>
                        <Route path="theme" view=AdminThemeStudio/>
                        <Route path="users" view=AdminUsers/>
                        <Route path="settings" view=AdminSettings/>
                    </Route>
                    <Route path="/*any" view=NotFound/>
                </Routes>
            </main>
            <footer class="terminal-footer" role="contentinfo">
                <div class="terminal-window">
                    <div class="terminal-header" aria-hidden="true">
                        <div class="terminal-controls">
                            <span class="control red"></span>
                            <span class="control yellow"></span>
                            <span class="control green"></span>
                        </div>
                        <div class="terminal-title">{move || format!("{}@portfolio:~$ cat ./system/info.md", profile().handle)}</div>
                    </div>
                    <div class="terminal-body">
                        <div class="terminal-grid">
                            <div class="terminal-block">
                                <div class="terminal-comment">"# SYSTEM_IDENTITY"</div>
                                <div class="terminal-prompt">
                                    <span class="user">{move || profile().handle}</span><span class="at">"@"</span><span class="host">"dev"</span><span class="path">"~$"</span> <span class="cmd">"whoami"</span>
                                </div>
                                <div class="terminal-output">
                                    <span class="accent">{move || format!("<{} />", profile().author)}</span>
                                    {move || profile().role}<br/>
                                    {move || home_cfg().terminal_stack}
                                </div>
                                <div class="terminal-prompt">
                                    <span class="user">{move || profile().handle}</span><span class="at">"@"</span><span class="host">"dev"</span><span class="path">"~$"</span> <span class="cmd">"echo $STATUS"</span>
                                </div>
                                <div class="terminal-output success">{move || home_cfg().terminal_status}</div>
                            </div>
                            <div class="terminal-block">
                                <div class="terminal-comment">"# NAVIGATION"</div>
                                <div class="terminal-prompt">
                                    <span class="user">{move || profile().handle}</span><span class="at">"@"</span><span class="host">"dev"</span><span class="path">"~$"</span> <span class="cmd">"ls -la"</span>
                                </div>
                                <div class="terminal-output">
                                    <A href="/" class="terminal-link">"drwxr-xr-x  home/"</A>
                                    <A href="/projects" class="terminal-link">"drwxr-xr-x  portfolio/"</A>
                                    <A href="/articles" class="terminal-link">"drwxr-xr-x  articles/"</A>
                                    <A href="/books" class="terminal-link">"drwxr-xr-x  books/"</A>
                                    <A href="/uses" class="terminal-link">"-rw-r--r--  uses.md"</A>
                                    <A href="/about" class="terminal-link">"-rw-r--r--  about.md"</A>
                                    <A href="/resume" class="terminal-link">"-rw-r--r--  resume.md"</A>
                                    <A href="/bookmarks" class="terminal-link">"-rw-r--r--  bookmarks.ron"</A>
                                </div>
                            </div>
                            <div class="terminal-block">
                                <div class="terminal-comment">"# NETWORK_PORTS"</div>
                                <div class="terminal-prompt">
                                    <span class="user">{move || profile().handle}</span><span class="at">"@"</span><span class="host">"dev"</span><span class="path">"~$"</span> <span class="cmd">"netstat -tulpn"</span>
                                </div>
                                <div class="terminal-output">
                                    <a href=move || profile().github_url target="_blank" rel="noopener noreferrer" class="terminal-link">"tcp 0 0 github.com:443 ESTABLISHED"</a>
                                    <a href=move || profile().linkedin_url target="_blank" rel="noopener noreferrer" class="terminal-link">"tcp 0 0 linkedin.com:443 ESTABLISHED"</a>
                                    <a href=move || format!("mailto:{}", profile().email) class="terminal-link">"tcp 0 0 smtp.mail:587 LISTENING"</a>
                                </div>
                            </div>
                            <div class="terminal-block">
                                <div class="terminal-comment">"# SKILL_TREE (Beginner → Advanced)"</div>
                                <div class="terminal-prompt">
                                    <span class="user">{move || profile().handle}</span><span class="at">"@"</span><span class="host">"dev"</span><span class="path">"~$"</span> <span class="cmd">"./show_progress.sh"</span>
                                </div>
                                <div class="terminal-output skill-tree">
                                    {move || home_cfg().terminal_skills.into_iter().enumerate().map(|(idx, sk)| view! {
                                        <div class="skill-level">
                                            <span class="lvl-num">{format!("[LVL {}]", idx + 1)}</span>" "
                                            <span class="lvl-name">{sk.name}</span>" "
                                            <span class="lvl-bar">{sk.bar}</span>" "
                                            <span class="lvl-pct">{sk.percent}</span>
                                        </div>
                                    }).collect_view()}
                                </div>
                            </div>
                        </div>
                        <div class="terminal-footer-bottom">
                            <div class="terminal-prompt">
                                <span class="user">{move || profile().handle}</span><span class="at">"@"</span><span class="host">"dev"</span><span class="path">"~$"</span> <span class="cmd">"uptime"</span>
                            </div>
                            <div class="terminal-output">
                                {move || format!("© 2026 {}. Compiled with Leptos & Axum. ", profile().author)}<span class="cursor" aria-hidden="true"></span>
                            </div>
                        </div>
                    </div>
                </div>
            </footer>
        </Router>
    }
}
