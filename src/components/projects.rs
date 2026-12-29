use crate::models::{safe_media_url, Lang, LoadState, PortfolioData, Project, ALL_CATEGORY};
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

#[component]
pub fn ProjectsSection(
    data_state: ReadSignal<LoadState<PortfolioData>>,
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
                        {move || if lang.get().is_en() { "Selected Work" } else { "Daftar Proyek" }}
                    </h2>
                    <p class="section-lead">
                        {move || if lang.get().is_en() {
                            "Filter by category, search keywords, or click a technology tag to narrow results. Select any project to open problem context, technical approach, and available links."
                        } else {
                            "Pilih kategori, ketik kata kunci, atau klik tag teknologi untuk menyaring karya. Klik salah satu proyek untuk membuka ringkasan masalah, pendekatan teknis, dan tautan yang tersedia."
                        }}
                    </p>
                </div>

                {move || match data_state.get() {
                    LoadState::Loading => view! {
                        <div class="state-panel" role="status" aria-live="polite">
                            <p class="state-title">
                                {move || if lang.get().is_en() { "Loading projects" } else { "Memuat daftar proyek" }}
                            </p>
                            <p class="state-desc">
                                {move || if lang.get().is_en() {
                                    "Fetching the latest data from /projects.json."
                                } else {
                                    "Aplikasi sedang mengambil data terbaru dari /projects.json."
                                }}
                            </p>
                        </div>
                    }.into_any(),
                    LoadState::Error(message) => view! {
                        <div class="state-panel state-panel-error" role="alert">
                            <p class="state-title">
                                {move || if lang.get().is_en() { "Failed to load project data" } else { "Gagal memuat data proyek" }}
                            </p>
                            <p class="state-desc">{message}</p>
                            <button
                                type="button"
                                class="btn btn-secondary"
                                on:click=move |_| on_retry.run(())
                            >
                                {move || if lang.get().is_en() { "Try again" } else { "Coba muat ulang" }}
                            </button>
                        </div>
                    }.into_any(),
                    LoadState::Loaded(_) => view! {
                        <div>
                            <div class="projects-toolbar">
                                <div
                                    class="filter-group"
                                    role="group"
                                    aria-label=move || if lang.get().is_en() { "Filter projects by category" } else { "Filter kategori proyek" }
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
                                                                if lang.get().is_en() {
                                                                    "All".to_string()
                                                                } else {
                                                                    "Semua".to_string()
                                                                }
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
                                        <span>
                                            {move || if lang.get().is_en() { "Search projects or stack" } else { "Cari proyek atau teknologi" }}
                                        </span>
                                        <kbd class="kbd-hint" aria-hidden="true">"/"</kbd>
                                    </label>
                                    <input
                                        id="project-search"
                                        node_ref=search_ref
                                        type="search"
                                        class="text-input"
                                        maxlength="120"
                                        aria-keyshortcuts="/ Control+k"
                                        placeholder=move || if lang.get().is_en() { "Example: KernelSU, WebUI, C" } else { "Contoh: KernelSU, WebUI, C" }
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
                                {move || {
                                    let shown = filtered_projects.get().len();
                                    let total = total_projects.get();
                                    if lang.get().is_en() {
                                        format!("Showing {} of {} projects", shown, total)
                                    } else {
                                        format!("Menampilkan {} dari {} proyek", shown, total)
                                    }
                                }}
                            </p>

                            {move || {
                                let list = filtered_projects.get();
                                if total_projects.get() == 0 {
                                    return view! {
                                        <div class="state-panel" role="status" aria-live="polite">
                                            <p class="state-title">
                                                {move || if lang.get().is_en() { "No projects in data file yet" } else { "Belum ada proyek di berkas data" }}
                                            </p>
                                            <p class="state-desc">
                                                {move || if lang.get().is_en() {
                                                    "Add at least one entry to the projects array in public/projects.json, then reload."
                                                } else {
                                                    "Tambahkan minimal satu objek proyek pada array projects di public/projects.json lalu muat ulang halaman."
                                                }}
                                            </p>
                                            <button
                                                type="button"
                                                class="btn btn-secondary"
                                                on:click=move |_| on_retry.run(())
                                            >
                                                {move || if lang.get().is_en() { "Reload data" } else { "Muat ulang data" }}
                                            </button>
                                        </div>
                                    }.into_any();
                                }

                                if list.is_empty() {
                                    return view! {
                                        <div class="state-panel" role="status" aria-live="polite">
                                            <p class="state-title">
                                                {move || if lang.get().is_en() { "No matching projects" } else { "Tidak ada proyek yang cocok" }}
                                            </p>
                                            <p class="state-desc">
                                                {move || if lang.get().is_en() {
                                                    "The current category and search term returned no results. Reset filters to view all entries."
                                                } else {
                                                    "Kombinasi kategori dan kata kunci saat ini tidak menghasilkan proyek. Reset filter untuk menampilkan kembali semua entri."
                                                }}
                                            </p>
                                            <button
                                                type="button"
                                                class="btn btn-secondary"
                                                on:click=reset_filters
                                            >
                                                {move || if lang.get().is_en() { "Reset filters" } else { "Reset filter" }}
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
                                            let media_url = safe_media_url(&project.image_url);
                                            let media_alt = project
                                                .image_alt
                                                .clone()
                                                .unwrap_or_else(|| format!("Tampilan {}", project.title));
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
                                                        {media_url.map(|src| {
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
                                                        })}
                                                    </div>

                                                    <div class="featured-aside">
                                                        <ul
                                                            class="tag-list"
                                                            aria-label=move || if lang.get().is_en() { "Project stack" } else { "Teknologi proyek" }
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
                                                                        let title_id = format!("Saring proyek dengan {}", tech_label);
                                                                        let title_en = format!("Filter projects with {}", tech_label);
                                                                        view! {
                                                                            <li>
                                                                                <button
                                                                                    type="button"
                                                                                    class="tech-tag tech-tag-btn"
                                                                                    title=move || if lang.get().is_en() { title_en.clone() } else { title_id.clone() }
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
                                                        <div>
                                                            <button
                                                                type="button"
                                                                class="btn btn-primary"
                                                                on:click=move |_| on_select_project.run(p_click.clone())
                                                            >
                                                                {move || if lang.get().is_en() { "Read project summary" } else { "Baca ringkasan proyek" }}
                                                            </button>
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
                                                            view! {
                                                                <li class="project-row" data-project-id=project.id.clone()>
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
                                                                            {move || if lang.get().is_en() { "View details" } else { "Lihat detail" }}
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
