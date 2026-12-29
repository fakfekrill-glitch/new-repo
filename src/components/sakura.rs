use leptos::prelude::*;

const PETALS: [(u8, u8, u8, i8, u8, i16, u8); 14] = [
    // (left %, delay s, duration s, drift px, size px, rotate deg, opacity %)
    (6, 0, 17, 68, 10, 210, 58),
    (14, 5, 21, -48, 8, -190, 46),
    (23, 11, 19, 54, 9, 250, 52),
    (31, 3, 23, -62, 11, 180, 42),
    (39, 9, 16, 44, 7, -230, 50),
    (48, 1, 20, -38, 10, 280, 44),
    (56, 13, 18, 72, 8, -170, 56),
    (63, 7, 22, -55, 9, 240, 48),
    (71, 2, 19, 48, 11, -210, 52),
    (78, 10, 24, -64, 8, 260, 45),
    (84, 4, 17, 42, 10, -240, 60),
    (91, 12, 20, -52, 9, 200, 50),
    (10, 15, 22, 60, 7, 300, 44),
    (88, 8, 18, -44, 8, -280, 48),
];

#[component]
pub fn SakuraLayer(motion_enabled: ReadSignal<bool>) -> impl IntoView {
    view! {
        <Show when=move || motion_enabled.get()>
            <div class="sakura-layer" aria-hidden="true">
                {PETALS
                    .into_iter()
                    .map(|(x, delay, dur, drift, size, rot, alpha)| {
                        let style = format!(
                            "--x: {}%; --delay: -{}s; --dur: {}s; --drift: {}px; --size: {}px; --rot: {}deg; --alpha: {:.2};",
                            x,
                            delay,
                            dur,
                            drift,
                            size,
                            rot,
                            (alpha as f32) / 100.0
                        );
                        view! { <span class="sakura-petal" style=style></span> }
                    })
                    .collect_view()}
            </div>
        </Show>
    }
}
