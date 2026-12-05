#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen(module = "/public/js/onboarding-loader.js")]
extern "C" {
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = renderGuidance)]
    fn render_guidance(value: String);
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = stopGuidance)]
    fn stop_guidance();
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = retryGuidance)]
    fn retry_guidance();
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = guidanceHelpFocus)]
    fn guidance_help_focus(open: bool);
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = guidanceDialogBusy)]
    fn guidance_dialog_busy() -> bool;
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
