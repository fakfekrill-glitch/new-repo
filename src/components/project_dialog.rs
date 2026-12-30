use crate::components::banner_video::BannerVideo;
use crate::components::icons::IconClose;
use crate::i18n::copy;
use crate::models::{safe_http_url, safe_media_url, DialogContent, Lang};
use crate::state::{build_deep_link_url, copy_text_to_clipboard};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;

#[component]
pub fn ProjectDialog(
    selected: Signal<Option<DialogContent>>,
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
        let copied_msg = copy(lang.get_untracked()).dialog_link_copied;
        spawn_local(async move {
            match copy_text_to_clipboard(&full_url).await {
                Ok(()) => set_link_copy_status.set(Some((true, copied_msg.to_string()))),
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
                    let releases = safe_http_url(&project.releases_url);
                    let demo = safe_http_url(&project.demo_url);
                    let video_url = safe_media_url(&project.video_url);
                    let poster_url = safe_media_url(&project.poster_url);
                    let video_alt = project.video_alt.unwrap_or_else(|| project.title.clone());
                    let media_url = safe_media_url(&project.image_url);
                    let media_alt = project.image_alt.unwrap_or_else(|| project.title.clone());
                    let has_links = repo.is_some() || releases.is_some() || demo.is_some();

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
                                    aria-label=move || copy(lang.get()).dialog_close_project_aria
                                    on:click=close_now
                                >
                                    <IconClose />
                                </button>
                            </div>

                            <p class="project-summary">{project.summary}</p>

                            {video_url.map(|v_src| {
                                view! {
                                    <BannerVideo
                                        src=v_src
                                        poster=poster_url
                                        alt=video_alt
                                        lang=lang
                                        compact=true
                                    />
                                }
                            })}

                            {media_url.map(|src| {
                                let full_href = src.clone();
                                view! {
                                    <figure class="project-media dialog-shot">
                                        <img
                                            src=src
                                            alt=media_alt
                                            width="720"
                                            height="1440"
                                            decoding="async"
                                        />
                                        <figcaption class="dialog-shot-caption">
                                            <a
                                                href=full_href
                                                target="_blank"
                                                rel="noopener noreferrer"
                                                referrerpolicy="no-referrer"
                                                class="inline-action-btn"
                                            >
                                                {move || copy(lang.get()).dialog_open_full_image}
                                            </a>
                                        </figcaption>
                                    </figure>
                                }
                            })}

                            <dl class="dialog-details">
                                <div class="dialog-section">
                                    <dt>{move || copy(lang.get()).dialog_role}</dt>
                                    <dd>{project.role}</dd>
                                </div>
                                <div class="dialog-section">
                                    <dt>{move || copy(lang.get()).dialog_problem}</dt>
                                    <dd>{project.problem}</dd>
                                </div>
                                <div class="dialog-section">
                                    <dt>{move || copy(lang.get()).dialog_approach}</dt>
                                    <dd>{project.approach}</dd>
                                </div>
                                <div class="dialog-section">
                                    <dt>{move || copy(lang.get()).dialog_outcome}</dt>
                                    <dd>{project.outcome}</dd>
                                </div>
                            </dl>

                            <div>
                                <ul
                                    class="tag-list"
                                    aria-label=move || copy(lang.get()).stack_aria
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
                                                let tech_for_title = tech_label.clone();
                                                view! {
                                                    <li>
                                                        <button
                                                            type="button"
                                                            class="tech-tag tech-tag-btn"
                                                            title=move || format!("{}{}", copy(lang.get()).tech_filter_prefix, tech_for_title)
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
                                                referrerpolicy="no-referrer"
                                                class="btn btn-secondary"
                                            >
                                                {move || copy(lang.get()).dialog_open_repo}
                                            </a>
                                        }
                                    })}
                                    {releases.map(|url| {
                                        view! {
                                            <a
                                                href=url
                                                target="_blank"
                                                rel="noopener noreferrer"
                                                referrerpolicy="no-referrer"
                                                class="btn btn-secondary"
                                            >
                                                {move || copy(lang.get()).dialog_open_releases}
                                            </a>
                                        }
                                    })}
                                    {demo.map(|url| {
                                        view! {
                                            <a
                                                href=url
                                                target="_blank"
                                                rel="noopener noreferrer"
                                                referrerpolicy="no-referrer"
                                                class="btn btn-primary"
                                            >
                                                {move || copy(lang.get()).dialog_open_demo}
                                            </a>
                                        }
                                    })}
                                    {(!has_links).then(|| {
                                        view! {
                                            <span class="inline-note">
                                                {move || copy(lang.get()).dialog_no_links}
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
                                        {move || copy(lang.get()).dialog_copy_link}
                                    </button>
                                    <button
                                        type="button"
                                        class="btn btn-ghost"
                                        on:click=close_now
                                    >
                                        {move || copy(lang.get()).close}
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
                                    aria-label=move || copy(lang.get()).dialog_close_note_aria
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
                                                referrerpolicy="no-referrer"
                                                class="btn btn-primary"
                                            >
                                                {move || copy(lang.get()).dialog_read_article}
                                            </a>
                                        }
                                    })}
                                    {(!has_url).then(|| {
                                        view! {
                                            <span class="inline-note">
                                                {move || copy(lang.get()).dialog_no_article_link}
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
                                        {move || copy(lang.get()).dialog_copy_link}
                                    </button>
                                    <button
                                        type="button"
                                        class="btn btn-ghost"
                                        on:click=close_now
                                    >
                                        {move || copy(lang.get()).close}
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
