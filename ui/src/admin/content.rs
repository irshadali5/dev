use leptos::*;
use leptos_router::*;
use crate::utils::render_markdown_preview;

#[component]
pub fn AdminPortfolio() -> impl IntoView {
    let timeline_action = create_server_action::<api::AddTimelineItem>();
    let update_timeline_action = create_server_action::<api::UpdateTimelineItem>();
    let delete_timeline_action = create_server_action::<api::DeleteTimelineItem>();

    let skills_action = create_server_action::<api::AddSkill>();
    let update_skill_action = create_server_action::<api::UpdateSkill>();
    let delete_skill_action = create_server_action::<api::DeleteSkill>();

    // Controlled timeline form signals
    let (tl_edit_id, set_tl_edit_id) = create_signal(Option::<String>::None);
    let (tl_type, set_tl_type) = create_signal("experience".to_string());
    let (tl_title, set_tl_title) = create_signal(String::new());
    let (tl_org, set_tl_org) = create_signal(String::new());
    let (tl_period, set_tl_period) = create_signal(String::new());
    let (tl_desc, set_tl_desc) = create_signal(String::new());
    let (tl_order, set_tl_order) = create_signal(0i32);

    // Controlled skill form signals
    let (sk_edit_id, set_sk_edit_id) = create_signal(Option::<String>::None);
    let (sk_cat, set_sk_cat) = create_signal(String::new());
    let (sk_name, set_sk_name) = create_signal(String::new());
    let (sk_order, set_sk_order) = create_signal(0i32);

    let timeline_res = create_resource(
        move || {
            (
                timeline_action.version().get(),
                update_timeline_action.version().get(),
                delete_timeline_action.version().get(),
            )
        },
        |_| async move { api::get_timeline().await.unwrap_or_default() },
    );

    let skills_res = create_resource(
        move || {
            (
                skills_action.version().get(),
                update_skill_action.version().get(),
                delete_skill_action.version().get(),
            )
        },
        |_| async move { api::get_skills().await.unwrap_or_default() },
    );

    let reset_tl = move || {
        set_tl_edit_id.set(None);
        set_tl_type.set("experience".to_string());
        set_tl_title.set(String::new());
        set_tl_org.set(String::new());
        set_tl_period.set(String::new());
        set_tl_desc.set(String::new());
        set_tl_order.set(0);
    };

    let reset_sk = move || {
        set_sk_edit_id.set(None);
        set_sk_cat.set(String::new());
        set_sk_name.set(String::new());
        set_sk_order.set(0);
    };

    let on_tl_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if let Some(id) = tl_edit_id.get() {
            update_timeline_action.dispatch(api::UpdateTimelineItem {
                id,
                item_type: tl_type.get(),
                title: tl_title.get(),
                organization: tl_org.get(),
                period: tl_period.get(),
                description: tl_desc.get(),
                order_index: tl_order.get(),
            });
        } else {
            timeline_action.dispatch(api::AddTimelineItem {
                item_type: tl_type.get(),
                title: tl_title.get(),
                organization: tl_org.get(),
                period: tl_period.get(),
                description: tl_desc.get(),
                order_index: tl_order.get(),
            });
        }
        reset_tl();
    };

    let on_sk_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if let Some(id) = sk_edit_id.get() {
            update_skill_action.dispatch(api::UpdateSkill {
                id,
                category: sk_cat.get(),
                name: sk_name.get(),
                order_index: sk_order.get(),
            });
        } else {
            skills_action.dispatch(api::AddSkill {
                category: sk_cat.get(),
                name: sk_name.get(),
                order_index: sk_order.get(),
            });
        }
        reset_sk();
    };

    view! {
        <div class="animate-in fade-in">
            <h1 class="admin-page-title">"Portfolio Management"</h1>

            <div class="admin-card glass-panel mb-6" style="margin-bottom: 2rem;">
                <h2 class="admin-card-title">
                    {move || if tl_edit_id.get().is_some() { "Edit Timeline Item" } else { "Add Timeline Item (Experience/Education/Certification)" }}
                </h2>
                <form on:submit=on_tl_submit class="auth-form">
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Type"</label>
                        <select class="form-input" prop:value=tl_type on:change=move |ev| set_tl_type.set(event_target_value(&ev))>
                            <option value="experience">"Experience"</option>
                            <option value="certification">"Certification / Course"</option>
                            <option value="education">"Education"</option>
                        </select>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Title"</label>
                        <input type="text" class="form-input" required=true prop:value=tl_title on:input=move |ev| set_tl_title.set(event_target_value(&ev))/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Organization"</label>
                        <input type="text" class="form-input" required=true prop:value=tl_org on:input=move |ev| set_tl_org.set(event_target_value(&ev))/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Period"</label>
                        <input type="text" class="form-input" required=true prop:value=tl_period on:input=move |ev| set_tl_period.set(event_target_value(&ev))/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Description"</label>
                        <textarea class="form-input" required=true prop:value=tl_desc on:input=move |ev| set_tl_desc.set(event_target_value(&ev))></textarea>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Order Index (lower is first)"</label>
                        <input type="number" class="form-input" prop:value=tl_order on:input=move |ev| {
                            if let Ok(n) = event_target_value(&ev).parse::<i32>() { set_tl_order.set(n); }
                        }/>
                    </div>
                    <div style="display: flex; gap: 0.5rem;">
                        <button type="submit" class="glass-button btn-primary">
                            {move || if tl_edit_id.get().is_some() { "Update Timeline Item" } else { "Add Timeline Item" }}
                        </button>
                        {move || tl_edit_id.get().is_some().then(|| view! {
                            <button type="button" class="btn btn-secondary" on:click=move |_| reset_tl()>"Cancel"</button>
                        })}
                    </div>
                </form>
            </div>

            <div class="admin-card glass-panel mb-6" style="margin-bottom: 2rem;">
                <h2 class="admin-card-title">"Existing Timeline Items"</h2>
                <div class="table-responsive">
                    <table class="admin-table">
                        <tr class="table-header-row">
                            <th class="table-th">"Type"</th>
                            <th class="table-th">"Title"</th>
                            <th class="table-th">"Org"</th>
                            <th class="table-th">"Actions"</th>
                        </tr>
                        <Suspense fallback=move || view! { <tr><td colspan="4">"Loading..."</td></tr> }>
                            {move || timeline_res.get().map(|items| {
                                items.into_iter().map(|item| {
                                    let id = item.id.to_string();
                                    let eid = id.clone();
                                    let etype = item.item_type.clone();
                                    let etitle = item.title.clone();
                                    let eorg = item.organization.clone();
                                    let eper = item.period.clone();
                                    let edesc = item.description.clone();
                                    let eord = item.order_index;
                                    view! {
                                        <tr class="table-row">
                                            <td class="table-td">{item.item_type}</td>
                                            <td class="table-td">{item.title}</td>
                                            <td class="table-td">{item.organization}</td>
                                            <td class="table-td" style="display: flex; gap: 0.75rem; align-items: center;">
                                                <button type="button" class="text-link" on:click=move |_| {
                                                    set_tl_edit_id.set(Some(eid.clone()));
                                                    set_tl_type.set(etype.clone());
                                                    set_tl_title.set(etitle.clone());
                                                    set_tl_org.set(eorg.clone());
                                                    set_tl_period.set(eper.clone());
                                                    set_tl_desc.set(edesc.clone());
                                                    set_tl_order.set(eord);
                                                }>"Edit"</button>
                                                <ActionForm action=delete_timeline_action>
                                                    <input type="hidden" name="id" value=id/>
                                                    <button type="submit" class="text-link" style="color: #ff5555;">"Delete"</button>
                                                </ActionForm>
                                            </td>
                                        </tr>
                                    }
                                }).collect_view()
                            })}
                        </Suspense>
                    </table>
                </div>
            </div>

            <div class="admin-card glass-panel mb-6" style="margin-bottom: 2rem;">
                <h2 class="admin-card-title">
                    {move || if sk_edit_id.get().is_some() { "Edit Skill" } else { "Add Skill" }}
                </h2>
                <form on:submit=on_sk_submit class="auth-form">
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Category"</label>
                        <input type="text" class="form-input" required=true prop:value=sk_cat on:input=move |ev| set_sk_cat.set(event_target_value(&ev))/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Skill Name"</label>
                        <input type="text" class="form-input" required=true prop:value=sk_name on:input=move |ev| set_sk_name.set(event_target_value(&ev))/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Order Index"</label>
                        <input type="number" class="form-input" prop:value=sk_order on:input=move |ev| {
                            if let Ok(n) = event_target_value(&ev).parse::<i32>() { set_sk_order.set(n); }
                        }/>
                    </div>
                    <div style="display: flex; gap: 0.5rem;">
                        <button type="submit" class="glass-button btn-primary">
                            {move || if sk_edit_id.get().is_some() { "Update Skill" } else { "Add Skill" }}
                        </button>
                        {move || sk_edit_id.get().is_some().then(|| view! {
                            <button type="button" class="btn btn-secondary" on:click=move |_| reset_sk()>"Cancel"</button>
                        })}
                    </div>
                </form>
            </div>

            <div class="admin-card glass-panel mb-6" style="margin-bottom: 2rem;">
                <h2 class="admin-card-title">"Existing Skills"</h2>
                <div class="table-responsive">
                    <table class="admin-table">
                        <tr class="table-header-row">
                            <th class="table-th">"Category"</th>
                            <th class="table-th">"Name"</th>
                            <th class="table-th">"Actions"</th>
                        </tr>
                        <Suspense fallback=move || view! { <tr><td colspan="3">"Loading..."</td></tr> }>
                            {move || skills_res.get().map(|items| {
                                items.into_iter().map(|item| {
                                    let id = item.id.to_string();
                                    let eid = id.clone();
                                    let ecat = item.category.clone();
                                    let ename = item.name.clone();
                                    let eord = item.order_index;
                                    view! {
                                        <tr class="table-row">
                                            <td class="table-td">{item.category}</td>
                                            <td class="table-td">{item.name}</td>
                                            <td class="table-td" style="display: flex; gap: 0.75rem; align-items: center;">
                                                <button type="button" class="text-link" on:click=move |_| {
                                                    set_sk_edit_id.set(Some(eid.clone()));
                                                    set_sk_cat.set(ecat.clone());
                                                    set_sk_name.set(ename.clone());
                                                    set_sk_order.set(eord);
                                                }>"Edit"</button>
                                                <ActionForm action=delete_skill_action>
                                                    <input type="hidden" name="id" value=id/>
                                                    <button type="submit" class="text-link" style="color: #ff5555;">"Delete"</button>
                                                </ActionForm>
                                            </td>
                                        </tr>
                                    }
                                }).collect_view()
                            })}
                        </Suspense>
                    </table>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn AdminProjects() -> impl IntoView {
    let add_action = create_server_action::<api::AddProject>();
    let update_action = create_server_action::<api::UpdateProject>();
    let delete_action = create_server_action::<api::DeleteProject>();

    let (editing_id, set_editing_id) = create_signal(Option::<String>::None);
    let (slug_in, set_slug_in) = create_signal(String::new());
    let (title_in, set_title_in) = create_signal(String::new());
    let (desc_in, set_desc_in) = create_signal(String::new());
    let (html_in, set_html_in) = create_signal(String::new());
    let (gh_in, set_gh_in) = create_signal(String::new());
    let (live_in, set_live_in) = create_signal(String::new());

    let projects_res = create_resource(
        move || {
            (
                add_action.version().get(),
                update_action.version().get(),
                delete_action.version().get(),
            )
        },
        |_| async move { api::get_projects().await.unwrap_or_default() },
    );

    let reset_form = move || {
        set_editing_id.set(None);
        set_slug_in.set(String::new());
        set_title_in.set(String::new());
        set_desc_in.set(String::new());
        set_html_in.set(String::new());
        set_gh_in.set(String::new());
        set_live_in.set(String::new());
    };

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let slug = slug_in.get();
        let title = title_in.get();
        let description = desc_in.get();
        let content_html = html_in.get();
        let github_url = {
            let v = gh_in.get();
            if v.trim().is_empty() { None } else { Some(v) }
        };
        let live_url = {
            let v = live_in.get();
            if v.trim().is_empty() { None } else { Some(v) }
        };
        if let Some(id) = editing_id.get() {
            update_action.dispatch(api::UpdateProject {
                id,
                slug,
                title,
                description,
                content_html,
                github_url,
                live_url,
            });
        } else {
            add_action.dispatch(api::AddProject {
                slug,
                title,
                description,
                content_html,
                github_url,
                live_url,
            });
        }
        reset_form();
    };

    view! {
        <div class="animate-in fade-in">
            <h1 class="admin-page-title">"Projects Management"</h1>

            <div class="admin-card glass-panel mb-6" style="margin-bottom: 2rem;">
                <h2 class="admin-card-title">
                    {move || if editing_id.get().is_some() { "Edit Project" } else { "Add Project" }}
                </h2>
                <form on:submit=on_submit class="auth-form">
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Slug"</label>
                        <input type="text" class="form-input" required=true prop:value=slug_in on:input=move |ev| set_slug_in.set(event_target_value(&ev))/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Title"</label>
                        <input type="text" class="form-input" required=true prop:value=title_in on:input=move |ev| set_title_in.set(event_target_value(&ev))/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Description"</label>
                        <textarea class="form-input" required=true prop:value=desc_in on:input=move |ev| set_desc_in.set(event_target_value(&ev))></textarea>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Content HTML"</label>
                        <textarea class="form-input" rows="5" required=true prop:value=html_in on:input=move |ev| set_html_in.set(event_target_value(&ev))></textarea>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"GitHub URL"</label>
                        <input type="text" class="form-input" prop:value=gh_in on:input=move |ev| set_gh_in.set(event_target_value(&ev))/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Live URL"</label>
                        <input type="text" class="form-input" prop:value=live_in on:input=move |ev| set_live_in.set(event_target_value(&ev))/>
                    </div>
                    <div style="display: flex; gap: 0.5rem;">
                        <button type="submit" class="glass-button btn-primary">
                            {move || if editing_id.get().is_some() { "Update Project" } else { "Add Project" }}
                        </button>
                        {move || editing_id.get().is_some().then(|| view! {
                            <button type="button" class="btn btn-secondary" on:click=move |_| reset_form()>"Cancel"</button>
                        })}
                    </div>
                </form>
            </div>

            <div class="admin-card glass-panel mb-6" style="margin-bottom: 2rem;">
                <h2 class="admin-card-title">"Existing Projects"</h2>
                <div class="table-responsive">
                    <table class="admin-table">
                        <tr class="table-header-row">
                            <th class="table-th">"Title"</th>
                            <th class="table-th">"Slug"</th>
                            <th class="table-th">"Actions"</th>
                        </tr>
                        <Suspense fallback=move || view! { <tr><td colspan="3">"Loading..."</td></tr> }>
                            {move || projects_res.get().map(|items| {
                                items.into_iter().map(|item| {
                                    let id = item.id.to_string();
                                    let eid = id.clone();
                                    let eslug = item.slug.clone();
                                    let etitle = item.title.clone();
                                    let edesc = item.description.clone();
                                    let ehtml = item.content_html.clone();
                                    let egh = item.github_url.clone().unwrap_or_default();
                                    let elive = item.live_url.clone().unwrap_or_default();
                                    view! {
                                        <tr class="table-row">
                                            <td class="table-td">{item.title}</td>
                                            <td class="table-td font-mono">{item.slug}</td>
                                            <td class="table-td" style="display: flex; gap: 0.75rem; align-items: center;">
                                                <button
                                                    type="button"
                                                    class="text-link"
                                                    on:click=move |_| {
                                                        set_editing_id.set(Some(eid.clone()));
                                                        set_slug_in.set(eslug.clone());
                                                        set_title_in.set(etitle.clone());
                                                        set_desc_in.set(edesc.clone());
                                                        set_html_in.set(ehtml.clone());
                                                        set_gh_in.set(egh.clone());
                                                        set_live_in.set(elive.clone());
                                                    }
                                                >"Edit"</button>
                                                <ActionForm action=delete_action>
                                                    <input type="hidden" name="id" value=id/>
                                                    <button type="submit" class="text-link" style="color: #ff5555;">"Delete"</button>
                                                </ActionForm>
                                            </td>
                                        </tr>
                                    }
                                }).collect_view()
                            })}
                        </Suspense>
                    </table>
                </div>
            </div>
        </div>
    }
}


#[component]
pub fn AdminArticles() -> impl IntoView {
    let add_action = create_server_action::<api::AddArticle>();
    let update_action = create_server_action::<api::UpdateArticle>();
    let delete_action = create_server_action::<api::DeleteArticle>();
    let (upload_status, set_upload_status) = create_signal(String::new());
    let (media_refresh, set_media_refresh) = create_signal(0u32);
    let _ = (&set_upload_status, &set_media_refresh);

    let (editing_id, set_editing_id) = create_signal(Option::<String>::None);
    let (title_input, set_title_input) = create_signal(String::new());
    let (slug_input, set_slug_input) = create_signal(String::new());
    let (desc_input, set_desc_input) = create_signal(String::new());
    let (tags_input, set_tags_input) = create_signal(String::new());
    let (body_md, set_body_md) = create_signal(String::from("## Introduction\n\nWrite your article in **Markdown**.\n\n```rust\nfn main() {\n    println!(\"Hello, world!\");\n}\n```\n"));
    let (is_published, set_is_published) = create_signal(true);
    let (editor_tab, set_editor_tab) = create_signal("split".to_string());

    let articles_res = create_resource(
        move || (add_action.version().get(), update_action.version().get(), delete_action.version().get()),
        |_| async move { api::get_admin_articles().await.unwrap_or_default() }
    );
    let media_res = create_resource(
        move || media_refresh.get(),
        |_| async move { api::list_media().await.unwrap_or_default() }
    );

    let on_file_change = move |ev: web_sys::Event| {
        #[cfg(not(feature = "ssr"))]
        {
            use wasm_bindgen::closure::Closure;
            use wasm_bindgen::JsCast;
            let Some(target) = ev.target() else { return };
            let Ok(input) = target.dyn_into::<web_sys::HtmlInputElement>() else { return };
            let Some(files) = input.files() else { return };
            let Some(file) = files.get(0) else { return };
            let filename = file.name();
            let Ok(reader) = web_sys::FileReader::new() else { return };
            let reader_clone = reader.clone();
            let onload = Closure::once(move || {
                if let Ok(result) = reader_clone.result() {
                    if let Some(data_url) = result.as_string() {
                        set_upload_status.set("Uploading...".to_string());
                        spawn_local(async move {
                            match api::upload_media(filename, data_url).await {
                                Ok(url) => {
                                    set_upload_status.set(format!("Uploaded! Markdown: ![alt]({})", url));
                                    set_media_refresh.update(|v| *v += 1);
                                }
                                Err(e) => set_upload_status.set(format!("Upload failed: {}", e)),
                            }
                        });
                    }
                }
            });
            reader.set_onload(Some(onload.as_ref().unchecked_ref()));
            onload.forget();
            let _ = reader.read_as_data_url(&file);
        }
        #[cfg(feature = "ssr")]
        {
            let _ = ev;
        }
    };

    view! {
        <div class="animate-in fade-in">
            <h1 class="admin-page-title">"Articles Management"</h1>

            <div class="admin-card glass-panel mb-6" style="margin-bottom: 2rem;">
                <h2 class="admin-card-title">"Media Upload (/media)"</h2>
                <p class="text-muted" style="margin-bottom: 0.75rem;">"Upload PNG, JPG, WebP, GIF, SVG, or PDF (max 5 MB) for use in articles."</p>
                <input type="file" accept=".png,.jpg,.jpeg,.webp,.gif,.svg,.pdf" on:change=on_file_change class="form-input"/>
                {move || {
                    let msg = upload_status.get();
                    if msg.is_empty() {
                        view! { <span></span> }.into_view()
                    } else {
                        view! { <p class="text-muted" style="margin-top: 0.75rem; font-family: var(--font-mono); font-size: 0.85rem;">{msg}</p> }.into_view()
                    }
                }}
                <Suspense fallback=move || view! { <span></span> }>
                    {move || media_res.get().map(|urls| {
                        if urls.is_empty() {
                            view! { <span></span> }.into_view()
                        } else {
                            view! {
                                <div style="margin-top: 1rem; display: flex; flex-direction: column; gap: 0.35rem;">
                                    {urls.into_iter().map(|u| {
                                        let del_target = u.clone();
                                        let md_snippet = format!("![image]({})", u);
                                        view! {
                                            <div style="display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;">
                                                <code style="font-size: 0.85rem;">{md_snippet}</code>
                                                <button
                                                    type="button"
                                                    class="glass-button btn-sm"
                                                    on:click=move |_| {
                                                        let target = del_target.clone();
                                                        spawn_local(async move {
                                                            if api::delete_media(target).await.is_ok() {
                                                                set_media_refresh.update(|v| *v += 1);
                                                            }
                                                        });
                                                    }
                                                >"Delete"</button>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_view()
                        }
                    })}
                </Suspense>
            </div>
            
            <div class="admin-card glass-panel mb-6" style="margin-bottom: 2rem;">
                <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 1rem; flex-wrap: wrap; gap: 0.75rem;">
                    <h2 class="admin-card-title" style="margin-bottom: 0;">"Markdown Studio & Publisher"</h2>
                    <div style="display: flex; gap: 0.4rem;">
                        <button type="button" class=move || format!("tag-chip {}", if editor_tab.get() == "write" { "active" } else { "" }) on:click=move |_| set_editor_tab.set("write".to_string())>"Write"</button>
                        <button type="button" class=move || format!("tag-chip {}", if editor_tab.get() == "split" { "active" } else { "" }) on:click=move |_| set_editor_tab.set("split".to_string())>"Split"</button>
                        <button type="button" class=move || format!("tag-chip {}", if editor_tab.get() == "preview" { "active" } else { "" }) on:click=move |_| set_editor_tab.set("preview".to_string())>"Preview"</button>
                    </div>
                </div>

                <form class="auth-form" on:submit=move |ev| {
                    ev.prevent_default();
                    let slug = slug_input.get();
                    let title = title_input.get();
                    let description = desc_input.get();
                    let body = body_md.get();
                    let published = is_published.get();
                    let raw_tags = tags_input.get();
                    let tags = if raw_tags.trim().is_empty() {
                        None
                    } else {
                        Some(raw_tags)
                    };
                    if let Some(id) = editing_id.get() {
                        update_action.dispatch(api::UpdateArticle { id, slug, title, description, body, published, tags });
                        set_editing_id.set(None);
                    } else {
                        add_action.dispatch(api::AddArticle { slug, title, description, body, published, tags });
                    }
                }>
                    <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 1rem; margin-bottom: 1rem;">
                        <div class="form-group">
                            <label class="form-label">"Title"</label>
                            <input type="text" name="title" class="form-input" required=true
                                prop:value=title_input
                                on:input=move |ev| {
                                    let val = event_target_value(&ev);
                                    if slug_input.get_untracked().is_empty() {
                                        let auto_slug = val.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect::<String>().split('-').filter(|s| !s.is_empty()).collect::<Vec<_>>().join("-");
                                        set_slug_input.set(auto_slug);
                                    }
                                    set_title_input.set(val);
                                }/>
                        </div>
                        <div class="form-group">
                            <label class="form-label">"Slug"</label>
                            <input type="text" name="slug" class="form-input" required=true
                                prop:value=slug_input
                                on:input=move |ev| set_slug_input.set(event_target_value(&ev))/>
                        </div>
                    </div>

                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Description"</label>
                        <input type="text" name="description" class="form-input" required=true
                            prop:value=desc_input
                            on:input=move |ev| set_desc_input.set(event_target_value(&ev))/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Tags (comma-separated, stored as RON)"</label>
                        <input type="text" name="tags" class="form-input" placeholder="rust, systems, distributed" prop:value=tags_input on:input=move |ev| set_tags_input.set(event_target_value(&ev))/>
                    </div>

                    <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.5rem; flex-wrap: wrap; gap: 0.5rem;">
                        <div style="display: flex; gap: 0.35rem; flex-wrap: wrap;">
                            <button type="button" class="btn btn-secondary" style="padding: 0.25rem 0.6rem; font-size: 0.78rem;" on:click=move |_| set_body_md.update(|s| s.push_str("\n## Heading\n"))>"H2"</button>
                            <button type="button" class="btn btn-secondary" style="padding: 0.25rem 0.6rem; font-size: 0.78rem;" on:click=move |_| set_body_md.update(|s| s.push_str("**bold**"))>"Bold"</button>
                            <button type="button" class="btn btn-secondary" style="padding: 0.25rem 0.6rem; font-size: 0.78rem;" on:click=move |_| set_body_md.update(|s| s.push_str("*italic*"))>"Italic"</button>
                            <button type="button" class="btn btn-secondary" style="padding: 0.25rem 0.6rem; font-size: 0.78rem;" on:click=move |_| set_body_md.update(|s| s.push_str("\n```rust\n// code\n```\n"))>"Code"</button>
                            <button type="button" class="btn btn-secondary" style="padding: 0.25rem 0.6rem; font-size: 0.78rem;" on:click=move |_| set_body_md.update(|s| s.push_str("[link](https://)"))>"Link"</button>
                            <button type="button" class="btn btn-secondary" style="padding: 0.25rem 0.6rem; font-size: 0.78rem;" on:click=move |_| set_body_md.update(|s| s.push_str("\n> Quote\n"))>"Quote"</button>
                            <button type="button" class="btn btn-secondary" style="padding: 0.25rem 0.6rem; font-size: 0.78rem;" on:click=move |_| set_body_md.update(|s| s.push_str("~~strike~~"))>"Strike"</button>
                            <button type="button" class="btn btn-secondary" style="padding: 0.25rem 0.6rem; font-size: 0.78rem;" on:click=move |_| set_body_md.update(|s| s.push_str("\n- [ ] Task 1\n- [x] Task 2\n"))>"Task"</button>
                            <button type="button" class="btn btn-secondary" style="padding: 0.25rem 0.6rem; font-size: 0.78rem;" on:click=move |_| set_body_md.update(|s| s.push_str("\n| Column A | Column B |\n| :--- | :--- |\n| Value 1 | Value 2 |\n"))>"Table"</button>
                            <button type="button" class="btn btn-secondary" style="padding: 0.25rem 0.6rem; font-size: 0.78rem;" on:click=move |_| set_body_md.update(|s| s.push_str("\n> [!NOTE]\n> Helpful note here.\n"))>"Alert"</button>
                        </div>
                        <span class="text-muted" style="font-size: 0.8rem; font-family: var(--font-mono);">
                            {move || {
                                let txt = body_md.get();
                                let words = txt.split_whitespace().count();
                                format!("{} words • {} min read", words, words.div_ceil(200).max(1))
                            }}
                        </span>
                    </div>

                    <div style=move || {
                        if editor_tab.get() == "split" {
                            "display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: 1rem; margin-bottom: 1rem;"
                        } else {
                            "display: grid; grid-template-columns: 1fr; gap: 1rem; margin-bottom: 1rem;"
                        }
                    }>
                        <div style=move || if editor_tab.get() == "preview" { "display: none;" } else { "" }>
                            <textarea
                                name="body"
                                class="form-input"
                                required=true
                                rows="16"
                                style="font-family: var(--font-mono); font-size: 0.9rem; line-height: 1.6; min-height: 360px; resize: vertical;"
                                prop:value=body_md
                                on:input=move |ev| set_body_md.set(event_target_value(&ev))
                            ></textarea>
                        </div>
                        <div
                            class="glass-panel prose"
                            style=move || if editor_tab.get() == "write" {
                                "display: none;"
                            } else {
                                "padding: 1.25rem; min-height: 360px; max-height: 520px; overflow-y: auto; border: 1px solid var(--border); border-radius: var(--radius-md);"
                            }
                            inner_html=move || render_markdown_preview(&body_md.get())
                        ></div>
                    </div>

                    <input type="hidden" name="published" value=move || if is_published.get() { "true" } else { "false" }/>
                    <div style="display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 1rem;">
                        <label style="display: inline-flex; align-items: center; gap: 0.5rem; cursor: pointer; font-size: 0.9rem;">
                            <input type="checkbox" checked=is_published on:change=move |ev| set_is_published.set(event_target_checked(&ev))/>
                            <span>"Publish immediately"</span>
                        </label>
                        <div style="display: flex; gap: 0.5rem; align-items: center;">
                            {move || editing_id.get().map(|_| view! {
                                <button type="button" class="btn btn-secondary" on:click=move |_| {
                                    set_editing_id.set(None);
                                    set_title_input.set(String::new());
                                    set_slug_input.set(String::new());
                                    set_desc_input.set(String::new());
                                    set_tags_input.set(String::new());
                                    set_body_md.set(String::new());
                                }>"Cancel Edit"</button>
                            })}
                            <button type="submit" class="glass-button btn-primary" disabled=move || add_action.pending().get() || update_action.pending().get()>
                                {move || if add_action.pending().get() || update_action.pending().get() {
                                    "Saving..."
                                } else if editing_id.get().is_some() {
                                    "Update Article"
                                } else if is_published.get() {
                                    "Publish Article"
                                } else {
                                    "Save Draft"
                                }}
                            </button>
                        </div>
                    </div>
                </form>
            </div>
            
            <div class="admin-card glass-panel mb-6" style="margin-bottom: 2rem;">
                <h2 class="admin-card-title">"Existing Articles & Drafts"</h2>
                <div class="table-responsive">
                    <table class="admin-table">
                        <tr class="table-header-row">
                            <th class="table-th">"Title"</th>
                            <th class="table-th">"Slug"</th>
                            <th class="table-th">"Status"</th>
                            <th class="table-th">"Actions"</th>
                        </tr>
                        <Suspense fallback=move || view! { <tr><td colspan="4">"Loading..."</td></tr> }>
                            {move || articles_res.get().map(|items| {
                                items.into_iter().map(|item| {
                                    let id = item.id.to_string();
                                    let edit_id = id.clone();
                                    let edit_title = item.title.clone();
                                    let edit_slug = item.slug.clone();
                                    let edit_desc = item.description.clone().unwrap_or_default();
                                    let edit_tags = item.tags.join(", ");
                                    let edit_body = item.body.clone();
                                    let edit_pub = item.published;
                                    let toggle_id = id.clone();
                                    view! {
                                        <tr class="table-row">
                                            <td class="table-td">{item.title}</td>
                                            <td class="table-td">{item.slug}</td>
                                            <td class="table-td">
                                                <button
                                                    type="button"
                                                    class=if item.published { "status-badge success" } else { "status-badge warning" }
                                                    style="cursor: pointer; border: none;"
                                                    title="Click to toggle published state"
                                                    on:click=move |_| {
                                                        let tid = toggle_id.clone();
                                                        let next_pub = !edit_pub;
                                                        spawn_local(async move {
                                                            if api::toggle_article_published(tid, next_pub).await.is_ok() {
                                                                articles_res.refetch();
                                                            }
                                                        });
                                                    }
                                                >
                                                    {if item.published { "Published" } else { "Draft" }}
                                                </button>
                                            </td>
                                            <td class="table-td" style="display: flex; gap: 0.75rem; align-items: center;">
                                                <button
                                                    type="button"
                                                    class="text-link"
                                                    on:click=move |_| {
                                                        set_editing_id.set(Some(edit_id.clone()));
                                                        set_title_input.set(edit_title.clone());
                                                        set_slug_input.set(edit_slug.clone());
                                                        set_desc_input.set(edit_desc.clone());
                                                        set_tags_input.set(edit_tags.clone());
                                                        set_body_md.set(edit_body.clone());
                                                        set_is_published.set(edit_pub);
                                                    }
                                                >"Edit"</button>
                                                <ActionForm action=delete_action>
                                                    <input type="hidden" name="id" value=id/>
                                                    <button type="submit" class="text-link" style="color: #ff5555;">"Delete"</button>
                                                </ActionForm>
                                            </td>
                                        </tr>
                                    }
                                }).collect_view()
                            })}
                        </Suspense>
                    </table>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn AdminBooks() -> impl IntoView {
    let add_action = create_server_action::<api::AddBook>();
    let update_action = create_server_action::<api::UpdateBook>();
    let delete_action = create_server_action::<api::DeleteBook>();

    let (editing_id, set_editing_id) = create_signal(Option::<String>::None);
    let (selected_book, set_selected_book) = create_signal(String::new());
    let (chapter_slug_in, set_chapter_slug_in) = create_signal(String::new());
    let (chapter_md_in, set_chapter_md_in) = create_signal(String::new());
    let (chapter_version, set_chapter_version) = create_signal(0u32);

    let manifest_res = create_resource(
        move || (selected_book.get(), chapter_version.get()),
        |(slug, _)| async move {
            if slug.is_empty() {
                None
            } else {
                api::get_book_manifest(slug).await.ok()
            }
        },
    );

    let load_chapter_action = create_action(|(book, ch): &(String, String)| {
        let b = book.clone();
        let c = ch.clone();
        async move { api::get_book_chapter_markdown(b, c).await }
    });
    let save_chapter_action = create_action(|(book, ch, md): &(String, String, String)| {
        let b = book.clone();
        let c = ch.clone();
        let m = md.clone();
        async move { api::save_book_chapter_markdown(b, c, m).await }
    });
    let delete_chapter_action = create_action(|(book, ch): &(String, String)| {
        let b = book.clone();
        let c = ch.clone();
        async move { api::delete_book_chapter(b, c).await }
    });

    create_effect(move |_| {
        if let Some(Ok(md)) = load_chapter_action.value().get() {
            set_chapter_md_in.set(md);
        }
    });
    create_effect(move |_| {
        if let Some(Ok(())) = save_chapter_action.value().get() {
            set_chapter_version.update(|v| *v += 1);
        }
    });
    create_effect(move |_| {
        if let Some(Ok(())) = delete_chapter_action.value().get() {
            set_chapter_slug_in.set(String::new());
            set_chapter_md_in.set(String::new());
            set_chapter_version.update(|v| *v += 1);
        }
    });

    let (slug_in, set_slug_in) = create_signal(String::new());
    let (title_in, set_title_in) = create_signal(String::new());
    let (desc_in, set_desc_in) = create_signal(String::new());

    let books_res = create_resource(
        move || {
            (
                add_action.version().get(),
                update_action.version().get(),
                delete_action.version().get(),
            )
        },
        |_| async move { api::get_books().await.unwrap_or_default() },
    );

    let reset_form = move || {
        set_editing_id.set(None);
        set_slug_in.set(String::new());
        set_title_in.set(String::new());
        set_desc_in.set(String::new());
    };

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let slug = slug_in.get();
        let title = title_in.get();
        let description = {
            let v = desc_in.get();
            if v.trim().is_empty() { None } else { Some(v) }
        };
        if let Some(id) = editing_id.get() {
            update_action.dispatch(api::UpdateBook {
                id,
                slug,
                title,
                description,
            });
        } else {
            add_action.dispatch(api::AddBook {
                slug,
                title,
                description,
            });
        }
        reset_form();
    };

    view! {
        <div class="animate-in fade-in">
            <h1 class="admin-page-title">"Books Management"</h1>

            <div class="admin-card glass-panel mb-6" style="margin-bottom: 2rem;">
                <h2 class="admin-card-title">
                    {move || if editing_id.get().is_some() { "Edit Book" } else { "Add Book" }}
                </h2>
                <form on:submit=on_submit class="auth-form">
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Slug"</label>
                        <input type="text" class="form-input" required=true prop:value=slug_in on:input=move |ev| set_slug_in.set(event_target_value(&ev))/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Title"</label>
                        <input type="text" class="form-input" required=true prop:value=title_in on:input=move |ev| set_title_in.set(event_target_value(&ev))/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Description"</label>
                        <textarea class="form-input" prop:value=desc_in on:input=move |ev| set_desc_in.set(event_target_value(&ev))></textarea>
                    </div>
                    <div style="display: flex; gap: 0.5rem;">
                        <button type="submit" class="glass-button btn-primary">
                            {move || if editing_id.get().is_some() { "Update Book" } else { "Add Book" }}
                        </button>
                        {move || editing_id.get().is_some().then(|| view! {
                            <button type="button" class="btn btn-secondary" on:click=move |_| reset_form()>"Cancel"</button>
                        })}
                    </div>
                </form>
            </div>

            <div class="admin-card glass-panel mb-6" style="margin-bottom: 2rem;">
                <h2 class="admin-card-title">"Existing Books"</h2>
                <div class="table-responsive">
                    <table class="admin-table">
                        <tr class="table-header-row">
                            <th class="table-th">"Title"</th>
                            <th class="table-th">"Slug"</th>
                            <th class="table-th">"Actions"</th>
                        </tr>
                        <Suspense fallback=move || view! { <tr><td colspan="3">"Loading..."</td></tr> }>
                            {move || books_res.get().map(|items| {
                                items.into_iter().map(|item| {
                                    let id = item.id.to_string();
                                    let eid = id.clone();
                                    let eslug = item.slug.clone();
                                    let etitle = item.title.clone();
                                    let edesc = item.description.clone().unwrap_or_default();
                                    view! {
                                        <tr class="table-row">
                                            <td class="table-td">{item.title}</td>
                                            <td class="table-td font-mono">{item.slug}</td>
                                            <td class="table-td" style="display: flex; gap: 0.75rem; align-items: center;">
                                                <button
                                                    type="button"
                                                    class="text-link"
                                                    on:click=move |_| {
                                                        set_editing_id.set(Some(eid.clone()));
                                                        set_slug_in.set(eslug.clone());
                                                        set_title_in.set(etitle.clone());
                                                        set_desc_in.set(edesc.clone());
                                                    }
                                                >"Edit"</button>
                                                <ActionForm action=delete_action>
                                                    <input type="hidden" name="id" value=id/>
                                                    <button type="submit" class="text-link" style="color: #ff5555;">"Delete"</button>
                                                </ActionForm>
                                            </td>
                                        </tr>
                                    }
                                }).collect_view()
                            })}
                        </Suspense>
                    </table>
                </div>
            </div>

            <div class="admin-card glass-panel">
                <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 1.25rem; flex-wrap: wrap; gap: 0.75rem;">
                    <h2 class="admin-card-title" style="margin-bottom: 0;">"Book Chapter Markdown Studio"</h2>
                    <select
                        class="form-input"
                        style="max-width: 300px;"
                        on:change=move |ev| {
                            set_selected_book.set(event_target_value(&ev));
                            set_chapter_slug_in.set(String::new());
                            set_chapter_md_in.set(String::new());
                        }
                    >
                        <option value="">"-- Select a book to edit chapters --"</option>
                        {move || books_res.get().map(|items| {
                            items.into_iter().map(|b| {
                                let s = b.slug.clone();
                                view! { <option value=s>{b.title}</option> }
                            }).collect_view()
                        })}
                    </select>
                </div>

                <Show
                    when=move || !selected_book.get().is_empty()
                    fallback=move || view! {
                        <p class="text-muted text-sm">"Choose a book above to browse, create, edit, or delete its Markdown chapters and automatically sync book.ron."</p>
                    }
                >
                    <div class="chapter-studio-grid">
                        <div class="chapter-list-panel">
                            <button
                                type="button"
                                class="btn btn-secondary"
                                style="margin-bottom: 0.5rem; width: 100%;"
                                on:click=move |_| {
                                    set_chapter_slug_in.set(String::new());
                                    set_chapter_md_in.set(r#"---
title: "New Chapter"
---

# New Chapter
"#.to_string());
                                }
                            >"+ New Chapter"</button>
                            <Suspense fallback=move || view! { <p class="text-muted text-sm">"Loading chapters..."</p> }>
                                {move || manifest_res.get().flatten().map(|meta| {
                                    meta.chapters.into_iter().map(|ch| {
                                        let ch_click = ch.clone();
                                        let ch_active = ch.clone();
                                        view! {
                                            <button
                                                type="button"
                                                class=move || if chapter_slug_in.get() == ch_active { "chapter-list-btn active" } else { "chapter-list-btn" }
                                                on:click=move |_| {
                                                    let b = selected_book.get_untracked();
                                                    set_chapter_slug_in.set(ch_click.clone());
                                                    load_chapter_action.dispatch((b, ch_click.clone()));
                                                }
                                            >
                                                <span>{ch}</span>
                                            </button>
                                        }
                                    }).collect_view()
                                })}
                            </Suspense>
                        </div>

                        <div>
                            <div class="form-group" style="margin-bottom: 1rem;">
                                <label class="form-label">"Chapter Slug (e.g. 01-getting-started)"</label>
                                <input
                                    type="text"
                                    class="form-input font-mono"
                                    placeholder="01-getting-started"
                                    prop:value=chapter_slug_in
                                    on:input=move |ev| set_chapter_slug_in.set(event_target_value(&ev))
                                />
                            </div>
                            <div class="form-group" style="margin-bottom: 1rem;">
                                <label class="form-label">"Chapter Markdown"</label>
                                <textarea
                                    class="form-input font-mono"
                                    rows="16"
                                    style="font-size: 0.85rem;"
                                    prop:value=chapter_md_in
                                    on:input=move |ev| set_chapter_md_in.set(event_target_value(&ev))
                                ></textarea>
                            </div>
                            <div style="display: flex; gap: 0.75rem; flex-wrap: wrap;">
                                <button
                                    type="button"
                                    class="glass-button btn-primary"
                                    disabled=save_chapter_action.pending()
                                    on:click=move |_| {
                                        let b = selected_book.get_untracked();
                                        let c = chapter_slug_in.get_untracked();
                                        let m = chapter_md_in.get_untracked();
                                        if !b.is_empty() && !c.trim().is_empty() {
                                            save_chapter_action.dispatch((b, c.trim().to_string(), m));
                                        }
                                    }
                                >
                                    {move || if save_chapter_action.pending().get() { "Saving Chapter..." } else { "Save Chapter" }}
                                </button>
                                <button
                                    type="button"
                                    class="btn btn-secondary"
                                    style="color: var(--color-danger, #f87171);"
                                    disabled=delete_chapter_action.pending()
                                    on:click=move |_| {
                                        let b = selected_book.get_untracked();
                                        let c = chapter_slug_in.get_untracked();
                                        if !b.is_empty() && !c.trim().is_empty() {
                                            delete_chapter_action.dispatch((b, c.trim().to_string()));
                                        }
                                    }
                                >
                                    "Delete Chapter"
                                </button>
                            </div>
                            {move || save_chapter_action.value().get().map(|res| match res {
                                Ok(_) => view! { <p class="form-success mt-4">"Chapter saved and search index refreshed."</p> }.into_view(),
                                Err(e) => view! { <p class="form-error mt-4">{e.to_string()}</p> }.into_view(),
                            })}
                            {move || delete_chapter_action.value().get().map(|res| match res {
                                Ok(_) => view! { <p class="form-success mt-4">"Chapter deleted."</p> }.into_view(),
                                Err(e) => view! { <p class="form-error mt-4">{e.to_string()}</p> }.into_view(),
                            })}
                        </div>
                    </div>
                </Show>
            </div>
        </div>
    }
}


#[component]
pub fn AdminMessages() -> impl IntoView {
    let (messages_version, set_messages_version) = create_signal(0u32);
    let (unread_only, set_unread_only) = create_signal(false);
    let messages_res = create_resource(
        move || messages_version.get(),
        |_| async move { api::get_contact_messages().await.unwrap_or_default() },
    );
    let (subs_version, set_subs_version) = create_signal(0u32);
    let sub_count_res = create_resource(
        move || subs_version.get(),
        |_| async move { api::get_newsletter_subscriber_count().await.unwrap_or(0) },
    );
    let subs_res = create_resource(
        move || subs_version.get(),
        |_| async move { api::get_all_newsletter_subscribers().await.unwrap_or_default() },
    );

    // Comments CRUD signals
    let (edit_comment_id, set_edit_comment_id) = create_signal(Option::<String>::None);
    let (comment_slug_in, set_comment_slug_in) = create_signal(String::new());
    let (comment_author_in, set_comment_author_in) = create_signal(String::new());
    let (comment_email_in, set_comment_email_in) = create_signal(String::new());
    let (comment_body_in, set_comment_body_in) = create_signal(String::new());
    let (comment_approved_in, set_comment_approved_in) = create_signal(true);

    let reset_comment_form = move || {
        set_edit_comment_id.set(None);
        set_comment_slug_in.set(String::new());
        set_comment_author_in.set(String::new());
        set_comment_email_in.set(String::new());
        set_comment_body_in.set(String::new());
        set_comment_approved_in.set(true);
    };

    // Subscribers CRUD signals
    let (edit_sub_id, set_edit_sub_id) = create_signal(Option::<String>::None);
    let (sub_email_in, set_sub_email_in) = create_signal(String::new());
    let (sub_active_in, set_sub_active_in) = create_signal(true);

    let reset_sub_form = move || {
        set_edit_sub_id.set(None);
        set_sub_email_in.set(String::new());
        set_sub_active_in.set(true);
    };
    let campaign_action = create_server_action::<api::SendNewsletterCampaign>();
    let (comments_version, set_comments_version) = create_signal(0u32);
    let comments_res = create_resource(
        move || comments_version.get(),
        |_| async move { api::get_admin_comments().await.unwrap_or_default() },
    );

    view! {
        <div class="animate-in fade-in">
            <h1 class="admin-page-title">"Messages & Newsletter"</h1>

            <div class="admin-card glass-panel" style="margin-bottom: 2rem;">
                <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 1rem; flex-wrap: wrap; gap: 0.5rem;">
                    <h2 class="admin-card-title" style="margin-bottom: 0;">"Send Newsletter Broadcast"</h2>
                    <span class="status-badge info">
                        {move || format!("{} Active Subscribers", sub_count_res.get().unwrap_or(0))}
                    </span>
                </div>
                <ActionForm action=campaign_action class="auth-form">
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Subject"</label>
                        <input type="text" name="subject" class="form-input" required=true placeholder="New article published..."/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Body (Markdown)"</label>
                        <textarea name="body_markdown" class="form-input" rows="5" required=true placeholder="Write your newsletter update in Markdown..."></textarea>
                    </div>
                    <button type="submit" class="glass-button btn-primary" disabled=campaign_action.pending()>
                        {move || if campaign_action.pending().get() { "Sending..." } else { "Send Broadcast" }}
                    </button>
                </ActionForm>
                {move || campaign_action.value().get().map(|res| match res {
                    Ok(n) => view! { <p class="text-green-400 text-sm mt-4">{format!("Broadcast delivered to {} subscriber(s).", n)}</p> }.into_view(),
                    Err(e) => view! { <p class="text-red-400 text-sm mt-4">{e.to_string()}</p> }.into_view(),
                })}
            </div>

            <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 1rem; flex-wrap: wrap; gap: 0.75rem;">
                <p class="text-muted" style="margin: 0;">"Incoming inquiries from the contact form."</p>
                <label style="display: inline-flex; align-items: center; gap: 0.5rem; font-size: 0.85rem; cursor: pointer;">
                    <input type="checkbox" prop:checked=unread_only on:change=move |ev| set_unread_only.set(event_target_checked(&ev))/>
                    <span>"Show unread only"</span>
                </label>
            </div>

            <div class="admin-card glass-panel">
                <div class="table-responsive">
                    <table class="admin-table">
                        <tr class="table-header-row">
                            <th class="table-th">"Date"</th>
                            <th class="table-th">"Name"</th>
                            <th class="table-th">"Email"</th>
                            <th class="table-th">"Message"</th>
                            <th class="table-th">"Status"</th>
                            <th class="table-th">"Actions"</th>
                        </tr>
                        <Suspense fallback=move || view! { <tr><td colspan="6">"Loading messages..."</td></tr> }>
                            {move || messages_res.get().map(|items| {
                                let only_unread = unread_only.get();
                                let items: Vec<_> = if only_unread {
                                    items.into_iter().filter(|m| !m.is_read).collect()
                                } else {
                                    items
                                };
                                if items.is_empty() {
                                    view! { <tr><td colspan="6" class="text-muted" style="padding: 1.5rem; text-align: center;">"No messages received yet."</td></tr> }.into_view()
                                } else {
                                    items.into_iter().map(|msg| {
                                        let id_read = msg.id.to_string();
                                        let id_del = msg.id.to_string();
                                        let is_read = msg.is_read;
                                        view! {
                                            <tr class="table-row">
                                                <td class="table-td text-muted font-mono" style="white-space: nowrap; font-size: 0.85rem;">
                                                    {msg.created_at.format("%b %d, %Y %H:%M").to_string()}
                                                </td>
                                                <td class="table-td font-medium">{msg.name}</td>
                                                <td class="table-td">
                                                    <a href=format!("mailto:{}", msg.email) class="text-link">{msg.email}</a>
                                                </td>
                                                <td class="table-td" style="max-width: 320px; line-height: 1.5;">{msg.message}</td>
                                                <td class="table-td">
                                                    {if is_read {
                                                        view! { <span class="status-badge success">"Read"</span> }.into_view()
                                                    } else {
                                                        view! { <span class="status-badge warning">"Unread"</span> }.into_view()
                                                    }}
                                                </td>
                                                <td class="table-td" style="white-space: nowrap;">
                                                    <div style="display: flex; gap: 0.5rem;">
                                                        {(!is_read).then(|| view! {
                                                            <button
                                                                type="button"
                                                                class="glass-button btn-sm"
                                                                on:click=move |_| {
                                                                    let mid = id_read.clone();
                                                                    spawn_local(async move {
                                                                        if api::mark_contact_message_read(mid).await.is_ok() {
                                                                            set_messages_version.update(|v| *v += 1);
                                                                        }
                                                                    });
                                                                }
                                                            >"Mark Read"</button>
                                                        })}
                                                        <button
                                                            type="button"
                                                            class="glass-button btn-sm"
                                                            on:click=move |_| {
                                                                let mid = id_del.clone();
                                                                spawn_local(async move {
                                                                    if api::delete_contact_message(mid).await.is_ok() {
                                                                        set_messages_version.update(|v| *v += 1);
                                                                    }
                                                                });
                                                            }
                                                        >"Delete"</button>
                                                    </div>
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()
                                }
                            })}
                        </Suspense>
                    </table>
                </div>
            </div>

            <h2 class="admin-card-title" style="margin-top: 2.5rem; margin-bottom: 1rem;">"Article Comments (CRUD)"</h2>
            <div class="admin-card glass-panel" style="margin-bottom: 1.5rem;">
                <h3 class="admin-card-title" style="font-size: 1rem;">
                    {move || if edit_comment_id.get().is_some() { "Update Comment" } else { "Create Comment / Admin Reply" }}
                </h3>
                <form
                    class="auth-form"
                    on:submit=move |ev: web_sys::SubmitEvent| {
                        ev.prevent_default();
                        let slug = comment_slug_in.get_untracked();
                        let author = comment_author_in.get_untracked();
                        let email = comment_email_in.get_untracked();
                        let body = comment_body_in.get_untracked();
                        let approved = comment_approved_in.get_untracked();
                        if let Some(cid) = edit_comment_id.get_untracked() {
                            spawn_local(async move {
                                if api::update_admin_comment(cid, author, body, approved).await.is_ok() {
                                    set_comments_version.update(|v| *v += 1);
                                }
                            });
                        } else {
                            spawn_local(async move {
                                if api::create_admin_comment(slug, author, email, body, approved).await.is_ok() {
                                    set_comments_version.update(|v| *v += 1);
                                }
                            });
                        }
                        reset_comment_form();
                    }
                >
                    <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 0.75rem; margin-bottom: 0.75rem;">
                        <Show when=move || edit_comment_id.get().is_none()>
                            <input
                                type="text"
                                class="form-input font-mono"
                                placeholder="Article slug (e.g. rust-ownership)"
                                required=true
                                prop:value=comment_slug_in
                                on:input=move |ev| set_comment_slug_in.set(event_target_value(&ev))
                            />
                        </Show>
                        <input
                            type="text"
                            class="form-input"
                            placeholder="Author name"
                            required=true
                            prop:value=comment_author_in
                            on:input=move |ev| set_comment_author_in.set(event_target_value(&ev))
                        />
                        <Show when=move || edit_comment_id.get().is_none()>
                            <input
                                type="email"
                                class="form-input"
                                placeholder="Author email (optional)"
                                prop:value=comment_email_in
                                on:input=move |ev| set_comment_email_in.set(event_target_value(&ev))
                            />
                        </Show>
                    </div>
                    <textarea
                        class="form-input"
                        rows="3"
                        placeholder="Comment body..."
                        required=true
                        style="margin-bottom: 0.75rem;"
                        prop:value=comment_body_in
                        on:input=move |ev| set_comment_body_in.set(event_target_value(&ev))
                    ></textarea>
                    <div style="display: flex; align-items: center; gap: 1rem; flex-wrap: wrap;">
                        <label style="display: inline-flex; align-items: center; gap: 0.45rem; font-size: 0.875rem; color: var(--text-secondary);">
                            <input
                                type="checkbox"
                                prop:checked=comment_approved_in
                                on:change=move |ev| set_comment_approved_in.set(event_target_checked(&ev))
                            />
                            "Approved (Visible)"
                        </label>
                        <button type="submit" class="glass-button btn-primary">
                            {move || if edit_comment_id.get().is_some() { "Save Comment" } else { "Post Comment" }}
                        </button>
                        {move || edit_comment_id.get().is_some().then(|| view! {
                            <button type="button" class="btn btn-secondary" on:click=move |_| reset_comment_form()>"Cancel"</button>
                        })}
                    </div>
                </form>
            </div>

            <div class="admin-card glass-panel">
                <div class="table-responsive">
                    <table class="admin-table">
                        <tr class="table-header-row">
                            <th class="table-th">"Date"</th>
                            <th class="table-th">"Article"</th>
                            <th class="table-th">"Author"</th>
                            <th class="table-th">"Comment"</th>
                            <th class="table-th">"Status"</th>
                            <th class="table-th">"Actions"</th>
                        </tr>
                        <Suspense fallback=move || view! { <tr><td colspan="6">"Loading comments..."</td></tr> }>
                            {move || comments_res.get().map(|items| {
                                if items.is_empty() {
                                    view! { <tr><td colspan="6" class="text-muted" style="padding: 1.5rem; text-align: center;">"No comments submitted yet."</td></tr> }.into_view()
                                } else {
                                    items.into_iter().map(|c| {
                                        let id_edit = c.id.clone();
                                        let slug_edit = c.article_slug.clone();
                                        let author_edit = c.author_name.clone();
                                        let body_edit = c.body.clone();
                                        let id_toggle = c.id.clone();
                                        let author_toggle = c.author_name.clone();
                                        let body_toggle = c.body.clone();
                                        let id_delete = c.id.clone();
                                        let is_approved = c.approved;
                                        view! {
                                            <tr class="table-row">
                                                <td class="table-td text-muted font-mono" style="white-space: nowrap; font-size: 0.85rem;">
                                                    {c.created_at.format("%b %d, %Y %H:%M").to_string()}
                                                </td>
                                                <td class="table-td font-mono" style="font-size: 0.85rem;">{c.article_slug}</td>
                                                <td class="table-td font-medium">{c.author_name}</td>
                                                <td class="table-td" style="max-width: 320px; line-height: 1.5;">{c.body}</td>
                                                <td class="table-td">
                                                    {if is_approved {
                                                        view! { <span class="status-badge success">"Approved"</span> }.into_view()
                                                    } else {
                                                        view! { <span class="status-badge warning">"Pending"</span> }.into_view()
                                                    }}
                                                </td>
                                                <td class="table-td" style="white-space: nowrap;">
                                                    <div style="display: flex; gap: 0.5rem;">
                                                        <button
                                                            type="button"
                                                            class="text-link"
                                                            on:click=move |_| {
                                                                set_edit_comment_id.set(Some(id_edit.clone()));
                                                                set_comment_slug_in.set(slug_edit.clone());
                                                                set_comment_author_in.set(author_edit.clone());
                                                                set_comment_body_in.set(body_edit.clone());
                                                                set_comment_approved_in.set(is_approved);
                                                            }
                                                        >"Edit"</button>
                                                        <button
                                                            type="button"
                                                            class="text-link"
                                                            on:click=move |_| {
                                                                let cid = id_toggle.clone();
                                                                let au = author_toggle.clone();
                                                                let bd = body_toggle.clone();
                                                                spawn_local(async move {
                                                                    if api::update_admin_comment(cid, au, bd, !is_approved).await.is_ok() {
                                                                        set_comments_version.update(|v| *v += 1);
                                                                    }
                                                                });
                                                            }
                                                        >{if is_approved { "Unapprove" } else { "Approve" }}</button>
                                                        <button
                                                            type="button"
                                                            class="text-link"
                                                            style="color: var(--color-danger, #f87171);"
                                                            on:click=move |_| {
                                                                let cid = id_delete.clone();
                                                                spawn_local(async move {
                                                                    if api::delete_comment(cid).await.is_ok() {
                                                                        set_comments_version.update(|v| *v += 1);
                                                                    }
                                                                });
                                                            }
                                                        >"Delete"</button>
                                                    </div>
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()
                                }
                            })}
                        </Suspense>
                    </table>
                </div>
            </div>

            <h2 class="admin-card-title" style="margin-top: 2.5rem; margin-bottom: 1rem;">"Newsletter Subscribers (CRUD)"</h2>
            <div class="admin-card glass-panel" style="margin-bottom: 1.5rem;">
                <h3 class="admin-card-title" style="font-size: 1rem;">
                    {move || if edit_sub_id.get().is_some() { "Update Subscriber" } else { "Add Subscriber" }}
                </h3>
                <form
                    class="auth-form"
                    style="display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: center;"
                    on:submit=move |ev: web_sys::SubmitEvent| {
                        ev.prevent_default();
                        let email = sub_email_in.get_untracked();
                        let active = sub_active_in.get_untracked();
                        if let Some(sid) = edit_sub_id.get_untracked() {
                            spawn_local(async move {
                                if api::admin_update_subscriber(sid, email, active).await.is_ok() {
                                    set_subs_version.update(|v| *v += 1);
                                }
                            });
                        } else {
                            spawn_local(async move {
                                if api::admin_create_subscriber(email).await.is_ok() {
                                    set_subs_version.update(|v| *v += 1);
                                }
                            });
                        }
                        reset_sub_form();
                    }
                >
                    <input
                        type="email"
                        class="form-input"
                        style="flex: 1; min-width: 240px;"
                        placeholder="subscriber@example.com"
                        required=true
                        prop:value=sub_email_in
                        on:input=move |ev| set_sub_email_in.set(event_target_value(&ev))
                    />
                    <Show when=move || edit_sub_id.get().is_some()>
                        <label style="display: inline-flex; align-items: center; gap: 0.45rem; font-size: 0.875rem; color: var(--text-secondary);">
                            <input
                                type="checkbox"
                                prop:checked=sub_active_in
                                on:change=move |ev| set_sub_active_in.set(event_target_checked(&ev))
                            />
                            "Active"
                        </label>
                    </Show>
                    <button type="submit" class="glass-button btn-primary">
                        {move || if edit_sub_id.get().is_some() { "Update" } else { "Add Subscriber" }}
                    </button>
                    {move || edit_sub_id.get().is_some().then(|| view! {
                        <button type="button" class="btn btn-secondary" on:click=move |_| reset_sub_form()>"Cancel"</button>
                    })}
                </form>
            </div>

            <div class="admin-card glass-panel">
                <div class="table-responsive">
                    <table class="admin-table">
                        <tr class="table-header-row">
                            <th class="table-th">"Subscribed"</th>
                            <th class="table-th">"Email"</th>
                            <th class="table-th">"Status"</th>
                            <th class="table-th">"Actions"</th>
                        </tr>
                        <Suspense fallback=move || view! { <tr><td colspan="4">"Loading subscribers..."</td></tr> }>
                            {move || subs_res.get().map(|items| {
                                if items.is_empty() {
                                    view! { <tr><td colspan="4" class="text-muted" style="padding: 1.5rem; text-align: center;">"No subscribers yet."</td></tr> }.into_view()
                                } else {
                                    items.into_iter().map(|sub| {
                                        let sid = sub.id.to_string();
                                        let sid_edit = sid.clone();
                                        let email_edit = sub.email.clone();
                                        let sid_toggle = sid.clone();
                                        let email_toggle = sub.email.clone();
                                        let sid_del = sid.clone();
                                        let active = sub.is_active;
                                        view! {
                                            <tr class="table-row">
                                                <td class="table-td text-muted font-mono" style="white-space: nowrap; font-size: 0.85rem;">
                                                    {sub.subscribed_at.format("%b %d, %Y").to_string()}
                                                </td>
                                                <td class="table-td font-mono">{sub.email}</td>
                                                <td class="table-td">
                                                    {if active {
                                                        view! { <span class="status-badge success">"Active"</span> }.into_view()
                                                    } else {
                                                        view! { <span class="status-badge warning">"Inactive"</span> }.into_view()
                                                    }}
                                                </td>
                                                <td class="table-td" style="display: flex; gap: 0.65rem; align-items: center;">
                                                    <button
                                                        type="button"
                                                        class="text-link"
                                                        on:click=move |_| {
                                                            set_edit_sub_id.set(Some(sid_edit.clone()));
                                                            set_sub_email_in.set(email_edit.clone());
                                                            set_sub_active_in.set(active);
                                                        }
                                                    >"Edit"</button>
                                                    <button
                                                        type="button"
                                                        class="text-link"
                                                        on:click=move |_| {
                                                            let id = sid_toggle.clone();
                                                            let em = email_toggle.clone();
                                                            spawn_local(async move {
                                                                if api::admin_update_subscriber(id, em, !active).await.is_ok() {
                                                                    set_subs_version.update(|v| *v += 1);
                                                                }
                                                            });
                                                        }
                                                    >{if active { "Deactivate" } else { "Activate" }}</button>
                                                    <button
                                                        type="button"
                                                        class="text-link"
                                                        style="color: var(--color-danger, #f87171);"
                                                        on:click=move |_| {
                                                            let id = sid_del.clone();
                                                            spawn_local(async move {
                                                                if api::admin_delete_subscriber(id).await.is_ok() {
                                                                    set_subs_version.update(|v| *v += 1);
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
                    </table>
                </div>
            </div>
        </div>
    }
}


#[component]
pub fn AdminMedia() -> impl IntoView {
    let (media_version, set_media_version) = create_signal(0u32);
    let (upload_status, set_upload_status) = create_signal(Option::<Result<String, String>>::None);
    let (copied_file, set_copied_file) = create_signal(Option::<String>::None);

    let upload_action = create_action(|(filename, data_base64): &(String, String)| {
        let f = filename.clone();
        let d = data_base64.clone();
        async move { api::upload_media(f, d).await }
    });

    let delete_action = create_action(|filename: &String| {
        let f = filename.clone();
        async move { api::delete_media(f).await }
    });

    create_effect(move |_| {
        if let Some(res) = upload_action.value().get() {
            match res {
                Ok(url) => {
                    set_upload_status.set(Some(Ok(format!("Uploaded to {}", url))));
                    set_media_version.update(|v| *v += 1);
                }
                Err(e) => set_upload_status.set(Some(Err(e.to_string()))),
            }
        }
    });

    create_effect(move |_| {
        if let Some(Ok(())) = delete_action.value().get() {
            set_media_version.update(|v| *v += 1);
        }
    });

    let media_res = create_resource(
        move || media_version.get(),
        |_| async move { api::list_media().await.unwrap_or_default() },
    );

    let on_file_change = move |ev: web_sys::Event| {
        #[cfg(not(feature = "ssr"))]
        {
            use wasm_bindgen::closure::Closure;
            use wasm_bindgen::JsCast;

            if let Some(input) = ev
                .target()
                .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
            {
                if let Some(files) = input.files() {
                    if let Some(file) = files.get(0) {
                        let filename = file.name();
                        if let Ok(reader) = web_sys::FileReader::new() {
                            let reader_clone = reader.clone();
                            let onload = Closure::wrap(Box::new(move |_e: web_sys::Event| {
                                if let Ok(result) = reader_clone.result() {
                                    if let Some(data_url) = result.as_string() {
                                        let b64 = data_url
                                            .split_once(',')
                                            .map(|(_, payload)| payload.to_string())
                                            .unwrap_or(data_url);
                                        upload_action.dispatch((filename.clone(), b64));
                                    }
                                }
                            }) as Box<dyn FnMut(web_sys::Event)>);
                            reader.set_onload(Some(onload.as_ref().unchecked_ref()));
                            onload.forget();
                            let _ = reader.read_as_data_url(&file);
                        }
                    }
                }
            }
        }
        #[cfg(feature = "ssr")]
        {
            let _ = ev;
        }
    };

    view! {
        <div class="animate-in fade-in">
            <h1 class="admin-page-title">"Media Library"</h1>

            <div class="admin-card glass-panel" style="margin-bottom: 1.5rem;">
                <h2 class="admin-card-title">"Upload Asset (WebP / PNG / JPG / SVG)"</h2>
                <p class="text-muted mb-6">"Upload images directly to your local media library. Raster images are automatically optimized on the server."</p>
                <input
                    type="file"
                    accept="image/*"
                    class="form-input"
                    on:change=on_file_change
                />
                {move || upload_status.get().map(|res| match res {
                    Ok(msg) => view! { <p class="form-success mt-4">{msg}</p> }.into_view(),
                    Err(err) => view! { <p class="form-error mt-4">{err}</p> }.into_view(),
                })}
            </div>

            <div class="admin-card glass-panel">
                <h2 class="admin-card-title">"Uploaded Assets"</h2>
                <Suspense fallback=move || view! { <p class="text-muted">"Loading media library..."</p> }>
                    {move || media_res.get().map(|items| {
                        if items.is_empty() {
                            view! { <p class="text-muted">"No media files uploaded yet."</p> }.into_view()
                        } else {
                            view! {
                                <div class="media-grid">
                                    {items.into_iter().map(|name| {
                                        let url = format!("/uploads/{}", name);
                                        let md_snippet = format!("![{}](/uploads/{})", name, name);
                                        let name_copy = name.clone();
                                        let name_del = name.clone();
                                        let name_check = name.clone();
                                        view! {
                                            <div class="media-item-card">
                                                <div class="media-thumb-wrap">
                                                    <img src=url alt=name.clone() class="media-thumb" loading="lazy"/>
                                                </div>
                                                <div class="media-item-meta">
                                                    <span class="media-filename">{name}</span>
                                                    <div class="media-actions">
                                                        <button
                                                            type="button"
                                                            class="text-link"
                                                            on:click=move |_| {
                                                                #[cfg(not(feature = "ssr"))]
                                                                {
                                                                    if let Some(win) = web_sys::window() {
                                                                        let _ = win.navigator().clipboard().write_text(&md_snippet);
                                                                    }
                                                                }
                                                                #[cfg(feature = "ssr")]
                                                                {
                                                                    let _ = &md_snippet;
                                                                }
                                                                set_copied_file.set(Some(name_copy.clone()));
                                                            }
                                                        >
                                                            {move || if copied_file.get().as_deref() == Some(name_check.as_str()) {
                                                                "Copied MD!"
                                                            } else {
                                                                "Copy MD"
                                                            }}
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="text-link"
                                                            style="color: var(--color-danger, #f87171);"
                                                            on:click=move |_| delete_action.dispatch(name_del.clone())
                                                        >"Delete"</button>
                                                    </div>
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_view()
                        }
                    })}
                </Suspense>
            </div>
        </div>
    }
}
