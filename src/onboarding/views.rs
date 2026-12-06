use super::{bridge, registry, state::TaskState, OnboardingCtx};
use crate::{
    components::{Drawer, Icon},
    i18n::{t, ts},
};
use leptos::prelude::*;
use leptos_router::{components::A, hooks::use_location};

/// Real navigation anchors retain router and workspace dirty-navigation guards.
#[component]
pub fn GuideLaunch(
    guide: &'static registry::GuideDef,
    #[prop(optional)] label: &'static str,
) -> impl IntoView {
    let ctx = use_context::<OnboardingCtx>();
    let pathname = use_location().pathname;
    view! {<A href=move||if guide.route=="*"{pathname.get()}else{guide.route.into()} attr:class="btn btn--secondary btn--sm" attr:data-guide-launch=guide.id on:click=move|event:leptos::ev::MouseEvent|{
        if event.default_prevented(){return;}
        if let Some(ctx)=ctx {
            if guide.route=="*"||registry::canonical(&pathname.get_untracked())==guide.route {event.prevent_default();if guide.id.starts_with("setup."){ctx.start_setup(guide.id,&pathname.get_untracked());}else{ctx.start(guide.id,false);}}
            else {ctx.queue_launch(guide.id,pathname.get_untracked());}
        }
    }>{move||if label.is_empty(){let title=ts(guide.title);if ctx.is_some_and(|c|c.preferences.with(|p|p.resume.contains_key(guide.id))){format!("{} · {}",title,ts("onboarding.resume"))}else{title}}else{ts(label)}}</A>}
}
#[component]
pub fn GuideButton(#[prop(optional)] goals: bool) -> impl IntoView {
    let Some(ctx) = use_context::<OnboardingCtx>() else {
        return ().into_any();
    };
    let pathname = use_location().pathname;
    let more = RwSignal::new(false);
    let header = !goals;
    view!{{move||{
        let route=pathname.get();let goals=goals||registry::canonical(&route)=="/";
        let guides:Vec<_>=registry::GUIDES.iter().filter(|g|goals||g.route==registry::canonical(&route)).filter(|g|g.id!="account.switch"||ctx.account_count>1).collect();
        if guides.len()==1 {return view!{<GuideLaunch guide=guides[0] label="onboarding.show_me"/>}.into_any();}
        view!{<details class="fa-guide-picker" data-guide-picker=""><summary data-tour=if header&&route=="/"{"overview.task-launcher"}else{""} class="btn btn--secondary"><Icon name="info" small=true/>{t("onboarding.show_me")}</summary><div class="fa-guide-picker__menu" role="group" aria-label=t("onboarding.choose_task") data-tour="overview.task-choices">
            {move||guides.iter().copied().filter(|g|!goals||more.get()||["pages.first-site","workers.first-api","remote.first-device","d1.first-query","drive.first-file"].contains(&g.id)).map(|g|view!{<GuideLaunch guide=g/>}).collect_view()}
            <Show when=move||goals&&!more.get()><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|more.set(true)>{t("onboarding.more_tasks")}</button></Show>
        </div></details>}.into_any()
    }}}.into_any()
}
#[component]
pub fn HelpLauncher() -> impl IntoView {
    let ctx = use_context::<OnboardingCtx>();
    ctx.map(|ctx|view!{<button type="button" class="btn btn--ghost fa-onboarding-launcher" data-tour="shell.help" aria-haspopup="dialog" on:click=move |_|ctx.open_help(false)><Icon name="search" small=true/>{t("onboarding.reference")}</button>})
}
#[component]
pub fn GettingStarted() -> impl IntoView {
    let Some(ctx) = use_context::<OnboardingCtx>() else {
        return ().into_any();
    };
    // guide_inactive: true when no guide is running OR guide is paused.
    // Both panels hide when a guide is actively running to avoid UI duplication
    // alongside the driver.js coachmark.
    let guide_inactive = move || ctx.run.get().map(|r|r.paused).unwrap_or(true);
    view!{<Show when=move||guide_inactive()&&ctx.ready.get()&&ctx.preferences.with(|p|p.enabled&&!p.dismissed)>
        <section class="panel fa-onboarding-invite" data-tour="overview.getting-started" aria-label=t("onboarding.invite_title")>
            <div><h2>{t("onboarding.invite_title")}</h2><p>{t("onboarding.choose_task")}</p></div>
            <div class="actions"><GuideButton goals=true/><button class="btn btn--ghost btn--sm" type="button" on:click=move |_|ctx.save(|p|p.dismissed=true)>{t("onboarding.later")}</button></div>
        </section>
    </Show><Show when=move||guide_inactive()&&ctx.ready.get()&&ctx.preferences.with(|p|p.enabled&&!p.checklist_hidden&&!p.goals.is_empty())>
        <section class="panel fa-onboarding-checklist" data-tour="overview.tasks"><div class="panel__head"><h2>{t("onboarding.your_tasks")}</h2><button class="btn btn--ghost btn--sm" type="button" on:click=move |_|ctx.save(|p|p.checklist_hidden=true)>{t("onboarding.hide")}</button></div><div class="panel__body stack">
            {move||ctx.preferences.get().goals.into_iter().rev().take(3).filter_map(|id|registry::guide(&id)).map(move|guide|view!{<TaskRow ctx guide/>}).collect_view()}
        </div></section>
    </Show>}.into_any()
}
#[component]
fn TaskRow(ctx: OnboardingCtx, guide: &'static registry::GuideDef) -> impl IntoView {
    view! {<div class="fa-onboarding-task"><div><b>{t(guide.title)}</b><p>{move||{
        let p=ctx.preferences.get(); if p.finished.iter().any(|id|id==guide.id) {ts("onboarding.guide_viewed")} else if let Some(step)=p.resume.get(guide.id) {format!("{} · {}/{}",ts("onboarding.guide_progress"),step+1,guide.steps.len())} else {ts("onboarding.not_started")}
    }}</p></div><GuideLaunch guide label="onboarding.resume"/></div>}
}
#[component]
pub fn GuidancePreferences() -> impl IntoView {
    let Some(ctx) = use_context::<OnboardingCtx>() else {
        return ().into_any();
    };
    view!{<section class="panel fa-onboarding-preferences" data-tour="settings.guidance"><div class="panel__head"><h2>{t("onboarding.preferences")}</h2></div><div class="panel__body stack">
        <label class="row"><input type="checkbox" prop:checked=move||ctx.preferences.get().enabled on:change=move|ev|{let enabled=event_target_checked(&ev);ctx.save(|p|p.enabled=enabled);if !enabled{ctx.pause();}}/>{t("onboarding.enabled")}</label>
        <p class="hint muted">{t("onboarding.privacy")}</p><div class="actions"><GuideButton goals=true/><button type="button" data-tour="settings.guidance.reset" class="btn btn--ghost" on:click=move |_|ctx.reset()>{t("onboarding.reset")}</button></div>
    </div></section>}.into_any()
}
#[component]
pub fn FieldHelp(guide: &'static str, #[prop(default = 0)] step: usize) -> impl IntoView {
    registry::guide(guide)
        .and_then(|g| g.steps.get(step))
        .map(|s| view! {<super::help::HelpTrigger topic=s.anchor/>})
}
#[component]
pub fn GuidanceRoot() -> impl IntoView {
    let Some(ctx) = use_context::<OnboardingCtx>() else {
        return ().into_any();
    };
    let readiness = use_context::<super::readiness::ReadinessCtx>();
    let pathname = use_location().pathname;
    let query = RwSignal::new(String::new());
    let manual_index = RwSignal::new(false);
    let manuals = NodeRef::<leptos::html::Details>::new();
    Effect::new(move |_| {
        let _locale = crate::i18n::current();
        bridge::configure_help(super::help::presentation());
    });
    Effect::new(move |_| {
        let _ = ctx.manual.get();
        if ctx.help.get_untracked() {
            bridge::focus_manual();
        }
    });
    Effect::new(move |_| {
        if !ctx.help.get() {
            bridge::help_focus(false);
        }
    });
    Effect::new(move |_| {
        let path = pathname.get();
        let launch = ctx.launch.get();
        bridge::close_help();
        ctx.help.set(false);
        ctx.manual.set(None);
        if let Some(launch) = launch {
            if launch.generation != ctx.generation.get_untracked() {
                ctx.launch.set(None);
                return;
            }
            if let Some(g) = registry::guide(launch.guide) {
                if g.route == registry::canonical(&path) {
                    ctx.launch.set(None);
                    ctx.start(g.id, false);
                    return;
                }
                if path != launch.from {
                    ctx.launch.set(None);
                }
            }
        }
        if let Some(run) = ctx.run.get_untracked().filter(|r| !r.paused) {
            if run.route != registry::canonical(&path) {
                ctx.pause();
            }
        }
    });
    Effect::new(move |_| {
        let _locale = crate::i18n::current();
        let path = pathname.get();
        match ctx.run.get() {
            Some(run) if !run.paused => {
                if let Some((g, s)) =
                    registry::guide(run.guide).and_then(|g| g.steps.get(run.step).map(|s| (g, s)))
                {
                    if run.route != registry::canonical(&path) {
                        bridge::stop();
                        return;
                    }
                    bridge::show(
                        serde_json::json!({"run":run.id,"epoch":run.epoch,"generation":ctx.generation.get(),"step":s.id,"guide":g.id,"anchor":s.anchor,"fallback":s.fallback,"title":ts(s.title),"body":ts(s.body),"presentation":s.presentation,"advance":s.advance,"pending":ctx.pending.get(),"skipIf":s.skip_if,"guideSetup":ts("onboarding.guide_setup"),"openExternal":ts("setup.dashboard"),"externalHref":if matches!(s.advance,registry::Advance::External)&&g.id.starts_with("setup.")&&g.id!="setup.r2-grant" {Some("https://dash.cloudflare.com/")}else{None},"setup":s.requires.and_then(|id|readiness.and_then(|r|r.hint(id))),"contextAnchor":ctx.return_to.get().and_then(|parent|registry::guide(parent.guide).and_then(|g|g.steps.get(parent.step)).map(|s|s.anchor)),
                    "next":ts("onboarding.next"),"done":ts("onboarding.done"),"back":ts("onboarding.back"),"close":ts("onboarding.close"),"skip":ts("onboarding.skip"),"useSelection":ts("onboarding.use_selection"),"waiting":ts("onboarding.wait_result"),"actHere":ts("onboarding.act_here"),"openNeeded":ts("onboarding.open_needed"),"openHint":ts("onboarding.open_hint"),"index":run.step,"count":g.steps.len()}),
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
                let Some(v) =
                    js_sys::Reflect::get(&JsValue::from(ev), &JsValue::from_str("detail"))
                        .ok()
                        .and_then(|v| v.as_string())
                        .and_then(|v| serde_json::from_str::<serde_json::Value>(&v).ok())
                else {
                    return;
                };
                if v["action"] == "help_close" {
                    ctx.help.set(false);
                    return;
                }
                if v["generation"].as_u64() != Some(u64::from(ctx.generation.get_untracked())) {
                    return;
                }
                let (Some(run), Some(epoch), Some(action)) = (
                    v["run"].as_u64().and_then(|v| u32::try_from(v).ok()),
                    v["epoch"].as_u64().and_then(|v| u32::try_from(v).ok()),
                    v["action"].as_str(),
                ) else {
                    return;
                };
                if let Some(id) = action.strip_prefix("setup:") {
                    if ctx
                        .run
                        .get_untracked()
                        .is_some_and(|r| !r.paused && r.id == run && r.epoch == epoch)
                        && registry::SETUP_GUIDES.iter().any(|g| g.id == id)
                    {
                        ctx.start_setup(id, &pathname.get_untracked());
                    }
                } else {
                    ctx.ui(run, epoch, action);
                }
            },
        );
        let worker = window_event_listener(
            leptos::ev::Custom::<web_sys::Event>::new("flarearc-worker-evidence"),
            move |ev| {
                if registry::canonical(&pathname.get_untracked()) != "/workers" {
                    return;
                }
                let Some(v) =
                    js_sys::Reflect::get(&JsValue::from(ev), &JsValue::from_str("detail"))
                        .ok()
                        .and_then(|v| v.as_string())
                        .and_then(|v| serde_json::from_str::<serde_json::Value>(&v).ok())
                else {
                    return;
                };
                if v["generation"].as_u64() != Some(u64::from(ctx.generation.get_untracked())) {
                    return;
                }
                if let Some(key) = v["event"].as_str().and_then(registry::event_key) {
                    ctx.record(key, TaskState::Satisfied);
                    let token = v["receipt"]["run"]
                        .as_u64()
                        .and_then(|id| u32::try_from(id).ok())
                        .zip(
                            v["receipt"]["epoch"]
                                .as_u64()
                                .and_then(|e| u32::try_from(e).ok()),
                        );
                    ctx.outcome(key, TaskState::Satisfied, token);
                }
            },
        );
        let contextual = window_event_listener(
            leptos::ev::Custom::<web_sys::Event>::new("flarearc-contextual"),
            move |ev| {
                let Some(v) =
                    js_sys::Reflect::get(&JsValue::from(ev), &JsValue::from_str("detail"))
                        .ok()
                        .and_then(|v| v.as_string())
                        .and_then(|v| serde_json::from_str::<serde_json::Value>(&v).ok())
                else {
                    return;
                };
                // Rich contextual help temporarily hides the visual in the renderer; it does not change epochs or drafts.
                if v["action"] == "manual" {
                    if let Some(id) = v["id"].as_str() {
                        ctx.open_manual(id);
                    }
                }
            },
        );
        let task = window_event_listener(
            leptos::ev::Custom::<web_sys::Event>::new("flarearc-guide-task"),
            move |ev| {
                let Some(v) =
                    js_sys::Reflect::get(&JsValue::from(ev), &JsValue::from_str("detail"))
                        .ok()
                        .and_then(|v| v.as_string())
                        .and_then(|v| serde_json::from_str::<serde_json::Value>(&v).ok())
                else {
                    return;
                };
                if v["generation"].as_u64() != Some(u64::from(ctx.generation.get_untracked())) {
                    return;
                }
                if let Some(id) = v["guide"].as_str() {
                    if registry::SETUP_GUIDES.iter().any(|g| {
                        g.id == id
                            && (g.route == "*"
                                || g.route == registry::canonical(&pathname.get_untracked()))
                    }) {
                        ctx.start_setup(id, &pathname.get_untracked());
                    }
                }
            },
        );
        on_cleanup(move || {
            ui.remove();
            worker.remove();
            contextual.remove();
            task.remove();
            bridge::stop();
        });
    }
    view!{
        <span class="sr-only" aria-live="polite" aria-atomic="true">{move||ctx.run.get().filter(|r|!r.paused).and_then(|r|registry::guide(r.guide).and_then(|g|g.steps.get(r.step))).map(|s|format!("{} · {}",ts(s.title),ts(s.body))).unwrap_or_default()}</span>
        <Drawer open=ctx.help title=t("onboarding.reference")><div class="drawer__body fa-onboarding-help">
            {move||ctx.manual.get().and_then(super::manual::manual).map(|guide|view!{<super::help::ManualDetail guide/>})}
            <Show when=move||ctx.manual.get().is_none()>
                <label class="field"><span>{t("onboarding.search")}</span><input class="input" type="search" prop:value=move||query.get() on:input=move|ev|query.set(event_target_value(&ev))/></label>
                <div class="fa-onboarding-topics">{move||{
                    let q=normalized(&query.get());let path=pathname.get();
                    registry::HELP.iter().filter(|h|if q.is_empty(){h.route==registry::canonical(&path)}else{normalized(&format!("{} {} {} {}",crate::i18n::lookup(crate::i18n::Lang::En,h.title),crate::i18n::lookup(crate::i18n::Lang::Vi,h.title),h.id,crate::i18n::lookup(crate::i18n::current(),h.body))).contains(&q)}).take(if q.is_empty(){5}else{72}).map(|h|view!{<details class="fa-onboarding-field"><summary>{t(h.title)}</summary><p>{t(h.body)}</p><super::help::ManualAction guide=h.manual recovery=true/></details>}).collect_view()
                }}</div>
                <details class="fa-onboarding-field" node_ref=manuals on:toggle=move |_|{#[cfg(feature="hydrate")] if let Some(node)=manuals.get_untracked(){manual_index.set(node.has_attribute("open"));}}><summary>{t("onboarding.manuals")}</summary><Show when=move||manual_index.get()><super::help::ManualIndex query route=Signal::derive(move||pathname.get())/></Show></details>
                <a class="link" href="/settings#workspace-setup">{t("setup.title")}</a>
            </Show>
        </div></Drawer>
        {move||ctx.run.get().and_then(|run|registry::guide(run.guide).map(|g|(run,g))).map(move|(run,g)|{
            // Only show resume button when on the guide's own route — not globally.
            if run.paused{
                let on_guide_route = registry::canonical(&pathname.get()) == run.route;
                if !on_guide_route { return ().into_any(); }
                return view!{
                <aside class="fa-onboarding-resume">
                    // Resume button: icon (always visible) + label (hidden when collapsed)
                    <button type="button" class="fa-resume-btn"
                        aria-label=t("onboarding.resume")
                        on:click=move |_| ctx.start(g.id, false)
                    >
                        <Icon name="play" small=true/>
                        <span class="fa-resume-label">{t("onboarding.resume")}</span>
                    </button>
                    // Close button: hidden when collapsed by overflow
                    <button type="button" class="fa-resume-close btn btn--icon btn--sm"
                        aria-label=t("onboarding.close")
                        on:click=move |_| ctx.run.set(None)
                    >
                        <Icon name="x" small=true/>
                    </button>
                </aside>
            }.into_any();
            }
            if !ctx.fallback.get(){return ().into_any();}
            let step=&g.steps[run.step];
            view!{<aside class="fa-onboarding-inline fa-guide-fallback" aria-label=t(g.title)><div class="fa-onboarding-inline-head"><span>{run.step+1}"/"{g.steps.len()}</span><button type="button" class="btn btn--icon" aria-label=t("onboarding.close") on:click=move |_|ctx.pause()><Icon name="x"/></button></div><h3>{t(step.title)}</h3><p>{t("onboarding.target_unavailable")}</p><div class="actions"><button type="button" class="btn btn--secondary btn--sm" on:click=move |_|ctx.retry_spotlight()>{t("onboarding.retry_target")}</button><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|ctx.advance(true)>{t("onboarding.skip")}</button><super::help::ManualAction recovery=true/></div></aside>}.into_any()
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
