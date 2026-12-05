//! FlareArc: Connect. Control. Simplify.
//!
//! One crate, two targets: native server (`ssr`) and WebAssembly hydration (`hydrate`).
//! `logic` and `model` are pure and shared. Everything that touches credentials lives in
//! `server` and is compiled out of the WASM bundle.

#![recursion_limit = "1024"]

pub mod api;
pub mod app;
pub mod assets;
pub mod cloud_deploy;
pub mod components;
pub mod d1;
pub mod drive;
pub mod i18n;
pub mod logic;
pub mod model;
pub mod onboarding;
pub mod pages;
pub mod readiness;
pub mod util;
pub mod version;

#[cfg(feature = "ssr")]
pub mod server;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(app::App);
    if let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    {
        let _ = el.set_attribute("data-hydrated", "1");
    }
}
