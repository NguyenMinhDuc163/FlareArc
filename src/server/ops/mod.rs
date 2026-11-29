//! Cloudflare operations. Every function takes a `Guard`, so account scope and CSRF were
//! already enforced. Request paths are assembled only from ids validated as Cloudflare ids.

pub mod access;
pub mod deploy;
pub mod dns;
pub mod redirects;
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

pub async fn list_zones(g: &Guard) -> Result<Vec<ZoneInfo>, AppError> {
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
    Ok(rows
        .iter()
        .filter_map(|z| {
            Some(ZoneInfo {
                id: s(z, "id")?,
                name: s(z, "name")?,
                status: s(z, "status").unwrap_or_default(),
            })
        })
        .collect())
}
