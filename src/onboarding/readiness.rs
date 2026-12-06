//! Memory-only account observations. Readiness never grants authority or completes a tour.
use super::{ManualAction, OnboardingCtx};
use crate::{
    api::workspace_requirement,
    i18n::{t, ts},
    readiness::{Observation, Reason, Requirement, Status},
    util::{use_ap, Ap, ApExt},
};
use leptos::prelude::*;
use std::collections::BTreeMap;
#[derive(Clone, Copy, Default)]
struct Entry {
    value: Observation,
    previous: Option<Observation>,
    retry_at: u64,
}
#[derive(Clone, Copy)]
pub struct ReadinessCtx {
    entries: RwSignal<BTreeMap<Requirement, Entry>>,
    active: RwSignal<u8>,
    session_invalid: RwSignal<bool>,
    guidance: OnboardingCtx,
}
fn now() -> u64 {
    #[cfg(feature = "hydrate")]
    {
        (js_sys::Date::now() / 1000.0) as u64
    }
    #[cfg(not(feature = "hydrate"))]
    {
        0
    }
}
pub fn provide() {
    let Some(guidance) = use_context::<OnboardingCtx>() else {
        return;
    };
    let ctx = ReadinessCtx {
        entries: RwSignal::new(BTreeMap::new()),
        active: RwSignal::new(0),
        session_invalid: RwSignal::new(false),
        guidance,
    };
    provide_context(ctx);
    #[cfg(feature = "hydrate")]
    {
        use wasm_bindgen::JsValue;
        let listener = window_event_listener(
            leptos::ev::Custom::<web_sys::Event>::new("flarearc-worker-readiness"),
            move |event| {
                let Some(value) =
                    js_sys::Reflect::get(&JsValue::from(event), &JsValue::from_str("detail"))
                        .ok()
                        .and_then(|v| v.as_string())
                        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                else {
                    return;
                };
                if value["generation"].as_u64()
                    != Some(u64::from(guidance.generation.get_untracked()))
                {
                    return;
                }
                let (status, reason) = match value["status"].as_str() {
                    Some("confirmed") => (Status::Satisfied, Reason::ReadConfirmed),
                    Some("missing") => (Status::Missing, Reason::AddressMissing),
                    Some("permission") => (Status::PermissionRequired, Reason::RoleDenied),
                    Some("unknown") => (Status::Unavailable, Reason::ProviderUnknown),
                    _ => return,
                };
                ctx.capture(&guidance.account.get_untracked()).set(
                    Requirement::WorkersAddress,
                    Observation::new(status, reason),
                );
            },
        );
        on_cleanup(move || listener.remove());
    }

    Effect::new(move |_| {
        let _ = guidance.generation.get();
        let _ = guidance.account.get();
        ctx.entries.set(BTreeMap::new());
        ctx.active.set(0);
        ctx.session_invalid.set(false);
    });
}
impl ReadinessCtx {
    pub fn setup_guide(self, id: Requirement) -> Option<&'static super::registry::GuideDef> {
        let observation = self.entry(id).value;
        let guide = match (id, observation.status, observation.reason) {
            (Requirement::R2Grant, _, Reason::GrantMissing) => "setup.r2-grant",
            (Requirement::R2Storage, Status::Missing, Reason::StorageInactive) => {
                "setup.r2-storage"
            }
            (Requirement::Domains, Status::Missing | Status::Pending, _) => "setup.domain",
            (Requirement::ZeroTrust, Status::Missing, _) => "setup.zero-trust",
            (Requirement::WorkersAddress, Status::Missing, _) => "workers.first-api",
            _ => return None,
        };
        super::registry::guide(guide)
    }
    pub fn hint(self, id: Requirement) -> Option<serde_json::Value> {
        let g = self.setup_guide(id)?;
        if !g.id.starts_with("setup.") {
            return None;
        }
        Some(
            serde_json::json!({"guide":g.id,"anchor":id.anchor(),"title":ts(id.key()),"body":ts("onboarding.setup_needed"),"label":ts("onboarding.guide_setup")}),
        )
    }
    fn entry(self, id: Requirement) -> Entry {
        self.entries
            .with(|v| v.get(&id).copied().unwrap_or_default())
    }
    fn blocked(self, id: Requirement) -> bool {
        let e = self.entry(id);
        self.session_invalid.get()
            || !self.guidance.ready.get()
            || self.active.get() >= 2
            || e.value.status == Status::Checking
            || e.retry_at > now()
    }
    fn store(self, id: Requirement, value: Observation, old: Entry) {
        let retry_at = now().saturating_add(value.retry_after);
        self.entries.update(|v| {
            v.insert(
                id,
                Entry {
                    value,
                    previous: if value.reason == Reason::RateLimited {
                        old.previous
                            .or(Some(old.value))
                            .filter(|p| p.observed_at > 0)
                    } else {
                        None
                    },
                    retry_at,
                },
            );
        });
        if value.retry_after > 0 {
            let generation = self.guidance.generation.get_untracked();
            let account = self.guidance.account.get_untracked();
            crate::util::later(
                (value.retry_after.saturating_mul(1000)).min(i32::MAX as u64) as i32,
                move || {
                    if self.guidance.generation.try_get_untracked() == Some(generation)
                        && self.guidance.account.try_get_untracked().as_ref() == Some(&account)
                    {
                        self.entries.update(|v| {
                            if let Some(entry) = v.get_mut(&id) {
                                if entry.retry_at == retry_at && entry.retry_at <= now() {
                                    entry.retry_at = 0;
                                }
                            }
                        });
                    }
                },
            );
        }
    }
    pub fn capture(self, account: &str) -> ReadinessReceipt {
        ReadinessReceipt {
            ctx: self,
            account: account.to_owned(),
            generation: self.guidance.generation.get_untracked(),
        }
    }
    fn check(self, app: Ap, id: Requirement) {
        if self.blocked(id) {
            return;
        }
        let generation = self.guidance.generation.get_untracked();
        let account = self.guidance.account.get_untracked();
        let request = app.ctx();
        let proof = super::Receipt {
            ctx: Some(self.guidance),
            account: account.clone(),
            generation,
            token: self
                .guidance
                .run
                .get_untracked()
                .filter(|r| !r.paused)
                .map(|r| (r.id, r.epoch)),
            operation: true,
        };
        let old = self.entry(id);
        self.entries.update(|v| {
            v.insert(
                id,
                Entry {
                    value: Observation::new(Status::Checking, Reason::Unverified),
                    previous: Some(old.value),
                    ..old
                },
            );
        });
        self.active.update(|v| *v += 1);
        leptos::task::spawn_local(async move {
            let value = workspace_requirement(request, id)
                .await
                .unwrap_or_else(|e| Observation::error(&e));
            if self.session_invalid.try_get_untracked() != Some(false)
                || self.guidance.generation.try_get_untracked() != Some(generation)
                || self.guidance.account.try_get_untracked().as_ref() != Some(&account)
            {
                return;
            }
            self.active.update(|v| *v = v.saturating_sub(1));
            if value.reason == Reason::SessionExpired {
                self.entries.set(BTreeMap::new());
                self.active.set(0);
                self.session_invalid.set(true);
            }
            self.store(id, value, old);
            if let Some(key) = super::registry::event_key(id.anchor()) {
                proof.set(
                    key,
                    match value.status {
                        Status::Satisfied => super::state::TaskState::Satisfied,
                        Status::PermissionRequired => super::state::TaskState::Permission,
                        Status::OperatorRequired => super::state::TaskState::Operator,
                        Status::Checking
                        | Status::Pending
                        | Status::Missing
                        | Status::NotChecked => super::state::TaskState::Pending,
                        _ => super::state::TaskState::Failed,
                    },
                );
            }
            #[cfg(feature = "hydrate")]
            if id == Requirement::Domains && value.status == Status::Satisfied {
                super::bridge::zones_changed();
            }
        });
    }
}
pub struct ReadinessReceipt {
    ctx: ReadinessCtx,
    account: String,
    generation: u32,
}
impl ReadinessReceipt {
    pub fn set(self, id: Requirement, mut value: Observation) {
        if self.ctx.guidance.generation.try_get_untracked() != Some(self.generation)
            || self.ctx.guidance.account.try_get_untracked().as_ref() != Some(&self.account)
        {
            return;
        }
        if self.ctx.session_invalid.get_untracked() {
            return;
        }
        if value.reason == Reason::SessionExpired {
            self.ctx.entries.set(BTreeMap::new());
            self.ctx.active.set(0);
            self.ctx.session_invalid.set(true);
        }
        value.observed_at = now();
        // Page observations do not start polling or overwrite an explicit check in flight.
        let old = self.ctx.entry(id);
        if old.value.status != Status::Checking && old.retry_at <= now() {
            self.ctx.store(id, value, old);
        }
    }
    pub async fn r2_buckets(
        self,
        future: impl std::future::Future<
            Output = Result<Vec<crate::drive::BucketInfo>, crate::model::AppError>,
        >,
    ) -> Result<Vec<crate::drive::BucketInfo>, crate::model::AppError> {
        let result = future.await;
        let value = match &result {
            Ok(_) => Observation::new(Status::Satisfied, Reason::ReadConfirmed),
            Err(
                crate::model::AppError::Forbidden(v)
                | crate::model::AppError::Invalid(v)
                | crate::model::AppError::Upstream(v),
            ) if v.contains("(code 10042)") => {
                Observation::new(Status::Missing, Reason::StorageInactive)
            }
            Err(error) => Observation::error(error),
        };
        self.set(Requirement::R2Storage, value);
        result
    }
    pub async fn zones(
        self,
        future: impl std::future::Future<
            Output = Result<Vec<crate::model::ZoneInfo>, crate::model::AppError>,
        >,
    ) -> Result<Vec<crate::model::ZoneInfo>, crate::model::AppError> {
        let result = future.await;
        let value = match &result {
            Ok(zones) if zones.iter().any(|v| v.status == "active") => {
                Observation::new(Status::Satisfied, Reason::ZoneActive)
            }
            Ok(zones) if zones.is_empty() => {
                Observation::new(Status::Missing, Reason::NoVisibleZones)
            }
            Ok(zones)
                if zones
                    .iter()
                    .any(|v| matches!(v.status.as_str(), "pending" | "initializing")) =>
            {
                Observation::new(Status::Pending, Reason::ZonePending)
            }
            Ok(_) => Observation::new(Status::Unavailable, Reason::ProviderUnknown),
            Err(error) => Observation::error(error),
        };
        self.set(Requirement::Domains, value);
        result
    }
}

#[component]
pub fn WorkspaceSetup() -> impl IntoView {
    let all = RwSignal::new(true);
    view! {<section class="panel fa-setup" id="workspace-setup" aria-labelledby="setup-title">
    <div class="panel__head"><h2 id="setup-title">{t("setup.title")}</h2></div>
    <div class="panel__body stack"><p class="muted">{t("setup.intro")}</p>
        <div class="fa-setup-start"><span>{t("setup.no_domain")}</span><a class="link" href="/pages">{t("setup.start_pages")}</a><a class="link" href="/databases">{t("setup.start_d1")}</a></div>
        <label class="fa-setup-toggle"><input type="checkbox" prop:checked=move||all.get() on:change=move|e|all.set(event_target_checked(&e))/>{t("setup.show_confirmed")}</label>
        <div class="fa-setup-list">{Requirement::ALL.into_iter().map(move|id|view!{<RequirementRow requirement=id hide_confirmed=Signal::derive(move||!all.get())/>}).collect_view()}</div>
        <p class="hint">{t("setup.session_only")}</p>
    </div></section>}
}
/// An inline opt-in check, used only on a dependent service, never a route gate.
#[component]
pub fn RequirementCheck(requirement: Requirement) -> impl IntoView {
    view! {<details class="fa-setup-inline"><summary data-tour=requirement.anchor()>{move||ts(requirement.key())}<span class="muted">{t("setup.inspect")}</span></summary><RequirementRow requirement/></details>}
}
#[component]
fn RequirementRow(
    requirement: Requirement,
    #[prop(optional, into)] hide_confirmed: Signal<bool>,
) -> impl IntoView {
    let Some(ctx) = use_context::<ReadinessCtx>() else {
        return ().into_any();
    };
    let app = use_ap();
    let id = requirement;
    view!{<Show when=move||!(hide_confirmed.get()&&ctx.entry(id).value.status==Status::Satisfied)>
        <article class="fa-setup-row" data-tour=format!("{}.state",id.anchor()) data-guide-ready=move||(ctx.entry(id).value.status==Status::Satisfied).to_string() aria-busy=move||(ctx.entry(id).value.status==Status::Checking).to_string()>
            <div class="fa-setup-copy"><h3>{move||ts(id.key())}</h3><p role="status" aria-live="polite"><strong>{move||ts(ctx.entry(id).value.status.key())}</strong></p>
                {move||ctx.entry(id).previous.filter(|_|ctx.entry(id).value.reason==Reason::RateLimited).map(|v|view!{<p class="hint">{t("setup.stale")}{ts(v.status.key())}</p>})}
                <details class="fa-setup-details"><summary>{t("onboarding.details")}</summary><p>{move||if ctx.entry(id).value.status==Status::NotChecked{ts(id.hint_key())}else{ts(ctx.entry(id).value.reason.key())}}</p><ManualAction guide=id.manual()/></details>
            </div><div class="actions">
                {move||ctx.setup_guide(id).map(|guide|view!{<super::GuideLaunch guide label="onboarding.guide_setup"/>})}
                <button data-tour=format!("{}.check",id.anchor()) class=move||if ctx.setup_guide(id).is_some(){"btn btn--ghost btn--sm"}else{"btn btn--secondary btn--sm"} type="button" disabled=move||ctx.blocked(id) on:click=move |_|ctx.check(app,id)>{t("setup.check")}</button>
                <Show when=move||ctx.entry(id).value.reason==Reason::GrantMissing><a data-tour="setup.r2-grant.authorize" class="btn btn--ghost btn--sm" href="/auth/login?access=r2" rel="external">{t("setup.authorize")}</a></Show>
                <Show when=move||ctx.entry(id).value.reason==Reason::SessionExpired><a class="btn btn--secondary btn--sm" href="/auth/login" rel="external">{t("setup.reconnect")}</a></Show>
                <Show when=move||matches!(ctx.entry(id).value.reason,Reason::StorageInactive|Reason::NoVisibleZones|Reason::ZonePending)||id==Requirement::ZeroTrust&&ctx.entry(id).value.status==Status::Missing><a data-tour=format!("{}.dashboard",id.anchor()) class="btn btn--ghost btn--sm" href=move||if id==Requirement::ZeroTrust{"https://one.dash.cloudflare.com/"}else{"https://dash.cloudflare.com/"} target="_blank" rel="noopener noreferrer">{t("setup.dashboard")}</a></Show>
            </div>
        </article></Show>}.into_any()
}
