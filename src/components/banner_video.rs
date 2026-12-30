use crate::i18n::copy;
use crate::models::Lang;
use leptos::html;
use leptos::prelude::*;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};

struct VideoListeners {
    observer: Option<web_sys::IntersectionObserver>,
    doc: Option<web_sys::Document>,
    _io_cb: Closure<dyn FnMut(js_sys::Array)>,
    vis_cb: Closure<dyn FnMut()>,
}

impl Drop for VideoListeners {
    fn drop(&mut self) {
        if let Some(ref obs) = self.observer {
            obs.disconnect();
        }
        if let Some(ref doc) = self.doc {
            let _ = doc.remove_event_listener_with_callback(
                "visibilitychange",
                self.vis_cb.as_ref().unchecked_ref(),
            );
        }
    }
}

fn prefers_reduced_motion() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
        .map(|mql| mql.matches())
        .unwrap_or(false)
}

fn prefers_save_data() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let nav: JsValue = window.navigator().into();
    let Ok(conn) = js_sys::Reflect::get(&nav, &JsValue::from_str("connection")) else {
        return false;
    };
    if conn.is_null() || conn.is_undefined() {
        return false;
    }
    js_sys::Reflect::get(&conn, &JsValue::from_str("saveData"))
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

fn is_document_hidden() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .map(|d| d.hidden())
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
    let figure_ref = NodeRef::<html::Figure>::new();
    let auto_allowed = !prefers_reduced_motion() && !prefers_save_data();
    let (is_playing, set_is_playing) = signal(false);
    let user_paused = StoredValue::new_local(Rc::new(Cell::new(!auto_allowed)));
    let in_view = StoredValue::new_local(Rc::new(Cell::new(false)));
    let listeners = StoredValue::new_local(None::<VideoListeners>);

    Effect::new(move |_| {
        let Some(video) = video_ref.get() else {
            return;
        };
        let Some(figure) = figure_ref.get() else {
            return;
        };
        if !auto_allowed {
            let _ = video.pause();
            set_is_playing.set(false);
            listeners.set_value(None);
            return;
        }

        video.set_muted(true);

        let user_paused_io = user_paused.get_value();
        let in_view_io = in_view.get_value();
        let video_io = video.clone();

        let io_cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
            let Some(entry) = entries
                .get(0)
                .dyn_into::<web_sys::IntersectionObserverEntry>()
                .ok()
            else {
                return;
            };
            let visible = entry.is_intersecting();
            in_view_io.set(visible);
            if visible && !user_paused_io.get() && !is_document_hidden() {
                video_io.set_muted(true);
                let _ = video_io.play();
            } else {
                let _ = video_io.pause();
            }
        });

        let observer_opt = web_sys::IntersectionObserver::new(io_cb.as_ref().unchecked_ref()).ok();
        if let Some(ref observer) = observer_opt {
            let el: &web_sys::Element = figure.as_ref();
            observer.observe(el);
        }

        let user_paused_vis = user_paused.get_value();
        let in_view_vis = in_view.get_value();
        let video_vis = video.clone();
        let vis_cb = Closure::<dyn FnMut()>::new(move || {
            if is_document_hidden() {
                let _ = video_vis.pause();
            } else if in_view_vis.get() && !user_paused_vis.get() {
                video_vis.set_muted(true);
                let _ = video_vis.play();
            }
        });

        let doc_opt = web_sys::window().and_then(|w| w.document());
        if let Some(ref doc) = doc_opt {
            let _ = doc.add_event_listener_with_callback(
                "visibilitychange",
                vis_cb.as_ref().unchecked_ref(),
            );
        }

        listeners.set_value(Some(VideoListeners {
            observer: observer_opt,
            doc: doc_opt,
            _io_cb: io_cb,
            vis_cb,
        }));
    });

    let on_toggle = move |_| {
        let Some(video) = video_ref.get() else {
            return;
        };
        if video.paused() {
            user_paused.get_value().set(false);
            video.set_muted(true);
            let _ = video.play();
            set_is_playing.set(true);
        } else {
            user_paused.get_value().set(true);
            let _ = video.pause();
            set_is_playing.set(false);
        }
    };

    let preload = if prefers_save_data() {
        "none"
    } else {
        "metadata"
    };

    let figure_class = if compact {
        "project-media project-video-wrap dialog-media"
    } else {
        "project-media project-video-wrap"
    };

    view! {
        <figure node_ref=figure_ref class=figure_class>
            <video
                node_ref=video_ref
                src=src
                poster=poster
                width="960"
                height="540"
                muted=true
                loop=true
                playsinline=true
                preload=preload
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
