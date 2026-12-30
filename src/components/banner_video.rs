use crate::i18n::copy;
use crate::models::Lang;
use leptos::html;
use leptos::prelude::*;

fn prefers_reduced_motion() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
        .map(|mql| mql.matches())
        .unwrap_or(false)
}

#[component]
pub fn BannerVideo(
    src: String,
    poster: Option<String>,
    alt: String,
    lang: ReadSignal<Lang>,
    #[prop(optional)] compact: bool,
) -> impl IntoView {
    let video_ref = NodeRef::<html::Video>::new();
    let (is_playing, set_is_playing) = signal(!prefers_reduced_motion());

    Effect::new(move |_| {
        let Some(video) = video_ref.get() else {
            return;
        };
        if prefers_reduced_motion() {
            let _ = video.pause();
            set_is_playing.set(false);
        } else {
            video.set_muted(true);
            let _ = video.play();
            set_is_playing.set(true);
        }
    });

    let on_toggle = move |_| {
        let Some(video) = video_ref.get() else {
            return;
        };
        if video.paused() {
            video.set_muted(true);
            let _ = video.play();
            set_is_playing.set(true);
        } else {
            let _ = video.pause();
            set_is_playing.set(false);
        }
    };

    let figure_class = if compact {
        "project-media project-video-wrap dialog-media"
    } else {
        "project-media project-video-wrap"
    };

    view! {
        <figure class=figure_class>
            <video
                node_ref=video_ref
                src=src
                poster=poster
                width="960"
                height="540"
                muted=true
                loop=true
                playsinline=true
                preload="metadata"
                aria-label=alt
                on:play=move |_| set_is_playing.set(true)
                on:pause=move |_| set_is_playing.set(false)
            ></video>
            <button
                type="button"
                class="video-toggle-btn"
                aria-pressed=move || if is_playing.get() { "true" } else { "false" }
                aria-label=move || {
                    let c = copy(lang.get());
                    if is_playing.get() {
                        c.video_pause_aria
                    } else {
                        c.video_play_aria
                    }
                }
                on:click=on_toggle
            >
                {move || {
                    let c = copy(lang.get());
                    if is_playing.get() { c.video_pause } else { c.video_play }
                }}
            </button>
        </figure>
    }
}
