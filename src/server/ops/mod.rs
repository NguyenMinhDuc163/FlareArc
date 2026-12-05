//! Cloudflare operations. Every function takes a `Guard`, so account scope and CSRF were
//! already enforced. Request paths are assembled only from ids validated as Cloudflare ids.

pub mod access;
pub mod cloud_deploy;
pub mod deploy;
pub mod diagnose;
pub mod dns;
pub mod mail;
pub mod preflight;
pub mod redirects;
pub mod remote_access;
pub mod tunnels;

use super::guard::Guard;
use crate::logic::validate;
use crate::model::{AppError, ZoneInfo};
use serde_json::Value;

pub fn s(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(Value::as_str).map(str::to_string)
}

pub fn id_arg(label: &str, id: &str) -> Result<String, AppError> {
    validate::cf_id(label, id).map_err(AppError::Invalid)
}

/// Zones of the selected account, cached for 60 seconds per session and account. Only zones
/// whose owner in the response is this account are kept.
pub async fn list_zones(g: &Guard) -> Result<Vec<ZoneInfo>, AppError> {
    let now = std::time::Instant::now();
    if let Some(z) = g.authed.entry.cached_zones(&g.account, now) {
        return Ok(z);
    }
    refresh_zones(g).await
}

/// Explicit user refresh bypasses the short page-read cache and updates it.
pub async fn refresh_zones(g: &Guard) -> Result<Vec<ZoneInfo>, AppError> {
    let now = std::time::Instant::now();
    let rows = g
        .app
        .cf
        .get_all(
            g.az(),
            "/zones",
            &[("account.id", g.account.clone()), ("order", "name".into())],
        )
        .await
        .map_err(|e| g.map(e))?;
    let zones: Vec<ZoneInfo> = rows
        .iter()
        .filter(|z| {
            z.pointer("/account/id")
                .and_then(Value::as_str)
                .is_none_or(|a| a == g.account)
        })
        .filter_map(|z| {
            Some(ZoneInfo {
                id: s(z, "id")?,
                name: s(z, "name")?,
                status: s(z, "status").unwrap_or_default(),
            })
        })
        .collect();
    g.authed.entry.store_zones(&g.account, zones.clone(), now);
    Ok(zones)
}

/// Finds the zone that covers a hostname. Read-only: it never changes anything.
pub async fn detect_zone(
    g: &Guard,
    input: &str,
    allow_url: bool,
) -> Result<crate::model::ZoneDetection, AppError> {
    let zones = list_zones(g).await?;
    Ok(crate::logic::zonematch::detect(input, allow_url, &zones))
}
