use super::{bridge, registry, state::TaskState, OnboardingCtx};
use crate::{
    components::{Drawer, Icon},
    i18n::{t, ts},
};
use leptos::prelude::*;
use leptos_router::{components::A, hooks::use_location};

#[component]
pub fn GuideButton() -> impl IntoView {
    let ctx = use_context::<OnboardingCtx>();
    ctx.map(|ctx| view! { <button type="button" class="btn btn--secondary fa-onboarding-guide" on:click=move |_| ctx.open_help(false)><Icon name="info" small=true/>{t("onboarding.guide")}</button> })
}
#[component]
pub fn HelpLauncher() -> impl IntoView {
    let ctx = use_context::<OnboardingCtx>();
    ctx.map(|ctx| view! { <button type="button" class="btn btn--ghost fa-onboarding-launcher" data-tour="shell.help" aria-haspopup="dialog" on:click=move |_| ctx.open_help(false)><Icon name="search" small=true/>{t("onboarding.help")}</button> })
}
#[component]
pub fn GettingStarted() -> impl IntoView {
    let Some(ctx) = use_context::<OnboardingCtx>() else {
        return ().into_any();
    };
    view! {
        <Show when=move || ctx.ready.get() && ctx.preferences.with(|p| p.enabled && !p.dismissed)>
            <section class="panel fa-onboarding-invite" class:fa-onboarding-invite--existing=move||ctx.evidence.with(|e|e.values().any(|v|*v==TaskState::Satisfied)) data-tour="overview.getting-started" aria-label=t("onboarding.invite_title")>
                <div><h2>{t("onboarding.invite_title")}</h2><p>{move || if ctx.evidence.with(|e| e.values().any(|v| *v == TaskState::Satisfied)) { ts("onboarding.existing") } else { ts("onboarding.invite_body") }}</p></div>
                <div class="actions"><a class="btn btn--ghost" href="/settings#workspace-setup">{t("setup.title")}</a><button class="btn btn--secondary" type="button" on:click=move |_| ctx.open_help(true)>{t("onboarding.goals")}</button><button class="btn btn--ghost" type="button" on:click=move |_| ctx.save(|p| p.dismissed=true)>{t("onboarding.later")}</button></div>
            </section>
        </Show>
        <Show when=move || ctx.ready.get() && ctx.preferences.with(|p| p.enabled && !p.checklist_hidden && !p.goals.is_empty())>
            <section class="panel fa-onboarding-checklist" data-tour="overview.tasks">
                <div class="panel__head"><h2>{t("onboarding.checklist")}</h2><button class="btn btn--ghost btn--sm" type="button" on:click=move |_| ctx.save(|p| p.checklist_hidden=true)>{t("onboarding.hide")}</button></div>
                <div class="panel__body stack">
                    {move || ctx.preferences.get().goals.into_iter().take(3).filter_map(|id| registry::guide(&id)).map(move |g| view! { <TaskRow ctx guide=g/> }).collect_view()}
                    <button type="button" class="btn btn--ghost" on:click=move |_|ctx.open_help(true)>{t("onboarding.change_goals")}</button>
                </div>
            </section>
        </Show>
    }.into_any()
}
#[component]
fn TaskRow(ctx: OnboardingCtx, guide: &'static registry::GuideDef) -> impl IntoView {
    let g = guide;
    let status = move || {
        let data = ctx.evidence.get();
        let keys: Vec<_> = g.steps.iter().filter_map(|s| s.event).collect();
        let done = keys
            .iter()
            .filter(|k| data.get(**k) == Some(&TaskState::Satisfied))
            .count();
        if g.zone && data.get("zones.available") == Some(&TaskState::Domain) {
            return ts("onboarding.state.domain");
        }
        if let Some(state) = keys.iter().filter_map(|k| data.get(*k)).find(|v| {
            !matches!(
                v,
                TaskState::Satisfied | TaskState::Pending | TaskState::Unknown
            )
        }) {
            return ts(state.key());
        }
        if keys.is_empty() || keys.iter().any(|k| !data.contains_key(*k)) {
            format!("{} · {}", done, ts("onboarding.state.unknown"))
        } else {
            format!("{done}/{}", keys.len())
        }
    };
    view! { <div class="fa-onboarding-task"><div><b>{t(g.title)}</b><p>{status}</p></div><A href=g.route attr:class="btn btn--secondary btn--sm">{t("onboarding.open")}</A></div> }
}
#[component]
pub fn GuidancePreferences() -> impl IntoView {
    let Some(ctx) = use_context::<OnboardingCtx>() else {
        return ().into_any();
    };
    view! { <section class="panel fa-onboarding-preferences" data-tour="settings.guidance">
        <div class="panel__head"><h2>{t("onboarding.preferences")}</h2></div>
        <div class="panel__body stack"><label class="row"><input type="checkbox" prop:checked=move ||ctx.preferences.get().enabled on:change=move |ev| { let enabled=event_target_checked(&ev);ctx.save(|p|p.enabled=enabled); }/>{t("onboarding.enabled")}</label>
            <p class="muted">{t("onboarding.privacy")}</p><div class="actions"><button type="button" class="btn btn--secondary" on:click=move |_| ctx.open_help(true)>{t("onboarding.change_goals")}</button><button type="button" class="btn btn--ghost" on:click=move |_|ctx.reset()>{t("onboarding.reset")}</button></div>
        </div></section> }.into_any()
}
/// Field help uses a trusted guide step; no user/provider strings become tooltip HTML.
#[component]
pub fn FieldHelp(guide: &'static str, #[prop(default = 0)] step: usize) -> impl IntoView {
    registry::guide(guide)
        .and_then(|g| g.steps.get(step))
        .map(|s| {
            view! {
                <super::help::HelpTrigger topic=s.anchor/>
            }
        })
}
#[component]
pub fn GuidanceRoot() -> impl IntoView {
    let Some(ctx) = use_context::<OnboardingCtx>() else {
        return ().into_any();
    };
    let location = use_location();
    let pathname = location.pathname;
    let query = RwSignal::new(String::new());
    Effect::new(move |_| {
        let _locale = crate::i18n::current();
        bridge::configure_help(super::help::presentation());
    });
    Effect::new(move |_| {
        if {
            let _manual = ctx.manual.get();
            ctx.help.get_untracked()
        } {
            bridge::focus_manual();
        }
    });
    Effect::new(move |_| {
        if !ctx.help.get() {
            bridge::help_focus(false);
        }
    });
    Effect::new(move |_| {
        let route = pathname.get();
        bridge::close_help();
        ctx.help.set(false);
        ctx.manual.set(None);
        if let Some(run) = ctx.run.get_untracked().filter(|r| !r.paused) {
            if registry::guide(run.guide).is_none_or(|g| g.route != registry::canonical(&route)) {
                ctx.pause();
            }
        }
    });
    Effect::new(move |_| {
        let _locale = crate::i18n::current();
        match ctx.run.get() {
            Some(run) if !run.paused => {
                if let Some((g, s)) =
                    registry::guide(run.guide).and_then(|g| g.steps.get(run.step).map(|s| (g, s)))
                {
                    bridge::show(
                        serde_json::json!({"run":run.id,"anchor":s.anchor,"title":ts(s.title),"body":ts(s.body),
                        "inline":s.inline||s.event.is_some(),"next":ts("onboarding.next"),"back":ts("onboarding.back"),
                        "close":ts("onboarding.close"),"skip":ts("onboarding.skip"),"index":run.step,"count":g.steps.len()}),
                    );
                }
            }
            _ => bridge::stop(),
        }
    });
    #[cfg(feature = "hydrate")]
    {
        use wasm_bindgen::JsValue;
        let ui = window_event_listener(
            leptos::ev::Custom::<web_sys::Event>::new("flarearc-guidance"),
            move |ev| {
                let Some(value) =
                    js_sys::Reflect::get(&JsValue::from(ev), &JsValue::from_str("detail"))
                        .ok()
                        .and_then(|v| v.as_string())
                        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                else {
                    return;
                };
                if value["action"] == "help_close" {
                    ctx.help.set(false);
                    return;
                }
                let Some(run) = ctx.run.get_untracked() else {
                    return;
                };
                if value["run"].as_u64() != Some(u64::from(run.id)) || run.paused {
                    return;
                }
                match value["action"].as_str() {
                    Some("next") => ctx.advance(false),
                    Some("back") => ctx.back(),
                    Some("close") => ctx.pause(),
                    Some("missing") => ctx.fallback.set(true),
                    _ => {}
                }
            },
        );
        let worker = window_event_listener(
            leptos::ev::Custom::<web_sys::Event>::new("flarearc-worker-evidence"),
            move |ev| {
                if registry::canonical(&pathname.get_untracked()) != "/workers" {
                    return;
                }
                let Some(value) =
                    js_sys::Reflect::get(&JsValue::from(ev), &JsValue::from_str("detail"))
                        .ok()
                        .and_then(|v| v.as_string())
                        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                else {
                    return;
                };
                if value["generation"].as_u64() != Some(u64::from(ctx.generation.get_untracked())) {
                    return;
                }
                if let Some(key) = value["event"].as_str().and_then(registry::event_key) {
                    ctx.record(key, TaskState::Satisfied);
                }
            },
        );
        let contextual = window_event_listener(
            leptos::ev::Custom::<web_sys::Event>::new("flarearc-contextual"),
            move |event| {
                let Some(value) =
                    js_sys::Reflect::get(&JsValue::from(event), &JsValue::from_str("detail"))
                        .ok()
                        .and_then(|value| value.as_string())
                        .and_then(|value| serde_json::from_str::<serde_json::Value>(&value).ok())
                else {
                    return;
                };
                match value["action"].as_str() {
                    Some("pause") => {
                        if ctx.run.get_untracked().is_some_and(|run| !run.paused) {
                            ctx.pause();
                        }
                    }
                    Some("manual") => {
                        if let Some(id) = value["id"].as_str() {
                            ctx.open_manual(id);
                        }
                    }
                    _ => {}
                }
            },
        );
        let escape = window_event_listener(leptos::ev::keydown, move |event| {
            if event.key() == "Escape"
                && !bridge::dialog_busy()
                && ctx.run.get_untracked().is_some_and(|r| !r.paused)
            {
                ctx.pause();
            }
        });
        on_cleanup(move || {
            ui.remove();
            worker.remove();
            escape.remove();
            contextual.remove();
            bridge::stop();
        });
    }
    view! {
        <Drawer open=ctx.help title=t("onboarding.help")>
            <div class="drawer__body fa-onboarding-help">
                {move || ctx.manual.get().and_then(super::manual::manual).map(|guide|view!{<super::help::ManualDetail guide=guide/>})}
                <Show when=move||ctx.manual.get().is_none()>
                <label class="field"><span>{t("onboarding.search")}</span><input class="input" type="search" prop:value=move||query.get() on:input=move|e|query.set(event_target_value(&e))/></label>
                <p class="muted">{t("onboarding.page_first")}</p>
                <Show when=move||ctx.goals_open.get()><h3 data-tour="overview.goals">{t("onboarding.goals")}</h3></Show>
                <Show when=move||!ctx.goals_open.get()>
                    <div class="fa-onboarding-topics">{move|| {
                        let q=normalized(&query.get());let route=pathname.get();
                        registry::HELP.iter().filter(|h| {
                            if q.is_empty(){return h.route==registry::canonical(&route);}
                            normalized(&format!("{} {} {} {} {}",crate::i18n::lookup(crate::i18n::Lang::En,h.title),crate::i18n::lookup(crate::i18n::Lang::Vi,h.title),crate::i18n::lookup(crate::i18n::Lang::En,h.body),crate::i18n::lookup(crate::i18n::Lang::Vi,h.body),h.id)).contains(&q)
                        }).map(|h|view!{<details class="fa-onboarding-field"><summary>{t(h.title)}</summary><p>{t(h.body)}</p><super::help::ManualAction guide=h.manual recovery=true/><a class="link" href=h.docs target="_blank" rel="noopener noreferrer">{t("onboarding.docs")}</a></details>}).collect_view()
                    }}</div>
                </Show>
                <Show when=move||!ctx.goals_open.get()><super::help::ManualIndex query=query route=Signal::derive(move||pathname.get())/></Show>
                <div class="fa-onboarding-results">
                    {move || {
                        let q=normalized(&query.get());let route=pathname.get();let goals=ctx.goals_open.get();
                        let mut guides:Vec<_>=registry::GUIDES.iter().filter(|g|!goals||g.goal).filter(|g|normalized(&format!("{} {} {} {} {} {}",crate::i18n::lookup(crate::i18n::Lang::En,g.title),crate::i18n::lookup(crate::i18n::Lang::Vi,g.title),crate::i18n::lookup(crate::i18n::Lang::En,g.body),crate::i18n::lookup(crate::i18n::Lang::Vi,g.body),g.route,g.keywords)).contains(&q)).collect();
                        guides.sort_by_key(|g|g.route!=registry::canonical(&route));
                        if guides.is_empty(){return view!{<p>{t("onboarding.no_results")}</p>}.into_any();}
                        guides.into_iter().map(move|g| {
                            let id=g.id;
                            view!{<article class="fa-onboarding-help-item">
                                <h3>{t(g.title)}</h3><p>{t(g.body)}</p>
                                <Show when=move||ctx.goals_open.get()&&g.goal><label class="row"><input type="checkbox" prop:checked=move||ctx.preferences.with(|p|p.goals.iter().any(|s|s==id)) on:change=move|ev|{let selected=event_target_checked(&ev);ctx.save(|p|{p.goals.retain(|s|s!=id);if selected{p.goals.push(id.into());}p.enabled=true;p.checklist_hidden=false;});}/>{t("onboarding.checklist")}</label></Show>
                                <div class="actions"><a href=g.route class="btn btn--secondary btn--sm" on:click=move |_|ctx.help.set(false)>{t("onboarding.open")}</a>
                                    <button type="button" class="btn btn--ghost btn--sm" disabled=move||registry::canonical(&pathname.get())!=g.route on:click=move |_|ctx.start(id,false)>{t("onboarding.start")}</button>
                                    <button type="button" class="btn btn--ghost btn--sm" disabled=move||registry::canonical(&pathname.get())!=g.route on:click=move |_|ctx.start(id,true)>{t("onboarding.replay")}</button></div>
                            </article>}
                        }).collect_view().into_any()
                    }}
                </div>
                <details class="fa-onboarding-field"><summary>{t("onboarding.whats_new")}</summary><p>{t("onboarding.whats_new_body")}</p></details>
                <p class="muted">{t("onboarding.finished_note")}</p>
                <a class="link" href="https://developers.cloudflare.com/" target="_blank" rel="noopener noreferrer">{t("onboarding.docs")}</a>
                <GuidancePreferences/>
                </Show>
            </div>
        </Drawer>
        {move || ctx.run.get().and_then(|run|registry::guide(run.guide).map(|g|(run,g))).map(move |(run,g)| {
            let step=&g.steps[run.step];
            if run.paused {
                return view!{<aside class="fa-onboarding-resume"><button class="btn btn--secondary" type="button" disabled=move||registry::canonical(&pathname.get())!=g.route on:click=move |_|ctx.start(g.id,false)>{t("onboarding.resume")}</button><button class="btn btn--ghost" type="button" on:click=move |_|ctx.run.set(None)>{t("onboarding.close")}</button></aside>}.into_any();
            }
            view!{<aside class="fa-onboarding-inline" aria-label=t(g.title)>
                <div class="fa-onboarding-inline-head"><span>{t(g.title)}" · "{run.step+1}"/"{g.steps.len()}</span><button type="button" class="btn btn--icon" aria-label=t("onboarding.close") on:click=move |_|ctx.pause()><Icon name="x"/></button></div>
                <h3>{t(step.title)}</h3><p>{t(step.body)}</p>
                <Show when=move||ctx.fallback.get()><p class="muted" role="status">{t("onboarding.fallback")}</p><Show when=move||!step.inline&&step.event.is_none()><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|ctx.retry_spotlight()>{t("onboarding.spotlight")}</button></Show></Show>
                <Show when=move||g.zone&&ctx.evidence.get().get("zones.available")==Some(&TaskState::Domain)><p class="fa-onboarding-prerequisite">{t("onboarding.domain")}</p><a class="link" href="https://dash.cloudflare.com/?to=/:account/add-site" target="_blank" rel="noopener noreferrer">{t("onboarding.domain_link")}</a></Show>
                <Show when=move||step.event.is_some()><p class="muted" role="status" aria-live="polite">{move||ts(step.event.and_then(|key|ctx.evidence.get().get(key).copied()).unwrap_or(TaskState::Unknown).key())}</p><p class="muted">{t("onboarding.waiting")}</p></Show>
                <div class="actions"><button type="button" class="btn btn--secondary btn--sm" disabled=run.step==0 on:click=move |_|ctx.back()>{t("onboarding.back")}</button><button type="button" class="btn btn--secondary btn--sm" disabled=move||step.event.is_some_and(|key|ctx.evidence.get().get(key)!=Some(&TaskState::Satisfied)) on:click=move |_|ctx.advance(false)>{t("onboarding.next")}</button><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|ctx.advance(true)>{t("onboarding.skip")}</button><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|ctx.pause()>{t("onboarding.pause")}</button></div>
            </aside>}.into_any()
        })}
    }.into_any()
}

pub(super) fn normalized(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .map(|c| {
            if "àáạảãâầấậẩẫăằắặẳẵ".contains(c) {
                'a'
            } else if "èéẹẻẽêềếệểễ".contains(c) {
                'e'
            } else if "ìíịỉĩ".contains(c) {
                'i'
            } else if "òóọỏõôồốộổỗơờớợởỡ".contains(c) {
                'o'
            } else if "ùúụủũưừứựửữ".contains(c) {
                'u'
            } else if "ỳýỵỷỹ".contains(c) {
                'y'
            } else if c == 'đ' {
                'd'
            } else {
                c
            }
        })
        .collect()
}
