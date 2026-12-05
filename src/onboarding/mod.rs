//! Opt-in guides. Tour navigation and verified business outcomes are independent.
pub(crate) mod bridge;
mod help;
pub mod manual;
pub mod readiness;
pub mod registry;
pub mod state;
mod views;
use crate::{
    model::AppError,
    util::{local_get, local_set, Ap, ApExt},
};
pub use help::{HelpTrigger, ManualAction};
use leptos::prelude::*;
use state::{GuideRun, Preferences, TaskState};
use std::collections::BTreeMap;
pub use views::{
    FieldHelp, GettingStarted, GuidancePreferences, GuidanceRoot, GuideButton, HelpLauncher,
};

#[derive(Clone, Copy)]
pub struct OnboardingCtx {
    pub account: RwSignal<String>,
    pub account_count: usize,
    pub generation: RwSignal<u32>,
    pub preferences: RwSignal<Preferences>,
    pub evidence: RwSignal<BTreeMap<&'static str, TaskState>>,
    pub run: RwSignal<Option<GuideRun>>,
    pub ready: RwSignal<bool>,
    pub help: RwSignal<bool>,
    pub manual: RwSignal<Option<&'static str>>,
    pub goals_open: RwSignal<bool>,
    pub fallback: RwSignal<bool>,
    pub serial: RwSignal<u32>,
}
pub fn provide(account: RwSignal<String>, account_count: usize) {
    let ctx = OnboardingCtx {
        account,
        account_count,
        generation: RwSignal::new(0),
        preferences: RwSignal::new(Preferences::default()),
        evidence: RwSignal::new(BTreeMap::new()),
        run: RwSignal::new(None),
        ready: RwSignal::new(false),
        help: RwSignal::new(false),
        manual: RwSignal::new(None),
        goals_open: RwSignal::new(false),
        fallback: RwSignal::new(false),
        serial: RwSignal::new(0),
    };
    provide_context(ctx);
    let previous = StoredValue::new(account.get_untracked());
    Effect::new(move |_| {
        let account = ctx.account.get();
        bridge::stop();
        ctx.run.set(None);
        ctx.evidence.set(BTreeMap::new());
        ctx.help.set(false);
        ctx.manual.set(None);
        bridge::close_help();
        if previous.get_value() != account {
            ctx.generation.update(|n| *n = n.wrapping_add(1));
            previous.set_value(account.clone());
        }
        let p = local_get(&state::storage_key(&account))
            .map(|v| Preferences::parse(&v))
            .unwrap_or_default();
        ctx.preferences.set(p);
        ctx.ready.set(true);
    });
    on_cleanup(move || {
        bridge::stop();
        bridge::help_focus(false);
        bridge::dispose_help();
    });
}
impl OnboardingCtx {
    pub fn save(self, update: impl FnOnce(&mut Preferences)) {
        self.preferences.update(update);
        if self.ready.get_untracked() {
            if let Ok(raw) = serde_json::to_string(&self.preferences.get_untracked()) {
                local_set(&state::storage_key(&self.account.get_untracked()), &raw);
            }
        }
    }
    pub fn open_help(self, goals: bool) {
        bridge::close_help();
        self.manual.set(None);
        if !self.help.get_untracked() && bridge::dialog_busy() {
            return;
        }
        self.pause();
        self.goals_open.set(goals);
        if !self.help.get_untracked() {
            bridge::help_focus(true);
        }
        self.help.set(true);
    }
    pub fn open_manual(self, id: &str) {
        let Some(guide) = manual::manual(id) else {
            return;
        };
        self.open_help(false);
        if self.help.get_untracked() {
            self.manual.set(Some(guide.id));
        }
    }
    pub fn start(self, id: &str, replay: bool) {
        bridge::close_help();
        let Some(g) = registry::guide(id) else {
            return;
        };
        self.serial.update(|n| *n = n.wrapping_add(1));
        let mut step = if replay {
            0
        } else {
            self.preferences
                .get_untracked()
                .resume
                .get(g.id)
                .copied()
                .unwrap_or(0)
        };
        if g.id == "account.switch" && self.account_count <= 1 {
            step = step.max(1);
        }
        self.help.set(false);
        self.fallback.set(false);
        self.run.set(Some(GuideRun {
            id: self.serial.get_untracked(),
            guide: g.id,
            step,
            paused: false,
        }));
        self.save(|p| {
            if !p.seen.iter().any(|s| s == g.id) {
                p.seen.push(g.id.into());
            }
        });
    }
    pub fn pause(self) {
        bridge::stop();
        if let Some(r) = self.run.get_untracked() {
            self.save(|p| {
                p.resume.insert(r.guide.into(), r.step);
            });
            self.run.update(|r| {
                if let Some(r) = r {
                    r.paused = true;
                }
            });
        }
    }
    pub fn advance(self, skip: bool) {
        let Some(mut r) = self.run.get_untracked().filter(|r| !r.paused) else {
            return;
        };
        let Some(g) = registry::guide(r.guide) else {
            return;
        };
        let Some(s) = g.steps.get(r.step) else {
            return;
        };
        if !skip
            && s.event.is_some_and(|e| {
                self.evidence.get_untracked().get(e) != Some(&TaskState::Satisfied)
            })
        {
            return;
        }
        r.step += 1;
        if r.step >= g.steps.len() {
            self.save(|p| {
                p.resume.remove(g.id);
                if !p.finished.iter().any(|s| s == g.id) {
                    p.finished.push(g.id.into());
                }
            });
            self.run.set(None);
            bridge::stop();
        } else {
            self.save(|p| {
                p.resume.insert(g.id.into(), r.step);
            });
            self.run.set(Some(r));
        }
    }
    pub fn back(self) {
        if let Some(mut run) = self.run.get_untracked().filter(|r| !r.paused) {
            run.step = run.step.saturating_sub(1);
            self.save(|p| {
                p.resume.insert(run.guide.into(), run.step);
            });
            self.run.set(Some(run));
        }
    }
    pub fn record(self, key: &'static str, value: TaskState) {
        if !registry::known_event(key) {
            return;
        }
        // The same provider state can be observed repeatedly without advancing twice.
        if self.evidence.get_untracked().get(key) == Some(&value) {
            return;
        }
        self.evidence.update(|s| {
            s.insert(key, value);
        });
        if value == TaskState::Satisfied {
            if let Some(r) = self.run.get_untracked().filter(|r| !r.paused) {
                if registry::guide(r.guide)
                    .and_then(|g| g.steps.get(r.step))
                    .is_some_and(|s| s.event == Some(key))
                {
                    self.advance(false);
                }
            }
        }
    }
    pub fn retry_spotlight(self) {
        if let Some(mut run) = self.run.get_untracked().filter(|r| !r.paused) {
            bridge::retry();
            self.serial.update(|n| *n = n.wrapping_add(1));
            run.id = self.serial.get_untracked();
            self.fallback.set(false);
            self.run.set(Some(run));
        }
    }
    pub fn reset(self) {
        self.pause();
        self.run.set(None);
        self.save(|p| *p = Preferences::default());
    }
}

/// Capture BEFORE starting an operation; a late response from another account is discarded.
#[derive(Clone, Copy)]
pub struct Tracker {
    ctx: Option<OnboardingCtx>,
    account: RwSignal<String>,
}
#[derive(Clone)]
pub struct Receipt {
    ctx: Option<OnboardingCtx>,
    account: String,
    generation: u32,
}
impl Tracker {
    pub fn new(app: Ap) -> Self {
        Self {
            ctx: use_context(),
            account: app.account(),
        }
    }
    pub fn capture(self) -> Receipt {
        Receipt {
            ctx: self.ctx,
            account: self.account.get_untracked(),
            generation: self.ctx.map(|c| c.generation.get_untracked()).unwrap_or(0),
        }
    }
    pub fn watch<T, F>(
        self,
        key: &'static str,
        future: F,
        valid: impl FnOnce(&T) -> bool,
    ) -> impl std::future::Future<Output = Result<T, AppError>>
    where
        F: std::future::Future<Output = Result<T, AppError>>,
    {
        self.observe(key, future, move |value| {
            if valid(value) {
                TaskState::Satisfied
            } else {
                TaskState::Pending
            }
        })
    }
    pub fn observe<T, F>(
        self,
        key: &'static str,
        future: F,
        classify: impl FnOnce(&T) -> TaskState,
    ) -> impl std::future::Future<Output = Result<T, AppError>>
    where
        F: std::future::Future<Output = Result<T, AppError>>,
    {
        self.capture().observe(key, future, classify)
    }
    pub fn capture_for(self, account: &str) -> Receipt {
        let mut receipt = self.capture();
        receipt.account = account.into();
        receipt
    }
}
impl Receipt {
    pub fn is_current(&self) -> bool {
        self.ctx.is_some_and(|ctx| {
            !ctx.generation.is_disposed()
                && ctx.generation.get_untracked() == self.generation
                && ctx.account.get_untracked() == self.account
        })
    }
    pub fn observe<T, F>(
        self,
        key: &'static str,
        future: F,
        classify: impl FnOnce(&T) -> TaskState,
    ) -> impl std::future::Future<Output = Result<T, AppError>>
    where
        F: std::future::Future<Output = Result<T, AppError>>,
    {
        async move {
            let result = future.await;
            match &result {
                Ok(value) => self.set(key, classify(value)),
                Err(error) => self.error(key, error),
            }
            result
        }
    }
    pub fn set(&self, key: &'static str, state: TaskState) {
        if let Some(c) = self.ctx {
            if !c.generation.is_disposed()
                && c.generation.get_untracked() == self.generation
                && c.account.get_untracked() == self.account
            {
                c.record(key, state);
            }
        }
    }
    pub fn error(&self, key: &'static str, error: &AppError) {
        let state = match error {
            AppError::Forbidden(_) => TaskState::Permission,
            AppError::RateLimited(_) => TaskState::RateLimited,
            _ => TaskState::Failed,
        };
        if matches!(error, AppError::Unauthenticated) {
            if let Some(c) = self.ctx {
                if !c.generation.is_disposed()
                    && c.generation.get_untracked() == self.generation
                    && c.account.get_untracked() == self.account
                {
                    c.pause();
                }
            }
        }
        self.set(key, state);
    }
}

pub fn confirmed(value: bool) -> TaskState {
    if value {
        TaskState::Satisfied
    } else {
        TaskState::Pending
    }
}

/// Reuse SSR-hydrated resource evidence without refetching. This observer is valid
/// only for the account/generation in which that resource was mounted; subsequent
/// fetches carry their own receipts, so an old response cannot update another account.
#[macro_export]
macro_rules! guidance_snapshot {
    ($tracker:expr, $resource:expr, $key:literal, |$value:ident| $classify:expr) => {{
        let receipt = $tracker.capture();
        let resource = $resource;
        let context = leptos::prelude::use_context::<$crate::onboarding::OnboardingCtx>();
        leptos::prelude::Effect::new(move |_| {
            use leptos::prelude::*;
            if !context.is_some_and(|ctx| ctx.ready.get()) || !receipt.is_current() {
                return;
            }
            if let Some(result) = resource.get() {
                match result {
                    Ok(value) => {
                        let $value = &value;
                        receipt.set($key, $classify);
                    }
                    Err(error) => receipt.error($key, &error),
                }
            }
        });
    }};
}
