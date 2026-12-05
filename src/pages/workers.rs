use crate::components::PageHead;
use crate::util::{use_ap, ApExt};
use leptos::prelude::*;
use leptos_meta::Title;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen(module = "/public/js/workers-loader.js")]
extern "C" {
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = mountStudio)]
    fn mount_studio(host: web_sys::Element, context: String);
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = unmountStudio)]
    fn unmount_studio(host: web_sys::Element);
}

/// The JS workspace owns ephemeral source/models only after hydration. Source is never in SSR.
#[component]
pub fn WorkersPage() -> impl IntoView {
    let app = use_ap();
    let host = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        let ctx = app.ctx();
        #[cfg(feature = "hydrate")]
        if let Some(host) = host.get() {
            mount_studio(host.into(), serde_json::to_string(&ctx).unwrap_or_default());
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = ctx;
    });
    on_cleanup(move || {
        #[cfg(feature = "hydrate")]
        if let Some(host) = host.get_untracked() {
            unmount_studio(host.into());
        }
    });
    view! {
        <Title text="Workers Studio · FlareArc"/>
        <div class="ws-page">
            <PageHead title="Workers Studio" sub="Write. Connect. Deploy."/>
            <div node_ref=host class="ws-studio" aria-label="Workers Studio workspace">
                <div class="ws-loading" role="status">"Loading your Cloudflare workspace…"</div>
            </div>
        </div>
    }
}
