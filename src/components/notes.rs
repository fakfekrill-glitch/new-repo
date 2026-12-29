use crate::models::{Lang, LoadState, PortfolioData, TechnicalNote};
use leptos::prelude::*;

#[component]
pub fn NotesSection(
    data_state: ReadSignal<LoadState<PortfolioData>>,
    on_select_note: Callback<TechnicalNote>,
    lang: ReadSignal<Lang>,
) -> impl IntoView {
    let notes = Memo::new(move |_| match data_state.get() {
        LoadState::Loaded(data) => data.notes,
        _ => Vec::new(),
    });

    view! {
        <Show when=move || !notes.get().is_empty()>
            <section id="catatan" class="section" data-reveal="">
                <div class="container">
                    <div class="section-head">
                        <span class="section-index">"03"</span>
                        <h2 class="section-title">
                            {move || if lang.get().is_en() { "Technical Notes" } else { "Catatan Teknis" }}
                        </h2>
                        <p class="section-lead">
                            {move || if lang.get().is_en() {
                                "Working notes covering POCO X3 Pro custom kernel builds, safe testing workflows, and KernelSU WebUI control design."
                            } else {
                                "Catatan kerja seputar build dan pengujian aman custom kernel POCO X3 Pro serta perancangan WebUI kontrol berbasis KernelSU."
                            }}
                        </p>
                    </div>

                    <ul class="notes-list">
                        {move || {
                            notes
                                .get()
                                .into_iter()
                                .map(|note| {
                                    let note_click = note.clone();
                                    view! {
                                        <li class="note-row" data-note-id=note.id.clone()>
                                            <div class="note-row-main">
                                                <div class="project-meta-row">
                                                    <span class="project-idx">{note.index.clone()}</span>
                                                    <span>{note.topic.clone()}</span>
                                                    <span>{note.date.clone()}</span>
                                                    {(!note.status_label.is_empty()).then(|| {
                                                        view! {
                                                            <span class="placeholder-note">{note.status_label.clone()}</span>
                                                        }
                                                    })}
                                                </div>
                                                <h3 class="note-row-title">{note.title.clone()}</h3>
                                                <p class="project-summary">{note.summary.clone()}</p>
                                            </div>
                                            <div class="note-row-actions">
                                                <button
                                                    type="button"
                                                    class="btn btn-secondary"
                                                    on:click=move |_| on_select_note.run(note_click.clone())
                                                >
                                                    {move || if lang.get().is_en() { "Read note" } else { "Baca catatan" }}
                                                </button>
                                            </div>
                                        </li>
                                    }
                                })
                                .collect_view()
                        }}
                    </ul>
                </div>
            </section>
        </Show>
    }
}
