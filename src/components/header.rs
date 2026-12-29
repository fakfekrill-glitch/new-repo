use crate::components::icons::{IconClose, IconMenu};
use crate::models::Lang;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;

fn build_nav_items(
    has_notes: bool,
    lang: Lang,
) -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    let en = lang.is_en();
    if has_notes {
        vec![
            ("01", "karya", if en { "Work" } else { "Karya" }, "#karya"),
            (
                "02",
                "kemampuan",
                if en { "Capabilities" } else { "Kemampuan" },
                "#kemampuan",
            ),
            (
                "03",
                "catatan",
                if en { "Notes" } else { "Catatan" },
                "#catatan",
            ),
            (
                "04",
                "tentang",
                if en { "About" } else { "Tentang" },
                "#tentang",
            ),
            (
                "05",
                "kontak",
                if en { "Contact" } else { "Kontak" },
                "#kontak",
            ),
        ]
    } else {
        vec![
            ("01", "karya", if en { "Work" } else { "Karya" }, "#karya"),
            (
                "02",
                "kemampuan",
                if en { "Capabilities" } else { "Kemampuan" },
                "#kemampuan",
            ),
            (
                "03",
                "tentang",
                if en { "About" } else { "Tentang" },
                "#tentang",
            ),
            (
                "04",
                "kontak",
                if en { "Contact" } else { "Kontak" },
                "#kontak",
            ),
        ]
    }
}

fn read_scroll_metrics(has_notes: bool) -> (f64, &'static str) {
    let Some(window) = web_sys::window() else {
        return (0.0, "");
    };
    let Some(document) = window.document() else {
        return (0.0, "");
    };

    let max_scroll = document
        .document_element()
        .map(|el| (el.scroll_height() - el.client_height()).max(0) as f64)
        .unwrap_or(0.0);
    let progress = if max_scroll > 0.0 {
        (window.scroll_y().unwrap_or(0.0) / max_scroll).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let mut active = "";
    for (_, id, _, _) in build_nav_items(has_notes, Lang::Id) {
        if let Some(el) = document.get_element_by_id(id) {
            if el.get_bounding_client_rect().top() <= 160.0 {
                active = id;
            }
        }
    }

    (progress, active)
}

#[component]
pub fn Header(
    brand_name: Signal<String>,
    _monogram: Signal<String>,
    has_notes: Signal<bool>,
    lang: ReadSignal<Lang>,
    on_toggle_lang: Callback<()>,
) -> impl IntoView {
    let (mobile_open, set_mobile_open) = signal(false);
    let (active_section, set_active_section) = signal("");
    let (scroll_progress, set_scroll_progress) = signal(0.0_f64);
    let menu_btn_ref = NodeRef::<html::Button>::new();

    let nav_items = Memo::new(move |_| build_nav_items(has_notes.get(), lang.get()));

    let sync_scroll = move || {
        let (progress, active) = read_scroll_metrics(has_notes.get_untracked());
        set_scroll_progress.set(progress);
        if active_section.get_untracked() != active {
            set_active_section.set(active);
        }
    };

    Effect::new(move |_| {
        let _ = has_notes.get();
        sync_scroll();
    });

    let scroll_handle = window_event_listener(ev::scroll, move |_| {
        sync_scroll();
    });
    let resize_handle = window_event_listener(ev::resize, move |_| {
        sync_scroll();
    });
    let escape_handle = window_event_listener(ev::keydown, move |ev: web_sys::KeyboardEvent| {
        if ev.key() == "Escape" && mobile_open.get_untracked() {
            set_mobile_open.set(false);
            if let Some(btn) = menu_btn_ref.get_untracked() {
                let _ = btn.focus();
            }
        }
    });
    on_cleanup(move || {
        scroll_handle.remove();
        resize_handle.remove();
        escape_handle.remove();
    });

    let close_mobile = move || {
        set_mobile_open.set(false);
    };

    view! {
        <>
            <header class="site-nav">
                <div class="container nav-inner">
                    <a
                        href="#beranda"
                        class="brand-link"
                        on:click=move |_| close_mobile()
                    >
                        <img
                            class="brand-logo-img"
                            src="/logo.svg"
                            alt=""
                            aria-hidden="true"
                            width="34"
                            height="34"
                            decoding="async"
                        />
                        <span>{move || brand_name.get()}</span>
                    </a>

                    <nav
                        class="nav-links-desktop"
                        aria-label=move || if lang.get().is_en() { "Primary navigation" } else { "Navigasi utama" }
                    >
                        {move || {
                            nav_items
                                .get()
                                .into_iter()
                                .map(|(_, id, label, href)| {
                                    view! {
                                        <a
                                            class="nav-link"
                                            href=href
                                            aria-current=move || {
                                                if active_section.get() == id {
                                                    Some("location")
                                                } else {
                                                    None
                                                }
                                            }
                                        >
                                            {label}
                                        </a>
                                    }
                                })
                                .collect_view()
                        }}
                    </nav>

                    <div class="nav-controls">
                        <button
                            type="button"
                            class="icon-btn lang-btn"
                            aria-label=move || {
                                if lang.get().is_en() {
                                    "Switch interface language to Indonesian"
                                } else {
                                    "Ganti bahasa antarmuka ke Inggris"
                                }
                            }
                            aria-pressed=move || if lang.get().is_en() { "true" } else { "false" }
                            on:click=move |_| on_toggle_lang.run(())
                        >
                            <span class=move || if !lang.get().is_en() { "lang-code is-active" } else { "lang-code" }>
                                "ID"
                            </span>
                            <span class="lang-sep" aria-hidden="true">"/"</span>
                            <span class=move || if lang.get().is_en() { "lang-code is-active" } else { "lang-code" }>
                                "EN"
                            </span>
                        </button>

                        <button
                            type="button"
                            class="icon-btn mobile-menu-btn"
                            node_ref=menu_btn_ref
                            aria-controls="mobile-nav-drawer"
                            aria-expanded=move || if mobile_open.get() { "true" } else { "false" }
                            aria-label=move || {
                                match (lang.get().is_en(), mobile_open.get()) {
                                    (true, true) => "Close navigation menu",
                                    (true, false) => "Open navigation menu",
                                    (false, true) => "Tutup menu navigasi",
                                    (false, false) => "Buka menu navigasi",
                                }
                            }
                            on:click=move |_| set_mobile_open.update(|open| *open = !*open)
                        >
                            {move || {
                                if mobile_open.get() {
                                    view! { <IconClose /> }.into_any()
                                } else {
                                    view! { <IconMenu /> }.into_any()
                                }
                            }}
                            <span>
                                {move || {
                                    match (lang.get().is_en(), mobile_open.get()) {
                                        (true, true) => "Close",
                                        (false, true) => "Tutup",
                                        (_, false) => "Menu",
                                    }
                                }}
                            </span>
                        </button>
                    </div>
                </div>

                <div
                    class="nav-progress"
                    aria-hidden="true"
                    style:transform=move || format!("scaleX({:.4})", scroll_progress.get())
                ></div>

                <div
                    id="mobile-nav-drawer"
                    class="mobile-drawer"
                    hidden=move || !mobile_open.get()
                >
                    <nav aria-label=move || if lang.get().is_en() { "Mobile navigation" } else { "Navigasi seluler" }>
                        <ul class="mobile-nav-list">
                            {move || {
                                nav_items
                                    .get()
                                    .into_iter()
                                    .map(|(idx, id, label, href)| {
                                        view! {
                                            <li>
                                                <a
                                                    class="mobile-nav-link"
                                                    href=href
                                                    aria-current=move || {
                                                        if active_section.get() == id {
                                                            Some("location")
                                                        } else {
                                                            None
                                                        }
                                                    }
                                                    on:click=move |_| close_mobile()
                                                >
                                                    <span>{label}</span>
                                                    <span class="mobile-nav-index">{idx}</span>
                                                </a>
                                            </li>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </ul>
                    </nav>
                </div>
            </header>

            <div
                class="mobile-backdrop"
                aria-hidden="true"
                hidden=move || !mobile_open.get()
                on:click=move |_| close_mobile()
            ></div>
        </>
    }
}
