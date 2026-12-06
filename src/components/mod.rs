//! Small UI kit shared by every page.

use crate::api::{detect_zone, diagnose_connection};
use crate::i18n::{srv, t, use_i18n, Lang};
use crate::logic::zonematch::Latest;
use crate::model::*;
use crate::tx;
use crate::util::*;
use leptos::prelude::*;

pub fn icon_paths(name: &str) -> &'static str {
    match name {
        "book" => {
            r#"<path d="M4 3h6a3 3 0 0 1 3 3v15a4 4 0 0 0-4-3H4z"/><path d="M20 3h-4a3 3 0 0 0-3 3v15a4 4 0 0 1 4-3h3z"/>"#
        }
        "arrow-left" => r#"<path d="m12 19-7-7 7-7"/><path d="M5 12h14"/>"#,
        "overview" => {
            r#"<rect width="7" height="9" x="3" y="3" rx="1"/><rect width="7" height="5" x="14" y="3" rx="1"/><rect width="7" height="9" x="14" y="12" rx="1"/><rect width="7" height="5" x="3" y="16" rx="1"/>"#
        }
        "tunnel" => {
            r#"<rect x="16" y="16" width="6" height="6" rx="1"/><rect x="2" y="16" width="6" height="6" rx="1"/><rect x="9" y="2" width="6" height="6" rx="1"/><path d="M5 16v-3a1 1 0 0 1 1-1h12a1 1 0 0 1 1 1v3"/><path d="M12 12V8"/>"#
        }
        "shield" => {
            r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9 12 2 2 4-4"/>"#
        }
        "policy" => {
            r#"<path d="m3 17 2 2 4-4"/><path d="m3 7 2 2 4-4"/><path d="M13 6h8"/><path d="M13 12h8"/><path d="M13 18h8"/>"#
        }
        "globe" => {
            r#"<circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/>"#
        }
        "mail" => r#"<rect x="3" y="5" width="18" height="14" rx="2"/><path d="m3 7 9 6 9-6"/>"#,
        "redirect" => r#"<path d="m15 14 5-5-5-5"/><path d="M4 20v-7a4 4 0 0 1 4-4h12"/>"#,
        "rocket" => {
            r#"<path d="M4.5 16.5c-1.5 1.26-2 5-2 5s3.74-.5 5-2c.71-.84.7-2.13-.09-2.91a2.18 2.18 0 0 0-2.91-.09z"/><path d="m12 15-3-3a22 22 0 0 1 2-3.95A12.88 12.88 0 0 1 22 2c0 2.72-.78 7.5-6 11a22.35 22.35 0 0 1-4 2z"/><path d="M9 12H4s.55-3.03 2-4c1.62-1.08 5 0 5 0"/><path d="M12 15v5s3.03-.55 4-2c1.08-1.62 0-5 0-5"/>"#
        }
        "terminal" => r#"<path d="m4 17 6-6-6-6"/><path d="M12 19h8"/>"#,
        "monitor" => {
            r#"<rect width="20" height="14" x="2" y="3" rx="2"/><path d="M8 21h8"/><path d="M12 17v4"/>"#
        }
        "laptop" => r#"<path d="M20 16V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v10"/><path d="M2 20h20"/>"#,
        "windows" => {
            r#"<path d="M3 5.5 10.5 4v7.5H3z"/><path d="M12 3.7 21 2v9.5h-9z"/><path d="M3 13h7.5v7.5L3 19z"/><path d="M12 13h9v9l-9-1.5z"/>"#
        }
        "settings" => {
            r#"<path d="M21 4h-7"/><path d="M10 4H3"/><path d="M21 12h-9"/><path d="M8 12H3"/><path d="M21 20h-5"/><path d="M12 20H3"/><path d="M14 2v4"/><path d="M8 10v4"/><path d="M16 18v4"/>"#
        }
        "plus" => r#"<path d="M5 12h14"/><path d="M12 5v14"/>"#,
        "x" => r#"<path d="M18 6 6 18"/><path d="m6 6 12 12"/>"#,
        "check" => r#"<path d="M20 6 9 17l-5-5"/>"#,
        "copy" => {
            r#"<rect width="13" height="13" x="9" y="9" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>"#
        }
        "trash" => {
            r#"<path d="M3 6h18"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6"/><path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/>"#
        }
        "edit" => r#"<path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"/>"#,
        "search" => r#"<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>"#,
        "refresh" => {
            r#"<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>"#
        }
        "eye" => {
            r#"<path d="M2 12s3-7 10-7 10 7 10 7-3 7-10 7-10-7-10-7Z"/><circle cx="12" cy="12" r="3"/>"#
        }
        "eye-off" => {
            r#"<path d="M9.88 9.88a3 3 0 1 0 4.24 4.24"/><path d="M10.73 5.08A10.43 10.43 0 0 1 12 5c7 0 10 7 10 7a13.16 13.16 0 0 1-1.67 2.68"/><path d="M6.61 6.61A13.526 13.526 0 0 0 2 12s3 7 10 7a9.74 9.74 0 0 0 5.39-1.61"/><path d="m2 2 20 20"/>"#
        }
        "external" => {
            r#"<path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>"#
        }
        "logout" => {
            r#"<path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><path d="m16 17 5-5-5-5"/><path d="M21 12H9"/>"#
        }
        "sun" => {
            r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/>"#
        }
        "moon" => r#"<path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>"#,
        "alert" => {
            r#"<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/><path d="M12 9v4"/><path d="M12 17h.01"/>"#
        }
        "info" => r#"<circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/>"#,
        "arrow-right" => r#"<path d="M5 12h14"/><path d="m12 5 7 7-7 7"/>"#,
        "arrow-up" => r#"<path d="m5 12 7-7 7 7"/><path d="M12 19V5"/>"#,
        "arrow-down" => r#"<path d="M12 5v14"/><path d="m19 12-7 7-7-7"/>"#,
        "chevron-left" => r#"<path d="m15 18-6-6 6-6"/>"#,
        "chevron-right" => r#"<path d="m9 18 6-6-6-6"/>"#,
        "lock" => {
            r#"<rect width="18" height="11" x="3" y="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>"#
        }
        "server" => {
            r#"<rect width="20" height="8" x="2" y="2" rx="2"/><rect width="20" height="8" x="2" y="14" rx="2"/><path d="M6 6h.01"/><path d="M6 18h.01"/>"#
        }
        "database" => {
            r#"<ellipse cx="12" cy="5" rx="9" ry="3"/><path d="M3 5v6c0 1.7 4 3 9 3s9-1.3 9-3V5"/><path d="M3 11v6c0 1.7 4 3 9 3s9-1.3 9-3v-6"/>"#
        }
        "upload" => r#"<path d="M12 16V4"/><path d="m7 9 5-5 5 5"/><path d="M5 20h14"/>"#,
        "bookmark" => r#"<path d="M6 3h12v18l-6-4-6 4z"/>"#,
        "cloud" => {
            r#"<path d="M17.5 19H7a5 5 0 1 1 1-9.9A7 7 0 0 1 21 12.5 3.5 3.5 0 0 1 17.5 19Z"/>"#
        }
        "table" => {
            r#"<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18M3 15h18M9 3v18"/>"#
        }
        "code" => r#"<path d="m8 9-3 3 3 3M16 9l3 3-3 3M14 5l-4 14"/>"#,
        "diagram" => {
            r#"<rect x="3" y="3" width="7" height="6" rx="1"/><rect x="14" y="15" width="7" height="6" rx="1"/><path d="M10 6h4a3 3 0 0 1 3 3v6"/>"#
        }
        "download" => r#"<path d="M12 3v12M7 10l5 5 5-5"/><path d="M5 21h14"/>"#,
        "link" => {
            r#"<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>"#
        }
        "activity" => r#"<path d="M22 12h-4l-3 9L9 3l-3 9H2"/>"#,
        "menu" => r#"<path d="M4 6h16"/><path d="M4 12h16"/><path d="M4 18h16"/>"#,
        "fullscreen" => {
            r#"<path d="M8 3H5a2 2 0 0 0-2 2v3"/><path d="M21 8V5a2 2 0 0 0-2-2h-3"/><path d="M3 16v3a2 2 0 0 0 2 2h3"/><path d="M16 21h3a2 2 0 0 0 2-2v-3"/>"#
        }
        "folder" => {
            r#"<path d="M3 6a2 2 0 0 1 2-2h5l2 2h7a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#
        }
        "folder-plus" => {
            r#"<path d="M3 6a2 2 0 0 1 2-2h5l2 2h7a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M12 10v6M9 13h6"/>"#
        }
        "file" => {
            r#"<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><path d="M14 2v6h6"/>"#
        }
        "clock" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>"#,
        "star" => {
            r#"<path d="m12 2 3.1 6.3 6.9 1-5 4.9 1.2 6.8-6.2-3.2L5.8 21 7 14.2 2 9.3l6.9-1z"/>"#
        }
        "heart" => {
            r#"<path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z"/>"#
        }
        "key" => {
            r#"<circle cx="7.5" cy="15.5" r="5.5"/><path d="m11.5 11.5 9-9M15 8l3 3M17 6l3 3"/>"#
        }
        "more" => {
            r#"<circle cx="5" cy="12" r="1" fill="currentColor"/><circle cx="12" cy="12" r="1" fill="currentColor"/><circle cx="19" cy="12" r="1" fill="currentColor"/>"#
        }
        "list" => {
            r#"<path d="M8 6h13M8 12h13M8 18h13"/><circle cx="3" cy="6" r="1" fill="currentColor"/><circle cx="3" cy="12" r="1" fill="currentColor"/><circle cx="3" cy="18" r="1" fill="currentColor"/>"#
        }
        "grid" => {
            r#"<rect x="3" y="3" width="7" height="7"/><rect x="14" y="3" width="7" height="7"/><rect x="3" y="14" width="7" height="7"/><rect x="14" y="14" width="7" height="7"/>"#
        }
        _ => "",
    }
}

#[component]
pub fn Icon(name: &'static str, #[prop(optional)] small: bool) -> impl IntoView {
    view! { <svg class=if small { "icon icon--sm" } else { "icon" } viewBox="0 0 24 24" aria-hidden="true" inner_html=icon_paths(name)></svg> }
}

/// Shared brand mark. The favicon is the canonical SVG so every surface stays consistent.
#[component]
pub fn Mark() -> impl IntoView {
    view! {
        <img class="mark" src=crate::assets::versioned("/favicon.svg") width="36" height="36" alt="" aria-hidden="true" draggable="false"/>
    }
}

#[component]
pub fn PageHead(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] sub: Signal<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <header class="page-head">
            <div>
                <h1>{move || title.get()}</h1>
                <p>{move || sub.get()}</p>
            </div>
            <div class="actions">{children.map(|c|c())}<crate::onboarding::GuideButton/></div>
        </header>
    }
}

#[component]
pub fn Badge(
    #[prop(into)] tone: String,
    #[prop(into)] text: Signal<String>,
    #[prop(optional)] live: bool,
) -> impl IntoView {
    let class = format!("badge badge--{tone}{}", if live { " dot-live" } else { "" });
    view! { <span class=class>{move || text.get()}</span> }
}

#[component]
pub fn SkeletonRows(#[prop(default = 5)] n: usize) -> impl IntoView {
    view! {
        <div class="sk-rows" role="status" aria-label=t("common.loading")>
            {(0..n).map(|i| view! { <span class="skeleton" style=format!("width:{}%", 92 - (i * 13) % 40)></span> }).collect_view()}
        </div>
    }
}

#[component]
pub fn EmptyState(
    icon: &'static str,
    #[prop(into)] title: Signal<String>,
    #[prop(into)] body: Signal<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="state">
            <div class="icon-box"><Icon name=icon/></div>
            <h3>{move || title.get()}</h3>
            <p>{move || body.get()}</p>
            <div class="actions">{children.map(|c|c())}<crate::onboarding::GuideButton/></div>
        </div>
    }
}

/// Error panel for one module. Permission problems get their own wording and a reconnect hint.
/// The message follows the language; text that came from Cloudflare is shown as received.
#[component]
pub fn ErrorState(
    err: AppError,
    #[prop(optional)] on_retry: Option<Callback<()>>,
    #[prop(optional)] manual: &'static str,
) -> impl IntoView {
    let access_not_enabled = matches!(&err, AppError::Forbidden(message) if message.contains("access.api.error.not_enabled"));
    let (icon, title_key) = match &err {
        AppError::Forbidden(_) if access_not_enabled => ("shield", "err.title.access_setup"),
        AppError::Forbidden(_) => ("lock", "err.title.forbidden"),
        AppError::RateLimited(_) => ("alert", "err.title.rate_limited"),
        AppError::NotFound(_) => ("search", "err.title.not_found"),
        _ => ("alert", "err.title.generic"),
    };
    let forbidden = matches!(err, AppError::Forbidden(_)) && !access_not_enabled;
    view! {
        <div class="state state--bad" role="alert">
            <div class="icon-box"><Icon name=icon/></div>
            <h3>{t(title_key)}</h3>
            <p>{move || if access_not_enabled { crate::i18n::ts("err.access_setup_hint") } else { err.text() }}</p>
            {forbidden.then(|| view! { <p>{t("err.forbidden_hint")}</p> })}
            <div class="actions">
                {on_retry.map(|r| view! { <button type="button" class="btn btn--secondary" on:click=move |_| r.run(())><Icon name="refresh" small=true/>{t("common.try_again")}</button> })}
                {forbidden.then(|| view! { <a class="btn btn--ghost" href="/settings">{t("common.open_settings")}</a> })}
                <crate::onboarding::ManualAction guide=manual recovery=true/>
                {access_not_enabled.then(|| view! { <a class="btn btn--ghost" href="https://one.dash.cloudflare.com/" target="_blank" rel="noopener noreferrer">{t("err.open_access_dashboard")}</a> })}
            </div>
        </div>
    }
}

#[component]
pub fn CopyButton(
    #[prop(into)] text: Signal<String>,
    #[prop(optional, into)] label: Option<Signal<String>>,
) -> impl IntoView {
    let done = RwSignal::new(false);
    let label: Signal<String> = label.unwrap_or_else(|| Signal::derive(t("common.copy")));
    view! {
        <button class="btn btn--icon" type="button" aria-label=move || label.get() title=move || label.get() on:click=move |_| {
            copy_text(text.get_untracked());
            done.set(true);
            later(1800, move || done.set(false));
        }>
            {move || if done.get() { view! { <Icon name="check"/> }.into_any() } else { view! { <Icon name="copy"/> }.into_any() }}
        </button>
    }
}

#[component]
pub fn CopyBox(
    #[prop(into)] text: Signal<String>,
    #[prop(optional, into)] label: Option<Signal<String>>,
) -> impl IntoView {
    let label: Signal<String> = label.unwrap_or_else(|| Signal::derive(t("common.copy_command")));
    view! {
        <div class="copybox">
            <pre tabindex="0"><code>{move || text.get()}</code></pre>
            <CopyButton text=text label=label/>
        </div>
    }
}

/// A right-hand panel. Closes on Escape, on the scrim and on the close button.
#[component]
pub fn Drawer(
    open: RwSignal<bool>,
    #[prop(into)] title: Signal<String>,
    #[prop(optional, into)] sub: Option<String>,
    #[prop(optional)] wide: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let panel = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        if open.get() {
            crate::onboarding::bridge::close_help();
            #[cfg(feature = "hydrate")]
            if let Some(el) = panel.get() {
                use wasm_bindgen::JsCast;
                let _ = el.unchecked_ref::<web_sys::HtmlElement>().focus();
            }
        }
    });
    let esc = window_event_listener(leptos::ev::keydown, move |e| {
        if open.get_untracked() && e.key() == "Escape" {
            open.set(false);
        }
    });
    on_cleanup(move || esc.remove());
    let children = StoredValue::new(children);
    view! {
        <Show when=move || open.get()>
            <div class="layer">
                <div class="layer__scrim" on:click=move |_| open.set(false)></div>
                <div class=if wide { "drawer drawer--wide" } else { "drawer" } role="dialog" aria-modal="true" aria-label=move || title.get() tabindex="-1" node_ref=panel>
                    <div class="drawer__head">
                        <div>
                            <h2>{move || title.get()}</h2>
                            {sub.clone().map(|s| view! { <p class="muted mono" style="font-size:13px;margin-top:6px">{s}</p> })}
                        </div>
                        <button type="button" class="btn btn--icon" aria-label=t("common.close_panel") on:click=move |_| open.set(false)><Icon name="x"/></button>
                    </div>
                    {children.with_value(|c| c())}
                </div>
            </div>
        </Show>
    }
}

/// Destructive or high-impact confirmation.
#[component]
pub fn Confirm(
    open: RwSignal<bool>,
    #[prop(into)] title: Signal<String>,
    #[prop(into)] confirm: Signal<String>,
    #[prop(optional)] danger: bool,
    #[prop(into)] pending: Signal<bool>,
    on_confirm: Callback<()>,
    #[prop(optional)] tour: &'static str,
    children: ChildrenFn,
) -> impl IntoView {
    Effect::new(move |_| {
        if open.get() {
            crate::onboarding::bridge::close_help();
        }
    });
    let esc = window_event_listener(leptos::ev::keydown, move |e| {
        if open.get_untracked() && e.key() == "Escape" {
            open.set(false);
        }
    });
    on_cleanup(move || esc.remove());
    let children = StoredValue::new(children);
    view! {
        <Show when=move || open.get()>
            <div class="layer">
                <div class="layer__scrim" on:click=move |_| open.set(false)></div>
                <div class="modal" role="alertdialog" aria-modal="true" aria-label=move || title.get()>
                    <h2>{move || title.get()}</h2>
                    <div class="stack">{children.with_value(|c| c())}</div>
                    <div class="modal__foot">
                        <button data-guide-cancel="" type="button" class="btn btn--secondary" on:click=move |_| open.set(false)>{t("common.cancel")}</button>
                        <button data-tour=tour type="button" class=if danger { "btn btn--danger" } else { "btn btn--primary" } disabled=move || pending.get() class:is-busy=move || pending.get() on:click=move |_| on_confirm.run(())>{move || confirm.get()}</button>
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn Field(
    #[prop(into)] label: Signal<String>,
    #[prop(optional, into)] hint: Option<Signal<String>>,
    #[prop(optional)] class: &'static str,
    #[prop(optional)] tour: &'static str,
    #[prop(optional)] help: &'static str,
    children: Children,
) -> impl IntoView {
    let topic = if help.is_empty() {
        if tour.ends_with(".name") {
            ""
        } else {
            tour
        }
    } else {
        help
    };
    view! {
        <div class=format!("field {class}") data-tour=(!tour.is_empty()).then_some(tour)>
            <div class="fa-field-label"><span class="label">{move || label.get()}</span><crate::onboarding::HelpTrigger topic=topic/></div>
            {children()}
            {hint.map(|h| view! { <span class="hint">{move || h.get()}</span> })}
        </div>
    }
}

#[component]
pub fn Toasts() -> impl IntoView {
    let app = use_app();
    view! {
        <div class="toasts" role="status" aria-live="polite">
            <For each=move || app.toasts.get() key=|t| t.id let:t>
                <div class=if t.ok { "toast toast--ok" } else { "toast toast--bad" }>
                    <Icon name=if t.ok { "check" } else { "alert" }/>
                    <span>{t.msg.clone()}</span>
                </div>
            </For>
        </div>
    }
}

/// Switches the interface language.
/// - `compact`: shows short code only (EN / VI) — for login bar
/// - `as_select`: native `<select>` dropdown — for Settings; scales to any number of languages
/// - `block`: stretches pill variant to full container width
/// The choice goes to a cookie only; it never touches the session.
#[component]
pub fn LangSwitcher(
    #[prop(optional)] compact: bool,
    #[prop(optional)] block: bool,
    #[prop(optional)] as_select: bool,
) -> impl IntoView {
    let i18n = use_i18n();
    if as_select {
        return view! {
            <select
                class="select"
                aria-label=t("lang.label")
                prop:value=move || i18n.lang.get().code()
                on:change=move |ev| {
                    let val = event_target_value(&ev);
                    for l in crate::i18n::Lang::ALL {
                        if l.code() == val { i18n.set(l); return; }
                    }
                }
            >
                {crate::i18n::Lang::ALL.into_iter().map(|l| view! {
                    <option value=l.code()>{l.native_name()}</option>
                }).collect_view()}
            </select>
        }.into_any();
    }
    let class = format!(
        "langsw{}{}",
        if compact { " langsw--compact" } else { "" },
        if block { " langsw--block" } else { "" }
    );
    view! {
        <div class=class role="group" aria-label=t("lang.label")>
            {crate::i18n::Lang::ALL.into_iter().map(|l| view! {
                <button
                    type="button"
                    class="langsw__opt"
                    lang=l.code()
                    aria-label=l.native_name()
                    title=l.native_name()
                    aria-pressed=move || (i18n.lang.get() == l).to_string()
                    on:click=move |_| i18n.set(l)
                >
                    <span class="langsw__short" aria-hidden="true">{l.short()}</span>
                    <span class="langsw__name">{l.native_name()}</span>
                </button>
            }).collect_view()}
        </div>
    }.into_any()
}


/// Compact Tag/Chip input — replaces textarea for email and domain lists.
///
/// Layout: chips (above, wrap) + single-line input (below, fixed height).
/// Chips area only appears when values exist — no empty space reserved.
///
/// Interaction:
/// - Enter adds a chip (prevents form submit)
/// - Backspace on empty field removes the last chip
/// - Pasting comma/whitespace/semicolon separated values adds multiple chips
/// - Duplicate values are silently ignored
/// - `validate`: optional fn returning `None` if valid, `Some(i18n_key)` if not
#[component]
pub fn TagInput(
    /// Reactive list of current values (source of truth)
    #[prop(into)] values: RwSignal<Vec<String>>,
    /// Placeholder text shown inside the input field
    #[prop(optional)] placeholder: &'static str,
    /// Optional validator: returns None if value is acceptable, Some(i18n_key) if not
    #[prop(optional)] validate: Option<fn(&str) -> Option<&'static str>>,
) -> impl IntoView {
    let input_val = RwSignal::new(String::new());
    let err_key: RwSignal<Option<&'static str>> = RwSignal::new(None);

    // Core add logic: normalise, deduplicate, validate, then push.
    let add_one = move |raw: String| {
        let v = raw.trim().to_ascii_lowercase();
        if v.is_empty() { return; }
        // silent dedup
        if values.with(|tags| tags.iter().any(|t| t == &v)) { return; }
        // optional format check
        if let Some(validator) = validate {
            if let Some(key) = validator(&v) {
                err_key.set(Some(key));
                return;
            }
        }
        values.update(|tags| tags.push(v));
        err_key.set(None);
    };

    // Commit the current input text, then clear it.
    let commit = move || {
        let raw = input_val.get_untracked();
        add_one(raw);
        input_val.set(String::new());
    };

    view! {
        <div class="tag-input">
            // Chips — only rendered when non-empty (no layout space when empty)
            <Show when=move || !values.get().is_empty()>
                <div class="tag-input__chips" role="list" aria-label=crate::i18n::ts("common.tags_aria")>
                    {move || values.get().into_iter().enumerate().map(|(i, tag)| {
                        let label = tag.clone();
                        view! {
                            <span class="tag-chip" role="listitem">
                                <span class="tag-chip__text">{tag}</span>
                                <button
                                    type="button"
                                    class="tag-chip__remove"
                                    aria-label=move || crate::i18n::tx!("common.remove_tag", value = label.clone())
                                    on:click=move |_| values.update(|v| { if i < v.len() { v.remove(i); } })
                                >"×"</button>
                            </span>
                        }
                    }).collect_view()}
                </div>
            </Show>

            // Single-line input — fixed height, matches FlareArc .input class
            <input
                class="input tag-input__field"
                type="text"
                placeholder=placeholder
                autocomplete="off"
                spellcheck="false"
                prop:value=move || input_val.get()
                on:input=move |e| {
                    let val = event_target_value(&e);
                    // Handle paste: if value contains delimiters, split into multiple chips
                    if val.contains(|c: char| c == ',' || c == '\n' || c == ';') {
                        for part in val.split(|c: char| c == ',' || c.is_whitespace() || c == ';') {
                            add_one(part.to_string());
                        }
                        input_val.set(String::new());
                    } else {
                        input_val.set(val);
                        err_key.set(None);
                    }
                }
                on:keydown=move |e: leptos::ev::KeyboardEvent| {
                    match e.key().as_str() {
                        "Enter" => {
                            e.prevent_default(); // never submit the parent form
                            commit();
                        }
                        "Backspace" if input_val.get_untracked().is_empty() => {
                            values.update(|v| { v.pop(); });
                        }
                        _ => {}
                    }
                }
            />

            // Inline validation error
            <Show when=move || err_key.get().is_some()>
                <p class="tag-input__error" role="alert">
                    {move || err_key.get().map(|k| crate::i18n::ts(k)).unwrap_or_default()}
                </p>
            </Show>
        </div>
    }
}

/// Zone dropdown for DNS and Rules. Reloads with the account.
#[component]
pub fn ZonePicker(
    zone: RwSignal<String>,
    zones: Resource<Result<Vec<ZoneInfo>, AppError>>,
) -> impl IntoView {
    let tour = if use_context::<crate::onboarding::OnboardingCtx>().is_some() {
        match leptos_router::hooks::use_location()
            .pathname
            .get_untracked()
            .as_str()
        {
            "/dns" => "dns.zone",
            "/rules" => "rules.zone",
            "/mail" => "mail.zone",
            _ => "zone.picker",
        }
    } else {
        "zone.picker"
    };
    view! {
        <Suspense fallback=|| view! { <span class="skeleton" style="width:200px;height:40px"></span> }>
            {move || zones.get().map(|r| match r {
                Ok(list) if list.is_empty() => view! { <span class="muted">{t("zone.none")}</span> }.into_any(),
                Ok(list) => view! {
                    <select data-tour=tour class="select" aria-label=t("zone.label") prop:value=move || zone.get() on:change=move |e| zone.set(event_target_value(&e))>
                        {list.into_iter().map(|z| { let id = z.id.clone(); let sel = id.clone(); view! { <option value=id selected=move || zone.get() == sel>{z.name}</option> } }).collect_view()}
                    </select>
                }.into_any(),
                Err(e) => view! { <span class="muted">{move || e.text()}</span> }.into_any(),
            })}
        </Suspense>
    }
}

/// Picks the first zone once the list is known and the current choice is empty or stale.
pub fn default_zone(zone: RwSignal<String>, zones: Resource<Result<Vec<ZoneInfo>, AppError>>) {
    Effect::new(move |_| {
        if let Some(Ok(list)) = zones.get() {
            let cur = zone.get_untracked();
            if !list.iter().any(|z| z.id == cur) {
                zone.set(list.first().map(|z| z.id.clone()).unwrap_or_default());
            }
        }
    });
}

/// Standard loading, error and success rendering for a resource.
pub fn load<T, F, V>(res: Resource<Result<T, AppError>>, rows: usize, render: F) -> impl IntoView
where
    T: Clone + Send + Sync + serde::Serialize + serde::de::DeserializeOwned + 'static,
    F: Fn(T) -> V + Send + Sync + 'static,
    V: IntoView + 'static,
{
    let render = std::sync::Arc::new(render);
    view! {
        <Suspense fallback=move || view! { <SkeletonRows n=rows/> }>
            {move || {
                let render = render.clone();
                res.get().map(move |r| match r {
                    Ok(v) => render(v).into_any(),
                    Err(e) => view! { <ErrorState err=e on_retry=Callback::new(move |_| res.refetch())/> }.into_any(),
                })
            }}
        </Suspense>
    }
}

// ------------------------------------------------------------------ zone detection

#[derive(Clone, PartialEq)]
enum Hint {
    Idle,
    Searching,
    Done(ZoneDetection),
    Failed(AppError),
}

/// Looks up the zone for a hostname as the user types (300 ms debounce) and shows what it found.
/// With `quiet`, a miss shows nothing (relative DNS names and private Access destinations are legitimate).
/// Only the newest answer counts, so a slow older reply can never overwrite a newer one.
/// `auto` picks the best zone for you; otherwise it offers a button when the page's zone differs.
/// Detection is read-only: it never creates anything.
#[component]
pub fn ZoneHint(
    #[prop(into)] hostname: Signal<String>,
    selected: RwSignal<String>,
    #[prop(optional)] auto: bool,
    #[prop(optional)] allow_url: bool,
    #[prop(optional)] quiet: bool,
) -> impl IntoView {
    let app = use_ap();
    let guidance = crate::onboarding::Tracker::new(app);
    let revision = RwSignal::new(0u32);
    #[cfg(feature = "hydrate")]
    {
        let refresh = window_event_listener(
            leptos::ev::Custom::<web_sys::Event>::new("flarearc-zones-changed"),
            move |_| revision.update(|n| *n += 1),
        );
        on_cleanup(move || refresh.remove());
    }
    let state = RwSignal::new(Hint::Idle);
    let latest = StoredValue::new(Latest::default());
    Effect::new(move |_| {
        let _ = revision.get();
        let h = hostname.get();
        // Reading the context subscribes to the account, so switching account restarts the lookup.
        let c = app.ctx();
        let proof = guidance.capture_action_for(&c.account);
        let id = latest.try_update_value(|l| l.next()).unwrap_or(0);
        if h.trim().is_empty() {
            state.set(Hint::Idle);
            return;
        }
        state.set(Hint::Searching);
        later(300, move || {
            if !latest.try_with_value(|l| l.is_current(id)).unwrap_or(false) {
                return;
            }
            leptos::task::spawn_local(async move {
                let r = detect_zone(c, h, allow_url).await;
                if !latest.try_with_value(|l| l.is_current(id)).unwrap_or(false) {
                    return;
                }
                match r {
                    Ok(d) => {
                        if auto {
                            if let Some(b) = &d.best {
                                if !d
                                    .candidates
                                    .iter()
                                    .any(|z| z.id == selected.get_untracked())
                                {
                                    selected.set(b.id.clone());
                                }
                            }
                        }
                        proof.set(
                            "zone.match",
                            crate::onboarding::confirmed(
                                d.state == DetectState::Found
                                    && d.candidates.iter().any(|z| {
                                        z.id == selected.get_untracked() && z.status == "active"
                                    }),
                            ),
                        );
                        state.set(Hint::Done(d));
                    }
                    Err(e) => {
                        if matches!(e, AppError::Unauthenticated) {
                            app.fail(&e);
                        }
                        state.set(Hint::Failed(e));
                    }
                }
            });
        });
    });
    view! {
        <div data-tour="zone.match" class="zone-hint" aria-live="polite">
            {move || match state.get() {
                Hint::Idle => ().into_any(),
                Hint::Searching => view! { <p class="muted"><span class="spinner" aria-hidden="true"></span>{t("zone.searching")}</p> }.into_any(),
                Hint::Failed(e) => view! { <p class="muted">{tx!("zone.failed", detail = e.text())}</p> }.into_any(),
                Hint::Done(d) => match d.state {
                    DetectState::Found => {
                        let best = d.best.clone().unwrap_or_else(|| d.candidates[0].clone());
                        let many = d.candidates.len() > 1;
                        let other = selected.get() != best.id && !auto;
                        let account = app.with_value(|a| a.account_name());
                        let cands = d.candidates.clone();
                        let best2 = best.clone();
                        view! {
                            <p><span class="badge badge--ok">{t("zone.found")}</span>" "<b>{best.name.clone()}</b><span class="muted">{tx!("zone.in_account", account = account)}</span></p>
                            {many.then(|| view! {
                                <div class="field"><label class="sr-only" for="zone-pick">{t("zone.label")}</label>
                                <select id="zone-pick" class="select" aria-label=t("zone.label") prop:value=move || selected.get() on:change=move |e| selected.set(event_target_value(&e))>
                                    {cands.iter().map(|z| { let id = z.id.clone(); let sel = id.clone(); view! { <option value=id selected=move || selected.get() == sel>{z.name.clone()}</option> } }).collect_view()}
                                </select></div>
                            })}
                            {other.then(|| { let id = best2.id.clone(); view! { <button type="button" class="btn btn--secondary btn--sm" on:click=move |_| selected.set(id.clone())>{tx!("zone.use", zone = best2.name.clone())}</button> } })}
                        }.into_any()
                    }
                    // `quiet` forms (DNS names, Access destinations) may hold relative or private names, so a miss is not an error there.
                    _ if quiet => ().into_any(),
                    _ => view! { <div class="inline-note inline-note--warn"><Icon name="alert"/><div>{srv(&d.message)}<Show when=move||d.state==DetectState::NotFound><div class="actions"><button data-tour="zone.recheck" type="button" class="btn btn--ghost btn--sm" on:click=move |_|revision.update(|n|*n+=1)>{t("common.refresh")}</button>{crate::onboarding::registry::guide("setup.domain-hostname").map(|guide|view!{<crate::onboarding::GuideLaunch guide label="onboarding.guide_setup"/>})}</div><crate::onboarding::readiness::RequirementCheck requirement=crate::readiness::Requirement::Domains/></Show></div></div> }.into_any(),
                },
            }}
        </div>
    }
}

// ------------------------------------------------------------------ status badges

/// Tone and catalogue key for a preflight result. `UnverifiedWrite` says so plainly.
/// Show the text with `t(key)`.
pub fn check_badge(s: CheckStatus) -> (&'static str, &'static str) {
    match s {
        CheckStatus::Ready => ("ok", "check.ready"),
        CheckStatus::ReadOnly => ("bad", "check.read_only"),
        CheckStatus::UnverifiedWrite => ("warn", "check.unverified_write"),
        CheckStatus::MissingPermission => ("bad", "check.missing_permission"),
        CheckStatus::Conflict => ("bad", "check.conflict"),
        CheckStatus::NotFound => ("bad", "check.not_found"),
        CheckStatus::ExpiredSession => ("bad", "check.expired_session"),
        CheckStatus::RateLimited => ("warn", "check.rate_limited"),
        CheckStatus::Unavailable => ("warn", "check.unavailable"),
        CheckStatus::NotRequired => ("plain", "check.not_required"),
    }
}

/// `(badge tone, catalogue key, step class)`. Show the text with `t(key)`.
pub fn diag_badge(s: DiagStatus) -> (&'static str, &'static str, &'static str) {
    match s {
        DiagStatus::Ok => ("ok", "diag.ok", "step step--done"),
        DiagStatus::Warning => ("warn", "diag.warning", "step step--warn"),
        DiagStatus::Failed => ("bad", "diag.failed", "step step--failed"),
        DiagStatus::Skipped => ("plain", "diag.skipped", "step"),
        DiagStatus::Unknown => ("plain", "diag.unknown", "step"),
    }
}

/// Results of a preflight, one row per check. Labels and details come from the server in English
/// and are mapped to the active language here.
#[component]
pub fn PreflightView(result: Preflight) -> impl IntoView {
    let can = result.can_continue;
    let checks = StoredValue::new(result.checks);
    view! {
        <div class="stack" style="gap:var(--s-3)">
            <div class="row between"><b style="font-weight:500">{t("preflight.checks")}</b><Badge tone=if can { "ok" } else { "bad" } text=if can { t("preflight.can_continue") } else { t("preflight.fix_red") }/></div>
            <ul class="check-list">
                {move || checks.with_value(|list| list.iter().map(|c| { let (tone, key) = check_badge(c.status); view! {
                    <li><Badge tone=tone text=t(key)/><div><b>{srv(&c.label)}</b><span>{srv(&c.detail)}</span></div></li>
                }}).collect_view())}
            </ul>
            <p class="muted" style="font-size:13px">{t("preflight.snapshot")}</p><crate::onboarding::ManualAction recovery=true/>
        </div>
    }
}

// ------------------------------------------------------------------ diagnostics

/// On-demand connection check. Tunnel level when `hostname` is None, end to end for one hostname otherwise.
#[component]
pub fn DiagnosePanel(
    tunnel_id: String,
    #[prop(optional)] hostname: Option<String>,
    #[prop(optional)] autorun: bool,
) -> impl IntoView {
    let app = use_ap();
    let busy = RwSignal::new(false);
    let result: RwSignal<Option<Diagnosis>> = RwSignal::new(None);
    let error: RwSignal<Option<AppError>> = RwSignal::new(None);
    let tid = StoredValue::new(tunnel_id);
    let host = StoredValue::new(hostname);
    let go = move || {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(None);
        let c = app.ctx();
        let (t, h) = (tid.get_value(), host.get_value());
        leptos::task::spawn_local(async move {
            match diagnose_connection(c, t, h).await {
                Ok(d) => result.set(Some(d)),
                Err(AppError::Unauthenticated) => app.fail(&AppError::Unauthenticated),
                Err(e) => error.set(Some(e)),
            }
            busy.set(false);
        });
    };
    if autorun {
        Effect::new(move |_| go());
    }
    view! {
        <div class="stack" style="gap:var(--s-3)">
            <div class="row between">
                <span class="muted">{move || match host.get_value() { Some(h) => tx!("diag.checks_host", host = h), None => crate::i18n::ts("diag.checks_tunnel") }}</span>
                <button class="btn btn--secondary btn--sm" class:is-busy=move || busy.get() disabled=move || busy.get() on:click=move |_| go()><Icon name="activity" small=true/>{move || if result.with(|r| r.is_some()) { crate::i18n::ts("diag.run_again") } else { crate::i18n::ts("diag.check_connection") }}</button>
            </div>
            <p class="form-status" role="status" style="color:var(--bad)">{move || error.get().map(|e| e.text()).unwrap_or_default()}</p>
            {move || result.get().map(|d| view! {
                <div class="steps panel panel__body">
                    {d.steps.into_iter().map(|s| { let (tone, key, cls) = diag_badge(s.status); let mark = match s.status { DiagStatus::Ok => "✓", DiagStatus::Failed => "!", DiagStatus::Warning => "!", DiagStatus::Skipped => "–", DiagStatus::Unknown => "?" }; view! {
                        <div class=cls><span class="step__mark">{mark}</span><div>
                            <div class="row between"><b>{srv(&s.label)}</b><span class="row"><Badge tone=tone text=t(key)/>{(s.ms > 0).then(|| view! { <span class="muted mono" style="font-size:12px">{tx!("diag.ms", ms = s.ms)}</span> })}</span></div>
                            <span>{srv(&s.detail)}</span>
                            {(!s.hint.is_empty()).then(|| view! { <span class="muted" style="display:block;margin-top:2px">{srv(&s.hint)}</span> })}
                        </div></div> }}).collect_view()}
                </div>
            })}
            <p class="muted" style="font-size:13px">{t("diag.footnote")}</p>
        </div>
    }
}
