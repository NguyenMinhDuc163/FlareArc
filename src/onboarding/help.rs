//! Reference help is independent of tour navigation and business evidence.
use super::{bridge, manual, registry, OnboardingCtx};
use crate::{
    components::{CopyBox, Icon},
    i18n::{t, ts},
    tx,
};
use leptos::prelude::*;
use leptos_router::hooks::use_location;

/// Derive a short, human-readable label from a Cloudflare docs URL.
/// e.g. "https://developers.cloudflare.com/workers/configuration/routing/workers-dev/"
///      → "workers / routing / workers-dev"
fn source_label(url: &str) -> String {
    let path = url
        .trim_start_matches("https://developers.cloudflare.com/")
        .trim_start_matches("https://github.com/NguyenMinhDuc163/FlareArc/")
        .trim_end_matches('/');
    // Take last 2–3 path segments, drop very generic ones
    let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    let skip_generic = [
        "get-started",
        "how-to",
        "setup",
        "reference",
        "blob",
        "main",
        "docs",
    ];
    let meaningful: Vec<&str> = parts
        .iter()
        .rev()
        .copied()
        .filter(|s| !skip_generic.contains(s))
        .take(3)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    if meaningful.is_empty() {
        parts
            .last()
            .copied()
            .unwrap_or("docs")
            .replace('-', " ")
            .to_string()
    } else {
        meaningful.join(" / ")
    }
}

#[component]
pub fn HelpTrigger(topic: &'static str) -> impl IntoView {
    let Some(help) = registry::field_help(topic) else {
        return ().into_any();
    };
    let host = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        #[cfg(feature = "hydrate")]
        if let Some(node) = host.get() {
            bridge::enhance_help(node.into());
        }
    });
    on_cleanup(move || {
        #[cfg(feature = "hydrate")]
        if let Some(node) = host.get_untracked() {
            bridge::release_help(node.into());
        }
    });
    view! {
        <div class="fa-context-source" data-help=help.id node_ref=host>
            <details class="fa-context-fallback">
                <summary class="fa-info-trigger" aria-label=move || tx!("help.help", topic=ts(help.title))><Icon name="info" small=true/></summary>
                <div class="fa-context-basic"><strong>{t(help.title)}</strong><p>{t(help.body)}</p>
                    {help.example.map(|key| view!{<code>{t(key)}</code>})}
                    {help.caution.map(|key| view!{<p>{t(key)}</p>})}
                    <a class="link" href=help.docs target="_blank" rel="noopener noreferrer">{t("help.docs")}</a>
                </div>
            </details>
            <span class="sr-only" data-help-description="">{t(help.tip)}</span>
        </div>
    }.into_any()
}

#[component]
pub fn ManualAction(
    #[prop(optional)] guide: &'static str,
    #[prop(optional)] recovery: bool,
) -> impl IntoView {
    let Some(ctx) = use_context::<OnboardingCtx>() else {
        return ().into_any();
    };
    let path = use_location().pathname;
    view! { {move || {
        let definition = if guide.is_empty() { manual::for_route(&path.get()) } else { manual::manual(guide) };
        definition.map(|definition| { let trigger=NodeRef::<leptos::html::Button>::new(); view! {
            <button node_ref=trigger type="button" class="btn btn--ghost btn--sm fa-manual-action" on:click=move |_| {
                if bridge::dialog_busy() && !ctx.help.get_untracked() {
                    #[cfg(feature="hydrate")]
                    if let Some(trigger)=trigger.get_untracked() { bridge::manual_at(trigger.into(),definition.id); }
                } else {ctx.open_manual(definition.id);}
            }>
                <Icon name="book" small=true/>{if recovery {t("help.manual")} else {t("help.setup")}}
            </button>
        }})
    }} }.into_any()
}

#[component]
pub fn ManualDetail(guide: &'static manual::ManualDef) -> impl IntoView {
    let ctx = use_context::<OnboardingCtx>();
    view! { <article class="fa-manual-detail" tabindex="-1" data-manual-detail=guide.id>
        <button type="button" class="btn btn--ghost btn--sm" on:click=move |_| if let Some(ctx)=ctx {ctx.manual.set(None)}><Icon name="arrow-left" small=true/>{t("help.back")}</button>
        <div class="fa-manual-title"><h3>{t(guide.title)}</h3></div>
        <p class="fa-manual-prerequisites"><b>{t("help.prerequisites")}</b>" · "{t(guide.prerequisites)}</p>
        {(!guide.native).then(||view!{<p class="fa-manual-limitation">{t("help.no_native")}</p>})}
        <ol class="fa-manual-steps">{guide.steps.iter().map(|key|view!{<li>{t(key)}</li>}).collect_view()}</ol>
        {guide.example.map(|key|view!{<div class="fa-manual-example"><p class="fa-context-meta">{t("help.example")}</p><CopyBox text=Signal::derive(move||ts(key)) label=t("common.copy")/></div>})}
        <h4>{t("help.verify")}</h4><p>{t(guide.verify)}</p>
        <h4>{t("help.limits")}</h4><p>{t(guide.limit)}</p><p>{t("help.recovery")}</p>
        <p class="fa-context-meta">{t("help.ui_variants")}</p>
        <div class="fa-manual-sources">
            <h4>{t("help.sources")}</h4>
            {guide.sources.iter().map(|url| {
                let label = source_label(url);
                view!{<a class="link" href=*url target="_blank" rel="noopener noreferrer">{label}</a>}
            }).collect_view()}
        </div>
        // F05 fix: Zero-Trust native goes to one.dash, others to dash.cloudflare.com
        {guide.native.then(|| {
            let href = if guide.anchor == "zero-trust" {
                "https://one.dash.cloudflare.com/"
            } else {
                "https://dash.cloudflare.com/"
            };
            view!{<a class="btn btn--secondary" href=href target="_blank" rel="noopener noreferrer"><Icon name="external" small=true/>{t("help.dashboard")}</a>}
        })}
        // F03 fix: use main branch instead of pinned commit
        {(!guide.native).then(||view!{<a class="link" href=move|| if crate::i18n::current()==crate::i18n::Lang::Vi {"https://github.com/NguyenMinhDuc163/FlareArc/blob/main/docs/README.vi.md"} else {"https://github.com/NguyenMinhDuc163/FlareArc/blob/main/README.md"} target="_blank" rel="noopener noreferrer">{t("help.operator_docs")}</a>})}
    </article> }
}

#[component]
pub fn ManualIndex(query: RwSignal<String>, route: Signal<String>) -> impl IntoView {
    let Some(ctx) = use_context::<OnboardingCtx>() else {
        return ().into_any();
    };
    view!{ <section class="fa-manual-index" aria-label=t("help.index")>
        <h3>{t("help.index")}</h3>
        <div class="fa-manual-index-list">{move || {
            let query=super::views::normalized(&query.get());let route=route.get();
            let mut guides:Vec<_>=manual::MANUALS.iter().filter(|guide| {
                if query.is_empty(){return guide.route==registry::canonical(&route);}
                let mut text=format!("{} {} {}",guide.id,guide.route,guide.anchor);
                for lang in [crate::i18n::Lang::En,crate::i18n::Lang::Vi] {
                    for key in [guide.title,guide.prerequisites,guide.limit].into_iter().chain(guide.steps.iter().copied()) {text.push(' ');text.push_str(crate::i18n::lookup(lang,key));}
                }
                super::views::normalized(&text).contains(&query)
            }).collect();
            guides.sort_by_key(|guide|guide.route!=registry::canonical(&route));
            if guides.is_empty(){return view!{<p class="muted">{t("help.empty")}</p>}.into_any();}
            guides.into_iter().map(|guide|view!{<button type="button" class="fa-manual-result" on:click=move |_|ctx.open_manual(guide.id)><span><b>{t(guide.title)}</b><small>{t(guide.prerequisites)}</small></span><Icon name="chevron-right" small=true/></button>}).collect_view().into_any()
        }}</div>
    </section> }.into_any()
}

/// Only translated public reference text crosses this boundary. No account/provider context.
pub fn presentation() -> serde_json::Value {
    let topics: serde_json::Map<String,serde_json::Value> = registry::HELP.iter().map(|help|(help.id.into(),serde_json::json!({
        "title":ts(help.title),"tip":ts(help.tip),"body":ts(help.body),"example":help.example.map(ts),"caution":help.caution.map(ts),"docs":help.docs,"manual":help.manual
    }))).collect();
    let manuals: serde_json::Map<String,serde_json::Value> = manual::MANUALS.iter().map(|guide|(guide.id.into(),serde_json::json!({
        "title":ts(guide.title),"prerequisites":ts(guide.prerequisites),"steps":guide.steps.iter().map(|key|ts(key)).collect::<Vec<_>>(),"verify":ts(guide.verify),"limit":ts(guide.limit),
        "sources":guide.sources.iter().map(|url|serde_json::json!({"url":url,"label":source_label(url)})).collect::<Vec<_>>(),
        "native":guide.native,"example":guide.example.map(ts),
        "dashboardHref":if guide.anchor=="zero-trust"{"https://one.dash.cloudflare.com/"}else{"https://dash.cloudflare.com/"}
    }))).collect();
    let labels: serde_json::Map<String, serde_json::Value> = [
        "help", "close", "docs", "manual", "back", "example", "verify",
    ]
    .into_iter()
    .map(|key| {
        (
            key.into(),
            serde_json::Value::String(ts(match key {
                "help" => "help.help",
                "close" => "help.close",
                "docs" => "help.docs",
                "manual" => "help.manual",
                "back" => "help.back",
                "example" => "help.example",
                _ => "help.verify",
            })),
        )
    })
    .collect();
    serde_json::json!({"topics":topics,"manuals":manuals,"labels":labels})
}
