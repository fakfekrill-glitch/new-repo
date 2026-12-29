use crate::components::icons::IconClose;
use crate::models::{safe_http_url, safe_media_url, DialogContent, Lang};
use crate::state::{build_deep_link_url, copy_text_to_clipboard};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;

#[component]
pub fn ProjectDialog(
    selected: ReadSignal<Option<DialogContent>>,
    on_close: Callback<()>,
    on_pick_tech: Callback<String>,
    lang: ReadSignal<Lang>,
) -> impl IntoView {
    let dialog_ref = NodeRef::<html::Dialog>::new();
    let (link_copy_status, set_link_copy_status) = signal::<Option<(bool, String)>>(None);

    Effect::new(move |_| {
        let Some(dialog) = dialog_ref.get() else {
            return;
        };
        if selected.get().is_some() {
            set_link_copy_status.set(None);
            if !dialog.open() {
                let _ = dialog.show_modal();
            }
        } else if dialog.open() {
            dialog.close();
        }
    });

    let copy_share_link = move |hash: String| {
        let full_url = build_deep_link_url(&hash).unwrap_or(hash);
        let is_en = lang.get_untracked().is_en();
        spawn_local(async move {
            match copy_text_to_clipboard(&full_url).await {
                Ok(()) => set_link_copy_status.set(Some((
                    true,
                    if is_en {
                        "Link copied.".to_string()
                    } else {
                        "Tautan disalin.".to_string()
                    },
                ))),
                Err(err) => set_link_copy_status.set(Some((false, err))),
            }
        });
    };

    let close_now = move |_| {
        if let Some(dialog) = dialog_ref.get() {
            dialog.close();
        }
    };

    let on_backdrop_click = move |ev: web_sys::MouseEvent| {
        let clicked_backdrop = ev
            .target()
            .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
            .map(|el| el.tag_name() == "DIALOG")
            .unwrap_or(false);
        if clicked_backdrop {
            if let Some(dialog) = dialog_ref.get() {
                dialog.close();
            }
        }
    };

    view! {
        <dialog
            node_ref=dialog_ref
            class="project-dialog"
            aria-labelledby="dialog-active-title"
            aria-modal="true"
            on:click=on_backdrop_click
            on:close=move |_| on_close.run(())
        >
            {move || match selected.get() {
                Some(DialogContent::Project(project)) => {
                    let project_hash = format!("#proyek/{}", project.id);
                    let repo = safe_http_url(&project.repo_url);
                    let demo = safe_http_url(&project.demo_url);
                    let media_url = safe_media_url(&project.image_url);
                    let media_alt = project
                        .image_alt
                        .unwrap_or_else(|| format!("Tampilan {}", project.title));
                    let has_links = repo.is_some() || demo.is_some();

                    Some(view! {
                        <div class="dialog-inner">
                            <div class="dialog-header">
                                <div class="dialog-heading-group">
                                    <div class="project-meta-row">
                                        <span class="project-idx">{project.index}</span>
                                        <span>{project.category}</span>
                                        <span>{project.year}</span>
                                        {(!project.status_label.is_empty()).then(|| {
                                            view! { <span class="placeholder-note">{project.status_label}</span> }
                                        })}
                                    </div>
                                    <h3 id="dialog-active-title" class="dialog-title">
                                        {project.title}
                                    </h3>
                                </div>
                                <button
                                    type="button"
                                    class="icon-btn"
                                    aria-label=move || if lang.get().is_en() { "Close project details" } else { "Tutup detail proyek" }
                                    on:click=close_now
                                >
                                    <IconClose />
                                </button>
                            </div>

                            <p class="project-summary">{project.summary}</p>

                            {media_url.map(|src| {
                                view! {
                                    <figure class="project-media dialog-media">
                                        <img
                                            src=src
                                            alt=media_alt
                                            width="1280"
                                            height="800"
                                            decoding="async"
                                        />
                                    </figure>
                                }
                            })}

                            <dl class="dialog-details">
                                <div class="dialog-section">
                                    <dt>{move || if lang.get().is_en() { "Role" } else { "Peran" }}</dt>
                                    <dd>{project.role}</dd>
                                </div>
                                <div class="dialog-section">
                                    <dt>{move || if lang.get().is_en() { "Problem" } else { "Masalah" }}</dt>
                                    <dd>{project.problem}</dd>
                                </div>
                                <div class="dialog-section">
                                    <dt>{move || if lang.get().is_en() { "Technical approach" } else { "Pendekatan teknis" }}</dt>
                                    <dd>{project.approach}</dd>
                                </div>
                                <div class="dialog-section">
                                    <dt>{move || if lang.get().is_en() { "Outcome" } else { "Hasil" }}</dt>
                                    <dd>{project.outcome}</dd>
                                </div>
                            </dl>

                            <div>
                                <ul
                                    class="tag-list"
                                    aria-label=move || if lang.get().is_en() { "Technology stack" } else { "Daftar teknologi" }
                                >
                                    {project
                                        .stack
                                        .into_iter()
                                        .map(|item| {
                                            let tech_label = item.clone();
                                            if tech_label.starts_with('[') {
                                                view! {
                                                    <li class="tech-tag">{tech_label}</li>
                                                }.into_any()
                                            } else {
                                                let title_id = format!("Saring proyek dengan {}", tech_label);
                                                let title_en = format!("Filter projects with {}", tech_label);
                                                view! {
                                                    <li>
                                                        <button
                                                            type="button"
                                                            class="tech-tag tech-tag-btn"
                                                            title=move || if lang.get().is_en() { title_en.clone() } else { title_id.clone() }
                                                            on:click=move |_| on_pick_tech.run(item.clone())
                                                        >
                                                            {tech_label}
                                                        </button>
                                                    </li>
                                                }.into_any()
                                            }
                                        })
                                        .collect_view()}
                                </ul>
                            </div>

                            <div class="dialog-footer">
                                <div class="dialog-links">
                                    {repo.map(|url| {
                                        view! {
                                            <a
                                                href=url
                                                target="_blank"
                                                rel="noopener noreferrer"
                                                class="btn btn-secondary"
                                            >
                                                {move || if lang.get().is_en() { "Open repository ↗" } else { "Buka repositori ↗" }}
                                            </a>
                                        }
                                    })}
                                    {demo.map(|url| {
                                        view! {
                                            <a
                                                href=url
                                                target="_blank"
                                                rel="noopener noreferrer"
                                                class="btn btn-primary"
                                            >
                                                {move || if lang.get().is_en() { "Open demo ↗" } else { "Buka demo ↗" }}
                                            </a>
                                        }
                                    })}
                                    {(!has_links).then(|| {
                                        view! {
                                            <span class="inline-note">
                                                {move || if lang.get().is_en() {
                                                    "Repository and demo links are not set yet in public/projects.json."
                                                } else {
                                                    "Tautan repositori dan demo belum diisi di public/projects.json."
                                                }}
                                            </span>
                                        }
                                    })}
                                </div>

                                <div class="dialog-footer-actions">
                                    <button
                                        type="button"
                                        class="btn btn-secondary"
                                        on:click=move |_| copy_share_link(project_hash.clone())
                                    >
                                        {move || if lang.get().is_en() { "Copy link" } else { "Salin tautan" }}
                                    </button>
                                    <button
                                        type="button"
                                        class="btn btn-ghost"
                                        on:click=close_now
                                    >
                                        {move || if lang.get().is_en() { "Close" } else { "Tutup" }}
                                    </button>
                                </div>
                            </div>
                            {move || link_copy_status.get().map(|(ok, msg)| {
                                if ok {
                                    view! { <p class="copy-status dialog-copy-status" role="status">{msg}</p> }.into_any()
                                } else {
                                    view! { <p class="field-error dialog-copy-status" role="alert">{msg}</p> }.into_any()
                                }
                            })}
                        </div>
                    }.into_any())
                }
                Some(DialogContent::Note(note)) => {
                    let note_hash = format!("#catatan/{}", note.id);
                    let ext_url = safe_http_url(&note.url);
                    let has_url = ext_url.is_some();

                    Some(view! {
                        <div class="dialog-inner">
                            <div class="dialog-header">
                                <div class="dialog-heading-group">
                                    <div class="project-meta-row">
                                        <span class="project-idx">{note.index}</span>
                                        <span>{note.topic}</span>
                                        <span>{note.date}</span>
                                        {(!note.status_label.is_empty()).then(|| {
                                            view! {
                                                <span class="placeholder-note">{note.status_label}</span>
                                            }
                                        })}
                                    </div>
                                    <h3 id="dialog-active-title" class="dialog-title">
                                        {note.title}
                                    </h3>
                                </div>
                                <button
                                    type="button"
                                    class="icon-btn"
                                    aria-label=move || if lang.get().is_en() { "Close technical note" } else { "Tutup catatan teknis" }
                                    on:click=close_now
                                >
                                    <IconClose />
                                </button>
                            </div>

                            <p class="project-summary">{note.summary}</p>

                            {(!note.content.is_empty()).then(|| {
                                view! {
                                    <div class="note-content-prose">
                                        {note
                                            .content
                                            .into_iter()
                                            .map(|paragraph| view! { <p>{paragraph}</p> })
                                            .collect_view()}
                                    </div>
                                }
                            })}

                            <div class="dialog-footer">
                                <div class="dialog-links">
                                    {ext_url.map(|url| {
                                        view! {
                                            <a
                                                href=url
                                                target="_blank"
                                                rel="noopener noreferrer"
                                                class="btn btn-primary"
                                            >
                                                {move || if lang.get().is_en() { "Read full article ↗" } else { "Baca selengkapnya ↗" }}
                                            </a>
                                        }
                                    })}
                                    {(!has_url).then(|| {
                                        view! {
                                            <span class="inline-note">
                                                {move || if lang.get().is_en() {
                                                    "External article URL is not set yet in public/projects.json."
                                                } else {
                                                    "Tautan artikel eksternal belum diisi di public/projects.json."
                                                }}
                                            </span>
                                        }
                                    })}
                                </div>

                                <div class="dialog-footer-actions">
                                    <button
                                        type="button"
                                        class="btn btn-secondary"
                                        on:click=move |_| copy_share_link(note_hash.clone())
                                    >
                                        {move || if lang.get().is_en() { "Copy link" } else { "Salin tautan" }}
                                    </button>
                                    <button
                                        type="button"
                                        class="btn btn-ghost"
                                        on:click=close_now
                                    >
                                        {move || if lang.get().is_en() { "Close" } else { "Tutup" }}
                                    </button>
                                </div>
                            </div>
                            {move || link_copy_status.get().map(|(ok, msg)| {
                                if ok {
                                    view! { <p class="copy-status dialog-copy-status" role="status">{msg}</p> }.into_any()
                                } else {
                                    view! { <p class="field-error dialog-copy-status" role="alert">{msg}</p> }.into_any()
                                }
                            })}
                        </div>
                    }.into_any())
                }
                None => None,
            }}
        </dialog>
    }
}
