use api::*;
use leptos::*;
use leptos_router::*;

#[component]
pub fn LoginPage() -> impl IntoView {
    let (email, set_email) = create_signal(String::new());
    let (password, set_password) = create_signal(String::new());
    let (error_msg, set_error_msg) = create_signal(String::new());
    let (success_msg, set_success_msg) = create_signal(String::new());
    let navigate = use_navigate();

    let login_action = create_action(move |(e, p): &(String, String)| {
        let e = e.clone();
        let p = p.clone();
        let navigate = navigate.clone();
        async move {
            match login(e, p).await {
                Ok(_) => {
                    set_success_msg.set("Login successful! Redirecting...".to_string());
                    set_error_msg.set(String::new());
                    navigate("/admin", Default::default());
                }
                Err(err) => {
                    set_error_msg.set(format!("Login failed: {}", err));
                    set_success_msg.set(String::new());
                }
            }
        }
    });

    view! {
        <div class="auth-layout animate-slide-up">
            <div class="auth-panel glass-panel">
                <h1 class="auth-title">"Admin Login"</h1>
                <form on:submit=move |ev| {
                    ev.prevent_default();
                    login_action.dispatch((email.get(), password.get()));
                } class="auth-form">
                    <div class="form-group">
                        <label class="form-label">"Email"</label>
                        <input type="email" class="form-input" required=true on:input=move |ev| set_email.set(event_target_value(&ev)) prop:value=email/>
                    </div>
                    <div class="form-group">
                        <label class="form-label">"Password"</label>
                        <input type="password" class="form-input" required=true on:input=move |ev| set_password.set(event_target_value(&ev)) prop:value=password/>
                    </div>
                    <button type="submit" class="glass-button btn-primary btn-block" disabled=login_action.pending()>
                        {move || if login_action.pending().get() { "Signing in..." } else { "Login" }}
                    </button>
                </form>

                {move || {
                    let err = error_msg.get();
                    if !err.is_empty() {
                        view! { <p class="form-error">{err}</p> }.into_view()
                    } else {
                        view! { <span></span> }.into_view()
                    }
                }}

                {move || {
                    let succ = success_msg.get();
                    if !succ.is_empty() {
                        view! { <p class="form-success">{succ}</p> }.into_view()
                    } else {
                        view! { <span></span> }.into_view()
                    }
                }}
            </div>
        </div>
    }
}

#[component]
pub fn Authenticated(children: ChildrenFn) -> impl IntoView {
    let auth = create_resource(|| (), |_| async move { check_auth().await.unwrap_or(false) });

    let children_view = children().into_view();

    view! {
        <Transition fallback=move || view! { <p>"Checking authentication..."</p> }>
            {
                let children_view = children_view.clone();
                move || {
                    let children_view = children_view.clone();
                    auth.get().map(move |is_auth| {
                        if is_auth {
                            children_view.clone().into_view()
                        } else {
                            view! {
                                <div class="unauthorized-card animate-slide-up">
                                    <h1>"Unauthorized"</h1>
                                    <p class="text-muted mb-6" style="margin-bottom: 2rem;">"You must be logged in to view this page."</p>
                                    <A href="/login" class="glass-button btn-primary">"Login here"</A>
                                </div>
                            }.into_view()
                        }
                    })
                }
            }
        </Transition>
    }
}

#[component]
pub fn AdminDashboard() -> impl IntoView {
    view! {
        <Authenticated>
            <div class="admin-layout animate-fade-in">
                <nav class="admin-sidebar glass-panel">
                    <h2 class="admin-sidebar-title">"Admin Panel"</h2>
                    <ul class="admin-sidebar-menu">
                        <li><A href="/admin" exact=true class="admin-nav-link" active_class="bg-brand-500/20 text-brand-400 font-medium">"Overview"</A></li>
                        <li><A href="/admin/analytics" class="admin-nav-link" active_class="bg-brand-500/20 text-brand-400 font-medium">"Analytics"</A></li>
                        <li><A href="/admin/messages" class="admin-nav-link" active_class="bg-brand-500/20 text-brand-400 font-medium">"Messages"</A></li>
                        <li><A href="/admin/portfolio" class="admin-nav-link" active_class="bg-brand-500/20 text-brand-400 font-medium">"Portfolio"</A></li>
                        <li><A href="/admin/projects" class="admin-nav-link" active_class="bg-brand-500/20 text-brand-400 font-medium">"Projects"</A></li>
                        <li><A href="/admin/articles" class="admin-nav-link" active_class="bg-brand-500/20 text-brand-400 font-medium">"Articles"</A></li>
                        <li><A href="/admin/books" class="admin-nav-link" active_class="bg-brand-500/20 text-brand-400 font-medium">"Books"</A></li>
                        <li><A href="/admin/settings" class="admin-nav-link" active_class="bg-brand-500/20 text-brand-400 font-medium">"Settings"</A></li>
                    </ul>
                </nav>
                <div class="admin-content glass-panel">
                    <Outlet/>
                </div>
            </div>
        </Authenticated>
    }
}

#[component]
pub fn AdminOverview() -> impl IntoView {
    let overview_res = create_resource(
        || (),
        |_| async move { api::get_system_overview().await.unwrap_or_default() },
    );
    let audit_res = create_resource(
        || (),
        |_| async move { api::get_audit_logs(Some(15)).await.unwrap_or_default() },
    );

    let (reindex_status, set_reindex_status) = create_signal(String::new());
    let reindex_action = create_action(move |_: &()| async move { api::rebuild_search_index().await });
    create_effect(move |_| {
        if let Some(res) = reindex_action.value().get() {
            match res {
                Ok(_) => set_reindex_status.set("Search index rebuilt cleanly.".to_string()),
                Err(e) => set_reindex_status.set(format!("Reindex failed: {}", e)),
            }
        }
    });

    let ov = move || overview_res.get().unwrap_or_default();

    view! {
        <div class="animate-in fade-in">
            <div class="flex items-center justify-between mb-6" style="display: flex; align-items: center; justify-content: space-between; margin-bottom: 1.5rem; flex-wrap: wrap; gap: 1rem;">
                <h1 class="admin-page-title mb-0" style="margin-bottom: 0;">"System Dashboard"</h1>
                <div style="display: flex; align-items: center; gap: 0.75rem;">
                    <button
                        class="btn btn-secondary"
                        disabled=move || reindex_action.pending().get()
                        on:click=move |_| reindex_action.dispatch(())
                    >
                        {move || if reindex_action.pending().get() { "Reindexing..." } else { "🔄 Rebuild Search Index" }}
                    </button>
                    <span class="status-badge success">"System Online"</span>
                </div>
            </div>
            {move || {
                let msg = reindex_status.get();
                if msg.is_empty() {
                    view! { <span></span> }.into_view()
                } else {
                    view! { <p class="text-muted" style="margin-bottom: 1rem;">{msg}</p> }.into_view()
                }
            }}

            <div class="dashboard-grid">
                <div class="metric-card glass-panel">
                    <span class="metric-title">"Published Articles"</span>
                    <span class="metric-value">{move || ov().articles_count}</span>
                    <span class="metric-trend info">"DB + content/articles"</span>
                </div>
                <div class="metric-card glass-panel">
                    <span class="metric-title">"Projects"</span>
                    <span class="metric-value">{move || ov().projects_count}</span>
                    <span class="metric-trend info">"DB + content/projects"</span>
                </div>
                <div class="metric-card glass-panel">
                    <span class="metric-title">"Books"</span>
                    <span class="metric-value">{move || ov().books_count}</span>
                    <span class="metric-trend info">"DB + content/books"</span>
                </div>
                <div class="metric-card glass-panel">
                    <span class="metric-title">"Skills"</span>
                    <span class="metric-value">{move || ov().skills_count}</span>
                    <span class="metric-trend up">"Stoolap MVCC"</span>
                </div>
            </div>

            <div class="admin-card glass-panel mt-6" style="margin-top: 1.5rem;">
                <h2 class="admin-card-title">"Live Operational Telemetry"</h2>
                <div class="table-responsive">
                    <table class="admin-table">
                        <tr class="table-header-row">
                            <th class="table-th">"Subsystem"</th>
                            <th class="table-th">"Metric"</th>
                            <th class="table-th">"Status"</th>
                        </tr>
                        <tr class="table-row">
                            <td class="table-td">"Page Views (Analytics)"</td>
                            <td class="table-td font-mono">{move || ov().total_views}</td>
                            <td class="table-td"><A href="/admin/analytics" class="status-badge info">"View Breakdown"</A></td>
                        </tr>
                        <tr class="table-row">
                            <td class="table-td">"Unread Contact Messages"</td>
                            <td class="table-td font-mono">{move || ov().unread_messages}</td>
                            <td class="table-td">
                                {move || if ov().unread_messages > 0 {
                                    view! { <A href="/admin/messages" class="status-badge warning">"Needs Review"</A> }.into_view()
                                } else {
                                    view! { <span class="status-badge success">"Inbox Clear"</span> }.into_view()
                                }}
                            </td>
                        </tr>
                        <tr class="table-row">
                            <td class="table-td">"Pending Comments"</td>
                            <td class="table-td font-mono">{move || ov().pending_comments}</td>
                            <td class="table-td">
                                {move || if ov().pending_comments > 0 {
                                    view! { <A href="/admin/messages" class="status-badge warning">"Moderation Queue"</A> }.into_view()
                                } else {
                                    view! { <span class="status-badge success">"All Moderated"</span> }.into_view()
                                }}
                            </td>
                        </tr>
                        <tr class="table-row">
                            <td class="table-td">"Active Newsletter Subscribers"</td>
                            <td class="table-td font-mono">{move || ov().subscribers}</td>
                            <td class="table-td"><span class="status-badge success">"Active"</span></td>
                        </tr>
                    </table>
                </div>
            </div>

            <div class="admin-card glass-panel mt-6" style="margin-top: 1.5rem;">
                <h2 class="admin-card-title">"Recent Audit Log"</h2>
                <div class="table-responsive">
                    <table class="admin-table">
                        <tr class="table-header-row">
                            <th class="table-th">"Time"</th>
                            <th class="table-th">"Action"</th>
                            <th class="table-th">"Target"</th>
                            <th class="table-th">"Status"</th>
                        </tr>
                        {move || {
                            let logs = audit_res.get().unwrap_or_default();
                            if logs.is_empty() {
                                view! {
                                    <tr class="table-row">
                                        <td colspan="4" class="table-td text-muted">"No audit events recorded yet."</td>
                                    </tr>
                                }.into_view()
                            } else {
                                logs.into_iter().map(|entry| {
                                    let badge_cls = if entry.status == "success" {
                                        "status-badge success"
                                    } else {
                                        "status-badge warning"
                                    };
                                    view! {
                                        <tr class="table-row">
                                            <td class="table-td text-muted font-mono" style="white-space: nowrap; font-size: 0.85rem;">
                                                {entry.created_at.format("%b %d %H:%M").to_string()}
                                            </td>
                                            <td class="table-td font-mono">{entry.action}</td>
                                            <td class="table-td">{entry.target}</td>
                                            <td class="table-td"><span class=badge_cls>{entry.status}</span></td>
                                        </tr>
                                    }
                                }).collect_view()
                            }
                        }}
                    </table>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn AdminAnalytics() -> impl IntoView {
    let analytics = create_resource(|| (), |_| async move { get_analytics().await.unwrap_or_default() });

    view! {
        <div class="animate-in fade-in">
            <h1 class="admin-page-title">"Analytics"</h1>
            <Transition fallback=move || view! {
                <div>
                    <div class="skeleton-loader skeleton-title"></div>
                    <div class="skeleton-loader skeleton-text"></div>
                    <div class="skeleton-loader skeleton-text short"></div>
                </div>
            }>
                {move || {
                    analytics.get().map(|views| {
                        view! {
                            <div class="table-responsive">
                                <table class="admin-table">
                                    <thead>
                                        <tr class="table-header-row">
                                            <th class="table-th">"Path / Slug"</th>
                                            <th class="table-th text-right">"Views"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {
                                            let max_views = views
                                                .iter()
                                                .filter(|v| v.slug != "total_views")
                                                .map(|v| v.view_count)
                                                .max()
                                                .unwrap_or(1)
                                                .max(1);
                                            views.into_iter().map(move |v| {
                                                let pct = if v.slug == "total_views" {
                                                    100.0
                                                } else {
                                                    (v.view_count as f64 / max_views as f64 * 100.0).clamp(2.0, 100.0)
                                                };
                                                view! {
                                                    <tr class="table-row">
                                                        <td class="table-td">
                                                            <div>{v.slug}</div>
                                                            <div style="width: 100%; height: 4px; background: var(--bg-tertiary); border-radius: 2px; margin-top: 4px; overflow: hidden;">
                                                                <div style=format!("width: {:.1}%; height: 100%; background: var(--accent);", pct)></div>
                                                            </div>
                                                        </td>
                                                        <td class="table-td text-right font-mono">{v.view_count}</td>
                                                    </tr>
                                                }
                                            }).collect_view()
                                        }
                                    </tbody>
                                </table>
                            </div>
                        }
                    })
                }}
            </Transition>
        </div>
    }
}

#[component]
pub fn AdminSettings() -> impl IntoView {
    let rebuild_action = create_action(|_: &()| async move { rebuild_search_index().await });
    let clear_cache_action = create_action(|_: &()| async move { api::clear_cache().await });
    let export_csv_action = create_action(|_: &()| async move { api::export_subscribers_csv().await });
    let export_ron_action = create_action(|_: &()| async move { api::export_content_ron().await });
    let export_json_action = create_action(|_: &()| async move { api::export_content_json().await });

    let (site_ron, set_site_ron) = create_signal(String::new());
    let (about_md, set_about_md) = create_signal(String::new());
    let site_ron_res = create_resource(|| (), |_| async move { api::get_site_config_ron().await.unwrap_or_default() });
    let about_md_res = create_resource(|| (), |_| async move { api::get_about_markdown().await.unwrap_or_default() });
    create_effect(move |_| {
        if let Some(raw) = site_ron_res.get() {
            if site_ron.get_untracked().is_empty() && !raw.is_empty() {
                set_site_ron.set(raw);
            }
        }
    });
    create_effect(move |_| {
        if let Some(raw) = about_md_res.get() {
            if about_md.get_untracked().is_empty() && !raw.is_empty() {
                set_about_md.set(raw);
            }
        }
    });
    let save_ron_action = create_action(move |val: &String| {
        let v = val.clone();
        async move { api::update_site_config_ron(v).await }
    });
    let save_about_action = create_action(move |val: &String| {
        let v = val.clone();
        async move { api::update_about_markdown(v).await }
    });
    let (home_ron, set_home_ron) = create_signal(String::new());
    let (uses_ron, set_uses_ron) = create_signal(String::new());
    let home_ron_res = create_resource(|| (), |_| async move { api::get_home_config_ron().await.unwrap_or_default() });
    let uses_ron_res = create_resource(|| (), |_| async move { api::get_uses_config_ron().await.unwrap_or_default() });
    create_effect(move |_| {
        if let Some(raw) = home_ron_res.get() {
            if home_ron.get_untracked().is_empty() && !raw.is_empty() {
                set_home_ron.set(raw);
            }
        }
    });
    create_effect(move |_| {
        if let Some(raw) = uses_ron_res.get() {
            if uses_ron.get_untracked().is_empty() && !raw.is_empty() {
                set_uses_ron.set(raw);
            }
        }
    });
    let save_home_action = create_action(move |val: &String| {
        let v = val.clone();
        async move { api::update_home_config_ron(v).await }
    });
    let save_uses_action = create_action(move |val: &String| {
        let v = val.clone();
        async move { api::update_uses_config_ron(v).await }
    });
    let logout_action = create_action(|_: &()| async move { api::logout().await });
    let pw_action = create_server_action::<api::ChangePassword>();

    create_effect(move |_| {
        if let Some(Ok(true)) = logout_action.value().get() {
            let navigate = leptos_router::use_navigate();
            navigate("/login", Default::default());
        }
    });

    view! {
        <div class="animate-in fade-in">
            <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 1.5rem; flex-wrap: wrap; gap: 1rem;">
                <h1 class="admin-page-title" style="margin-bottom: 0;">"Settings"</h1>
                <button
                    class="btn btn-secondary"
                    on:click=move |_| logout_action.dispatch(())
                    disabled=logout_action.pending()
                >
                    "Sign Out"
                </button>
            </div>

            <div class="admin-card glass-panel" style="margin-bottom: 1.5rem;">
                <h2 class="admin-card-title">"Search Engine & Cache"</h2>
                <p class="text-slate-400 mb-6">"Rebuild the Tantivy search index or flush in-memory feed, sitemap, and GitHub caches."</p>
                <div style="display: flex; gap: 0.75rem; flex-wrap: wrap;">
                    <button
                        on:click=move |_| rebuild_action.dispatch(())
                        disabled=rebuild_action.pending()
                        class="glass-button glow-button auto-width"
                    >
                        {move || if rebuild_action.pending().get() { "Rebuilding..." } else { "Rebuild Index" }}
                    </button>
                    <button
                        on:click=move |_| clear_cache_action.dispatch(())
                        disabled=clear_cache_action.pending()
                        class="btn btn-secondary"
                    >
                        {move || if clear_cache_action.pending().get() { "Clearing..." } else { "Flush Memory Cache" }}
                    </button>
                </div>
                {move || {
                    rebuild_action.value().get().map(|res| match res {
                        Ok(_) => view! { <p class="text-green-400 text-sm mt-4">"Search index rebuilt successfully."</p> }.into_view(),
                        Err(e) => view! { <p class="text-red-400 text-sm mt-4">"Failed to rebuild index: " {e.to_string()}</p> }.into_view(),
                    })
                }}
                {move || {
                    clear_cache_action.value().get().map(|res| match res {
                        Ok(_) => view! { <p class="text-green-400 text-sm mt-4">"In-memory cache cleared."</p> }.into_view(),
                        Err(e) => view! { <p class="text-red-400 text-sm mt-4">"Failed to clear cache: " {e.to_string()}</p> }.into_view(),
                    })
                }}
            </div>

            <div class="admin-card glass-panel" style="margin-bottom: 1.5rem;">
                <h2 class="admin-card-title">"Data Export & Backup Snapshot"</h2>
                <p class="text-slate-400 mb-6">"Export active newsletter subscribers as CSV or generate a full JSON snapshot of database content."</p>
                <div style="display: flex; gap: 0.75rem; flex-wrap: wrap; margin-bottom: 1rem;">
                    <button
                        type="button"
                        on:click=move |_| export_csv_action.dispatch(())
                        disabled=export_csv_action.pending()
                        class="btn btn-secondary"
                    >
                        {move || if export_csv_action.pending().get() { "Exporting CSV..." } else { "Export Subscribers (CSV)" }}
                    </button>
                    <button
                        type="button"
                        on:click=move |_| export_ron_action.dispatch(())
                        disabled=export_ron_action.pending()
                        class="glass-button btn-primary"
                    >
                        {move || if export_ron_action.pending().get() { "Building RON..." } else { "Export Full Snapshot (RON)" }}
                    </button>
                    <button
                        type="button"
                        on:click=move |_| export_json_action.dispatch(())
                        disabled=export_json_action.pending()
                        class="btn btn-secondary"
                    >
                        {move || if export_json_action.pending().get() { "Building JSON..." } else { "Export Full Snapshot (JSON)" }}
                    </button>
                </div>
                {move || export_csv_action.value().get().map(|res| match res {
                    Ok(csv) => view! {
                        <textarea readonly=true class="form-input font-mono" rows="6" style="font-size: 0.8rem;">{csv}</textarea>
                    }.into_view(),
                    Err(e) => view! { <p class="text-red-400 text-sm">{e.to_string()}</p> }.into_view(),
                })}
                {move || export_ron_action.value().get().map(|res| match res {
                    Ok(ron_out) => view! {
                        <textarea readonly=true class="form-input font-mono" rows="10" style="font-size: 0.8rem; margin-top: 0.75rem;">{ron_out}</textarea>
                    }.into_view(),
                    Err(e) => view! { <p class="text-red-400 text-sm">{e.to_string()}</p> }.into_view(),
                })}
                {move || export_json_action.value().get().map(|res| match res {
                    Ok(json) => view! {
                        <textarea readonly=true class="form-input font-mono" rows="10" style="font-size: 0.8rem; margin-top: 0.75rem;">{json}</textarea>
                    }.into_view(),
                    Err(e) => view! { <p class="text-red-400 text-sm">{e.to_string()}</p> }.into_view(),
                })}
            </div>

            <div class="admin-card glass-panel" style="margin-bottom: 1.5rem;">
                <h2 class="admin-card-title">"Site Configuration (content/site_config.ron)"</h2>
                <p class="text-slate-400 mb-6">"Edit your site title, bio, URLs, and handles directly in validated RON format."</p>
                <textarea
                    class="form-input font-mono"
                    rows="12"
                    style="font-size: 0.85rem; margin-bottom: 0.75rem;"
                    prop:value=site_ron
                    on:input=move |ev| set_site_ron.set(event_target_value(&ev))
                ></textarea>
                <button
                    type="button"
                    class="glass-button btn-primary"
                    disabled=save_ron_action.pending()
                    on:click=move |_| save_ron_action.dispatch(site_ron.get())
                >
                    {move || if save_ron_action.pending().get() { "Validating & Saving..." } else { "Save site_config.ron" }}
                </button>
                {move || save_ron_action.value().get().map(|res| match res {
                    Ok(_) => view! { <p class="text-green-400 text-sm mt-4">"site_config.ron validated and saved."</p> }.into_view(),
                    Err(e) => view! { <p class="text-red-400 text-sm mt-4">{e.to_string()}</p> }.into_view(),
                })}
            </div>

            <div class="admin-card glass-panel" style="margin-bottom: 1.5rem;">
                <h2 class="admin-card-title">"About Page Content (content/about.md)"</h2>
                <p class="text-slate-400 mb-6">"Update your About page biography in Markdown."</p>
                <textarea
                    class="form-input font-mono"
                    rows="8"
                    style="font-size: 0.85rem; margin-bottom: 0.75rem;"
                    prop:value=about_md
                    on:input=move |ev| set_about_md.set(event_target_value(&ev))
                ></textarea>
                <button
                    type="button"
                    class="glass-button btn-primary"
                    disabled=save_about_action.pending()
                    on:click=move |_| save_about_action.dispatch(about_md.get())
                >
                    {move || if save_about_action.pending().get() { "Saving..." } else { "Save about.md" }}
                </button>
                {move || save_about_action.value().get().map(|res| match res {
                    Ok(_) => view! { <p class="text-green-400 text-sm mt-4">"about.md saved."</p> }.into_view(),
                    Err(e) => view! { <p class="text-red-400 text-sm mt-4">{e.to_string()}</p> }.into_view(),
                })}
            </div>

            <div class="admin-card glass-panel" style="margin-bottom: 1.5rem;">
                <h2 class="admin-card-title">"Homepage Layout (content/home.ron)"</h2>
                <p class="text-slate-400 mb-6">"Edit hero pills, architecture pillars, and terminal skills in validated RON."</p>
                <textarea
                    class="form-input font-mono"
                    rows="10"
                    style="font-size: 0.85rem; margin-bottom: 0.75rem;"
                    prop:value=home_ron
                    on:input=move |ev| set_home_ron.set(event_target_value(&ev))
                ></textarea>
                <button
                    type="button"
                    class="glass-button btn-primary"
                    disabled=save_home_action.pending()
                    on:click=move |_| save_home_action.dispatch(home_ron.get())
                >
                    {move || if save_home_action.pending().get() { "Validating & Saving..." } else { "Save home.ron" }}
                </button>
                {move || save_home_action.value().get().map(|res| match res {
                    Ok(_) => view! { <p class="text-green-400 text-sm mt-4">"home.ron validated and saved."</p> }.into_view(),
                    Err(e) => view! { <p class="text-red-400 text-sm mt-4">{e.to_string()}</p> }.into_view(),
                })}
            </div>

            <div class="admin-card glass-panel" style="margin-bottom: 1.5rem;">
                <h2 class="admin-card-title">"Uses / Setup Page (content/uses.ron)"</h2>
                <p class="text-slate-400 mb-6">"Edit hardware, software, and tooling categories in validated RON."</p>
                <textarea
                    class="form-input font-mono"
                    rows="10"
                    style="font-size: 0.85rem; margin-bottom: 0.75rem;"
                    prop:value=uses_ron
                    on:input=move |ev| set_uses_ron.set(event_target_value(&ev))
                ></textarea>
                <button
                    type="button"
                    class="glass-button btn-primary"
                    disabled=save_uses_action.pending()
                    on:click=move |_| save_uses_action.dispatch(uses_ron.get())
                >
                    {move || if save_uses_action.pending().get() { "Validating & Saving..." } else { "Save uses.ron" }}
                </button>
                {move || save_uses_action.value().get().map(|res| match res {
                    Ok(_) => view! { <p class="text-green-400 text-sm mt-4">"uses.ron validated and saved."</p> }.into_view(),
                    Err(e) => view! { <p class="text-red-400 text-sm mt-4">{e.to_string()}</p> }.into_view(),
                })}
            </div>

            <div class="admin-card glass-panel">
                <h2 class="admin-card-title">"Change Admin Password"</h2>
                <ActionForm action=pw_action class="auth-form">
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Current Password"</label>
                        <input type="password" name="current_password" class="form-input" required=true/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"New Password (min 8 chars)"</label>
                        <input type="password" name="new_password" class="form-input" minlength="8" required=true/>
                    </div>
                    <button type="submit" class="glass-button btn-primary" disabled=pw_action.pending()>
                        {move || if pw_action.pending().get() { "Updating..." } else { "Update Password" }}
                    </button>
                </ActionForm>
                {move || {
                    pw_action.value().get().map(|res| match res {
                        Ok(_) => view! { <p class="text-green-400 text-sm mt-4">"Password updated successfully."</p> }.into_view(),
                        Err(e) => view! { <p class="text-red-400 text-sm mt-4">{e.to_string()}</p> }.into_view(),
                    })
                }}
            </div>
        </div>
    }
}
