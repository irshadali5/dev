use leptos::*;
use leptos_router::*;
use crate::utils::render_markdown_preview;

#[component]
pub fn AdminPortfolio() -> impl IntoView {
    let timeline_action = create_server_action::<api::AddTimelineItem>();
    let delete_timeline_action = create_server_action::<api::DeleteTimelineItem>();
    
    let skills_action = create_server_action::<api::AddSkill>();
    let delete_skill_action = create_server_action::<api::DeleteSkill>();

    let timeline_res = create_resource(
        move || (timeline_action.version().get(), delete_timeline_action.version().get()),
        |_| async move { api::get_timeline().await.unwrap_or_default() }
    );
    
    let skills_res = create_resource(
        move || (skills_action.version().get(), delete_skill_action.version().get()),
        |_| async move { api::get_skills().await.unwrap_or_default() }
    );

    view! {
        <div class="animate-in fade-in">
            <h1 class="admin-page-title">"Portfolio Management"</h1>
            
            <div class="admin-card glass-panel mb-6" style="margin-bottom: 2rem;">
                <h2 class="admin-card-title">"Add Timeline Item (Experience/Education/Certification)"</h2>
                <ActionForm action=timeline_action class="auth-form">
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Type"</label>
                        <select name="item_type" class="form-input">
                            <option value="experience">"Experience"</option>
                            <option value="certification">"Certification / Course"</option>
                            <option value="education">"Education"</option>
                        </select>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Title (e.g. Junior Developer)"</label>
                        <input type="text" name="title" class="form-input" required=true/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Organization (e.g. Company Name)"</label>
                        <input type="text" name="organization" class="form-input" required=true/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Period (e.g. 2023 - Present)"</label>
                        <input type="text" name="period" class="form-input" required=true/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Description"</label>
                        <textarea name="description" class="form-input" required=true></textarea>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Order Index (lower is first)"</label>
                        <input type="number" name="order_index" class="form-input" value="0"/>
                    </div>
                    <button type="submit" class="glass-button btn-primary">"Add Timeline Item"</button>
                </ActionForm>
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
                                    view! {
                                        <tr class="table-row">
                                            <td class="table-td">{item.item_type}</td>
                                            <td class="table-td">{item.title}</td>
                                            <td class="table-td">{item.organization}</td>
                                            <td class="table-td">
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
                <h2 class="admin-card-title">"Add Skill"</h2>
                <ActionForm action=skills_action class="auth-form">
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Category (e.g. Languages & Frameworks)"</label>
                        <input type="text" name="category" class="form-input" required=true/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Skill Name (e.g. Rust)"</label>
                        <input type="text" name="name" class="form-input" required=true/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Order Index"</label>
                        <input type="number" name="order_index" class="form-input" value="0"/>
                    </div>
                    <button type="submit" class="glass-button btn-primary">"Add Skill"</button>
                </ActionForm>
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
                                    view! {
                                        <tr class="table-row">
                                            <td class="table-td">{item.category}</td>
                                            <td class="table-td">{item.name}</td>
                                            <td class="table-td">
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
    let delete_action = create_server_action::<api::DeleteProject>();

    let projects_res = create_resource(
        move || (add_action.version().get(), delete_action.version().get()),
        |_| async move { api::get_projects().await.unwrap_or_default() }
    );

    view! {
        <div class="animate-in fade-in">
            <h1 class="admin-page-title">"Projects Management"</h1>
            
            <div class="admin-card glass-panel mb-6" style="margin-bottom: 2rem;">
                <h2 class="admin-card-title">"Add Project"</h2>
                <ActionForm action=add_action class="auth-form">
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Slug"</label>
                        <input type="text" name="slug" class="form-input" required=true/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Title"</label>
                        <input type="text" name="title" class="form-input" required=true/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Description"</label>
                        <textarea name="description" class="form-input" required=true></textarea>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Content HTML"</label>
                        <textarea name="content_html" class="form-input" required=true></textarea>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"GitHub URL"</label>
                        <input type="text" name="github_url" class="form-input"/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Live URL"</label>
                        <input type="text" name="live_url" class="form-input"/>
                    </div>
                    <button type="submit" class="glass-button btn-primary">"Add Project"</button>
                </ActionForm>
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
                                    view! {
                                        <tr class="table-row">
                                            <td class="table-td">{item.title}</td>
                                            <td class="table-td">{item.slug}</td>
                                            <td class="table-td">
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
                    if let Some(id) = editing_id.get() {
                        update_action.dispatch(api::UpdateArticle { id, slug, title, description, body, published });
                        set_editing_id.set(None);
                    } else {
                        add_action.dispatch(api::AddArticle { slug, title, description, body, published });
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
    let delete_action = create_server_action::<api::DeleteBook>();

    let books_res = create_resource(
        move || (add_action.version().get(), delete_action.version().get()),
        |_| async move { api::get_books().await.unwrap_or_default() }
    );

    view! {
        <div class="animate-in fade-in">
            <h1 class="admin-page-title">"Books Management"</h1>
            
            <div class="admin-card glass-panel mb-6" style="margin-bottom: 2rem;">
                <h2 class="admin-card-title">"Add Book"</h2>
                <ActionForm action=add_action class="auth-form">
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Slug"</label>
                        <input type="text" name="slug" class="form-input" required=true/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Title"</label>
                        <input type="text" name="title" class="form-input" required=true/>
                    </div>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <label class="form-label">"Description"</label>
                        <textarea name="description" class="form-input"></textarea>
                    </div>
                    <button type="submit" class="glass-button btn-primary">"Add Book"</button>
                </ActionForm>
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
                                    view! {
                                        <tr class="table-row">
                                            <td class="table-td">{item.title}</td>
                                            <td class="table-td">{item.slug}</td>
                                            <td class="table-td">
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
pub fn AdminMessages() -> impl IntoView {
    let (messages_version, set_messages_version) = create_signal(0u32);
    let messages_res = create_resource(
        move || messages_version.get(),
        |_| async move { api::get_contact_messages().await.unwrap_or_default() },
    );
    let sub_count_res = create_resource(|| (), |_| async move { api::get_newsletter_subscriber_count().await.unwrap_or(0) });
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

            <p class="text-muted" style="margin-bottom: 1rem;">"Incoming inquiries from the contact form."</p>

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

            <h2 class="admin-card-title" style="margin-top: 2.5rem; margin-bottom: 1rem;">"Article Comment Moderation"</h2>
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
                                        let id_approve = c.id.clone();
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
                                                        {(!is_approved).then(|| view! {
                                                            <button
                                                                type="button"
                                                                class="glass-button btn-sm"
                                                                on:click=move |_| {
                                                                    let cid = id_approve.clone();
                                                                    spawn_local(async move {
                                                                        if api::approve_comment(cid).await.is_ok() {
                                                                            set_comments_version.update(|v| *v += 1);
                                                                        }
                                                                    });
                                                                }
                                                            >"Approve"</button>
                                                        })}
                                                        <button
                                                            type="button"
                                                            class="glass-button btn-sm"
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
        </div>
    }
}

