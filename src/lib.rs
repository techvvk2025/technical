#![recursion_limit = "256"]

pub mod api;
pub mod apps;
pub mod app;
pub mod browser;
pub mod components;
pub mod pages;
pub mod state;
pub mod event_visual;
pub mod ho_so;
pub mod nang_luong;
pub mod sua_chua;
pub mod tool;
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
        crate::browser::reload_after_crash();
    }));
    leptos::mount::hydrate_body(App);
    crate::browser::mark_hydrated();
    crate::browser::watch_sticky_heads();
}