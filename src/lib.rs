#![recursion_limit = "256"]

pub mod api;
pub mod apps;
pub mod app;
pub mod browser;
pub mod components;
pub mod pages;
pub mod state;
pub mod event_visual;
pub mod home;

// Code chỉ chạy phía server (database, đăng nhập...) nằm trong module này
#[cfg(feature = "ssr")]
pub mod server;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use crate::app::*;
    // Panic hook first, so a panic during hydration is also caught
    std::panic::set_hook(Box::new(|info| {
        console_error_panic_hook::hook(info);
        crate::browser::show_crash_banner();
    }));
    leptos::mount::hydrate_body(App);
    crate::browser::mark_hydrated();
}