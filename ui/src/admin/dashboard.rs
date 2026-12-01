use api::*;
use leptos::*;
use leptos_router::*;

#[component]
pub fn LoginPage() -> impl IntoView {
    let login_action = create_server_action::<Login>();
    let navigate = use_navigate();
    let navigate_passkey = navigate.clone();

    let (email_hint, set_email_hint) = create_signal(String::new());
    let (passkey_busy, set_passkey_busy) = create_signal(false);
    let (passkey_error, set_passkey_error) = create_signal(Option::<String>::None);

    create_effect(move |_| {
        if let Some(Ok(true)) = login_action.value().get() {
            navigate("/admin", Default::default());
        }
    });

    let on_passkey_login = move |_| {
        set_passkey_busy.set(true);
        set_passkey_error.set(None);
        let nav = navigate_passkey.clone();
        let email_val = email_hint.get_untracked();
        let email_opt = if email_val.trim().is_empty() {
            None
        } else {
            Some(email_val)
        };
        spawn_local(async move {
            match api::begin_passkey_login(email_opt).await {
                Ok(challenge) => {
                    match crate::webauthn::get_passkey_credential(&challenge.options_json).await {
                        Ok(cred_json) => {
                            match api::finish_passkey_login(challenge.challenge_id, cred_json).await {
                                Ok(true) => {
                                    nav("/admin", Default::default());
                                }
                                Ok(false) => {
                                    set_passkey_error.set(Some("Passkey verification failed.".to_string()));
                                }
                                Err(e) => set_passkey_error.set(Some(e.to_string())),
                            }
                        }
                        Err(e) => set_passkey_error.set(Some(e)),
                    }
                }
                Err(e) => set_passkey_error.set(Some(e.to_string())),
            }
            set_passkey_busy.set(false);
        });
    };

    view! {
        <div class="auth-layout animate-slide-up">
            <div class="auth-panel glass-panel">
                <h1 class="auth-title">"Admin Login"</h1>
                <ActionForm action=login_action class="auth-form">
                    <div class="form-group">
                        <label class="form-label" for="login-email">"Email"</label>
                        <input
                            id="login-email"
                            type="email"
                            name="email"
                            class="form-input"
                            autocomplete="username webauthn"
                            required=true
                            on:input=move |ev| set_email_hint.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="form-group">
                        <label class="form-label" for="login-password">"Password"</label>
                        <input id="login-password" type="password" name="password" class="form-input" autocomplete="current-password" required=true/>
                    </div>
                    <button type="submit" class="glass-button btn-primary btn-block" disabled=login_action.pending()>
                        {move || if login_action.pending().get() { "Signing in..." } else { "Login" }}
                    </button>
                </ActionForm>

                <div style="margin: 1.25rem 0; display: flex; align-items: center; gap: 0.75rem; color: var(--text-tertiary); font-size: 0.8rem;">
                    <span style="flex: 1; height: 1px; background: var(--border);"></span>
                    <span>"OR"</span>
                    <span style="flex: 1; height: 1px; background: var(--border);"></span>
                </div>

                <button
                    type="button"
                    class="btn btn-secondary btn-block"
                    disabled=move || passkey_busy.get()
                    on:click=on_passkey_login
                >
                    {move || if passkey_busy.get() { "Waiting for authenticator..." } else { "Sign in with Passkey" }}
                </button>
                {move || passkey_error.get().map(|err| view! {
                    <p class="form-error mt-4">{err}</p>
                })}

                {move || {
                    login_action.value().get().map(|res| match res {
                        Ok(true) => view! {
                            <p class="form-success">"Login successful! Redirecting..."</p>
                        }.into_view(),
                        Ok(false) => view! {
                            <p class="form-error">"Invalid credentials."</p>
                        }.into_view(),
                        Err(err) => view! {
                            <p class="form-error">{format!("Login failed: {}", err)}</p>
                        }.into_view(),
                    })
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
                        <li><A href="/admin" exact=true class="admin-nav-link" active_class="active">"Overview"</A></li>
                        <li><A href="/admin/analytics" class="admin-nav-link" active_class="active">"Analytics"</A></li>
                        <li><A href="/admin/messages" class="admin-nav-link" active_class="active">"Messages"</A></li>
                        <li><A href="/admin/portfolio" class="admin-nav-link" active_class="active">"Portfolio"</A></li>
                        <li><A href="/admin/projects" class="admin-nav-link" active_class="active">"Projects"</A></li>
                        <li><A href="/admin/articles" class="admin-nav-link" active_class="active">"Articles"</A></li>
                        <li><A href="/admin/books" class="admin-nav-link" active_class="active">"Books"</A></li>
                        <li><A href="/admin/media" class="admin-nav-link" active_class="active">"Media"</A></li>
                        <li><A href="/admin/theme" class="admin-nav-link" active_class="active">"Theme & Colors"</A></li>
                        <li><A href="/admin/users" class="admin-nav-link" active_class="active">"Users"</A></li>
                        <li><A href="/admin/settings" class="admin-nav-link" active_class="active">"Settings"</A></li>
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
    let (resume_ron, set_resume_ron) = create_signal(String::new());
    let resume_ron_res = create_resource(|| (), |_| async move { api::get_resume_config_ron().await.unwrap_or_default() });
    create_effect(move |_| {
        if let Some(raw) = resume_ron_res.get() {
            if resume_ron.get_untracked().is_empty() && !raw.is_empty() {
                set_resume_ron.set(raw);
            }
        }
    });
    let save_resume_action = create_action(move |val: &String| {
        let v = val.clone();
        async move { api::update_resume_config_ron(v).await }
    });
    let logout_action = create_action(|_: &()| async move { api::logout().await });
    let pw_action = create_server_action::<api::ChangePassword>();
    let (passkeys_ver, set_passkeys_ver) = create_signal(0u32);
    let (passkey_label, set_passkey_label) = create_signal(String::new());
    let (passkey_reg_busy, set_passkey_reg_busy) = create_signal(false);
    let (passkey_msg, set_passkey_msg) = create_signal(Option::<Result<String, String>>::None);

    let passkeys_res = create_resource(move || passkeys_ver.get(), |_| async move {
        api::list_my_passkeys().await.unwrap_or_default()
    });

    let on_register_passkey = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let label = passkey_label.get_untracked();
        let clean_label = if label.trim().is_empty() {
            "Admin Passkey".to_string()
        } else {
            label.trim().to_string()
        };
        set_passkey_reg_busy.set(true);
        set_passkey_msg.set(None);
        spawn_local(async move {
            match api::begin_passkey_registration(clean_label.clone()).await {
                Ok(challenge) => {
                    match crate::webauthn::create_passkey_credential(&challenge.options_json).await {
                        Ok(cred_json) => {
                            match api::finish_passkey_registration(
                                challenge.challenge_id,
                                clean_label,
                                cred_json,
                            )
                            .await
                            {
                                Ok(summary) => {
                                    set_passkey_msg.set(Some(Ok(format!(
                                        "Registered passkey \"{}\".",
                                        summary.label
                                    ))));
                                    set_passkey_label.set(String::new());
                                    set_passkeys_ver.update(|v| *v += 1);
                                }
                                Err(e) => set_passkey_msg.set(Some(Err(e.to_string()))),
                            }
                        }
                        Err(e) => set_passkey_msg.set(Some(Err(e))),
                    }
                }
                Err(e) => set_passkey_msg.set(Some(Err(e.to_string()))),
            }
            set_passkey_reg_busy.set(false);
        });
    };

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

            <div class="admin-card glass-panel" style="margin-bottom: 1.5rem;">
                <h2 class="admin-card-title">"Resume Configuration (content/resume.ron)"</h2>
                <p class="text-muted mb-6">"Edit your structured resume summary, skills, and experience entries in validated RON."</p>
                <textarea
                    class="form-input font-mono"
                    rows="10"
                    style="font-size: 0.85rem; margin-bottom: 0.75rem;"
                    prop:value=resume_ron
                    on:input=move |ev| set_resume_ron.set(event_target_value(&ev))
                ></textarea>
                <button
                    type="button"
                    class="glass-button btn-primary"
                    disabled=save_resume_action.pending()
                    on:click=move |_| save_resume_action.dispatch(resume_ron.get())
                >
                    {move || if save_resume_action.pending().get() { "Validating & Saving..." } else { "Save resume.ron" }}
                </button>
                {move || save_resume_action.value().get().map(|res| match res {
                    Ok(_) => view! { <p class="form-success mt-4">"resume.ron validated and saved."</p> }.into_view(),
                    Err(e) => view! { <p class="form-error mt-4">{e.to_string()}</p> }.into_view(),
                })}
            </div>

            <div class="admin-card glass-panel" style="margin-bottom: 1.5rem;">
                <h2 class="admin-card-title">"Passkeys & WebAuthn Security"</h2>
                <p class="text-muted mb-6">"Register hardware security keys, Touch ID, Face ID, or Windows Hello for passwordless admin sign-in."</p>
                <form
                    on:submit=on_register_passkey
                    style="display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: center; margin-bottom: 1.25rem;"
                >
                    <input
                        type="text"
                        class="form-input"
                        style="flex: 1; min-width: 220px;"
                        placeholder="Device label (e.g. MacBook Touch ID, YubiKey 5C)"
                        prop:value=passkey_label
                        on:input=move |ev| set_passkey_label.set(event_target_value(&ev))
                    />
                    <button
                        type="submit"
                        class="glass-button btn-primary"
                        disabled=move || passkey_reg_busy.get()
                    >
                        {move || if passkey_reg_busy.get() { "Waiting for device..." } else { "Register Passkey" }}
                    </button>
                </form>
                {move || passkey_msg.get().map(|res| match res {
                    Ok(msg) => view! { <p class="form-success" style="margin-bottom: 1rem;">{msg}</p> }.into_view(),
                    Err(err) => view! { <p class="form-error" style="margin-bottom: 1rem;">{err}</p> }.into_view(),
                })}

                <div class="table-responsive">
                    <table class="admin-table">
                        <thead>
                            <tr class="table-header-row">
                                <th class="table-th">"Device Label"</th>
                                <th class="table-th">"Registered"</th>
                                <th class="table-th">"Last Used"</th>
                                <th class="table-th">"Actions"</th>
                            </tr>
                        </thead>
                        <tbody>
                            <Suspense fallback=move || view! { <tr><td colspan="4" class="table-td">"Loading passkeys..."</td></tr> }>
                                {move || passkeys_res.get().map(|items| {
                                    if items.is_empty() {
                                        view! { <tr><td colspan="4" class="table-td text-muted">"No passkeys registered yet."</td></tr> }.into_view()
                                    } else {
                                        items.into_iter().map(|pk| {
                                            let pk_id = pk.id.to_string();
                                            let last_used = pk
                                                .last_used_at
                                                .map(|dt| dt.format("%Y-%m-%d %H:%M UTC").to_string())
                                                .unwrap_or_else(|| "Never".to_string());
                                            view! {
                                                <tr class="table-row">
                                                    <td class="table-td">{pk.label}</td>
                                                    <td class="table-td font-mono">{pk.created_at.format("%Y-%m-%d").to_string()}</td>
                                                    <td class="table-td font-mono">{last_used}</td>
                                                    <td class="table-td">
                                                        <button
                                                            type="button"
                                                            class="text-link"
                                                            style="color: var(--color-danger, #f87171);"
                                                            on:click=move |_| {
                                                                let id = pk_id.clone();
                                                                spawn_local(async move {
                                                                    if api::delete_my_passkey(id).await.is_ok() {
                                                                        set_passkeys_ver.update(|v| *v += 1);
                                                                    }
                                                                });
                                                            }
                                                        >"Delete"</button>
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view()
                                    }
                                })}
                            </Suspense>
                        </tbody>
                    </table>
                </div>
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


#[component]
pub fn AdminThemeStudio() -> impl IntoView {
    let (config, set_config) = create_signal(domain::models::ThemeConfig::default());
    let (raw_ron, set_raw_ron) = create_signal(String::new());
    let (editing_mode, set_editing_mode) = create_signal("dark".to_string());
    let (loaded, set_loaded) = create_signal(false);
    let (new_preset_id, set_new_preset_id) = create_signal(String::new());
    let (new_preset_label, set_new_preset_label) = create_signal(String::new());
    let (new_preset_desc, set_new_preset_desc) = create_signal(String::new());

    let theme_ctx = use_context::<Resource<(), domain::models::ThemeConfig>>();

    let cfg_res = create_resource(|| (), |_| async move {
        api::get_theme_config().await.unwrap_or_default()
    });
    let ron_res = create_resource(|| (), |_| async move {
        api::get_theme_config_ron().await.unwrap_or_default()
    });

    create_effect(move |_| {
        if let Some(c) = cfg_res.get() {
            if !loaded.get_untracked() {
                set_config.set(c);
                set_loaded.set(true);
            }
        }
    });
    create_effect(move |_| {
        if let Some(r) = ron_res.get() {
            if raw_ron.get_untracked().is_empty() && !r.is_empty() {
                set_raw_ron.set(r);
            }
        }
    });

    let save_visual_action = create_action(move |cfg: &domain::models::ThemeConfig| {
        let c = cfg.clone();
        async move { api::update_theme_structured(c).await }
    });

    let save_ron_action = create_action(move |val: &String| {
        let v = val.clone();
        async move { api::update_theme_config_ron(v).await }
    });

    let reset_action = create_action(|_: &()| async move { api::reset_theme_config().await });

    create_effect(move |_| {
        if let Some(Ok(pretty)) = save_visual_action.value().get() {
            set_raw_ron.set(pretty);
            if let Some(ctx) = theme_ctx {
                ctx.refetch();
            }
        }
    });

    create_effect(move |_| {
        if let Some(Ok(())) = save_ron_action.value().get() {
            cfg_res.refetch();
            set_loaded.set(false);
            if let Some(ctx) = theme_ctx {
                ctx.refetch();
            }
        }
    });

    create_effect(move |_| {
        if let Some(Ok(defaults)) = reset_action.value().get() {
            set_config.set(defaults);
            ron_res.refetch();
            set_raw_ron.set(String::new());
            if let Some(ctx) = theme_ctx {
                ctx.refetch();
            }
        }
    });

    let update_token = move |field: &'static str, value: String| {
        let mode = editing_mode.get_untracked();
        set_config.update(|cfg| {
            let active_id = cfg.active_preset.clone();
            if let Some(preset) = cfg.presets.iter_mut().find(|p| p.id == active_id) {
                let pal = if mode == "dark" { &mut preset.dark } else { &mut preset.light };
                match field {
                    "bg_primary" => pal.bg_primary = value,
                    "bg_secondary" => pal.bg_secondary = value,
                    "bg_tertiary" => pal.bg_tertiary = value,
                    "bg_card" => pal.bg_card = value,
                    "text_primary" => pal.text_primary = value,
                    "text_secondary" => pal.text_secondary = value,
                    "text_tertiary" => pal.text_tertiary = value,
                    "accent" => pal.accent = value,
                    "accent_hover" => pal.accent_hover = value,
                    "accent_light" => pal.accent_light = value,
                    "accent_glow" => pal.accent_glow = value,
                    "border" => pal.border = value,
                    "success" => pal.success = value,
                    "warning" => pal.warning = value,
                    "danger" => pal.danger = value,
                    "info" => pal.info = value,
                    _ => {}
                }
            }
        });
    };

    let current_palette = move || {
        let cfg = config.get();
        let mode = editing_mode.get();
        cfg.active_preset_ref()
            .map(|p| if mode == "dark" { p.dark.clone() } else { p.light.clone() })
            .unwrap_or_else(|| domain::models::ThemeConfig::default().presets[0].dark.clone())
    };

    let color_fields: Vec<(&'static str, &'static str, bool)> = vec![
        ("bg_primary", "--bg-primary", true),
        ("bg_secondary", "--bg-secondary", true),
        ("bg_tertiary", "--bg-tertiary", true),
        ("bg_card", "--bg-card", true),
        ("text_primary", "--text-primary", true),
        ("text_secondary", "--text-secondary", true),
        ("text_tertiary", "--text-tertiary", true),
        ("accent", "--accent", true),
        ("accent_hover", "--accent-hover", true),
        ("border", "--border", true),
        ("success", "--color-success", true),
        ("warning", "--color-warning", true),
        ("danger", "--color-danger", true),
        ("info", "--color-info", true),
        ("accent_light", "--accent-light", false),
        ("accent_glow", "--accent-glow", false),
    ];

    view! {
        <div class="animate-in fade-in">
            <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 1.5rem; flex-wrap: wrap; gap: 1rem;">
                <div>
                    <h1 class="admin-page-title" style="margin-bottom: 0.25rem;">"Theme & Color Studio (RON)"</h1>
                    <p class="text-muted text-sm">"Customize color palettes, presets, and typography stored in content/theme.ron."</p>
                </div>
                <div style="display: flex; gap: 0.75rem; flex-wrap: wrap;">
                    <button
                        type="button"
                        class="glass-button btn-primary"
                        disabled=save_visual_action.pending()
                        on:click=move |_| save_visual_action.dispatch(config.get())
                    >
                        {move || if save_visual_action.pending().get() { "Saving theme.ron..." } else { "Save Visual Theme" }}
                    </button>
                    <button
                        type="button"
                        class="btn btn-secondary"
                        disabled=reset_action.pending()
                        on:click=move |_| reset_action.dispatch(())
                    >
                        "Reset Defaults"
                    </button>
                </div>
            </div>

            {move || save_visual_action.value().get().map(|res| match res {
                Ok(_) => view! { <p class="form-success" style="margin-bottom: 1rem;">"Saved content/theme.ron and refreshed live styles."</p> }.into_view(),
                Err(e) => view! { <p class="form-error" style="margin-bottom: 1rem;">{e.to_string()}</p> }.into_view(),
            })}

            <div class="admin-card glass-panel" style="margin-bottom: 1.5rem;">
                <h2 class="admin-card-title">"Active Color Preset"</h2>
                <div class="theme-preset-grid">
                    {move || {
                        let cfg = config.get();
                        let active = cfg.active_preset.clone();
                        cfg.presets.into_iter().map(|preset| {
                            let pid = preset.id.clone();
                            let is_active = pid == active;
                            let sw_bg = preset.dark.bg_primary.clone();
                            let sw_card = preset.dark.bg_card.clone();
                            let sw_accent = preset.dark.accent.clone();
                            let sw_light_accent = preset.light.accent.clone();
                            view! {
                                <button
                                    type="button"
                                    class=if is_active { "theme-preset-card active" } else { "theme-preset-card" }
                                    on:click=move |_| {
                                        let chosen = pid.clone();
                                        set_config.update(|c| c.active_preset = chosen);
                                    }
                                >
                                    <div class="theme-preset-header">
                                        <span class="theme-preset-name">{preset.label}</span>
                                        <span class="preset-swatches">
                                            <span class="preset-swatch" style=format!("background: {};", sw_bg)></span>
                                            <span class="preset-swatch" style=format!("background: {};", sw_card)></span>
                                            <span class="preset-swatch" style=format!("background: {};", sw_accent)></span>
                                            <span class="preset-swatch" style=format!("background: {};", sw_light_accent)></span>
                                        </span>
                                    </div>
                                    <span class="theme-preset-desc">{preset.description}</span>
                                </button>
                            }
                        }).collect_view()
                    }}
                </div>

                <div style="display: flex; align-items: center; gap: 1rem; flex-wrap: wrap; margin-bottom: 1.25rem;">
                    <label class="form-label" style="margin: 0;">"Default Visitor Mode:"</label>
                    <button
                        type="button"
                        class=move || if config.get().default_mode == "dark" { "btn btn-primary" } else { "btn btn-secondary" }
                        on:click=move |_| set_config.update(|c| c.default_mode = "dark".to_string())
                    >"Dark"</button>
                    <button
                        type="button"
                        class=move || if config.get().default_mode == "light" { "btn btn-primary" } else { "btn btn-secondary" }
                        on:click=move |_| set_config.update(|c| c.default_mode = "light".to_string())
                    >"Light"</button>
                    <button
                        type="button"
                        class="btn btn-secondary"
                        style="margin-left: auto; color: var(--color-danger, #f87171);"
                        disabled=move || config.get().presets.len() <= 1
                        on:click=move |_| {
                            set_config.update(|c| {
                                if c.presets.len() > 1 {
                                    let target = c.active_preset.clone();
                                    c.presets.retain(|p| p.id != target);
                                    if let Some(first) = c.presets.first() {
                                        c.active_preset = first.id.clone();
                                    }
                                }
                            });
                        }
                    >"Delete Active Preset"</button>
                </div>

                <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(170px, 1fr)); gap: 0.75rem; padding-top: 1rem; border-top: 1px solid var(--border);">
                    <input
                        type="text"
                        class="form-input font-mono"
                        placeholder="New preset ID (e.g. midnight)"
                        prop:value=new_preset_id
                        on:input=move |ev| set_new_preset_id.set(event_target_value(&ev))
                    />
                    <input
                        type="text"
                        class="form-input"
                        placeholder="Preset label (e.g. Midnight Blue)"
                        prop:value=new_preset_label
                        on:input=move |ev| set_new_preset_label.set(event_target_value(&ev))
                    />
                    <input
                        type="text"
                        class="form-input"
                        placeholder="Short description"
                        prop:value=new_preset_desc
                        on:input=move |ev| set_new_preset_desc.set(event_target_value(&ev))
                    />
                    <button
                        type="button"
                        class="btn btn-secondary"
                        on:click=move |_| {
                            let id = new_preset_id.get_untracked().trim().to_lowercase();
                            let label = new_preset_label.get_untracked().trim().to_string();
                            let desc = new_preset_desc.get_untracked().trim().to_string();
                            if !id.is_empty() && !label.is_empty() {
                                set_config.update(|c| {
                                    if !c.presets.iter().any(|p| p.id == id) {
                                        let base = c.active_preset_ref().cloned()
                                            .unwrap_or_else(|| domain::models::ThemeConfig::default().presets[0].clone());
                                        c.presets.push(domain::models::ThemePreset {
                                            id: id.clone(),
                                            label,
                                            description: if desc.is_empty() { "Custom RON color preset.".to_string() } else { desc },
                                            light: base.light,
                                            dark: base.dark,
                                        });
                                        c.active_preset = id;
                                    }
                                });
                                set_new_preset_id.set(String::new());
                                set_new_preset_label.set(String::new());
                                set_new_preset_desc.set(String::new());
                            }
                        }
                    >"+ Add Preset"</button>
                </div>
            </div>

            <div class="admin-card glass-panel" style="margin-bottom: 1.5rem;">
                <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 1.25rem; flex-wrap: wrap; gap: 0.75rem;">
                    <h2 class="admin-card-title" style="margin-bottom: 0;">"Palette Token Editor"</h2>
                    <div style="display: flex; gap: 0.5rem;">
                        <button
                            type="button"
                            class=move || if editing_mode.get() == "dark" { "btn btn-primary" } else { "btn btn-secondary" }
                            on:click=move |_| set_editing_mode.set("dark".to_string())
                        >"Dark Palette"</button>
                        <button
                            type="button"
                            class=move || if editing_mode.get() == "light" { "btn btn-primary" } else { "btn btn-secondary" }
                            on:click=move |_| set_editing_mode.set("light".to_string())
                        >"Light Palette"</button>
                    </div>
                </div>

                <div class="color-token-grid">
                    {color_fields.into_iter().map(|(field, css_var, is_hex)| {
                        let get_val = move || {
                            let pal = current_palette();
                            match field {
                                "bg_primary" => pal.bg_primary,
                                "bg_secondary" => pal.bg_secondary,
                                "bg_tertiary" => pal.bg_tertiary,
                                "bg_card" => pal.bg_card,
                                "text_primary" => pal.text_primary,
                                "text_secondary" => pal.text_secondary,
                                "text_tertiary" => pal.text_tertiary,
                                "accent" => pal.accent,
                                "accent_hover" => pal.accent_hover,
                                "accent_light" => pal.accent_light,
                                "accent_glow" => pal.accent_glow,
                                "border" => pal.border,
                                "success" => pal.success,
                                "warning" => pal.warning,
                                "danger" => pal.danger,
                                "info" => pal.info,
                                _ => String::new(),
                            }
                        };
                        view! {
                            <div class="color-token-field">
                                <label class="color-token-label">{css_var}</label>
                                <div class="color-token-inputs">
                                    {is_hex.then(|| view! {
                                        <input
                                            type="color"
                                            class="color-picker-swatch"
                                            prop:value=move || {
                                                let v = get_val();
                                                if v.starts_with('#') && v.len() == 7 { v } else { "#6366f1".to_string() }
                                            }
                                            on:input=move |ev| update_token(field, event_target_value(&ev))
                                        />
                                    })}
                                    <input
                                        type="text"
                                        class="form-input font-mono"
                                        style="padding: 0.45rem 0.65rem; font-size: 0.82rem;"
                                        prop:value=get_val
                                        on:input=move |ev| update_token(field, event_target_value(&ev))
                                    />
                                </div>
                            </div>
                        }
                    }).collect_view()}
                </div>
            </div>

            <div class="admin-card glass-panel" style="margin-bottom: 1.5rem;">
                <h2 class="admin-card-title">"Typography & Layout Tokens"</h2>
                <div class="color-token-grid">
                    <div class="color-token-field">
                        <label class="color-token-label">"--font-sans"</label>
                        <input
                            type="text"
                            class="form-input font-mono"
                            style="padding: 0.45rem 0.65rem; font-size: 0.82rem;"
                            prop:value=move || config.get().typography.font_sans
                            on:input=move |ev| set_config.update(|c| c.typography.font_sans = event_target_value(&ev))
                        />
                    </div>
                    <div class="color-token-field">
                        <label class="color-token-label">"--font-mono"</label>
                        <input
                            type="text"
                            class="form-input font-mono"
                            style="padding: 0.45rem 0.65rem; font-size: 0.82rem;"
                            prop:value=move || config.get().typography.font_mono
                            on:input=move |ev| set_config.update(|c| c.typography.font_mono = event_target_value(&ev))
                        />
                    </div>
                    <div class="color-token-field">
                        <label class="color-token-label">"--nav-height"</label>
                        <input
                            type="text"
                            class="form-input font-mono"
                            style="padding: 0.45rem 0.65rem; font-size: 0.82rem;"
                            prop:value=move || config.get().typography.nav_height
                            on:input=move |ev| set_config.update(|c| c.typography.nav_height = event_target_value(&ev))
                        />
                    </div>
                    <div class="color-token-field">
                        <label class="color-token-label">"--radius-lg"</label>
                        <input
                            type="text"
                            class="form-input font-mono"
                            style="padding: 0.45rem 0.65rem; font-size: 0.82rem;"
                            prop:value=move || config.get().typography.radius_lg
                            on:input=move |ev| set_config.update(|c| c.typography.radius_lg = event_target_value(&ev))
                        />
                    </div>
                </div>
            </div>

            <div class="admin-card glass-panel">
                <h2 class="admin-card-title">"Raw RON Editor (content/theme.ron)"</h2>
                <p class="text-muted mb-6">"Add new presets or fine-tune any theme property directly in validated RON format."</p>
                <textarea
                    class="form-input font-mono"
                    rows="16"
                    style="font-size: 0.82rem; margin-bottom: 0.75rem;"
                    prop:value=raw_ron
                    on:input=move |ev| set_raw_ron.set(event_target_value(&ev))
                ></textarea>
                <button
                    type="button"
                    class="glass-button btn-primary"
                    disabled=save_ron_action.pending()
                    on:click=move |_| save_ron_action.dispatch(raw_ron.get())
                >
                    {move || if save_ron_action.pending().get() { "Validating & Saving..." } else { "Save theme.ron" }}
                </button>
                {move || save_ron_action.value().get().map(|res| match res {
                    Ok(_) => view! { <p class="form-success mt-4">"content/theme.ron validated and saved."</p> }.into_view(),
                    Err(e) => view! { <p class="form-error mt-4">{e.to_string()}</p> }.into_view(),
                })}
            </div>
        </div>
    }
}


#[component]
pub fn AdminUsers() -> impl IntoView {
    let (users_ver, set_users_ver) = create_signal(0u32);
    let (editing_id, set_editing_id) = create_signal(Option::<String>::None);
    let (email_in, set_email_in) = create_signal(String::new());
    let (role_in, set_role_in) = create_signal("admin".to_string());
    let (password_in, set_password_in) = create_signal(String::new());
    let (search_q, set_search_q) = create_signal(String::new());
    let (feedback, set_feedback) = create_signal(Option::<Result<String, String>>::None);

    let users_res = create_resource(move || users_ver.get(), |_| async move {
        api::get_admin_users().await.unwrap_or_default()
    });

    let create_action = create_action(|(email, pw, role): &(String, String, String)| {
        let e = email.clone();
        let p = pw.clone();
        let r = role.clone();
        async move { api::create_admin_user(e, p, r).await }
    });

    let update_action = leptos::create_action(|(id, email, role, pw): &(String, String, String, Option<String>)| {
        let i = id.clone();
        let e = email.clone();
        let r = role.clone();
        let p = pw.clone();
        async move { api::update_admin_user(i, e, r, p).await }
    });

    let delete_action = leptos::create_action(|id: &String| {
        let i = id.clone();
        async move { api::delete_admin_user(i).await }
    });

    let reset_form = move || {
        set_editing_id.set(None);
        set_email_in.set(String::new());
        set_role_in.set("admin".to_string());
        set_password_in.set(String::new());
    };

    create_effect(move |_| {
        if let Some(res) = create_action.value().get() {
            match res {
                Ok(u) => {
                    set_feedback.set(Some(Ok(format!("Created user {}.", u.email))));
                    set_users_ver.update(|v| *v += 1);
                    reset_form();
                }
                Err(e) => set_feedback.set(Some(Err(e.to_string()))),
            }
        }
    });

    create_effect(move |_| {
        if let Some(res) = update_action.value().get() {
            match res {
                Ok(()) => {
                    set_feedback.set(Some(Ok("User updated successfully.".to_string())));
                    set_users_ver.update(|v| *v += 1);
                    reset_form();
                }
                Err(e) => set_feedback.set(Some(Err(e.to_string()))),
            }
        }
    });

    create_effect(move |_| {
        if let Some(res) = delete_action.value().get() {
            match res {
                Ok(()) => {
                    set_feedback.set(Some(Ok("User deleted.".to_string())));
                    set_users_ver.update(|v| *v += 1);
                }
                Err(e) => set_feedback.set(Some(Err(e.to_string()))),
            }
        }
    });

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let email = email_in.get_untracked();
        let role = role_in.get_untracked();
        let pw = password_in.get_untracked();
        if let Some(id) = editing_id.get_untracked() {
            let opt_pw = if pw.trim().is_empty() { None } else { Some(pw) };
            update_action.dispatch((id, email, role, opt_pw));
        } else {
            create_action.dispatch((email, pw, role));
        }
    };

    view! {
        <div class="animate-in fade-in">
            <h1 class="admin-page-title">"Users & Admin Accounts"</h1>

            <div class="admin-card glass-panel" style="margin-bottom: 1.5rem;">
                <h2 class="admin-card-title">
                    {move || if editing_id.get().is_some() { "Update User Account" } else { "Create User Account" }}
                </h2>
                <form on:submit=on_submit class="auth-form">
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Email Address"</label>
                        <input
                            type="email"
                            class="form-input"
                            required=true
                            placeholder="admin@example.com"
                            prop:value=email_in
                            on:input=move |ev| set_email_in.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Role"</label>
                        <select
                            class="form-input"
                            prop:value=role_in
                            on:change=move |ev| set_role_in.set(event_target_value(&ev))
                        >
                            <option value="admin">"Admin (Full Access)"</option>
                            <option value="editor">"Editor"</option>
                            <option value="viewer">"Viewer"</option>
                        </select>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">
                            {move || if editing_id.get().is_some() {
                                "New Password (leave blank to keep current)"
                            } else {
                                "Password (min 8 chars)"
                            }}
                        </label>
                        <input
                            type="password"
                            class="form-input"
                            required=move || editing_id.get().is_none()
                            prop:value=password_in
                            on:input=move |ev| set_password_in.set(event_target_value(&ev))
                        />
                    </div>
                    <div style="display: flex; gap: 0.75rem;">
                        <button type="submit" class="glass-button btn-primary">
                            {move || if editing_id.get().is_some() { "Save Changes" } else { "Create User" }}
                        </button>
                        {move || editing_id.get().is_some().then(|| view! {
                            <button type="button" class="btn btn-secondary" on:click=move |_| reset_form()>"Cancel"</button>
                        })}
                    </div>
                </form>
                {move || feedback.get().map(|res| match res {
                    Ok(msg) => view! { <p class="form-success mt-4">{msg}</p> }.into_view(),
                    Err(err) => view! { <p class="form-error mt-4">{err}</p> }.into_view(),
                })}
            </div>

            <div class="admin-card glass-panel">
                <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 1rem; gap: 0.75rem; flex-wrap: wrap;">
                    <h2 class="admin-card-title" style="margin-bottom: 0;">"Existing Accounts"</h2>
                    <input
                        type="search"
                        class="form-input"
                        style="max-width: 260px;"
                        placeholder="Filter by email or role..."
                        prop:value=search_q
                        on:input=move |ev| set_search_q.set(event_target_value(&ev))
                    />
                </div>
                <div class="table-responsive">
                    <table class="admin-table">
                        <thead>
                            <tr class="table-header-row">
                                <th class="table-th">"Email"</th>
                                <th class="table-th">"Role"</th>
                                <th class="table-th">"Created"</th>
                                <th class="table-th">"Actions"</th>
                            </tr>
                        </thead>
                        <tbody>
                            <Suspense fallback=move || view! { <tr><td colspan="4" class="table-td">"Loading users..."</td></tr> }>
                                {move || users_res.get().map(|users| {
                                    let q = search_q.get().trim().to_lowercase();
                                    let filtered: Vec<_> = users.into_iter().filter(|u| {
                                        q.is_empty() || u.email.to_lowercase().contains(&q) || u.role.to_lowercase().contains(&q)
                                    }).collect();
                                    if filtered.is_empty() {
                                        view! { <tr><td colspan="4" class="table-td text-muted">"No matching users found."</td></tr> }.into_view()
                                    } else {
                                        filtered.into_iter().map(|u| {
                                            let uid = u.id.to_string();
                                            let eid = uid.clone();
                                            let eemail = u.email.clone();
                                            let erole = u.role.clone();
                                            let did = uid.clone();
                                            let badge_cls = if u.role == "admin" { "status-badge success" } else { "status-badge info" };
                                            view! {
                                                <tr class="table-row">
                                                    <td class="table-td font-mono">{u.email}</td>
                                                    <td class="table-td"><span class=badge_cls>{u.role}</span></td>
                                                    <td class="table-td font-mono">{u.created_at.format("%Y-%m-%d").to_string()}</td>
                                                    <td class="table-td" style="display: flex; gap: 0.75rem; align-items: center;">
                                                        <button
                                                            type="button"
                                                            class="text-link"
                                                            on:click=move |_| {
                                                                set_editing_id.set(Some(eid.clone()));
                                                                set_email_in.set(eemail.clone());
                                                                set_role_in.set(erole.clone());
                                                                set_password_in.set(String::new());
                                                            }
                                                        >"Edit"</button>
                                                        <button
                                                            type="button"
                                                            class="text-link"
                                                            style="color: var(--color-danger, #f87171);"
                                                            on:click=move |_| delete_action.dispatch(did.clone())
                                                        >"Delete"</button>
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view()
                                    }
                                })}
                            </Suspense>
                        </tbody>
                    </table>
                </div>
            </div>
        </div>
    }
}
