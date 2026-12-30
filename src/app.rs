use crate::components::about::AboutSection;
use crate::components::capabilities::CapabilitiesSection;
use crate::components::contact::ContactSection;
use crate::components::footer::Footer;
use crate::components::header::Header;
use crate::components::hero::Hero;
use crate::components::notes::NotesSection;
use crate::components::project_dialog::ProjectDialog;
use crate::components::projects::ProjectsSection;
use crate::components::sakura::SakuraLayer;
use crate::i18n::{copy, localize_data};
use crate::models::{
    DialogContent, Lang, LoadState, PortfolioData, Profile, Project, TechnicalNote, ALL_CATEGORY,
};
use crate::state::{
    fetch_portfolio_data, load_initial_lang, read_location_hash, replace_location_hash,
    save_lang_preference, set_document_lang, set_document_title,
};
use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;

fn is_safe_slug(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 96
        && id
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'))
}

fn resolve_hash_target(data: &PortfolioData, hash: &str) -> Option<DialogContent> {
    if hash.len() > 128 {
        return None;
    }
    if let Some(id) = hash.strip_prefix("#proyek/") {
        if !is_safe_slug(id) {
            return None;
        }
        return data
            .projects
            .iter()
            .find(|p| p.id == id)
            .cloned()
            .map(DialogContent::Project);
    }
    if let Some(id) = hash.strip_prefix("#catatan/") {
        if !is_safe_slug(id) {
            return None;
        }
        return data
            .notes
            .iter()
            .find(|n| n.id == id)
            .cloned()
            .map(DialogContent::Note);
    }
    None
}

fn content_to_hash(content: &DialogContent) -> String {
    match content {
        DialogContent::Project(p) => format!("#proyek/{}", p.id),
        DialogContent::Note(n) => format!("#catatan/{}", n.id),
    }
}

fn sync_parallax_and_reveals(motion_enabled: bool) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };

    if let Some(root) = document.document_element() {
        let classes = root.class_list();
        if motion_enabled {
            let _ = classes.add_1("motion-on");
        } else {
            let _ = classes.remove_1("motion-on");
        }

        let max_scroll = (root.scroll_height() - root.client_height()).max(0) as f64;
        let ratio = if motion_enabled && max_scroll > 0.0 {
            (window.scroll_y().unwrap_or(0.0) / max_scroll).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if let Some(bg) = document.query_selector(".space-bg-img").ok().flatten() {
            let offset_px = ratio * -36.0;
            let _ = bg.set_attribute(
                "style",
                &format!("transform: translate3d(0, {:.2}px, 0) scale(1.07);", offset_px),
            );
        }
    }

    let vh = window
        .inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(900.0);

    for id in ["karya", "kemampuan", "catatan", "tentang", "kontak"] {
        if let Some(el) = document.get_element_by_id(id) {
            if !motion_enabled || el.get_bounding_client_rect().top() <= vh * 0.94 {
                let _ = el.class_list().add_1("is-visible");
            }
        }
    }
}

#[component]
pub fn App() -> impl IntoView {
    let (data_state, set_data_state) = signal(LoadState::<PortfolioData>::Loading);
    let (dialog_content, set_dialog_content) = signal::<Option<DialogContent>>(None);
    let (active_category, set_active_category) = signal(ALL_CATEGORY.to_string());
    let (search_query, set_search_query) = signal(String::new());
    let (motion_enabled, _set_motion_enabled) = signal(true);
    let (lang, set_lang) = signal(load_initial_lang());

    let localized_state = Memo::new(move |_| match data_state.get() {
        LoadState::Loaded(data) => LoadState::Loaded(localize_data(&data, lang.get())),
        LoadState::Loading => LoadState::Loading,
        LoadState::Error(err) => LoadState::Error(err),
    });

    let localized_dialog = Signal::derive(move || {
        let selected = dialog_content.get()?;
        if let LoadState::Loaded(data) = localized_state.get() {
            match selected {
                DialogContent::Project(p) => data
                    .projects
                    .into_iter()
                    .find(|item| item.id == p.id)
                    .map(DialogContent::Project),
                DialogContent::Note(n) => data
                    .notes
                    .into_iter()
                    .find(|item| item.id == n.id)
                    .map(DialogContent::Note),
            }
        } else {
            Some(selected)
        }
    });

    let load_data = move || {
        set_data_state.set(LoadState::Loading);
        spawn_local(async move {
            match fetch_portfolio_data().await {
                Ok(data) => {
                    let initial_hash = read_location_hash();
                    if let Some(target) = resolve_hash_target(&data, &initial_hash) {
                        set_dialog_content.set(Some(target));
                    }
                    set_data_state.set(LoadState::Loaded(data));
                }
                Err(err) => {
                    set_data_state.set(LoadState::Error(err));
                }
            }
        });
    };

    Effect::new(move |_| {
        load_data();
    });

    Effect::new(move |_| {
        let current_lang = lang.get();
        set_document_lang(current_lang.html_lang());
        set_active_category.set(ALL_CATEGORY.to_string());
        let name = match data_state.get() {
            LoadState::Loaded(data) => data.profile.name,
            _ => "Dalu Raziq Hidayatullah".to_string(),
        };
        set_document_title(&format!("{} | {}", name, copy(current_lang).title_suffix));
    });

    Effect::new(move |_| {
        let enabled = motion_enabled.get();
        let _ = data_state.get();
        sync_parallax_and_reveals(enabled);
    });

    let scroll_fx = window_event_listener(ev::scroll, move |_| {
        sync_parallax_and_reveals(motion_enabled.get_untracked());
    });
    let resize_fx = window_event_listener(ev::resize, move |_| {
        sync_parallax_and_reveals(motion_enabled.get_untracked());
    });
    let hash_listener = window_event_listener(ev::hashchange, move |_| {
        let LoadState::Loaded(data) = data_state.get_untracked() else {
            return;
        };
        let hash = read_location_hash();
        let next = resolve_hash_target(&data, &hash);
        if next.is_some() {
            set_dialog_content.set(next);
        } else if !hash.starts_with("#proyek/") && !hash.starts_with("#catatan/") {
            set_dialog_content.set(None);
        }
    });
    on_cleanup(move || {
        scroll_fx.remove();
        resize_fx.remove();
        hash_listener.remove();
    });

    let profile = Signal::derive(move || -> Option<Profile> {
        match localized_state.get() {
            LoadState::Loaded(data) => Some(data.profile),
            _ => None,
        }
    });

    let brand_name = Signal::derive(move || {
        profile
            .get()
            .map(|p| p.name)
            .unwrap_or_else(|| "Dalu Raziq Hidayatullah".to_string())
    });

    let monogram = Signal::derive(move || {
        profile
            .get()
            .map(|p| p.monogram)
            .unwrap_or_else(|| "DR".to_string())
    });

    let is_placeholder = Signal::derive(move || match localized_state.get() {
        LoadState::Loaded(data) => data.is_placeholder,
        _ => false,
    });

    let has_notes = Signal::derive(move || match localized_state.get() {
        LoadState::Loaded(data) => !data.notes.is_empty(),
        _ => false,
    });

    let on_select_project = Callback::new(move |project: Project| {
        let content = DialogContent::Project(project);
        let hash = content_to_hash(&content);
        let _ = replace_location_hash(Some(&hash));
        set_dialog_content.set(Some(content));
    });

    let on_select_note = Callback::new(move |note: TechnicalNote| {
        let content = DialogContent::Note(note);
        let hash = content_to_hash(&content);
        let _ = replace_location_hash(Some(&hash));
        set_dialog_content.set(Some(content));
    });

    let on_close_dialog = Callback::new(move |_| {
        let current_hash = read_location_hash();
        if current_hash.starts_with("#proyek/") || current_hash.starts_with("#catatan/") {
            let _ = replace_location_hash(None);
        }
        set_dialog_content.set(None);
    });

    let on_pick_tech = Callback::new(move |tech: String| {
        let current_hash = read_location_hash();
        if current_hash.starts_with("#proyek/") || current_hash.starts_with("#catatan/") {
            let _ = replace_location_hash(None);
        }
        set_dialog_content.set(None);
        set_active_category.set(ALL_CATEGORY.to_string());
        set_search_query.set(tech);
        if let Some(el) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("karya"))
        {
            el.scroll_into_view();
        }
    });

    let on_select_lang = Callback::new(move |next_lang: Lang| {
        save_lang_preference(next_lang.code());
        set_lang.set(next_lang);
    });

    let on_retry = Callback::new(move |_| {
        load_data();
    });

    let data_signal: Signal<LoadState<PortfolioData>> = localized_state.into();

    view! {
        <>
            <SakuraLayer motion_enabled=motion_enabled />

            <div class="app-shell">
                <a href="#konten-utama" class="skip-link">
                    {move || copy(lang.get()).skip_link}
                </a>

                <Header
                    brand_name=brand_name
                    _monogram=monogram
                    has_notes=has_notes
                    lang=lang
                    on_select_lang=on_select_lang
                />

                <main id="konten-utama" tabindex="-1">
                    <Hero
                        profile=profile
                        is_placeholder=is_placeholder
                        motion_enabled=motion_enabled
                        lang=lang
                    />
                    <ProjectsSection
                        data_state=data_signal
                        active_category=active_category
                        set_active_category=set_active_category
                        search_query=search_query
                        set_search_query=set_search_query
                        on_select_project=on_select_project
                        on_pick_tech=on_pick_tech
                        on_retry=on_retry
                        lang=lang
                    />
                    <CapabilitiesSection data_state=data_signal on_pick_tech=on_pick_tech lang=lang />
                    <NotesSection data_state=data_signal on_select_note=on_select_note lang=lang />
                    <AboutSection data_state=data_signal has_notes=has_notes lang=lang />
                    <ContactSection profile=profile has_notes=has_notes lang=lang />
                </main>

                <Footer brand_name=brand_name />

                <ProjectDialog
                    selected=localized_dialog
                    on_close=on_close_dialog
                    on_pick_tech=on_pick_tech
                    lang=lang
                />
            </div>
        </>
    }
}
