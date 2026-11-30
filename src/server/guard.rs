//! Authorisation for server functions: session, CSRF token, and account/zone scope.

use super::auth::{authorize, Authed};
use super::cf::Authz;
use super::vault::ct_eq;
use super::AppState;
use crate::logic::validate;
use crate::model::{AppError, Ctx};
use tower_sessions::Session;

pub struct Guard {
    pub app: AppState,
    pub authed: Authed,
    pub account: String,
}

pub fn app_state() -> Result<AppState, AppError> {
    leptos::prelude::use_context::<AppState>()
        .ok_or_else(|| AppError::Internal("Server state is not available.".into()))
}

pub async fn session() -> Result<Session, AppError> {
    leptos_axum::extract::<Session>()
        .await
        .map_err(|_| AppError::Unauthenticated)
}

/// Session-level check (no account): used by `session_info`.
pub async fn guard_session() -> Result<(AppState, Authed), AppError> {
    let app = app_state()?;
    let s = session().await?;
    let a = authorize(&app, &s).await?;
    Ok((app, a))
}

/// Full check for a call that acts on an account: valid session, CSRF token, and an account
/// the OAuth grant really covers. The browser's account id is never trusted on its own.
pub async fn guard(ctx: &Ctx) -> Result<Guard, AppError> {
    let (app, authed) = guard_session().await?;
    if !ct_eq(&authed.entry.csrf, &ctx.csrf) {
        return Err(AppError::Forbidden(
            "The page is out of date. Reload and try again.".into(),
        ));
    }
    let account = validate::cf_id("Account", &ctx.account).map_err(AppError::Invalid)?;
    if !authed.accounts.iter().any(|a| a.id == account) {
        return Err(AppError::Forbidden(
            "This account is not covered by your Cloudflare authorization.".into(),
        ));
    }
    Ok(Guard {
        app,
        authed,
        account,
    })
}

impl Guard {
    pub fn from_mcp(app: AppState, authed: Authed, account: String) -> Result<Self, AppError> {
        let account = validate::cf_id("Account", &account).map_err(AppError::Invalid)?;
        if !authed.accounts.iter().any(|a| a.id == account) {
            return Err(AppError::Forbidden(
                "This account is not covered by the Cloudflare authorization.".into(),
            ));
        }
        Ok(Self {
            app,
            authed,
            account,
        })
    }
    pub fn az(&self) -> &Authz {
        &self.authed.az
    }

    /// Confirms a zone belongs to the selected account for this grant (cached per session).
    pub async fn zone(&self, zone_id: &str) -> Result<crate::model::ZoneInfo, AppError> {
        let zone_id = validate::cf_id("Zone", zone_id).map_err(AppError::Invalid)?;
        let v = self
            .app
            .cf
            .get_value(self.az(), &format!("/zones/{zone_id}"), &[])
            .await
            .map_err(|e| self.map(e))?;
        let owner = v
            .pointer("/account/id")
            .and_then(|x| x.as_str())
            .unwrap_or("");
        if owner != self.account {
            return Err(AppError::Forbidden(
                "That zone does not belong to the selected account.".into(),
            ));
        }
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let mut g = self.authed.entry.auth.lock().await;
        if let Some(a) = g.as_mut() {
            a.verified_zones
                .insert((self.account.clone(), zone_id.clone()));
        }
        Ok(crate::model::ZoneInfo {
            id: zone_id,
            name: s("name"),
            status: s("status"),
        })
    }

    /// A 401 from Cloudflare means the grant no longer works: end the session.
    pub fn map(&self, e: AppError) -> AppError {
        if e == AppError::Unauthenticated {
            let entry = self.authed.entry.clone();
            let app = self.app.clone();
            let sid = self.authed.sid.clone();
            tokio::spawn(async move {
                app.vault.take(&sid);
                entry.kill().await;
            });
        }
        e
    }
}
