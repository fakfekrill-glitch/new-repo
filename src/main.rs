mod app;
mod components;
mod i18n;
mod models;
mod state;

use app::App;
use leptos::prelude::mount_to_body;

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
