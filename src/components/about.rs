use crate::models::{safe_media_url, Lang, LoadState, PortfolioData};
use leptos::prelude::*;

#[component]
pub fn AboutSection(
    data_state: ReadSignal<LoadState<PortfolioData>>,
    has_notes: Signal<bool>,
    lang: ReadSignal<Lang>,
) -> impl IntoView {
    view! {
        <section id="tentang" class="section" data-reveal="">
            <div class="container">
                <div class="about-sheet">
                    <div class="section-head">
                        <span class="section-index">
                            {move || if has_notes.get() { "04" } else { "03" }}
                        </span>
                        <h2 class="section-title">
                            {move || if lang.get().is_en() { "About & Experience" } else { "Tentang & Riwayat" }}
                        </h2>
                    </div>

                    {move || match data_state.get() {
                        LoadState::Loading => view! {
                            <div class="state-panel" role="status" aria-live="polite">
                                <p class="state-title">
                                    {move || if lang.get().is_en() { "Loading profile" } else { "Memuat profil" }}
                                </p>
                                <p class="state-desc">
                                    {move || if lang.get().is_en() {
                                        "Fetching biography and experience from /projects.json."
                                    } else {
                                        "Biografi dan riwayat sedang diambil dari /projects.json."
                                    }}
                                </p>
                            </div>
                        }.into_any(),
                        LoadState::Error(_) => view! {
                            <div class="state-panel" role="status">
                                <p class="state-title">
                                    {move || if lang.get().is_en() { "Profile unavailable" } else { "Profil belum tersedia" }}
                                </p>
                                <p class="state-desc">
                                    {move || if lang.get().is_en() {
                                        "Fix or reload /projects.json to display biography and experience."
                                    } else {
                                        "Perbaiki atau muat ulang /projects.json untuk menampilkan biografi dan riwayat."
                                    }}
                                </p>
                            </div>
                        }.into_any(),
                        LoadState::Loaded(data) => {
                            let profile = data.profile;
                            let avatar_url = safe_media_url(&profile.avatar_url);
                            let avatar_alt = profile
                                .avatar_alt
                                .unwrap_or_else(|| format!("Foto profil {}", profile.name));
                            let cv_href = safe_media_url(&profile.cv_url);
                            let cv_label = profile
                                .cv_label
                                .filter(|s| !s.trim().is_empty())
                                .unwrap_or_else(|| {
                                    if lang.get_untracked().is_en() {
                                        "Download CV (PDF)".to_string()
                                    } else {
                                        "Unduh CV (PDF)".to_string()
                                    }
                                });
                            let experience = data.experience;
                            view! {
                                <div class="about-layout">
                                    <div class="about-profile">
                                        <div class="avatar-frame">
                                            {match avatar_url {
                                                Some(src) => view! {
                                                    <img
                                                        class="avatar-img"
                                                        src=src
                                                        alt=avatar_alt
                                                        width="600"
                                                        height="750"
                                                        loading="lazy"
                                                        decoding="async"
                                                    />
                                                }.into_any(),
                                                None => view! {
                                                    <div
                                                        class="avatar-placeholder"
                                                        role="img"
                                                        aria-label=move || if lang.get().is_en() { "Profile photo placeholder with monogram initials" } else { "Placeholder foto profil dengan inisial monogram" }
                                                    >
                                                        <div>
                                                            <p class="avatar-initials">{profile.monogram}</p>
                                                            <p class="avatar-caption">
                                                                {move || if lang.get().is_en() { "[PROFILE PHOTO]" } else { "[FOTO PROFIL]" }}
                                                            </p>
                                                        </div>
                                                    </div>
                                                }.into_any(),
                                            }}
                                        </div>

                                        <div class="about-prose">
                                            {profile
                                                .bio_paragraphs
                                                .into_iter()
                                                .map(|paragraph| view! { <p>{paragraph}</p> })
                                                .collect_view()}

                                            {cv_href.map(|href| {
                                                let is_external = href.starts_with("http://") || href.starts_with("https://");
                                                if is_external {
                                                    view! {
                                                        <div class="cv-download-wrap">
                                                            <a
                                                                href=href
                                                                target="_blank"
                                                                rel="noopener noreferrer"
                                                                class="btn btn-secondary"
                                                            >
                                                                {format!("{} ↗", cv_label)}
                                                            </a>
                                                        </div>
                                                    }.into_any()
                                                } else {
                                                    view! {
                                                        <div class="cv-download-wrap">
                                                            <a href=href download=true class="btn btn-secondary">
                                                                {cv_label}
                                                            </a>
                                                        </div>
                                                    }.into_any()
                                                }
                                            })}
                                        </div>
                                    </div>

                                    <div class="experience-block">
                                        <h3 class="subsection-title">
                                            {move || if lang.get().is_en() { "Experience" } else { "Riwayat Pengalaman" }}
                                        </h3>
                                        {if experience.is_empty() {
                                            view! {
                                                <div class="state-panel" role="status">
                                                    <p class="state-title">
                                                        {move || if lang.get().is_en() { "No experience entries yet" } else { "Belum ada riwayat" }}
                                                    </p>
                                                    <p class="state-desc">
                                                        {move || if lang.get().is_en() {
                                                            "Add entries to the experience array in public/projects.json."
                                                        } else {
                                                            "Tambahkan entri pengalaman Anda pada array experience di public/projects.json."
                                                        }}
                                                    </p>
                                                </div>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <ol class="experience-list">
                                                    {experience
                                                        .into_iter()
                                                        .map(|exp| {
                                                            view! {
                                                                <li class="experience-item">
                                                                    <span class="experience-period">{exp.period}</span>
                                                                    <p class="experience-role">{exp.role}</p>
                                                                    <p class="experience-org">{exp.organization}</p>
                                                                    <p class="experience-summary">{exp.summary}</p>
                                                                </li>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </ol>
                                            }.into_any()
                                        }}
                                    </div>
                                </div>
                            }.into_any()
                        }
                    }}
                </div>
            </div>
        </section>
    }
}
