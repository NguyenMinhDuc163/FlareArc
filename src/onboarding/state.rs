//! Browser preferences contain catalogue IDs only; provider evidence stays in memory.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Preferences {
    pub version: u8,
    pub dismissed: bool,
    pub enabled: bool,
    pub checklist_hidden: bool,
    pub goals: Vec<String>,
    pub seen: Vec<String>,
    pub finished: Vec<String>,
    pub resume: BTreeMap<String, usize>,
    pub step_hint: BTreeMap<String, String>,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            version: 1,
            dismissed: false,
            enabled: true,
            checklist_hidden: false,
            goals: vec![],
            seen: vec![],
            finished: vec![],
            resume: BTreeMap::new(),
            step_hint: BTreeMap::new(),
        }
    }
}
impl Preferences {
    pub fn parse(raw: &str) -> Self {
        if raw.len() > 32_768 {
            return Self::default();
        }
        let Ok(mut p) = serde_json::from_str::<Self>(raw) else {
            return Self::default();
        };
        if p.version != 1 {
            return Self::default();
        }
        p.goals
            .retain(|id| super::registry::guide(id).is_some_and(|g| g.goal));
        p.goals.sort();
        p.goals.dedup();
        for ids in [&mut p.seen, &mut p.finished] {
            ids.retain(|id| super::registry::guide(id).is_some());
            ids.sort();
            ids.dedup();
        }
        p.resume
            .retain(|id, step| super::registry::guide(id).is_some_and(|g| *step < g.steps.len()));
        p.step_hint.retain(|id, step| {
            super::registry::guide(id)
                .is_some_and(|g| g.steps.iter().any(|s| s.id == step.as_str()))
        });
        p
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskState {
    Unknown,
    Pending,
    Satisfied,
    Permission,
    Domain,
    Operator,
    Failed,
    RateLimited,
    Unsupported,
}
impl TaskState {
    pub fn key(self) -> &'static str {
        match self {
            Self::Unknown => "onboarding.state.unknown",
            Self::Pending => "onboarding.state.pending",
            Self::Satisfied => "onboarding.state.satisfied",
            Self::Permission => "onboarding.state.permission",
            Self::Domain => "onboarding.state.domain",
            Self::Operator => "onboarding.state.operator",
            Self::Failed => "onboarding.state.failed",
            Self::RateLimited => "onboarding.state.rate_limited",
            Self::Unsupported => "onboarding.state.unsupported",
        }
    }
}
#[derive(Clone, Debug)]
pub struct GuideRun {
    pub id: u32,
    pub guide: &'static str,
    pub step: usize,
    pub paused: bool,
    pub epoch: u32,
    pub route: String,
}

pub fn storage_key(account: &str) -> String {
    // Account/browser scope, not a user identity. Never derive this from session/CSRF.
    let hash = account.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    format!("flarearc.onboarding.v1:{hash:016x}")
}

/// Explicit cross-route intent only; never reconstructed from a URL.
#[derive(Clone, Debug)]
pub struct Launch {
    pub guide: &'static str,
    pub generation: u32,
    pub from: String,
}
