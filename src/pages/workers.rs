use crate::components::PageHead;
use crate::i18n::t;
use crate::util::{use_ap, ApExt};
use leptos::prelude::*;
use leptos_meta::Title;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen(module = "/public/js/workers-loader.js")]
extern "C" {
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = mountStudio)]
    fn mount_studio(host: web_sys::Element, context: String, generation: u32);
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
        let generation = use_context::<crate::onboarding::OnboardingCtx>()
            .map(|c| c.generation.get())
            .unwrap_or(0);
        #[cfg(feature = "hydrate")]
        if let Some(host) = host.get() {
            mount_studio(
                host.into(),
                serde_json::to_string(&ctx).unwrap_or_default(),
                generation,
            );
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = (ctx, generation);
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
            <PageHead title=t("workers.title") sub=t("workers.sub") tooltip="tip.workers"/>
            <div node_ref=host class="ws-studio" aria-label=t("workers.workspace")>
                <div class="ws-loading" role="status">{t("workers.loading")}</div>
            </div>
        </div>
    }
}
