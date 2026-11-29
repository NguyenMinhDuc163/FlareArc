//! Small UI kit shared by every page.

use crate::api::{detect_zone, diagnose_connection};
use crate::logic::zonematch::Latest;
use crate::model::*;
use crate::util::*;
use leptos::prelude::*;

pub fn icon_paths(name: &str) -> &'static str {
    match name {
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
        "redirect" => r#"<path d="m15 14 5-5-5-5"/><path d="M4 20v-7a4 4 0 0 1 4-4h12"/>"#,
        "rocket" => {
            r#"<path d="M4.5 16.5c-1.5 1.26-2 5-2 5s3.74-.5 5-2c.71-.84.7-2.13-.09-2.91a2.18 2.18 0 0 0-2.91-.09z"/><path d="m12 15-3-3a22 22 0 0 1 2-3.95A12.88 12.88 0 0 1 22 2c0 2.72-.78 7.5-6 11a22.35 22.35 0 0 1-4 2z"/><path d="M9 12H4s.55-3.03 2-4c1.62-1.08 5 0 5 0"/><path d="M12 15v5s3.03-.55 4-2c1.08-1.62 0-5 0-5"/>"#
        }
        "terminal" => r#"<path d="m4 17 6-6-6-6"/><path d="M12 19h8"/>"#,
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
        "link" => {
            r#"<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>"#
        }
        "activity" => r#"<path d="M22 12h-4l-3 9L9 3l-3 9H2"/>"#,
        "menu" => r#"<path d="M4 6h16"/><path d="M4 12h16"/><path d="M4 18h16"/>"#,
        "fullscreen" => {
            r#"<path d="M8 3H5a2 2 0 0 0-2 2v3"/><path d="M21 8V5a2 2 0 0 0-2-2h-3"/><path d="M3 16v3a2 2 0 0 0 2 2h3"/><path d="M16 21h3a2 2 0 0 0 2-2v-3"/>"#
        }
        _ => "",
    }
}

#[component]
pub fn Icon(name: &'static str, #[prop(optional)] small: bool) -> impl IntoView {
    view! { <svg class=if small { "icon icon--sm" } else { "icon" } viewBox="0 0 24 24" aria-hidden="true" inner_html=icon_paths(name)></svg> }
}

/// The FlareArc mark: an open arc with one lit point.
#[component]
pub fn Mark() -> impl IntoView {
    view! {
        <svg class="mark" viewBox="0 0 32 32" fill="none" aria-hidden="true">
            <path d="M4.5 24A12 12 0 0 1 24 6.5" stroke="currentColor" stroke-width="2.6" stroke-linecap="round"/>
            <path d="M9 26.5A12 12 0 0 0 26.5 9.5" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" opacity=".38"/>
            <circle cx="24.6" cy="7.4" r="3.1" fill="var(--accent)"/>
        </svg>
    }
}

#[component]
pub fn PageHead(
    #[prop(into)] title: String,
    #[prop(into)] sub: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <header class="page-head">
            <div>
                <h1>{title}</h1>
                <p>{sub}</p>
            </div>
            {children.map(|c| view! { <div class="actions">{c()}</div> })}
        </header>
    }
}

#[component]
pub fn Badge(
    #[prop(into)] tone: String,
    #[prop(into)] text: String,
    #[prop(optional)] live: bool,
) -> impl IntoView {
    let class = format!("badge badge--{tone}{}", if live { " dot-live" } else { "" });
    view! { <span class=class>{text}</span> }
}

#[component]
pub fn SkeletonRows(#[prop(default = 5)] n: usize) -> impl IntoView {
    view! {
        <div class="sk-rows" role="status" aria-label="Loading">
            {(0..n).map(|i| view! { <span class="skeleton" style=format!("width:{}%", 92 - (i * 13) % 40)></span> }).collect_view()}
        </div>
    }
}

#[component]
pub fn EmptyState(
    icon: &'static str,
    #[prop(into)] title: String,
    #[prop(into)] body: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="state">
            <div class="icon-box"><Icon name=icon/></div>
            <h3>{title}</h3>
            <p>{body}</p>
            {children.map(|c| view! { <div class="actions">{c()}</div> })}
        </div>
    }
}

/// Error panel for one module. Permission problems get their own wording and a reconnect hint.
#[component]
pub fn ErrorState(
    err: AppError,
    #[prop(optional)] on_retry: Option<Callback<()>>,
) -> impl IntoView {
    let (icon, title) = match &err {
        AppError::Forbidden(_) => ("lock", "Permission needed"),
        AppError::RateLimited(_) => ("alert", "Slow down a moment"),
        AppError::NotFound(_) => ("search", "Nothing here"),
        _ => ("alert", "This could not be loaded"),
    };
    let forbidden = matches!(err, AppError::Forbidden(_));
    view! {
        <div class="state state--bad" role="alert">
            <div class="icon-box"><Icon name=icon/></div>
            <h3>{title}</h3>
            <p>{err.to_string()}</p>
            {forbidden.then(|| view! { <p>"Your OAuth grant may not include this permission. Disconnect and connect again to review what is granted."</p> })}
            <div class="actions">
                {on_retry.map(|r| view! { <button class="btn btn--secondary" on:click=move |_| r.run(())><Icon name="refresh" small=true/>"Try again"</button> })}
                {forbidden.then(|| view! { <a class="btn btn--ghost" href="/settings">"Open settings"</a> })}
            </div>
        </div>
    }
}

#[component]
pub fn CopyButton(
    #[prop(into)] text: Signal<String>,
    #[prop(optional, into)] label: Option<String>,
) -> impl IntoView {
    let done = RwSignal::new(false);
    let label = label.unwrap_or_else(|| "Copy".into());
    view! {
        <button class="btn btn--icon" type="button" aria-label=label.clone() title=label on:click=move |_| {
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
    #[prop(optional, into)] label: Option<String>,
) -> impl IntoView {
    view! {
        <div class="copybox">
            <pre tabindex="0"><code>{move || text.get()}</code></pre>
            <CopyButton text=text label=label.unwrap_or_else(|| "Copy command".into())/>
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
                        <button class="btn btn--icon" aria-label="Close panel" on:click=move |_| open.set(false)><Icon name="x"/></button>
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
    #[prop(into)] title: String,
    #[prop(into)] confirm: String,
    #[prop(optional)] danger: bool,
    #[prop(into)] pending: Signal<bool>,
    on_confirm: Callback<()>,
    children: ChildrenFn,
) -> impl IntoView {
    let esc = window_event_listener(leptos::ev::keydown, move |e| {
        if open.get_untracked() && e.key() == "Escape" {
            open.set(false);
        }
    });
    on_cleanup(move || esc.remove());
    let children = StoredValue::new(children);
    let title = StoredValue::new(title);
    let confirm = StoredValue::new(confirm);
    view! {
        <Show when=move || open.get()>
            <div class="layer">
                <div class="layer__scrim" on:click=move |_| open.set(false)></div>
                <div class="modal" role="alertdialog" aria-modal="true" aria-label=title.get_value()>
                    <h2>{title.get_value()}</h2>
                    <div class="stack">{children.with_value(|c| c())}</div>
                    <div class="modal__foot">
                        <button class="btn btn--secondary" on:click=move |_| open.set(false)>"Cancel"</button>
                        <button class=if danger { "btn btn--danger" } else { "btn btn--primary" } disabled=move || pending.get() class:is-busy=move || pending.get() on:click=move |_| on_confirm.run(())>{confirm.get_value()}</button>
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn Field(
    #[prop(into)] label: String,
    #[prop(optional, into)] hint: Option<String>,
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <div class=format!("field {class}")>
            <span class="label">{label}</span>
            {children()}
            {hint.map(|h| view! { <span class="hint">{h}</span> })}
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

/// Zone dropdown for DNS and Rules. Reloads with the account.
#[component]
pub fn ZonePicker(
    zone: RwSignal<String>,
    zones: Resource<Result<Vec<ZoneInfo>, AppError>>,
) -> impl IntoView {
    view! {
        <Suspense fallback=|| view! { <span class="skeleton" style="width:200px;height:40px"></span> }>
            {move || zones.get().map(|r| match r {
                Ok(list) if list.is_empty() => view! { <span class="muted">"No zones in this account"</span> }.into_any(),
                Ok(list) => view! {
                    <select class="select" aria-label="Zone" prop:value=move || zone.get() on:change=move |e| zone.set(event_target_value(&e))>
                        {list.into_iter().map(|z| { let id = z.id.clone(); let sel = id.clone(); view! { <option value=id selected=move || zone.get() == sel>{z.name}</option> } }).collect_view()}
                    </select>
                }.into_any(),
                Err(e) => view! { <span class="muted">{e.to_string()}</span> }.into_any(),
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
    Failed(String),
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
    let state = RwSignal::new(Hint::Idle);
    let latest = StoredValue::new(Latest::default());
    Effect::new(move |_| {
        let h = hostname.get();
        // Reading the context subscribes to the account, so switching account restarts the lookup.
        let c = app.ctx();
        let id = latest.try_update_value(|l| l.next()).unwrap_or(0);
        if h.trim().is_empty() {
            state.set(Hint::Idle);
            return;
        }
        state.set(Hint::Searching);
        later(300, move || {
            if !latest.with_value(|l| l.is_current(id)) {
                return;
            }
            leptos::task::spawn_local(async move {
                let r = detect_zone(c, h, allow_url).await;
                if !latest.with_value(|l| l.is_current(id)) {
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
                        state.set(Hint::Done(d));
                    }
                    Err(e) => {
                        if matches!(e, AppError::Unauthenticated) {
                            app.fail(&e);
                        }
                        state.set(Hint::Failed(e.to_string()));
                    }
                }
            });
        });
    });
    view! {
        <div class="zone-hint" aria-live="polite">
            {move || match state.get() {
                Hint::Idle => ().into_any(),
                Hint::Searching => view! { <p class="muted"><span class="spinner" aria-hidden="true"></span>"Looking for the zone…"</p> }.into_any(),
                Hint::Failed(m) => view! { <p class="muted">{format!("Zone lookup failed: {m}")}</p> }.into_any(),
                Hint::Done(d) => match d.state {
                    DetectState::Found => {
                        let best = d.best.clone().unwrap_or_else(|| d.candidates[0].clone());
                        let many = d.candidates.len() > 1;
                        let other = selected.get() != best.id && !auto;
                        let account = app.with_value(|a| a.account_name());
                        let cands = d.candidates.clone();
                        let best2 = best.clone();
                        view! {
                            <p><span class="badge badge--ok">"Zone found"</span>" "<b>{best.name.clone()}</b><span class="muted">{format!(" in {account}")}</span></p>
                            {many.then(|| view! {
                                <div class="field"><label class="sr-only" for="zone-pick">"Zone"</label>
                                <select id="zone-pick" class="select" aria-label="Zone" prop:value=move || selected.get() on:change=move |e| selected.set(event_target_value(&e))>
                                    {cands.iter().map(|z| { let id = z.id.clone(); let sel = id.clone(); view! { <option value=id selected=move || selected.get() == sel>{z.name.clone()}</option> } }).collect_view()}
                                </select></div>
                            })}
                            {other.then(|| { let id = best2.id.clone(); view! { <button type="button" class="btn btn--secondary btn--sm" on:click=move |_| selected.set(id.clone())>{format!("Use {}", best2.name)}</button> } })}
                        }.into_any()
                    }
                    // `quiet` forms (DNS names, Access destinations) may hold relative or private names, so a miss is not an error there.
                    _ if quiet => ().into_any(),
                    _ => view! { <div class="inline-note inline-note--warn"><Icon name="alert"/><div>{d.message.clone()}</div></div> }.into_any(),
                },
            }}
        </div>
    }
}

// ------------------------------------------------------------------ status badges

/// Tone and wording for a preflight result. `UnverifiedWrite` says so plainly.
pub fn check_badge(s: CheckStatus) -> (&'static str, &'static str) {
    match s {
        CheckStatus::Ready => ("ok", "Ready"),
        CheckStatus::ReadOnly => ("bad", "Read only"),
        CheckStatus::UnverifiedWrite => ("warn", "Write not verified"),
        CheckStatus::MissingPermission => ("bad", "Missing permission"),
        CheckStatus::Conflict => ("bad", "Conflict"),
        CheckStatus::NotFound => ("bad", "Not found"),
        CheckStatus::ExpiredSession => ("bad", "Session ended"),
        CheckStatus::RateLimited => ("warn", "Rate limited"),
        CheckStatus::Unavailable => ("warn", "Unavailable"),
        CheckStatus::NotRequired => ("plain", "Not required"),
    }
}

pub fn diag_badge(s: DiagStatus) -> (&'static str, &'static str, &'static str) {
    // (badge tone, label, step class)
    match s {
        DiagStatus::Ok => ("ok", "OK", "step step--done"),
        DiagStatus::Warning => ("warn", "Warning", "step step--warn"),
        DiagStatus::Failed => ("bad", "Failed", "step step--failed"),
        DiagStatus::Skipped => ("plain", "Skipped", "step"),
        DiagStatus::Unknown => ("plain", "Unknown", "step"),
    }
}

/// Results of a preflight, one row per check.
#[component]
pub fn PreflightView(result: Preflight) -> impl IntoView {
    let can = result.can_continue;
    view! {
        <div class="stack" style="gap:var(--s-3)">
            <div class="row between"><b style="font-weight:500">"Checks"</b><Badge tone=if can { "ok" } else { "bad" } text=if can { "Can continue" } else { "Fix the items marked red" }/></div>
            <ul class="check-list">
                {result.checks.into_iter().map(|c| { let (tone, text) = check_badge(c.status); view! {
                    <li><Badge tone=tone text=text/><div><b>{c.label}</b><span>{c.detail}</span></div></li>
                }}).collect_view()}
            </ul>
            <p class="muted" style="font-size:13px">"A snapshot from a moment ago. It reads only and cannot promise the write will succeed."</p>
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
    let error = RwSignal::new(String::new());
    let tid = StoredValue::new(tunnel_id);
    let host = StoredValue::new(hostname);
    let go = move || {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(String::new());
        let c = app.ctx();
        let (t, h) = (tid.get_value(), host.get_value());
        leptos::task::spawn_local(async move {
            match diagnose_connection(c, t, h).await {
                Ok(d) => result.set(Some(d)),
                Err(AppError::Unauthenticated) => app.fail(&AppError::Unauthenticated),
                Err(e) => error.set(e.to_string()),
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
                <span class="muted">{move || match host.get_value() { Some(h) => format!("Checks {h} layer by layer."), None => "Checks this tunnel's link and routes.".to_string() }}</span>
                <button class="btn btn--secondary btn--sm" class:is-busy=move || busy.get() disabled=move || busy.get() on:click=move |_| go()><Icon name="activity" small=true/>{move || if result.with(|r| r.is_some()) { "Run again" } else { "Check connection" }}</button>
            </div>
            <p class="form-status" role="status" style="color:var(--bad)">{move || error.get()}</p>
            {move || result.get().map(|d| view! {
                <div class="steps panel panel__body">
                    {d.steps.into_iter().map(|s| { let (tone, label, cls) = diag_badge(s.status); let mark = match s.status { DiagStatus::Ok => "✓", DiagStatus::Failed => "!", DiagStatus::Warning => "!", DiagStatus::Skipped => "–", DiagStatus::Unknown => "?" }; view! {
                        <div class=cls><span class="step__mark">{mark}</span><div>
                            <div class="row between"><b>{s.label}</b><span class="row"><Badge tone=tone text=label/>{(s.ms > 0).then(|| view! { <span class="muted mono" style="font-size:12px">{format!("{} ms", s.ms)}</span> })}</span></div>
                            <span>{s.detail}</span>
                            {(!s.hint.is_empty()).then(|| view! { <span class="muted" style="display:block;margin-top:2px">{s.hint}</span> })}
                        </div></div> }}).collect_view()}
                </div>
            })}
            <p class="muted" style="font-size:13px">"A connected tunnel does not prove the service is up, and a protected hostname may answer 401 or redirect to login. FlareArc probes only from its own server."</p>
        </div>
    }
}
