//! Read only the requested prerequisite; no subscription or token creation.
use super::guard::Guard;
use crate::{
    model::AppError,
    readiness::{Observation, Reason, Requirement, Status},
};
use serde_json::Value;
pub const R2_TOKEN_SCOPE: &str = "account-api-tokens.write";
pub fn token_grant(g: &Guard) -> Observation {
    if !g.authed.scopes_known {
        return Observation::new(Status::NotChecked, Reason::GrantUnknown);
    }
    if g.authed.scopes.iter().any(|s| s == R2_TOKEN_SCOPE) {
        return Observation::new(Status::Satisfied, Reason::GrantPresent);
    }
    if !g
        .app
        .cfg
        .scopes
        .iter()
        .chain(g.app.cfg.optional_scopes.iter())
        .any(|s| s == R2_TOKEN_SCOPE)
    {
        return Observation::new(Status::OperatorRequired, Reason::ScopeNotConfigured);
    }
    Observation::new(Status::PermissionRequired, Reason::GrantMissing)
}
pub fn r2_inactive(error: &AppError) -> bool {
    // Cloudflare's R2 NotEntitled code, interpreted only in an R2 response.
    matches!(error, AppError::Forbidden(s)|AppError::Invalid(s)|AppError::Upstream(s) if s.contains("(code 10042)"))
}
pub async fn inspect(g: &Guard, requirement: Requirement) -> Observation {
    use Requirement::*;
    let mut observation = match requirement {
        R2Grant => token_grant(g),
        OperatorSsh => Observation::new(
            if g.app.cfg.ssh_targets.iter().any(|v| v.account == g.account) {
                Status::Satisfied
            } else {
                Status::OperatorRequired
            },
            if g.app.cfg.ssh_targets.iter().any(|v| v.account == g.account) {
                Reason::OperatorEnabled
            } else {
                Reason::OperatorDisabled
            },
        ),
        OperatorMcp => Observation::new(
            if g.app.cfg.mcp_enabled {
                Status::Satisfied
            } else {
                Status::OperatorRequired
            },
            if g.app.cfg.mcp_enabled {
                Reason::OperatorEnabled
            } else {
                Reason::OperatorDisabled
            },
        ),
        Domains => match super::ops::refresh_zones(g).await {
            Ok(zones) if zones.iter().any(|z| z.status == "active") => {
                Observation::new(Status::Satisfied, Reason::ZoneActive)
            }
            Ok(zones) if zones.is_empty() => {
                Observation::new(Status::Missing, Reason::NoVisibleZones)
            }
            Ok(zones)
                if zones
                    .iter()
                    .any(|z| matches!(z.status.as_str(), "pending" | "initializing")) =>
            {
                Observation::new(Status::Pending, Reason::ZonePending)
            }
            Ok(_) => Observation::new(Status::Unavailable, Reason::ProviderUnknown),
            Err(e) => Observation::error(&e),
        },
        WorkersAddress | R2Storage | ZeroTrust => {
            let suffix = match requirement {
                WorkersAddress => "workers/subdomain",
                R2Storage => "r2/buckets",
                _ => "access/organizations",
            };
            let query = if requirement == R2Storage {
                vec![("per_page", "1".to_string())]
            } else {
                vec![]
            };
            match g
                .app
                .cf
                .get_value(g.az(), &format!("/accounts/{}/{suffix}", g.account), &query)
                .await
            {
                Ok(v) => match requirement {
                    WorkersAddress => match v.get("subdomain") {
                        Some(Value::String(s)) if !s.is_empty() => {
                            Observation::new(Status::Satisfied, Reason::ReadConfirmed)
                        }
                        Some(Value::String(_)) | Some(Value::Null) => {
                            Observation::new(Status::Missing, Reason::AddressMissing)
                        }
                        _ => Observation::new(Status::Unavailable, Reason::ProviderUnknown),
                    },
                    R2Storage if v.get("buckets").is_some_and(Value::is_array) => {
                        Observation::new(Status::Satisfied, Reason::ReadConfirmed)
                    }
                    ZeroTrust
                        if v.get("auth_domain")
                            .and_then(Value::as_str)
                            .is_some_and(|s| !s.is_empty()) =>
                    {
                        Observation::new(Status::Satisfied, Reason::OrganizationConfirmed)
                    }
                    _ => Observation::new(Status::Unavailable, Reason::ProviderUnknown),
                },
                Err(e) if requirement == R2Storage && r2_inactive(&e) => {
                    Observation::new(Status::Missing, Reason::StorageInactive)
                }
                Err(e) => Observation::error(&e),
            }
        }
    };
    observation.observed_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    observation
}
