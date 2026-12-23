mod app;
mod components;
mod engine;
mod pages;
mod routes;
mod topics;

use app::App;
use leptos::prelude::*;

fn main() {
    #[cfg(debug_assertions)]
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
