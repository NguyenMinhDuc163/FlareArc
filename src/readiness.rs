//! Current prerequisites, distinct from persisted learning progress.
use crate::model::AppError;
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Requirement {
    WorkersAddress,
    R2Storage,
    R2Grant,
    ZeroTrust,
    Domains,
    OperatorSsh,
    OperatorMcp,
}
impl Requirement {
    pub const ALL: [Self; 7] = [
        Self::WorkersAddress,
        Self::R2Storage,
        Self::R2Grant,
        Self::ZeroTrust,
        Self::Domains,
        Self::OperatorSsh,
        Self::OperatorMcp,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Self::WorkersAddress => "setup.workers",
            Self::R2Storage => "setup.r2",
            Self::R2Grant => "setup.grant",
            Self::ZeroTrust => "setup.access",
            Self::Domains => "setup.domains",
            Self::OperatorSsh => "setup.ssh",
            Self::OperatorMcp => "setup.mcp",
        }
    }
    pub fn anchor(self) -> &'static str {
        match self {
            Self::WorkersAddress => "setup.workers-address",
            Self::R2Storage => "setup.r2-storage",
            Self::R2Grant => "setup.r2-grant",
            Self::ZeroTrust => "setup.zero-trust",
            Self::Domains => "setup.domains",
            Self::OperatorSsh => "setup.ssh",
            Self::OperatorMcp => "setup.mcp",
        }
    }
    pub fn manual(self) -> &'static str {
        match self {
            Self::WorkersAddress => "workers-endpoint",
            Self::R2Storage => "r2-activation",
            Self::R2Grant => "r2-transfers",
            Self::ZeroTrust => "zero-trust",
            Self::Domains => "domain-readiness",
            Self::OperatorSsh => "ssh-operator",
            Self::OperatorMcp => "mcp",
        }
    }
    pub fn route(self) -> &'static str {
        match self {
            Self::WorkersAddress => "/workers",
            Self::R2Storage | Self::R2Grant => "/drive",
            Self::ZeroTrust => "/applications",
            Self::Domains => "/dns",
            Self::OperatorSsh => "/ssh",
            Self::OperatorMcp => "/mcp-server",
        }
    }
    pub fn hint_key(self) -> &'static str {
        match self {
            Self::WorkersAddress => "setup.workers_hint",
            Self::R2Storage => "setup.r2_hint",
            Self::R2Grant => "setup.grant_hint",
            Self::ZeroTrust => "setup.access_hint",
            Self::Domains => "setup.domains_hint",
            Self::OperatorSsh => "setup.ssh_hint",
            Self::OperatorMcp => "setup.mcp_hint",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    #[default]
    NotChecked,
    Checking,
    Satisfied,
    Missing,
    Pending,
    PermissionRequired,
    BillingRequired,
    OperatorRequired,
    Unsupported,
    Unavailable,
    Error,
}
impl Status {
    pub fn key(self) -> &'static str {
        match self {
            Self::NotChecked => "setup.not_checked",
            Self::Checking => "setup.checking",
            Self::Satisfied => "setup.confirmed",
            Self::Missing => "setup.missing",
            Self::Pending => "setup.pending",
            Self::PermissionRequired => "setup.permission",
            Self::BillingRequired => "setup.billing",
            Self::OperatorRequired => "setup.operator",
            Self::Unsupported => "setup.unsupported",
            Self::Unavailable => "setup.unavailable",
            Self::Error => "setup.error",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reason {
    Unverified,
    ReadConfirmed,
    AddressMissing,
    StorageInactive,
    GrantPresent,
    GrantMissing,
    GrantUnknown,
    ScopeNotConfigured,
    RoleDenied,
    OrganizationConfirmed,
    NoVisibleZones,
    ZonePending,
    ZoneActive,
    OperatorEnabled,
    OperatorDisabled,
    RateLimited,
    SessionExpired,
    ProviderUnknown,
}
impl Reason {
    pub fn key(self) -> &'static str {
        match self {
            Self::Unverified => "setup.unverified",
            Self::ReadConfirmed => "setup.read_only",
            Self::AddressMissing => "setup.address_missing",
            Self::StorageInactive => "setup.storage_inactive",
            Self::GrantPresent => "setup.grant_present",
            Self::GrantMissing => "setup.grant_missing",
            Self::GrantUnknown => "setup.grant_unknown",
            Self::ScopeNotConfigured => "setup.scope_unconfigured",
            Self::RoleDenied => "setup.role_denied",
            Self::OrganizationConfirmed => "setup.organization_confirmed",
            Self::NoVisibleZones => "setup.no_zones",
            Self::ZonePending => "setup.zone_pending",
            Self::ZoneActive => "setup.zone_active",
            Self::OperatorEnabled => "setup.operator_enabled",
            Self::OperatorDisabled => "setup.operator_disabled",
            Self::RateLimited => "setup.rate_limited",
            Self::SessionExpired => "setup.session_expired",
            Self::ProviderUnknown => "setup.provider_unknown",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Observation {
    pub status: Status,
    pub reason: Reason,
    pub observed_at: u64,
    pub retry_after: u64,
}
impl Default for Observation {
    fn default() -> Self {
        Self::new(Status::NotChecked, Reason::Unverified)
    }
}
impl Observation {
    pub fn new(status: Status, reason: Reason) -> Self {
        Self {
            status,
            reason,
            observed_at: 0,
            retry_after: 0,
        }
    }
    pub fn error(error: &AppError) -> Self {
        match error {
            AppError::Forbidden(_) => Self::new(Status::PermissionRequired, Reason::RoleDenied),
            AppError::Unauthenticated => {
                Self::new(Status::PermissionRequired, Reason::SessionExpired)
            }
            AppError::RateLimited(delay) => Self {
                retry_after: (*delay).max(1),
                ..Self::new(Status::Unavailable, Reason::RateLimited)
            },
            AppError::NotFound(_) | AppError::Upstream(_) => {
                Self::new(Status::Unavailable, Reason::ProviderUnknown)
            }
            _ => Self::new(Status::Error, Reason::ProviderUnknown),
        }
    }
}
