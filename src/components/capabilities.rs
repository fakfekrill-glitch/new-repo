use crate::models::{Capability, Lang, LoadState, PortfolioData};
use leptos::prelude::*;

#[component]
pub fn CapabilitiesSection(
    data_state: ReadSignal<LoadState<PortfolioData>>,
    on_pick_tech: Callback<String>,
    lang: ReadSignal<Lang>,
) -> impl IntoView {
    let items = move || -> Vec<Capability> {
        match data_state.get() {
            LoadState::Loaded(data) => data.capabilities,
            _ => Vec::new(),
        }
    };

    view! {
        <section id="kemampuan" class="section" data-reveal="">
            <div class="container capabilities-layout">
                <div class="capabilities-intro">
                    <span class="section-index">"02"</span>
                    <h2 class="section-title">
                        {move || if lang.get().is_en() { "Core Capabilities" } else { "Fokus Kemampuan" }}
                    </h2>
                    <p class="section-lead">
                        {move || if lang.get().is_en() {
                            "Technical focus areas grouped as a working index so recruiters or collaborators can quickly assess stack fit. Click any technology tag to filter related projects."
                        } else {
                            "Pengelompokan area teknis ini disusun sebagai indeks kerja agar perekrut atau kolaborator cepat menilai kesesuaian stack. Klik salah satu label teknologi untuk menyaring proyek terkait."
                        }}
                    </p>
                </div>

                {move || match data_state.get() {
                    LoadState::Loading => view! {
                        <div class="state-panel" role="status" aria-live="polite">
                            <p class="state-title">
                                {move || if lang.get().is_en() { "Loading capabilities" } else { "Memuat daftar kemampuan" }}
                            </p>
                            <p class="state-desc">
                                {move || if lang.get().is_en() { "Fetching data from /projects.json." } else { "Data sedang diambil dari /projects.json." }}
                            </p>
                        </div>
                    }.into_any(),
                    LoadState::Error(_) => view! {
                        <div class="state-panel" role="status">
                            <p class="state-title">
                                {move || if lang.get().is_en() { "Capabilities unavailable" } else { "Indeks kemampuan belum tersedia" }}
                            </p>
                            <p class="state-desc">
                                {move || if lang.get().is_en() {
                                    "Capabilities appear automatically once /projects.json loads in the Projects section."
                                } else {
                                    "Daftar kemampuan akan tampil otomatis setelah /projects.json berhasil dimuat pada bagian Daftar Proyek."
                                }}
                            </p>
                        </div>
                    }.into_any(),
                    LoadState::Loaded(_) => {
                        let list = items();
                        if list.is_empty() {
                            return view! {
                                <div class="state-panel" role="status">
                                    <p class="state-title">
                                        {move || if lang.get().is_en() { "No capabilities listed yet" } else { "Belum ada area kemampuan" }}
                                    </p>
                                    <p class="state-desc">
                                        {move || if lang.get().is_en() {
                                            "Add entries to the capabilities array in public/projects.json."
                                        } else {
                                            "Tambahkan entri pada array capabilities di public/projects.json."
                                        }}
                                    </p>
                                </div>
                            }.into_any();
                        }
                        view! {
                            <ul class="capability-list">
                                {list
                                    .into_iter()
                                    .map(|cap| {
                                        view! {
                                            <li class="capability-row">
                                                <div class="capability-head">
                                                    <span class="capability-index">{cap.index}</span>
                                                    <h3 class="capability-name">{cap.area}</h3>
                                                </div>
                                                <p class="capability-desc">{cap.description}</p>
                                                <ul
                                                    class="tag-list"
                                                    aria-label=move || if lang.get().is_en() { "Related technologies" } else { "Teknologi terkait" }
                                                >
                                                    {cap.items
                                                        .into_iter()
                                                        .map(|tech| {
                                                            let tech_label = tech.clone();
                                                            if tech_label.starts_with('[') {
                                                                view! {
                                                                    <li class="tech-tag">{tech_label}</li>
                                                                }.into_any()
                                                            } else {
                                                                let title_id = format!("Cari proyek dengan {}", tech_label);
                                                                let title_en = format!("Filter projects with {}", tech_label);
                                                                view! {
                                                                    <li>
                                                                        <button
                                                                            type="button"
                                                                            class="tech-tag tech-tag-btn"
                                                                            title=move || if lang.get().is_en() { title_en.clone() } else { title_id.clone() }
                                                                            on:click=move |_| on_pick_tech.run(tech.clone())
                                                                        >
                                                                            {tech_label}
                                                                        </button>
                                                                    </li>
                                                                }.into_any()
                                                            }
                                                        })
                                                        .collect_view()}
                                                </ul>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        }.into_any()
                    }
                }}
            </div>
        </section>
    }
}
