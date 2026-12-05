#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen(module = "/public/js/onboarding-loader.js")]
extern "C" {
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = renderGuidance)]
    fn render_guidance(value: String);
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = stopGuidance)]
    fn stop_guidance();
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = guidanceZonesChanged)]
    fn guidance_zones_changed();
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = retryGuidance)]
    fn retry_guidance();
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = guidanceHelpFocus)]
    fn guidance_help_focus(open: bool);
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = guidanceDialogBusy)]
    fn guidance_dialog_busy() -> bool;
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = configureContextHelp)]
    fn configure_context_help(json: String);
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = closeContextHelp)]
    fn close_context_help();
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = disposeContextHelp)]
    fn dispose_context_help();
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = enhanceContextHelp)]
    fn enhance_context_help(host: web_sys::Element);
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = releaseContextHelp)]
    fn release_context_help(host: web_sys::Element);
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = showContextManualAt)]
    fn show_context_manual_at(host: web_sys::Element, id: String);
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = focusManualDetail)]
    fn focus_manual_detail();
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = describeGuidanceField)]
    pub fn describe_guidance_field(host: web_sys::Element, id: String);
}
pub fn show(value: serde_json::Value) {
    #[cfg(feature = "hydrate")]
    render_guidance(value.to_string());
    #[cfg(not(feature = "hydrate"))]
    let _ = value;
}
pub fn stop() {
    #[cfg(feature = "hydrate")]
    stop_guidance();
}
pub fn dialog_busy() -> bool {
    #[cfg(feature = "hydrate")]
    {
        guidance_dialog_busy()
    }
    #[cfg(not(feature = "hydrate"))]
    {
        false
    }
}

pub fn retry() {
    #[cfg(feature = "hydrate")]
    retry_guidance();
}
pub fn help_focus(open: bool) {
    #[cfg(feature = "hydrate")]
    guidance_help_focus(open);
    #[cfg(not(feature = "hydrate"))]
    let _ = open;
}

pub fn configure_help(value: serde_json::Value) {
    #[cfg(feature = "hydrate")]
    configure_context_help(value.to_string());
    #[cfg(not(feature = "hydrate"))]
    let _ = value;
}
pub fn close_help() {
    #[cfg(feature = "hydrate")]
    close_context_help();
}
pub fn dispose_help() {
    #[cfg(feature = "hydrate")]
    dispose_context_help();
}
#[cfg(feature = "hydrate")]
pub fn enhance_help(host: web_sys::Element) {
    enhance_context_help(host);
}
#[cfg(feature = "hydrate")]
pub fn release_help(host: web_sys::Element) {
    release_context_help(host);
}

#[cfg(feature = "hydrate")]
pub fn manual_at(host: web_sys::Element, id: &'static str) {
    show_context_manual_at(host, id.into());
}
pub fn focus_manual() {
    #[cfg(feature = "hydrate")]
    focus_manual_detail();
}

pub fn zones_changed() {
    #[cfg(feature = "hydrate")]
    guidance_zones_changed();
}
