use crate::models::{safe_media_url, Lang, Profile};
use leptos::html;
use leptos::prelude::*;

#[component]
pub fn Hero(
    profile: Signal<Option<Profile>>,
    is_placeholder: Signal<bool>,
    motion_enabled: ReadSignal<bool>,
    lang: ReadSignal<Lang>,
) -> impl IntoView {
    let card_ref = NodeRef::<html::Div>::new();
    let (tilt_style, set_tilt_style) = signal(String::new());

    let headline = move || {
        profile.get().map(|p| p.hero_headline).unwrap_or_else(|| {
            "Pengembangan custom kernel POCO X3 Pro dan kontrol perangkat berbasis KernelSU."
                .to_string()
        })
    };

    let summary = move || {
        profile.get().map(|p| p.hero_summary).unwrap_or_else(|| {
            "Berbasis di Surabaya, saya mengerjakan build serta pengujian custom kernel untuk POCO X3 Pro dan WebUI kontrol berbasis KernelSU untuk manajemen perangkat."
                .to_string()
        })
    };

    let name = move || {
        profile
            .get()
            .map(|p| p.name)
            .unwrap_or_else(|| "Dalu Raziq Hidayatullah".to_string())
    };

    let monogram = move || {
        profile
            .get()
            .map(|p| p.monogram)
            .unwrap_or_else(|| "DR".to_string())
    };

    let avatar_url = move || profile.get().and_then(|p| safe_media_url(&p.avatar_url));
    let avatar_alt = move || {
        profile.get().and_then(|p| p.avatar_alt).unwrap_or_else(|| {
            if lang.get().is_en() {
                format!("Profile photo of {}", name())
            } else {
                format!("Foto profil {}", name())
            }
        })
    };

    let role = move || {
        profile
            .get()
            .map(|p| p.role)
            .unwrap_or_else(|| "Developer Custom Kernel POCO X3 Pro".to_string())
    };

    let location = move || {
        profile
            .get()
            .map(|p| p.location)
            .unwrap_or_else(|| "Surabaya".to_string())
    };

    let availability = move || {
        profile
            .get()
            .map(|p| p.availability)
            .unwrap_or_else(|| "Lagi fokus ke custom kernel".to_string())
    };

    let on_pointer_move = move |ev: web_sys::PointerEvent| {
        if !motion_enabled.get_untracked() || ev.pointer_type() == "touch" {
            return;
        }
        let Some(card) = card_ref.get_untracked() else {
            return;
        };
        let rect = card.get_bounding_client_rect();
        if rect.width() <= 0.0 || rect.height() <= 0.0 {
            return;
        }
        let px = ((ev.client_x() as f64 - rect.left()) / rect.width()).clamp(0.0, 1.0);
        let py = ((ev.client_y() as f64 - rect.top()) / rect.height()).clamp(0.0, 1.0);
        let rot_y = (px - 0.5) * 7.0;
        let rot_x = (0.5 - py) * 7.0;

        set_tilt_style.set(format!(
            "--mx: {:.1}%; --my: {:.1}%; --rx: {:.2}deg; --ry: {:.2}deg; --sheen-opacity: 1;",
            px * 100.0,
            py * 100.0,
            rot_x,
            rot_y
        ));
    };

    let on_pointer_leave = move |_| {
        set_tilt_style.set(String::new());
    };

    Effect::new(move |_| {
        if !motion_enabled.get() {
            set_tilt_style.set(String::new());
        }
    });

    view! {
        <section id="beranda" class="hero-section">
            <div class="container hero-grid">
                <div class="hero-copy">
                    <h1 class="hero-title">{headline}</h1>
                    <p class="hero-summary">{summary}</p>

                    <div class="hero-actions">
                        <a href="#karya" class="btn btn-primary">
                            {move || if lang.get().is_en() { "View projects" } else { "Lihat daftar proyek" }}
                        </a>
                        <a href="#kontak" class="btn btn-secondary">
                            {move || if lang.get().is_en() { "Send message" } else { "Kirim pesan" }}
                        </a>
                    </div>

                    <div class="hero-meta-line">
                        <span class="hero-meta-label">
                            {move || if lang.get().is_en() { "Site stack: Rust + Leptos 0.8 (WASM)" } else { "Stack situs: Rust + Leptos 0.8 (WASM)" }}
                        </span>
                        <span class="hero-meta-label">
                            {move || if lang.get().is_en() { "Hosting target: Vercel CDN" } else { "Target hosting: Vercel CDN" }}
                        </span>
                    </div>
                </div>

                <div
                    class="hero-glass hero-interactive"
                    node_ref=card_ref
                    style=move || tilt_style.get()
                    on:pointermove=on_pointer_move
                    on:pointerleave=on_pointer_leave
                >
                    <div class="hero-portrait-frame">
                        {move || match avatar_url() {
                            Some(src) => view! {
                                <img
                                    class="hero-portrait-img"
                                    src=src
                                    alt=avatar_alt()
                                    width="640"
                                    height="480"
                                    fetchpriority="high"
                                    decoding="async"
                                />
                            }.into_any(),
                            None => view! {
                                <div
                                    class="hero-portrait-placeholder"
                                    role="img"
                                    aria-label=move || if lang.get().is_en() { "Large profile photo placeholder" } else { "Placeholder foto profil besar" }
                                >
                                    <span class="hero-portrait-initials">{monogram}</span>
                                    <span class="hero-portrait-caption">
                                        {move || if lang.get().is_en() { "[PROFILE PHOTO]" } else { "[FOTO PROFIL]" }}
                                    </span>
                                    <span class="hero-portrait-hint">
                                        {move || if lang.get().is_en() { "Set avatar_url in public/projects.json" } else { "Isi avatar_url di public/projects.json" }}
                                    </span>
                                </div>
                            }.into_any(),
                        }}
                    </div>

                    <div class="hero-identity-block">
                        <p class="hero-name">{name}</p>
                        <p class="hero-role">{role}</p>
                    </div>

                    <dl class="hero-specs">
                        <div class="hero-spec-item">
                            <dt>{move || if lang.get().is_en() { "Location" } else { "Lokasi" }}</dt>
                            <dd>{location}</dd>
                        </div>
                        <div class="hero-spec-item">
                            <dt>{move || if lang.get().is_en() { "Availability" } else { "Ketersediaan" }}</dt>
                            <dd>{availability}</dd>
                        </div>
                    </dl>

                    <Show when=move || is_placeholder.get()>
                        <p class="hero-notice">
                            <span class="placeholder-note">
                                {move || if lang.get().is_en() { "Placeholder sample" } else { "Contoh placeholder" }}
                            </span>
                            {move || if lang.get().is_en() {
                                " Name, photo, projects, and contact currently use placeholder values; JSON content stays in the language written in public/projects.json."
                            } else {
                                " Nama, foto, proyek, dan kontak saat ini memakai penanda sementara."
                            }}
                        </p>
                    </Show>
                </div>
            </div>
        </section>
    }
}
