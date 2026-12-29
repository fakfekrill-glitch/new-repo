use leptos::prelude::*;

#[component]
pub fn Footer(brand_name: Signal<String>) -> impl IntoView {
    view! {
        <footer class="site-footer">
            <div class="container footer-inner">
                <div class="footer-meta">
                    <p class="footer-brand">{move || brand_name.get()}</p>
                    <p class="footer-note">
                        "Made with Rust + Leptos CSR (WebAssembly)"
                    </p>
                </div>
            </div>
        </footer>
    }
}
