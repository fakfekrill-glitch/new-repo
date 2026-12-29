use crate::i18n::copy;
use crate::models::{Capability, Lang, LoadState, PortfolioData};
use leptos::prelude::*;

#[component]
pub fn CapabilitiesSection(
    data_state: Signal<LoadState<PortfolioData>>,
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
                    <h2 class="section-title">{move || copy(lang.get()).cap_title}</h2>
                    <p class="section-lead">{move || copy(lang.get()).cap_lead}</p>
                </div>

                {move || match data_state.get() {
                    LoadState::Loading => view! {
                        <div class="state-panel" role="status" aria-live="polite">
                            <p class="state-title">{move || copy(lang.get()).cap_loading_title}</p>
                            <p class="state-desc">{move || copy(lang.get()).cap_loading_desc}</p>
                        </div>
                    }.into_any(),
                    LoadState::Error(_) => view! {
                        <div class="state-panel" role="status">
                            <p class="state-title">{move || copy(lang.get()).cap_error_title}</p>
                            <p class="state-desc">{move || copy(lang.get()).cap_error_desc}</p>
                        </div>
                    }.into_any(),
                    LoadState::Loaded(_) => {
                        let list = items();
                        if list.is_empty() {
                            return view! {
                                <div class="state-panel" role="status">
                                    <p class="state-title">{move || copy(lang.get()).cap_empty_title}</p>
                                    <p class="state-desc">{move || copy(lang.get()).cap_empty_desc}</p>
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
                                                    aria-label=move || copy(lang.get()).cap_tags_aria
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
                                                                let tech_for_title = tech_label.clone();
                                                                view! {
                                                                    <li>
                                                                        <button
                                                                            type="button"
                                                                            class="tech-tag tech-tag-btn"
                                                                            title=move || format!("{}{}", copy(lang.get()).tech_filter_prefix, tech_for_title)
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
