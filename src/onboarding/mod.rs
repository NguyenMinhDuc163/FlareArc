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
use state::{GuideRun, Launch, Preferences, TaskState};
use std::collections::BTreeMap;
pub use views::{
    FieldHelp, GettingStarted, GuidancePreferences, GuidanceRoot, GuideButton, GuideLaunch,
    HelpLauncher,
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
    pub pending: RwSignal<bool>,
    pub launch: RwSignal<Option<Launch>>,
    pub return_to: RwSignal<Option<GuideRun>>,
    pub suspended: RwSignal<bool>,
    pub awaited: RwSignal<Option<(u32, u32, &'static str)>>,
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
        pending: RwSignal::new(false),
        launch: RwSignal::new(None),
        return_to: RwSignal::new(None),
        suspended: RwSignal::new(false),
        awaited: RwSignal::new(None),
    };
    provide_context(ctx);
    let previous = StoredValue::new(account.get_untracked());
    Effect::new(move |_| {
        let account = ctx.account.get();
        bridge::stop();
        ctx.run.set(None);
        ctx.launch.set(None);
        ctx.return_to.set(None);
        ctx.suspended.set(false);
        ctx.awaited.set(None);
        ctx.pending.set(false);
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
        if !g.id.starts_with("setup.") {
            self.return_to.set(None);
        }
        self.serial.update(|n| *n = n.wrapping_add(1));
        let preferences = self.preferences.get_untracked();
        let step = if replay {
            0
        } else {
            preferences
                .step_hint
                .get(g.id)
                .and_then(|hint| g.steps.iter().position(|s| s.id == hint.as_str()))
                .or_else(|| preferences.resume.get(g.id).copied())
                .unwrap_or(0)
        }
        .min(g.steps.len().saturating_sub(1));
        if g.id == "account.switch" && self.account_count <= 1 {
            return;
        }
        self.help.set(false);
        self.fallback.set(false);
        self.pending.set(false);
        self.suspended.set(false);
        self.awaited.set(None);
        self.run.set(Some(GuideRun {
            id: self.serial.get_untracked(),
            guide: g.id,
            step,
            paused: false,
            epoch: 0,
            route: g.route.into(),
        }));
        self.save(|p| {
            p.resume.insert(g.id.into(), step);
            if let Some(s) = g.steps.get(step) {
                p.step_hint.insert(g.id.into(), s.id.into());
            }
            if g.goal && !p.goals.iter().any(|id| id == g.id) {
                p.goals.push(g.id.into());
            }
            if !p.seen.iter().any(|s| s == g.id) {
                p.seen.push(g.id.into());
            }
        });
    }
    pub fn start_setup(self, id: &str, route: &str) {
        let Some(g) = registry::SETUP_GUIDES.iter().find(|g| g.id == id) else {
            return;
        };
        if self
            .run
            .get_untracked()
            .is_some_and(|r| r.guide == g.id && !r.paused)
        {
            return;
        }
        if let Some(parent) = self
            .run
            .get_untracked()
            .filter(|r| !r.guide.starts_with("setup."))
        {
            self.save(|p| {
                p.resume.insert(parent.guide.into(), parent.step);
            });
            self.return_to.set(Some(parent));
        }
        self.start(g.id, false);
        if g.route == "*" {
            self.run.update(|r| {
                if let Some(r) = r {
                    r.route = registry::canonical(route).into();
                }
            });
        }
    }
    pub fn pause(self) {
        bridge::stop();
        self.pending.set(false);
        if let Some(r) = self.run.get_untracked() {
            self.save(|p| {
                p.resume.insert(r.guide.into(), r.step);
                if let Some(s) = registry::guide(r.guide).and_then(|g| g.steps.get(r.step)) {
                    p.step_hint.insert(r.guide.into(), s.id.into());
                }
            });
            self.run.update(|r| {
                if let Some(r) = r {
                    r.paused = true;
                    r.epoch = r.epoch.wrapping_add(1);
                }
            });
        }
    }
    pub fn advance(self, skip: bool) {
        let Some(r) = self.run.get_untracked().filter(|r| !r.paused) else {
            return;
        };
        let Some(g) = registry::guide(r.guide) else {
            return;
        };
        let Some(s) = g.steps.get(r.step) else {
            return;
        };
        // Open and Select can advance via Next button (tour browsing mode).
        // Commit and Outcome still require their respective evidence/validation.
        if !skip
            && !matches!(
                s.advance,
                registry::Advance::Next
                    | registry::Advance::External
                    | registry::Advance::Open(_)
                    | registry::Advance::Select(_)
            )
        {
            return;
        }
        self.move_next(r, g);
    }
    fn move_next(self, mut r: GuideRun, g: &'static registry::GuideDef) {
        bridge::stop();
        self.pending.set(false);
        self.fallback.set(false);
        self.suspended.set(false);
        self.awaited.set(None);
        r.epoch = r.epoch.wrapping_add(1);
        r.step += 1;
        if r.step >= g.steps.len() {
            self.save(|p| {
                p.resume.remove(g.id);
                p.step_hint.remove(g.id);
                if !p.finished.iter().any(|s| s == g.id) {
                    p.finished.push(g.id.into());
                }
            });
            self.run.set(None);
            bridge::stop();
            if let Some(mut parent) = self.return_to.get_untracked() {
                self.return_to.set(None);
                parent.paused = false;
                parent.epoch = parent.epoch.wrapping_add(1);
                self.run.set(Some(parent));
            }
        } else {
            self.save(|p| {
                p.resume.insert(g.id.into(), r.step);
                if let Some(s) = g.steps.get(r.step) {
                    p.step_hint.insert(g.id.into(), s.id.into());
                }
            });
            self.run.set(Some(r));
        }
    }
    pub fn back(self) {
        if let Some(mut run) = self.run.get_untracked().filter(|r| !r.paused) {
            bridge::stop();
            self.pending.set(false);
            self.fallback.set(false);
            run.step = run.step.saturating_sub(1);
            run.epoch = run.epoch.wrapping_add(1);
            self.save(|p| {
                p.resume.insert(run.guide.into(), run.step);
                if let Some(s) = registry::guide(run.guide).and_then(|g| g.steps.get(run.step)) {
                    p.step_hint.insert(run.guide.into(), s.id.into());
                }
            });
            self.run.set(Some(run));
        }
    }
    pub fn record(self, key: &'static str, value: TaskState) {
        if !registry::known_event(key) {
            return;
        }
        self.evidence.update(|s| {
            s.insert(key, value);
        });
    }
    pub fn queue_launch(self, id: &str, from: String) {
        let Some(guide) = registry::guide(id) else {
            return;
        };
        self.pause();
        self.help.set(false);
        self.manual.set(None);
        let launch = Launch {
            guide: guide.id,
            generation: self.generation.get_untracked(),
            from,
        };
        self.launch.set(Some(launch));
        self.save(|p| {
            p.resume.entry(guide.id.into()).or_insert(0);
        });
        let generation = self.generation.get_untracked();
        crate::util::later(3000, move || {
            if self.generation.try_get_untracked() == Some(generation)
                && self
                    .launch
                    .try_get_untracked()
                    .flatten()
                    .is_some_and(|l| l.guide == guide.id)
            {
                self.launch.set(None);
            }
        });
    }
    /// UI progress accepts only the currently rendered step, never arbitrary event names.
    pub fn ui(self, run: u32, epoch: u32, action: &str) {
        let Some(r) = self
            .run
            .get_untracked()
            .filter(|r| !r.paused && r.id == run && r.epoch == epoch)
        else {
            return;
        };
        let Some(g) = registry::guide(r.guide) else {
            return;
        };
        let Some(s) = g.steps.get(r.step) else { return };
        match action {
            "shown" | "resolving" | "missing" => {
                self.suspended.set(false);
                self.fallback.set(action == "missing");
                if let Some((id, epoch, key)) = self
                    .awaited
                    .get_untracked()
                    .filter(|(id, epoch, _)| *id == r.id && *epoch == r.epoch)
                {
                    self.awaited.set(None);
                    self.outcome(key, TaskState::Satisfied, Some((id, epoch)));
                }
            }
            "suspended" => self.suspended.set(true),
            "cancelled" if matches!(s.advance, registry::Advance::Outcome(_)) => {
                self.pending.set(false);
                self.awaited.set(None);
                self.run.update(|r| {
                    if let Some(r) = r {
                        r.epoch = r.epoch.wrapping_add(1);
                    }
                });
            }
            "target_changed" => {
                self.pending.set(false);
                self.run.update(|r| {
                    if let Some(r) = r {
                        r.epoch = r.epoch.wrapping_add(1);
                    }
                });
            }
            "satisfied" if !s.skip_if.is_empty() => self.move_next(r, g),
            "pending" if matches!(s.advance, registry::Advance::Outcome(_)) => {
                self.pending.set(true)
            }
            "ui" if matches!(
                s.advance,
                registry::Advance::Open(_)
                    | registry::Advance::Select(_)
                    | registry::Advance::Commit
            ) =>
            {
                self.move_next(r, g)
            }
            "next" => self.advance(false),
            "skip" => self.advance(true),
            "back" => self.back(),
            "close" => self.pause(),
            _ => {}
        }
    }
    fn outcome(self, key: &'static str, value: TaskState, token: Option<(u32, u32)>) {
        if !self.pending.get_untracked() {
            return;
        }
        let Some(r) = self
            .run
            .get_untracked()
            .filter(|r| !r.paused && Some((r.id, r.epoch)) == token)
        else {
            return;
        };
        let Some(g) = registry::guide(r.guide) else {
            return;
        };
        if g.steps.get(r.step).and_then(|s| s.event()) != Some(key) {
            return;
        }
        if value == TaskState::Satisfied && self.suspended.get_untracked() {
            self.awaited.set(Some((r.id, r.epoch, key)));
            return;
        }
        if value == TaskState::Satisfied {
            self.move_next(r, g);
        } else {
            self.pending.set(false);
            self.awaited.set(None);
        }
    }
    pub fn retry_spotlight(self) {
        if let Some(mut run) = self.run.get_untracked().filter(|r| !r.paused) {
            bridge::retry();
            self.serial.update(|n| *n = n.wrapping_add(1));
            run.id = self.serial.get_untracked();
            run.epoch = run.epoch.wrapping_add(1);
            self.fallback.set(false);
            self.run.set(Some(run));
        }
    }
    pub fn reset(self) {
        self.pause();
        self.run.set(None);
        self.launch.set(None);
        self.return_to.set(None);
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
    token: Option<(u32, u32)>,
    operation: bool,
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
            operation: false,
            token: self
                .ctx
                .and_then(|c| c.run.get_untracked())
                .filter(|r| !r.paused)
                .map(|r| (r.id, r.epoch)),
        }
    }
    pub fn capture_action(self) -> Receipt {
        let mut r = self.capture();
        r.operation = true;
        r
    }
    pub fn action<T, F>(
        self,
        key: &'static str,
        future: F,
        classify: impl FnOnce(&T) -> TaskState,
    ) -> impl std::future::Future<Output = Result<T, AppError>>
    where
        F: std::future::Future<Output = Result<T, AppError>>,
    {
        self.capture_action().observe(key, future, classify)
    }
    pub fn capture_action_for(self, account: &str) -> Receipt {
        let mut r = self.capture_action();
        r.account = account.into();
        r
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
                if self.operation {
                    c.outcome(key, state, self.token);
                }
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
