//! Cloudflare OAuth 2.0 Authorization Code flow (server side, PKCE S256) and session handling.

use super::cf::Authz;
use super::vault::{ct_eq, Auth, Entry, Pending, PENDING_TTL};
use super::{AppState, Config};
use crate::model::{AccountInfo, AppError};
use axum::extract::{Query, State};
use axum::response::{IntoResponse, Redirect, Response};
use axum::Form;
use oauth2::{
    basic::{BasicClient, BasicErrorResponseType},
    AuthType, AuthUrl, AuthorizationCode, ClientId, ClientSecret, CsrfToken, EndpointNotSet,
    EndpointSet, HttpRequest, HttpResponse, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl,
    RefreshToken, RequestTokenError, RevocationUrl, Scope, StandardRevocableToken, TokenResponse,
    TokenUrl,
};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tower_sessions::Session;

/// RFC 9207 issuer announced by Cloudflare's discovery document.
pub const ISSUER: &str = "https://dash.cloudflare.com";
const REFRESH_SKEW: Duration = Duration::from_secs(90);
pub const API_RATE_PER_MIN: u32 = 600;

type Client = BasicClient<EndpointSet, EndpointNotSet, EndpointNotSet, EndpointSet, EndpointSet>;

pub fn oauth_client(cfg: &Config) -> Result<Client, String> {
    fn e(what: &'static str) -> impl Fn(oauth2::url::ParseError) -> String {
        move |x| format!("invalid {what}: {x}")
    }
    Ok(BasicClient::new(ClientId::new(cfg.client_id.clone()))
        .set_client_secret(ClientSecret::new(
            cfg.client_secret.expose_secret().to_string(),
        ))
        .set_auth_uri(AuthUrl::new(cfg.auth_url.clone()).map_err(e("auth url"))?)
        .set_token_uri(TokenUrl::new(cfg.token_url.clone()).map_err(e("token url"))?)
        .set_revocation_url(RevocationUrl::new(cfg.revoke_url.clone()).map_err(e("revoke url"))?)
        .set_redirect_uri(RedirectUrl::new(cfg.redirect_uri.clone()).map_err(e("redirect uri"))?)
        // client_secret_basic, as registered on the OAuth client.
        .set_auth_type(AuthType::BasicAuth))
}

#[derive(Debug)]
pub struct HttpErr(String);

impl std::fmt::Display for HttpErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for HttpErr {}

/// Bridges `oauth2` to the shared reqwest pool. Redirects are disabled on the client.
async fn send(client: reqwest::Client, req: HttpRequest) -> Result<HttpResponse, HttpErr> {
    let (parts, body) = req.into_parts();
    let resp = client
        .request(parts.method, parts.uri.to_string())
        .headers(parts.headers)
        .body(body)
        .send()
        .await
        .map_err(|e| {
            HttpErr(if e.is_timeout() {
                "token endpoint timed out".into()
            } else {
                "token endpoint unreachable".into()
            })
        })?;
    let mut b = http::Response::builder().status(resp.status());
    for (k, v) in resp.headers() {
        b = b.header(k, v);
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|_| HttpErr("token response cut off".into()))?;
    b.body(bytes.to_vec())
        .map_err(|_| HttpErr("bad token response".into()))
}

pub async fn session_id(session: &Session) -> Result<String, AppError> {
    // Persist on every login start. A browser can retain a validly signed
    // session cookie after this process restarts while the in-memory store is
    // empty; saving here recreates that record before the OAuth round trip.
    session
        .insert("v", 1u8)
        .await
        .map_err(|_| AppError::Internal("Session store error.".into()))?;
    session
        .save()
        .await
        .map_err(|_| AppError::Internal("Session store error.".into()))?;
    session
        .id()
        .map(|i| i.to_string())
        .ok_or_else(|| AppError::Internal("Session id missing.".into()))
}

pub fn login_redirect(code: &str) -> Response {
    Redirect::to(&format!("/login?e={code}")).into_response()
}

#[derive(Default, Deserialize)]
pub struct LoginQuery {
    access: Option<String>,
}

/// `GET /auth/login`: starts the flow. The state and PKCE verifier stay in the vault.
pub async fn login(
    State(app): State<AppState>,
    session: Session,
    Query(query): Query<LoginQuery>,
) -> Response {
    let Ok(sid) = session_id(&session).await else {
        return login_redirect("internal");
    };
    let now = Instant::now();
    let entry = match app.vault.get_or_create(&sid, now) {
        Ok(e) => e,
        Err(_) => return login_redirect("busy"),
    };
    {
        let p = entry.pending.lock().expect("pending lock");
        if p.as_ref()
            .is_some_and(|p| now.duration_since(p.created) < Duration::from_secs(2))
        {
            return login_redirect("slow");
        }
    }
    let Ok(client) = oauth_client(&app.cfg) else {
        return login_redirect("internal");
    };
    let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
    let optional_return = match query.access.as_deref() {
        Some("r2") => Some("/drive"),
        Some("mail") => Some("/mail"),
        Some("workers") => Some("/workers"),
        _ => None,
    };
    let request_optional = optional_return.is_some();
    let mut requested_scopes = app.cfg.scopes.clone();
    if request_optional {
        let additional = if query.access.as_deref() == Some("workers") {
            &app.cfg.workers_scopes
        } else {
            &app.cfg.optional_scopes
        };
        for scope in additional {
            if !requested_scopes.contains(scope) {
                requested_scopes.push(scope.clone());
            }
        }
    }
    let mut req = client
        .authorize_url(CsrfToken::new_random)
        .set_pkce_challenge(challenge);
    for s in &requested_scopes {
        req = req.add_scope(Scope::new(s.clone()));
    }
    let (url, state) = req.url();
    *entry.pending.lock().expect("pending lock") = Some(Pending {
        state: state.secret().clone(),
        verifier: SecretString::from(verifier.secret().clone()),
        created: now,
        requested_scopes,
        return_to: optional_return.map(str::to_string),
    });
    Redirect::to(url.as_str()).into_response()
}

#[derive(Deserialize)]
pub struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
    iss: Option<String>,
}

/// `GET /auth/callback`. The query (code, state) is never logged.
pub async fn callback(
    State(app): State<AppState>,
    session: Session,
    Query(q): Query<CallbackQuery>,
) -> Response {
    let Some(old_sid) = session.id().map(|i| i.to_string()) else {
        return login_redirect("expired");
    };
    let now = Instant::now();
    let Some(entry) = app.vault.get(&old_sid, now) else {
        return login_redirect("expired");
    };
    // One-shot: the pending state is consumed whatever happens next.
    let pending = entry.pending.lock().expect("pending lock").take();
    let Some(pending) = pending else {
        return login_redirect("expired");
    };
    if now.duration_since(pending.created) > PENDING_TTL {
        return login_redirect("expired");
    }
    match q.state.as_deref() {
        Some(s) if ct_eq(s, &pending.state) => {}
        _ => return login_redirect("state"),
    }
    if q.error.is_some() {
        return pending
            .return_to
            .as_deref()
            .map(|path| Redirect::to(path).into_response())
            .unwrap_or_else(|| login_redirect("denied"));
    }
    if q.iss.as_deref().is_some_and(|iss| iss != ISSUER) {
        return login_redirect("issuer");
    }
    let Some(code) = q.code.filter(|c| !c.is_empty() && c.len() < 4096) else {
        return login_redirect("denied");
    };
    let Ok(client) = oauth_client(&app.cfg) else {
        return login_redirect("internal");
    };
    let http = app.http.clone();
    let tok = client
        .exchange_code(AuthorizationCode::new(code))
        .set_pkce_verifier(PkceCodeVerifier::new(
            pending.verifier.expose_secret().to_string(),
        ))
        .request_async(&|r: HttpRequest| send(http.clone(), r))
        .await;
    let tok = match tok {
        Ok(t) => t,
        Err(e) => {
            tracing::warn!("token exchange failed: {}", short_token_error(&e));
            return login_redirect("exchange");
        }
    };
    let access = SecretString::from(tok.access_token().secret().clone());
    let refresh = tok
        .refresh_token()
        .map(|r| SecretString::from(r.secret().clone()));
    let expires_at = tok.expires_in().map(|d| now + d);
    let scopes_known = tok.scopes().is_some();
    let scopes: Vec<String> = tok
        .scopes()
        .map(|s| s.iter().map(|x| x.to_string()).collect())
        .unwrap_or_else(|| pending.requested_scopes.clone());

    let az = Authz {
        token: access.clone(),
    };
    let accounts: Vec<AccountInfo> = match app.cf.get_all(&az, "/accounts", &[]).await {
        Ok(list) => list
            .iter()
            .filter_map(|a| {
                Some(AccountInfo {
                    id: a.get("id")?.as_str()?.to_string(),
                    name: a.get("name")?.as_str()?.to_string(),
                })
            })
            .collect(),
        Err(AppError::Forbidden(_)) => return login_redirect("scope"),
        Err(_) => return login_redirect("accounts"),
    };
    if accounts.is_empty() {
        return login_redirect("noaccount");
    }

    // Fresh session id after authentication, against fixation.
    if session.cycle_id().await.is_err() || session.save().await.is_err() {
        return login_redirect("internal");
    }
    let Some(new_sid) = session.id().map(|i| i.to_string()) else {
        return login_redirect("internal");
    };
    if !app.vault.rekey(&old_sid, &new_sid) {
        return login_redirect("expired");
    }
    *entry.auth.lock().await = Some(Auth {
        access,
        refresh,
        expires_at,
        accounts,
        scopes,
        scopes_known,
        verified_zones: HashSet::new(),
    });
    entry
        .authed
        .store(true, std::sync::atomic::Ordering::SeqCst);
    if let Ok(Some(raw)) = session.get::<String>("mcp_authorize").await {
        let _ = session.remove::<String>("mcp_authorize").await;
        if let Ok(q) = serde_json::from_str::<crate::server::mcp::AuthorizeQuery>(&raw) {
            let encoded = url::form_urlencoded::Serializer::new(String::new())
                .append_pair("response_type", &q.response_type)
                .append_pair("client_id", &q.client_id)
                .append_pair("redirect_uri", &q.redirect_uri)
                .append_pair("state", q.state.as_deref().unwrap_or(""))
                .append_pair("code_challenge", &q.code_challenge)
                .append_pair("code_challenge_method", &q.code_challenge_method)
                .append_pair("resource", q.resource.as_deref().unwrap_or(""))
                .append_pair("scope", q.scope.as_deref().unwrap_or(""))
                .finish();
            return Redirect::to(&format!("/mcp/oauth/authorize?{encoded}")).into_response();
        }
    }
    Redirect::to(pending.return_to.as_deref().unwrap_or("/")).into_response()
}

fn short_token_error(e: &RequestTokenError<HttpErr, oauth2::basic::BasicErrorResponse>) -> String {
    match e {
        RequestTokenError::ServerResponse(r) => format!("server error {:?}", r.error()),
        RequestTokenError::Request(r) => format!("request: {r}"),
        RequestTokenError::Parse(..) => "unparseable response".into(),
        RequestTokenError::Other(_) => "other".into(),
    }
}

#[derive(Deserialize)]
pub struct LogoutForm {
    csrf: String,
}

/// `POST /auth/logout` (Origin checked by middleware, CSRF token checked here).
pub async fn logout(
    State(app): State<AppState>,
    session: Session,
    Form(f): Form<LogoutForm>,
) -> Response {
    let sid = session.id().map(|i| i.to_string());
    let entry = sid
        .as_deref()
        .and_then(|s| app.vault.get(s, Instant::now()));
    if let Some(e) = &entry {
        if !ct_eq(&e.csrf, &f.csrf) {
            return (axum::http::StatusCode::FORBIDDEN, "Invalid CSRF token.").into_response();
        }
    }
    let mut revoked_ok = true;
    if let (Some(sid), Some(entry)) = (sid.as_deref(), entry) {
        app.vault.take(sid);
        // Copy the tokens out, then kill: a refresh that was in flight sees `dead` and stores nothing.
        let (access, refresh) = {
            let g = entry.auth.lock().await;
            g.as_ref()
                .map(|a| (Some(a.access.clone()), a.refresh.clone()))
                .unwrap_or((None, None))
        };
        entry.kill().await;
        revoked_ok = revoke(&app, access, refresh).await;
    }
    let _ = session.flush().await;
    login_redirect(if revoked_ok { "loggedout" } else { "revoke" })
}

async fn revoke(
    app: &AppState,
    access: Option<SecretString>,
    refresh: Option<SecretString>,
) -> bool {
    let Ok(client) = oauth_client(&app.cfg) else {
        return false;
    };
    let mut ok = true;
    let mut tokens = Vec::new();
    if let Some(r) = refresh {
        tokens.push(StandardRevocableToken::RefreshToken(RefreshToken::new(
            r.expose_secret().to_string(),
        )));
    }
    if let Some(a) = access {
        tokens.push(StandardRevocableToken::AccessToken(
            oauth2::AccessToken::new(a.expose_secret().to_string()),
        ));
    }
    for t in tokens {
        let http = app.http.clone();
        match client.revoke_token(t) {
            Ok(req) => {
                if req
                    .request_async(&|r: HttpRequest| send(http.clone(), r))
                    .await
                    .is_err()
                {
                    ok = false;
                }
            }
            Err(_) => ok = false,
        }
    }
    ok
}

pub struct Authed {
    pub sid: String,
    pub entry: Arc<Entry>,
    pub az: Authz,
    pub accounts: Vec<AccountInfo>,
    pub scopes: Vec<String>,
    pub scopes_known: bool,
}

/// Resolves the session to usable credentials, refreshing the access token when it is about to
/// expire. Only one refresh runs per session; the per-session mutex is held across the network call.
pub async fn authorize(app: &AppState, session: &Session) -> Result<Authed, AppError> {
    let sid = session
        .id()
        .map(|i| i.to_string())
        .ok_or(AppError::Unauthenticated)?;
    authorize_sid(app, &sid, true).await
}

/// Resolves an owner session for MCP. MCP activity deliberately does not extend browser idle TTL.
pub async fn authorize_sid(app: &AppState, sid: &str, touch: bool) -> Result<Authed, AppError> {
    let sid = sid.to_string();
    let now = Instant::now();
    let entry = app.vault.get(&sid, now).ok_or(AppError::Unauthenticated)?;
    if !entry.allow_request(now, API_RATE_PER_MIN) {
        return Err(AppError::RateLimited(30));
    }
    if touch {
        entry.touch(now);
    }
    let mut guard = entry.auth.lock().await;
    let auth = guard.as_mut().ok_or(AppError::Unauthenticated)?;
    if auth.expires_at.is_some_and(|t| t <= now + REFRESH_SKEW) {
        let Some(refresh) = auth.refresh.clone() else {
            drop(guard);
            entry.kill().await;
            app.vault.take(&sid);
            return Err(AppError::Unauthenticated);
        };
        match refresh_tokens(app, &refresh).await {
            Ok(new) => {
                if entry.is_dead() {
                    return Err(AppError::Unauthenticated);
                }
                auth.access = new.0;
                if let Some(r) = new.1 {
                    auth.refresh = Some(r);
                }
                auth.expires_at = new.2.map(|d| Instant::now() + d);
            }
            Err(RefreshFail::Revoked) => {
                drop(guard);
                entry.kill().await;
                app.vault.take(&sid);
                return Err(AppError::Unauthenticated);
            }
            Err(RefreshFail::Temporary) => {
                return Err(AppError::Upstream(
                    "Could not renew the Cloudflare authorization. Try again in a moment.".into(),
                ))
            }
        }
    }
    let az = Authz {
        token: auth.access.clone(),
    };
    let accounts = auth.accounts.clone();
    let (scopes, scopes_known) = (auth.scopes.clone(), auth.scopes_known);
    drop(guard);
    Ok(Authed {
        scopes,
        scopes_known,
        sid,
        entry,
        az,
        accounts,
    })
}

pub enum RefreshFail {
    Revoked,
    Temporary,
}

async fn refresh_tokens(
    app: &AppState,
    refresh: &SecretString,
) -> Result<(SecretString, Option<SecretString>, Option<Duration>), RefreshFail> {
    let client = oauth_client(&app.cfg).map_err(|_| RefreshFail::Temporary)?;
    let http = app.http.clone();
    let rt = RefreshToken::new(refresh.expose_secret().to_string());
    match client
        .exchange_refresh_token(&rt)
        .request_async(&|r: HttpRequest| send(http.clone(), r))
        .await
    {
        Ok(t) => Ok((
            SecretString::from(t.access_token().secret().clone()),
            t.refresh_token()
                .map(|r| SecretString::from(r.secret().clone())),
            t.expires_in(),
        )),
        Err(RequestTokenError::ServerResponse(r))
            if matches!(
                r.error(),
                BasicErrorResponseType::InvalidGrant
                    | BasicErrorResponseType::InvalidClient
                    | BasicErrorResponseType::UnauthorizedClient
            ) =>
        {
            Err(RefreshFail::Revoked)
        }
        Err(_) => Err(RefreshFail::Temporary),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::server::config::Config;

    fn cfg() -> Config {
        Config {
            client_id: "cid".into(),
            client_secret: SecretString::from("sec".to_string()),
            redirect_uri: "https://m.example.com/auth/callback".into(),
            scopes: vec!["offline_access".into(), "account.read".into()],
            optional_scopes: vec!["account-api-tokens.write".into()],
            workers_scopes: vec![],
            app_origin: "https://m.example.com".into(),
            cookie_secure: true,
            idle_ttl: Duration::from_secs(3600),
            absolute_ttl: Duration::from_secs(7200),
            ssh_targets: vec![],
            known_hosts: None,
            api_base: "https://api.example".into(),
            auth_url: "https://dash.cloudflare.com/oauth2/auth".into(),
            token_url: "https://dash.cloudflare.com/oauth2/token".into(),
            revoke_url: "https://dash.cloudflare.com/oauth2/revoke".into(),
            dev_fixture: false,
            mcp_enabled: false,
        }
    }

    #[test]
    fn authorization_url_carries_pkce_state_and_scopes() {
        let c = oauth_client(&cfg()).unwrap();
        let (challenge, _v) = PkceCodeChallenge::new_random_sha256();
        let (url, state) = c
            .authorize_url(CsrfToken::new_random)
            .set_pkce_challenge(challenge)
            .add_scope(Scope::new("offline_access".into()))
            .add_scope(Scope::new("account.read".into()))
            .url();
        let q: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
        assert_eq!(url.host_str(), Some("dash.cloudflare.com"));
        assert_eq!(url.path(), "/oauth2/auth");
        assert_eq!(q["response_type"], "code");
        assert_eq!(q["client_id"], "cid");
        assert_eq!(q["redirect_uri"], "https://m.example.com/auth/callback");
        assert_eq!(q["code_challenge_method"], "S256");
        assert_eq!(q["scope"], "offline_access account.read");
        assert_eq!(q["state"], *state.secret());
        assert!(
            !url.as_str().contains("sec"),
            "client secret never appears in the authorization URL"
        );
    }

    #[test]
    fn states_are_unique() {
        assert_ne!(
            CsrfToken::new_random().secret(),
            CsrfToken::new_random().secret()
        );
    }

    #[test]
    fn state_comparison_rejects_mismatch_and_length_tricks() {
        assert!(ct_eq("abc", "abc"));
        assert!(!ct_eq("abc", "abd"));
        assert!(!ct_eq("", "a"));
    }

    #[tokio::test]
    async fn authorize_without_session_or_vault_entry_is_unauthenticated() {
        let app = AppState::new(cfg()).unwrap();
        let store = tower_sessions::MemoryStore::default();
        let session = Session::new(None, Arc::new(store), None);
        assert_eq!(
            authorize(&app, &session).await.err(),
            Some(AppError::Unauthenticated)
        );
    }
}
