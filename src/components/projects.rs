use crate::components::banner_video::BannerVideo;
use crate::i18n::{copy, format_count};
use crate::models::{
    safe_http_url, safe_media_url, Lang, LoadState, PortfolioData, Project, ALL_CATEGORY,
};
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

#[component]
pub fn ProjectsSection(
    data_state: Signal<LoadState<PortfolioData>>,
    active_category: ReadSignal<String>,
    set_active_category: WriteSignal<String>,
    search_query: ReadSignal<String>,
    set_search_query: WriteSignal<String>,
    on_select_project: Callback<Project>,
    on_pick_tech: Callback<String>,
    on_retry: Callback<()>,
    lang: ReadSignal<Lang>,
) -> impl IntoView {
    let search_ref = NodeRef::<html::Input>::new();

    let key_handle = window_event_listener(ev::keydown, move |ev: web_sys::KeyboardEvent| {
        let key = ev.key();
        let is_ctrl_k = (ev.ctrl_key() || ev.meta_key()) && key.eq_ignore_ascii_case("k");
        let is_slash = key == "/" && !ev.ctrl_key() && !ev.meta_key() && !ev.alt_key();

        if !is_ctrl_k && !is_slash {
            return;
        }

        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if doc.query_selector("dialog[open]").ok().flatten().is_some() {
                return;
            }
            if is_slash {
                if let Some(active) = doc.active_element() {
                    let tag = active.tag_name();
                    let editable = active
                        .dyn_ref::<web_sys::HtmlElement>()
                        .map(|el| el.is_content_editable())
                        .unwrap_or(false);
                    if matches!(tag.as_str(), "INPUT" | "TEXTAREA" | "SELECT") || editable {
                        return;
                    }
                }
            }
        }

        if let Some(input) = search_ref.get_untracked() {
            ev.prevent_default();
            let _ = input.focus();
        }
    });
    on_cleanup(move || {
        key_handle.remove();
    });

    let categories = Memo::new(move |_| {
        let mut list = vec![ALL_CATEGORY.to_string()];
        if let LoadState::Loaded(data) = data_state.get() {
            for project in data.projects {
                if !list.contains(&project.category) {
                    list.push(project.category);
                }
            }
        }
        list
    });

    let total_projects = Memo::new(move |_| match data_state.get() {
        LoadState::Loaded(data) => data.projects.len(),
        _ => 0,
    });

    let filtered_projects = Memo::new(move |_| {
        let LoadState::Loaded(data) = data_state.get() else {
            return Vec::new();
        };
        let cat = active_category.get();
        let query = search_query.get().trim().to_lowercase();

        data.projects
            .into_iter()
            .filter(|project| {
                let matches_cat = cat == ALL_CATEGORY || project.category == cat;
                if !matches_cat {
                    return false;
                }
                if query.is_empty() {
                    return true;
                }
                project.title.to_lowercase().contains(&query)
                    || project.summary.to_lowercase().contains(&query)
                    || project.category.to_lowercase().contains(&query)
                    || project
                        .stack
                        .iter()
                        .any(|item| item.to_lowercase().contains(&query))
            })
            .collect::<Vec<_>>()
    });

    let reset_filters = move |_| {
        set_active_category.set(ALL_CATEGORY.to_string());
        set_search_query.set(String::new());
    };

    view! {
        <section id="karya" class="section" data-reveal="">
            <div class="container">
                <div class="section-head">
                    <span class="section-index">"01"</span>
                    <h2 class="section-title">
                        {move || copy(lang.get()).projects_title}
                    </h2>
                    <p class="section-lead">
                        {move || copy(lang.get()).projects_lead}
                    </p>
                </div>

                {move || match data_state.get() {
                    LoadState::Loading => view! {
                        <div class="state-panel" role="status" aria-live="polite">
                            <p class="state-title">
                                {move || copy(lang.get()).projects_loading_title}
                            </p>
                            <p class="state-desc">
                                {move || copy(lang.get()).projects_loading_desc}
                            </p>
                        </div>
                    }.into_any(),
                    LoadState::Error(message) => view! {
                        <div class="state-panel state-panel-error" role="alert">
                            <p class="state-title">
                                {move || copy(lang.get()).projects_error_title}
                            </p>
                            <p class="state-desc">{message}</p>
                            <button
                                type="button"
                                class="btn btn-secondary"
                                on:click=move |_| on_retry.run(())
                            >
                                {move || copy(lang.get()).retry}
                            </button>
                        </div>
                    }.into_any(),
                    LoadState::Loaded(_) => view! {
                        <div>
                            <div class="projects-toolbar">
                                <div
                                    class="filter-group"
                                    role="group"
                                    aria-label=move || copy(lang.get()).filter_aria
                                >
                                    {move || {
                                        categories
                                            .get()
                                            .into_iter()
                                            .map(|cat| {
                                                let cat_for_click = cat.clone();
                                                let cat_for_state = cat.clone();
                                                let cat_for_label = cat.clone();
                                                view! {
                                                    <button
                                                        type="button"
                                                        class="filter-btn"
                                                        aria-pressed=move || {
                                                            if active_category.get() == cat_for_state {
                                                                "true"
                                                            } else {
                                                                "false"
                                                            }
                                                        }
                                                        on:click=move |_| {
                                                            set_active_category.set(cat_for_click.clone());
                                                        }
                                                    >
                                                        {move || {
                                                            if cat_for_label == ALL_CATEGORY {
                                                                copy(lang.get()).filter_all.to_string()
                                                            } else {
                                                                cat_for_label.clone()
                                                            }
                                                        }}
                                                    </button>
                                                }
                                            })
                                            .collect_view()
                                    }}
                                </div>

                                <div class="search-field">
                                    <label for="project-search" class="field-label search-label-row">
                                        <span>{move || copy(lang.get()).search_label}</span>
                                        <kbd class="kbd-hint" aria-hidden="true">"/"</kbd>
                                    </label>
                                    <input
                                        id="project-search"
                                        node_ref=search_ref
                                        type="search"
                                        class="text-input"
                                        maxlength="120"
                                        aria-keyshortcuts="/ Control+k"
                                        placeholder=move || copy(lang.get()).search_placeholder
                                        prop:value=move || search_query.get()
                                        on:input=move |ev| {
                                            set_search_query.set(event_target_value(&ev));
                                        }
                                        on:keydown=move |ev: web_sys::KeyboardEvent| {
                                            if ev.key() == "Escape" && !search_query.get_untracked().is_empty() {
                                                ev.stop_propagation();
                                                set_search_query.set(String::new());
                                            }
                                        }
                                    />
                                </div>
                            </div>

                            <p class="results-count" role="status" aria-live="polite">
                                {move || format_count(lang.get(), filtered_projects.get().len(), total_projects.get())}
                            </p>

                            {move || {
                                let list = filtered_projects.get();
                                if total_projects.get() == 0 {
                                    return view! {
                                        <div class="state-panel" role="status" aria-live="polite">
                                            <p class="state-title">
                                                {move || copy(lang.get()).empty_data_title}
                                            </p>
                                            <p class="state-desc">
                                                {move || copy(lang.get()).empty_data_desc}
                                            </p>
                                            <button
                                                type="button"
                                                class="btn btn-secondary"
                                                on:click=move |_| on_retry.run(())
                                            >
                                                {move || copy(lang.get()).reload_data}
                                            </button>
                                        </div>
                                    }.into_any();
                                }

                                if list.is_empty() {
                                    return view! {
                                        <div class="state-panel" role="status" aria-live="polite">
                                            <p class="state-title">
                                                {move || copy(lang.get()).empty_filter_title}
                                            </p>
                                            <p class="state-desc">
                                                {move || copy(lang.get()).empty_filter_desc}
                                            </p>
                                            <button
                                                type="button"
                                                class="btn btn-secondary"
                                                on:click=reset_filters
                                            >
                                                {move || copy(lang.get()).reset_filters}
                                            </button>
                                        </div>
                                    }.into_any();
                                }

                                let featured_pos = list.iter().position(|p| p.featured);
                                let (featured_opt, rest) = match featured_pos {
                                    Some(idx) => {
                                        let mut others = list;
                                        let featured = others.remove(idx);
                                        (Some(featured), others)
                                    }
                                    None => (None, list),
                                };

                                view! {
                                    <div>
                                        {featured_opt.map(|project| {
                                            let p_click = project.clone();
                                            let releases_url = safe_http_url(&project.releases_url);
                                            let video_url = safe_media_url(&project.video_url);
                                            let poster_url = safe_media_url(&project.poster_url);
                                            let video_alt = project
                                                .video_alt
                                                .clone()
                                                .unwrap_or_else(|| project.title.clone());
                                            let media_url = safe_media_url(&project.image_url);
                                            let media_alt = project
                                                .image_alt
                                                .clone()
                                                .unwrap_or_else(|| project.title.clone());
                                            view! {
                                                <article class="featured-project interactive-surface" data-project-id=project.id.clone()>
                                                    <div class="featured-body">
                                                        <div class="project-meta-row">
                                                            <span class="project-idx">{project.index.clone()}</span>
                                                            <span>{project.category.clone()}</span>
                                                            <span>{project.year.clone()}</span>
                                                            {(!project.status_label.is_empty()).then(|| {
                                                                view! { <span class="placeholder-note">{project.status_label.clone()}</span> }
                                                            })}
                                                        </div>
                                                        <h3 class="featured-title">{project.title.clone()}</h3>
                                                        <p class="project-summary">{project.summary.clone()}</p>
                                                        {match video_url {
                                                            Some(v_src) => view! {
                                                                <BannerVideo
                                                                    src=v_src
                                                                    poster=poster_url
                                                                    alt=video_alt
                                                                    lang=lang
                                                                />
                                                            }.into_any(),
                                                            None => media_url.map(|src| {
                                                                view! {
                                                                    <figure class="project-media">
                                                                        <img
                                                                            src=src
                                                                            alt=media_alt
                                                                            width="1280"
                                                                            height="800"
                                                                            loading="lazy"
                                                                            decoding="async"
                                                                        />
                                                                    </figure>
                                                                }
                                                            }).into_any(),
                                                        }}
                                                    </div>

                                                    <div class="featured-aside">
                                                        <ul
                                                            class="tag-list"
                                                            aria-label=move || copy(lang.get()).stack_aria
                                                        >
                                                            {project
                                                                .stack
                                                                .iter()
                                                                .map(|item| {
                                                                    let tech_label = item.clone();
                                                                    let tech_val = item.clone();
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
                                                                                    on:click=move |_| on_pick_tech.run(tech_val.clone())
                                                                                >
                                                                                    {tech_label}
                                                                                </button>
                                                                            </li>
                                                                        }.into_any()
                                                                    }
                                                                })
                                                                .collect_view()}
                                                        </ul>
                                                        <div class="featured-cta-group">
                                                            <button
                                                                type="button"
                                                                class="btn btn-primary"
                                                                on:click=move |_| on_select_project.run(p_click.clone())
                                                            >
                                                                {move || copy(lang.get()).read_summary}
                                                            </button>
                                                            {releases_url.map(|url| view! {
                                                                <a
                                                                    href=url
                                                                    target="_blank"
                                                                    rel="noopener noreferrer"
                                                                    referrerpolicy="no-referrer"
                                                                    class="btn btn-secondary"
                                                                >
                                                                    {move || copy(lang.get()).dialog_open_releases}
                                                                </a>
                                                            })}
                                                        </div>
                                                    </div>
                                                </article>
                                            }
                                        })}

                                        {(!rest.is_empty()).then(|| {
                                            view! {
                                                <ul class="project-index-list">
                                                    {rest
                                                        .into_iter()
                                                        .map(|project| {
                                                            let p_click = project.clone();
                                                            let thumb_url = safe_media_url(&project.image_url);
                                                            let thumb_alt = project
                                                                .image_alt
                                                                .clone()
                                                                .unwrap_or_else(|| project.title.clone());
                                                            let row_class = if thumb_url.is_some() {
                                                                "project-row project-row-with-thumb"
                                                            } else {
                                                                "project-row"
                                                            };
                                                            view! {
                                                                <li class=row_class data-project-id=project.id.clone()>
                                                                    {thumb_url.map(|src| view! {
                                                                        <figure class="project-row-thumb">
                                                                            <img
                                                                                src=src
                                                                                alt=thumb_alt
                                                                                width="720"
                                                                                height="1440"
                                                                                loading="lazy"
                                                                                decoding="async"
                                                                            />
                                                                        </figure>
                                                                    })}
                                                                    <div class="project-row-main">
                                                                        <div class="project-meta-row">
                                                                            <span class="project-idx">{project.index.clone()}</span>
                                                                            <span>{project.category.clone()}</span>
                                                                            <span>{project.year.clone()}</span>
                                                                            {(!project.status_label.is_empty()).then(|| {
                                                                                view! { <span class="placeholder-note">{project.status_label.clone()}</span> }
                                                                            })}
                                                                        </div>
                                                                        <h3 class="project-row-title">{project.title.clone()}</h3>
                                                                        <p class="project-summary">{project.summary.clone()}</p>
                                                                    </div>

                                                                    <div class="project-row-actions">
                                                                        <button
                                                                            type="button"
                                                                            class="btn btn-secondary"
                                                                            on:click=move |_| on_select_project.run(p_click.clone())
                                                                        >
                                                                            {move || copy(lang.get()).view_details}
                                                                        </button>
                                                                    </div>
                                                                </li>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </ul>
                                            }
                                        })}
                                    </div>
                                }.into_any()
                            }}
                        </div>
                    }.into_any(),
                }}
            </div>
        </section>
    }
}
