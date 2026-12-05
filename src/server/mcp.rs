//! OAuth-protected MCP server. Credentials remain in the browser owner's RAM vault; MCP tokens
//! are opaque, hashed at rest and resolve to a least-privilege grant only.

use super::{auth, guard::Guard, AppState};
use crate::model::*;
use axum::{
    body::Body,
    extract::{Form, Query, Request, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    Json,
};
use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager, StreamableHttpServerConfig, StreamableHttpService,
};
use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router, ServerHandler,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tower::ServiceExt;
use tower_sessions::Session;

mod inventory;
use inventory::{BucketInput, DatabaseInput, ListInput, NameInput};

const ACCESS_TTL: Duration = Duration::from_secs(15 * 60);
const REFRESH_TTL: Duration = Duration::from_secs(24 * 60 * 60);
const CODE_TTL: Duration = Duration::from_secs(2 * 60);
const PLAN_TTL: Duration = Duration::from_secs(10 * 60);
const MAX_CLIENTS: usize = 500;
const MAX_GRANTS: usize = 2000;
const MCP_SCOPES: [&str; 13] = [
    "infra:read",
    "infra:diagnose",
    "deploy:write",
    "remote:write",
    "tunnel:write",
    "dns:write",
    "access:write",
    "infra:delete",
    "workers:read",
    "pages:read",
    "r2:read",
    "d1:read",
    "mail:read",
];

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn hash(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn pkce(verifier: &str) -> String {
    use base64::Engine;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}
fn clean(s: &str, max: usize) -> Option<String> {
    let s = s.trim();
    (!s.is_empty() && s.len() <= max && !s.chars().any(char::is_control)).then(|| s.to_string())
}
fn valid_redirect(raw: &str) -> bool {
    let Ok(u) = url::Url::parse(raw) else {
        return false;
    };
    if u.fragment().is_some() || !u.username().is_empty() || u.password().is_some() {
        return false;
    }
    if u.scheme() == "https" {
        return match u.host() {
            Some(url::Host::Domain(host)) => host
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-')),
            Some(url::Host::Ipv4(_)) | Some(url::Host::Ipv6(_)) => true,
            None => false,
        };
    }
    u.scheme() == "http" && matches!(u.host_str(), Some("localhost" | "127.0.0.1" | "::1"))
}

#[derive(Clone, Debug, Serialize)]
pub struct GrantView {
    pub id: String,
    pub client_name: String,
    pub account_id: String,
    pub zones: Vec<String>,
    pub mode: String,
    pub tools: Vec<String>,
    pub created_at: u64,
    pub last_used_at: Option<u64>,
    pub expires_at: u64,
    pub revoked: bool,
}

#[derive(Clone)]
struct Client {
    name: String,
    redirects: Vec<String>,
    created: Instant,
}
#[derive(Clone)]
struct PendingAuth {
    client_id: String,
    redirect_uri: String,
    state: String,
    challenge: String,
    owner_sid: String,
    requested_scopes: Vec<String>,
    created: Instant,
}
#[derive(Clone)]
struct AuthCode {
    client_id: String,
    redirect_uri: String,
    challenge: String,
    owner_sid: String,
    account: String,
    zones: Vec<String>,
    mode: String,
    tools: Vec<String>,
    grant_ttl: Duration,
    expires: Instant,
}
#[derive(Clone)]
struct Grant {
    view: GrantView,
    owner_sid: String,
    client_id: String,
    generation: u64,
}
#[derive(Clone)]
struct Token {
    grant_id: String,
    generation: u64,
    expires: Instant,
}
#[derive(Clone, Serialize)]
enum PlanPayload {
    Quick(DeployInput),
    Remote(RemoteAccessInput),
    RemoteRemove(String),
    Resource(ResourceChange),
}
impl PlanPayload {
    fn destructive(&self) -> bool {
        matches!(self, PlanPayload::RemoteRemove(_))
            || matches!(
                self,
                PlanPayload::Resource(
                    ResourceChange::TunnelDelete { .. }
                        | ResourceChange::PublishedRouteDelete { .. }
                        | ResourceChange::PrivateRouteDelete { .. }
                        | ResourceChange::DnsDelete { .. }
                        | ResourceChange::AccessAppDelete { .. }
                        | ResourceChange::AccessPolicyDelete { .. }
                        | ResourceChange::AppPolicyDetach { .. }
                        | ResourceChange::RedirectDelete { .. }
                )
            )
    }
}
#[derive(Clone)]
struct Plan {
    id: String,
    grant_id: String,
    digest: String,
    summary: String,
    details: Value,
    created: Instant,
    expires: Instant,
    approved: bool,
    approved_digest: Option<String>,
    grant_generation: u64,
    denied: bool,
    consumed: bool,
    result: Option<Result<CallToolResult, rmcp::ErrorData>>,
    payload: PlanPayload,
}
enum PlanClaim {
    ApprovalRequired,
    Pending,
    Replay(Result<CallToolResult, rmcp::ErrorData>),
    Execute(PlanPayload, Value),
}
impl Plan {
    fn claim(
        &mut self,
        grant_id: &str,
        generation: u64,
        kind: &str,
        now: Instant,
    ) -> Result<PlanClaim, rmcp::ErrorData> {
        if self.grant_id != grant_id {
            return Err(err("Plan belongs to another grant."));
        }
        let matches_kind = matches!(
            (&self.payload, kind),
            (PlanPayload::Quick(_), "quick")
                | (PlanPayload::Remote(_), "remote")
                | (PlanPayload::RemoteRemove(_), "remove")
                | (PlanPayload::Resource(_), "resource")
        );
        if !matches_kind {
            return Err(err("Plan type does not match this apply tool."));
        }
        if self.denied {
            return Err(err("Plan was denied."));
        }
        if self.grant_generation != generation
            || (self.approved && self.approved_digest.as_deref() != Some(self.digest.as_str()))
        {
            return Err(err(
                "Plan approval is stale. Create and approve a new plan.",
            ));
        }
        // A consumed plan can only return its existing result/status, never mutate again.
        if self.consumed {
            return Ok(match &self.result {
                Some(r) => PlanClaim::Replay(r.clone()),
                None => PlanClaim::Pending,
            });
        }
        if self.expires <= now {
            return Err(err("Plan expired. Create and approve a new plan."));
        }
        if !self.approved {
            return Ok(PlanClaim::ApprovalRequired);
        }
        self.consumed = true;
        Ok(PlanClaim::Execute(
            self.payload.clone(),
            self.details.clone(),
        ))
    }
    fn status(&self) -> &'static str {
        if self.denied {
            "denied"
        } else if self.consumed {
            match &self.result {
                Some(Ok(_)) => "completed",
                Some(Err(_)) => "failed",
                None => "pending",
            }
        } else if self.expires <= Instant::now() {
            "expired"
        } else if self.approved {
            "approved"
        } else {
            "approval_required"
        }
    }
}

#[derive(Clone)]
struct Audit {
    owner_sid: String,
    grant_id: String,
    action: String,
    status: String,
    at: u64,
}

#[derive(Default)]
struct Store {
    clients: HashMap<String, Client>,
    pending: HashMap<String, PendingAuth>,
    codes: HashMap<String, AuthCode>,
    grants: HashMap<String, Grant>,
    access: HashMap<String, Token>,
    refresh: HashMap<String, Token>,
    spent_refresh: HashMap<String, (String, Instant)>,
    plans: HashMap<String, Plan>,
    audit: VecDeque<Audit>,
}

#[derive(Clone, Default)]
pub struct McpState(Arc<Mutex<Store>>);
impl McpState {
    pub fn new() -> Self {
        Self::default()
    }
    fn purge(s: &mut Store) {
        let now = Instant::now();
        let unix = now_unix();
        s.clients
            .retain(|_, c| now.duration_since(c.created) < Duration::from_secs(86400));
        s.codes.retain(|_, c| c.expires > now);
        s.access.retain(|_, t| t.expires > now);
        s.refresh.retain(|_, t| t.expires > now);
        s.spent_refresh.retain(|_, (_, expires)| *expires > now);
        s.plans.retain(|_, p| p.expires > now);
        s.pending
            .retain(|_, p| now.duration_since(p.created) < Duration::from_secs(600));
        s.grants
            .retain(|_, g| !g.view.revoked && g.view.expires_at > unix);
        s.access
            .retain(|_, token| s.grants.contains_key(&token.grant_id));
        s.refresh
            .retain(|_, token| s.grants.contains_key(&token.grant_id));
        s.plans
            .retain(|_, plan| s.grants.contains_key(&plan.grant_id));
    }
    fn push_audit(s: &mut Store, audit: Audit) {
        s.audit.push_front(audit);
        while s.audit.len() > 10_000 {
            s.audit.pop_back();
        }
    }
    pub fn activity_for(&self, sid: &str) -> Vec<McpAuditInfo> {
        let Ok(s) = self.0.lock() else {
            return vec![];
        };
        s.audit
            .iter()
            .filter(|event| event.owner_sid == sid)
            .take(500)
            .map(|event| McpAuditInfo {
                grant_id: event.grant_id.clone(),
                action: event.action.clone(),
                status: event.status.clone(),
                at: event.at,
            })
            .collect()
    }
    pub fn grants_for(&self, sid: &str) -> Vec<GrantView> {
        let Ok(mut s) = self.0.lock() else {
            return vec![];
        };
        Self::purge(&mut s);
        s.grants
            .values()
            .filter(|g| g.owner_sid == sid)
            .map(|g| g.view.clone())
            .collect()
    }
    pub fn revoke(&self, sid: &str, id: &str) -> bool {
        let Ok(mut s) = self.0.lock() else {
            return false;
        };
        let Some(g) = s.grants.get_mut(id) else {
            return false;
        };
        if g.owner_sid != sid {
            return false;
        }
        g.view.revoked = true;
        g.generation += 1;
        Self::push_audit(
            &mut s,
            Audit {
                owner_sid: sid.into(),
                grant_id: id.into(),
                action: "grant_revoke".into(),
                status: "ok".into(),
                at: now_unix(),
            },
        );
        true
    }
    pub fn pending_plans(&self, sid: &str) -> Vec<McpPlanInfo> {
        let Ok(mut s) = self.0.lock() else {
            return vec![];
        };
        Self::purge(&mut s);
        s.plans
            .values()
            .filter(|p| !p.consumed)
            .filter_map(|p| {
                let g = s.grants.get(&p.grant_id)?;
                (g.owner_sid == sid).then(|| McpPlanInfo {
                    id: p.id.clone(),
                    summary: p.summary.clone(),
                    client_name: g.view.client_name.clone(),
                    account_id: g.view.account_id.clone(),
                    details: p.details.clone(),
                    destructive: p.payload.destructive(),
                    expires_at: now_unix()
                        + p.expires
                            .saturating_duration_since(Instant::now())
                            .as_secs(),
                    approved: p.approved,
                })
            })
            .collect()
    }
    pub fn decide_plan(&self, sid: &str, id: &str, approve: bool) -> bool {
        let Ok(mut s) = self.0.lock() else {
            return false;
        };
        let Some(gid) = s.plans.get(id).map(|p| p.grant_id.clone()) else {
            return false;
        };
        if s.grants
            .get(&gid)
            .is_none_or(|g| g.owner_sid != sid || g.view.revoked || g.view.expires_at <= now_unix())
        {
            return false;
        }
        let decided = if let Some(p) = s.plans.get_mut(id) {
            if p.consumed || p.expires <= Instant::now() {
                return false;
            }
            if approve {
                p.approved = true;
                p.approved_digest = Some(p.digest.clone())
            } else {
                p.denied = true;
                p.consumed = true
            };
            true
        } else {
            false
        };
        if decided {
            Self::push_audit(
                &mut s,
                Audit {
                    owner_sid: sid.into(),
                    grant_id: gid,
                    action: "plan_decision".into(),
                    status: if approve { "approved" } else { "denied" }.into(),
                    at: now_unix(),
                },
            );
        }
        decided
    }
}

pub fn tool_catalog() -> Vec<McpToolInfo> {
    [
        ("get_context", "infra:read", false),
        ("list_accounts", "infra:read", false),
        ("list_zones", "infra:read", false),
        ("detect_zone", "infra:read", false),
        ("check_permissions", "infra:read", false),
        ("list_tunnels", "infra:read", false),
        ("list_connectors", "infra:read", false),
        ("list_published_routes", "infra:read", false),
        ("list_private_routes", "infra:read", false),
        ("list_virtual_networks", "infra:read", false),
        ("list_dns_records", "infra:read", false),
        ("list_applications", "infra:read", false),
        ("list_policies", "infra:read", false),
        ("get_application_policies", "infra:read", false),
        ("list_redirect_rules", "infra:read", false),
        ("remote_access_list", "infra:read", false),
        ("remote_access_edit_input", "infra:read", false),
        ("diagnose_connection", "infra:diagnose", false),
        ("plan_status", "approval", false),
        ("resource_change_preview", "scoped write", false),
        ("resource_change_apply", "scoped write", true),
        ("quick_deploy_preview", "deploy:write", false),
        ("quick_deploy_apply", "deploy:write", true),
        ("remote_access_preview", "remote:write", false),
        ("remote_access_apply", "remote:write", true),
        (
            "remote_access_remove_preview",
            "remote:write + infra:delete",
            false,
        ),
        (
            "remote_access_remove_apply",
            "remote:write + infra:delete",
            true,
        ),
    ]
    .into_iter()
    .chain(
        inventory::TOOLS
            .into_iter()
            .map(|(name, group)| (name, group, false)),
    )
    .map(|(name, group, mutating)| McpToolInfo {
        name: name.into(),
        group: group.into(),
        mutating,
    })
    .collect()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegisterRequest {
    client_name: String,
    redirect_uris: Vec<String>,
    token_endpoint_auth_method: Option<String>,
    grant_types: Option<Vec<String>>,
    response_types: Option<Vec<String>>,
}

pub async fn metadata(State(app): State<AppState>) -> Json<Value> {
    let o = &app.cfg.app_origin;
    Json(
        json!({"issuer":o,"authorization_endpoint":format!("{o}/mcp/oauth/authorize"),"token_endpoint":format!("{o}/mcp/oauth/token"),"registration_endpoint":format!("{o}/mcp/oauth/register"),"revocation_endpoint":format!("{o}/mcp/oauth/revoke"),"response_types_supported":["code"],"grant_types_supported":["authorization_code","refresh_token"],"code_challenge_methods_supported":["S256"],"token_endpoint_auth_methods_supported":["none"],"scopes_supported":MCP_SCOPES}),
    )
}
pub async fn protected_metadata(State(app): State<AppState>) -> Json<Value> {
    let o = &app.cfg.app_origin;
    Json(
        json!({"resource":format!("{o}/mcp"),"authorization_servers":[o],"bearer_methods_supported":["header"],"scopes_supported":MCP_SCOPES}),
    )
}
pub async fn register(State(app): State<AppState>, Json(r): Json<RegisterRequest>) -> Response {
    if !app.cfg.mcp_enabled {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"error":"temporarily_unavailable"})),
        )
            .into_response();
    }
    let Some(name) = clean(&r.client_name, 80) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid_client_metadata"})),
        )
            .into_response();
    };
    if r.redirect_uris.is_empty()
        || r.redirect_uris.len() > 5
        || r.redirect_uris.iter().any(|u| !valid_redirect(u))
        || r.token_endpoint_auth_method
            .as_deref()
            .is_some_and(|m| m != "none")
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid_redirect_uri"})),
        )
            .into_response();
    }
    if r.grant_types.as_ref().is_some_and(|v| {
        v.iter()
            .any(|x| x != "authorization_code" && x != "refresh_token")
    }) || r
        .response_types
        .as_ref()
        .is_some_and(|v| v.iter().any(|x| x != "code"))
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid_client_metadata"})),
        )
            .into_response();
    }
    let id = crate::server::vault::random_token(24);
    let mut s = app.mcp.0.lock().expect("mcp store");
    McpState::purge(&mut s);
    if s.clients.len() >= MAX_CLIENTS {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({"error":"server_error"})),
        )
            .into_response();
    }
    s.clients.insert(
        id.clone(),
        Client {
            name: name.clone(),
            redirects: r.redirect_uris.clone(),
            created: Instant::now(),
        },
    );
    (StatusCode::CREATED,Json(json!({"client_id":id,"client_name":name,"redirect_uris":r.redirect_uris,"token_endpoint_auth_method":"none","grant_types":["authorization_code","refresh_token"],"response_types":["code"]}))).into_response()
}

#[derive(Clone, Serialize, Deserialize)]
pub struct AuthorizeQuery {
    pub response_type: String,
    pub client_id: String,
    pub redirect_uri: String,
    pub state: Option<String>,
    pub code_challenge: String,
    pub code_challenge_method: String,
    pub resource: Option<String>,
    pub scope: Option<String>,
}

fn consent_response(mut response: Response, app_origin: &str, redirect_uri: &str) -> Response {
    if !valid_redirect(redirect_uri) {
        return (StatusCode::BAD_REQUEST, "Invalid redirect URI.").into_response();
    }
    let Ok(callback) = url::Url::parse(redirect_uri) else {
        return (StatusCode::BAD_REQUEST, "Invalid redirect URI.").into_response();
    };
    let policy = super::routes::content_security_policy(
        app_origin,
        Some(&callback.origin().ascii_serialization()),
    );
    let Ok(policy) = HeaderValue::from_str(&policy) else {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not prepare consent.",
        )
            .into_response();
    };
    response
        .headers_mut()
        .insert(header::CONTENT_SECURITY_POLICY, policy);
    response
}

pub async fn authorize(
    State(app): State<AppState>,
    headers: HeaderMap,
    session: Session,
    Query(q): Query<AuthorizeQuery>,
) -> Response {
    if !app.cfg.mcp_enabled {
        return (StatusCode::SERVICE_UNAVAILABLE, "MCP is disabled.").into_response();
    }
    let client = {
        let s = app.mcp.0.lock().expect("mcp store");
        s.clients.get(&q.client_id).cloned()
    };
    let Some(client) = client else {
        return (StatusCode::BAD_REQUEST, "Unknown OAuth client.").into_response();
    };
    if q.response_type != "code"
        || q.code_challenge_method != "S256"
        || q.code_challenge.len() > 128
        || !client.redirects.iter().any(|u| u == &q.redirect_uri)
    {
        return (StatusCode::BAD_REQUEST, "Invalid authorization request.").into_response();
    }
    if q.resource
        .as_deref()
        .is_some_and(|r| r != format!("{}/mcp", app.cfg.app_origin))
        || q.scope.as_deref().is_some_and(|s| s.len() > 256)
    {
        return (StatusCode::BAD_REQUEST, "Invalid resource or scope.").into_response();
    }
    let requested_scopes: Vec<String> = q
        .scope
        .as_deref()
        .unwrap_or_default()
        .split_ascii_whitespace()
        .map(str::to_string)
        .collect();
    if requested_scopes
        .iter()
        .any(|scope| !MCP_SCOPES.contains(&scope.as_str()))
        || (!requested_scopes.is_empty()
            && !requested_scopes.iter().any(|scope| scope == "infra:read"))
    {
        return (StatusCode::BAD_REQUEST, "Unsupported OAuth scope.").into_response();
    }
    let visible_scopes = requested_scopes.clone();
    let redirect_uri = q.redirect_uri.clone();
    let sid = match session.id().map(|x| x.to_string()) {
        Some(s)
            if app
                .vault
                .get(&s, Instant::now())
                .is_some_and(|e| e.authed.load(std::sync::atomic::Ordering::SeqCst)) =>
        {
            s
        }
        _ => {
            let raw = serde_json::to_string(&q).unwrap_or_default();
            let _ = session.insert("mcp_authorize", raw).await;
            return Redirect::to("/auth/login").into_response();
        }
    };
    let id = crate::server::vault::random_token(24);
    let state = q.state.unwrap_or_default();
    app.mcp.0.lock().expect("mcp store").pending.insert(
        id.clone(),
        PendingAuth {
            client_id: q.client_id,
            redirect_uri: q.redirect_uri,
            state,
            challenge: q.code_challenge,
            owner_sid: sid.clone(),
            requested_scopes,
            created: Instant::now(),
        },
    );
    let authed = match auth::authorize_sid(&app, &sid, true).await {
        Ok(a) => a,
        Err(_) => return Redirect::to("/auth/login").into_response(),
    };
    let mut options = String::new();
    for a in authed.accounts {
        options.push_str(&format!(
            "<option value=\"{}\">{}</option>",
            esc(&a.id),
            esc(&a.name)
        ));
    }
    let csrf = esc(&authed.entry.csrf);
    let title = esc(&client.name);
    let lang = crate::i18n::choose(
        headers.get(header::COOKIE).and_then(|v| v.to_str().ok()),
        headers
            .get(header::ACCEPT_LANGUAGE)
            .and_then(|v| v.to_str().ok()),
    );
    let l = |key| crate::i18n::lookup(lang, key);
    let scope_attr = |scope: &str, checked: bool| {
        if visible_scopes.is_empty() || visible_scopes.iter().any(|value| value == scope) {
            if checked {
                "checked"
            } else {
                ""
            }
        } else {
            "disabled"
        }
    };
    let inventory_scopes = inventory::READ_SCOPES
        .iter()
        .map(|scope| {
            let key = match *scope {
                "workers:read" => "mcp.consent.workers",
                "pages:read" => "mcp.consent.pages",
                "r2:read" => "mcp.consent.r2",
                "d1:read" => "mcp.consent.d1",
                "mail:read" => "mcp.consent.mail",
                _ => unreachable!("Unknown inventory scope"),
            };
            format!(
                "<label><input type=\"checkbox\" name=\"tools\" value=\"{}\" {}> {}</label>",
                scope,
                scope_attr(scope, false),
                esc(l(key))
            )
        })
        .collect::<String>();
    let response = Html(format!(r#"<!doctype html><html lang="{lang_code}"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{authorize} {title}</title><link rel="stylesheet" href="/app.css"><body><main class="mcp-consent"><form class="panel mcp-consent__card" method="post" action="/mcp/oauth/consent"><div class="panel__head"><div><h1>{authorize} {title}</h1><p>{body}</p></div></div><div class="panel__body stack"><input type="hidden" name="request_id" value="{id}"><input type="hidden" name="csrf" value="{csrf}"><label class="field"><span>{account}</span><select class="select" name="account">{options}</select></label><label class="field"><span>{zones}</span><input class="input" name="zones" maxlength="400" placeholder="{zones_hint}" value="*"></label><label class="field"><span>{mode}</span><select class="select" name="mode"><option value="read_only">{read_only}</option><option value="approval">{approval}</option></select></label><label class="field"><span>{lifetime}</span><select class="select" name="duration"><option value="1">{hour}</option><option value="8" selected>{hours8}</option><option value="24">{hours24}</option></select></label><fieldset class="mcp-scope"><legend>{groups}</legend><label><input type="checkbox" name="tools" value="infra:read" checked disabled> {view}</label><input type="hidden" name="tools" value="infra:read"><label><input type="checkbox" name="tools" value="infra:diagnose" {diagnose_attr}> {diagnose}</label><label><input type="checkbox" name="tools" value="deploy:write" {deploy_attr}> {deploy}</label><label><input type="checkbox" name="tools" value="remote:write" {remote_attr}> {remote}</label><label><input type="checkbox" name="tools" value="tunnel:write" {tunnels_attr}> {tunnels}</label><label><input type="checkbox" name="tools" value="dns:write" {dns_attr}> {dns}</label><label><input type="checkbox" name="tools" value="access:write" {access_attr}> {access}</label><label><input type="checkbox" name="tools" value="infra:delete" {delete_attr}> {delete}</label>{inventory_scopes}</fieldset></div><div class="panel__foot"><button class="btn btn--primary" name="decision" value="allow">{allow}</button><button class="btn btn--secondary" name="decision" value="deny">{deny}</button></div></form></main></body></html>"#,
        lang_code=lang.code(), authorize=l("mcp.consent.authorize"), body=l("mcp.consent.body"), account=l("mcp.consent.account"), zones=l("mcp.consent.zones"), zones_hint=l("mcp.consent.zones_hint"), mode=l("mcp.consent.mode"), read_only=l("mcp.consent.read_only"), approval=l("mcp.consent.approval"), lifetime=l("mcp.consent.lifetime"), hour=l("mcp.consent.hour"), hours8=l("mcp.consent.hours8"), hours24=l("mcp.consent.hours24"), groups=l("mcp.consent.groups"), view=l("mcp.consent.view"), diagnose=l("mcp.consent.diagnose"), deploy=l("mcp.consent.deploy"), remote=l("mcp.consent.remote"), tunnels=l("mcp.consent.tunnels"), dns=l("mcp.consent.dns"), access=l("mcp.consent.access"), delete=l("mcp.consent.delete"), allow=l("mcp.consent.allow"), deny=l("mcp.consent.deny"), diagnose_attr=scope_attr("infra:diagnose", true), deploy_attr=scope_attr("deploy:write", false), remote_attr=scope_attr("remote:write", false), tunnels_attr=scope_attr("tunnel:write", false), dns_attr=scope_attr("dns:write", false), access_attr=scope_attr("access:write", false), delete_attr=scope_attr("infra:delete", false)
    )).into_response();
    consent_response(response, &app.cfg.app_origin, &redirect_uri)
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[derive(Deserialize)]
pub struct ConsentForm {
    request_id: String,
    csrf: String,
    account: String,
    zones: String,
    mode: String,
    duration: String,
    tools: Option<Vec<String>>,
    decision: String,
}
pub async fn consent(
    State(app): State<AppState>,
    session: Session,
    Form(fields): Form<Vec<(String, String)>>,
) -> Response {
    let mut values = serde_json::Map::new();
    let mut tools = Vec::new();
    for (key, value) in fields {
        if key == "tools" {
            tools.push(value);
        } else if values.insert(key, Value::String(value)).is_some() {
            return (StatusCode::BAD_REQUEST, "Duplicate consent field.").into_response();
        }
    }
    values.insert("tools".into(), json!(tools));
    let Ok(f) = serde_json::from_value::<ConsentForm>(Value::Object(values)) else {
        return (StatusCode::BAD_REQUEST, "Invalid consent form.").into_response();
    };
    let Some(sid) = session.id().map(|x| x.to_string()) else {
        return (StatusCode::UNAUTHORIZED, "Session ended.").into_response();
    };
    let Some(entry) = app.vault.get(&sid, Instant::now()) else {
        return (StatusCode::UNAUTHORIZED, "Session ended.").into_response();
    };
    if !crate::server::vault::ct_eq(&entry.csrf, &f.csrf) {
        return (StatusCode::FORBIDDEN, "Invalid CSRF token.").into_response();
    }
    let pending = app
        .mcp
        .0
        .lock()
        .expect("mcp store")
        .pending
        .remove(&f.request_id);
    let Some(p) = pending else {
        return (StatusCode::BAD_REQUEST, "Authorization request expired.").into_response();
    };
    if p.owner_sid != sid {
        return (StatusCode::FORBIDDEN, "Authorization owner mismatch.").into_response();
    }
    if f.decision != "allow" {
        return consent_response(
            Redirect::to(&oauth_redirect(
                &p.redirect_uri,
                &[("error", "access_denied"), ("state", &p.state)],
            ))
            .into_response(),
            &app.cfg.app_origin,
            &p.redirect_uri,
        );
    }
    let authed = match auth::authorize_sid(&app, &sid, true).await {
        Ok(a) => a,
        Err(_) => return (StatusCode::UNAUTHORIZED, "Session ended.").into_response(),
    };
    if !authed.accounts.iter().any(|a| a.id == f.account) {
        return (StatusCode::FORBIDDEN, "Account is outside this session.").into_response();
    }
    let zones: Vec<String> = f
        .zones
        .split(',')
        .map(str::trim)
        .filter(|z| *z == "*" || (z.len() == 32 && z.bytes().all(|b| b.is_ascii_hexdigit())))
        .take(50)
        .map(str::to_string)
        .collect();
    if zones.is_empty() {
        return (StatusCode::BAD_REQUEST, "Select at least one zone.").into_response();
    }
    let mode = if f.mode == "approval" {
        "approval"
    } else {
        "read_only"
    }
    .to_string();
    let mut tools: Vec<String> = f
        .tools
        .unwrap_or_default()
        .into_iter()
        .filter(|x| MCP_SCOPES.contains(&x.as_str()))
        .collect();
    if !p.requested_scopes.is_empty() {
        tools.retain(|scope| p.requested_scopes.contains(scope));
    }
    tools.sort();
    tools.dedup();
    if !tools.iter().any(|x| x == "infra:read") {
        tools.push("infra:read".into())
    }
    let requested_ttl = Duration::from_secs(match f.duration.as_str() {
        "1" => 3600,
        "24" => 86400,
        _ => 28800,
    });
    let remaining = app
        .vault
        .absolute
        .saturating_sub(Instant::now().saturating_duration_since(entry.created));
    let grant_ttl = requested_ttl.min(remaining);
    if grant_ttl.is_zero() {
        return (StatusCode::UNAUTHORIZED, "Session ended.").into_response();
    }
    let code = crate::server::vault::random_token(32);
    app.mcp.0.lock().expect("mcp store").codes.insert(
        hash(&code),
        AuthCode {
            client_id: p.client_id,
            redirect_uri: p.redirect_uri.clone(),
            challenge: p.challenge,
            owner_sid: sid,
            account: f.account,
            zones,
            mode,
            tools,
            grant_ttl,
            expires: Instant::now() + CODE_TTL,
        },
    );
    consent_response(
        Redirect::to(&oauth_redirect(
            &p.redirect_uri,
            &[("code", &code), ("state", &p.state)],
        ))
        .into_response(),
        &app.cfg.app_origin,
        &p.redirect_uri,
    )
}
fn oauth_redirect(base: &str, pairs: &[(&str, &str)]) -> String {
    let mut u = url::Url::parse(base).expect("validated redirect");
    u.query_pairs_mut().extend_pairs(pairs.iter().copied());
    u.to_string()
}

#[derive(Deserialize)]
pub struct TokenForm {
    grant_type: String,
    code: Option<String>,
    redirect_uri: Option<String>,
    client_id: String,
    code_verifier: Option<String>,
    refresh_token: Option<String>,
    resource: Option<String>,
}
pub async fn token(State(app): State<AppState>, Form(f): Form<TokenForm>) -> Response {
    if !app.cfg.mcp_enabled {
        return oauth_error(StatusCode::SERVICE_UNAVAILABLE, "temporarily_unavailable");
    }
    if f.resource
        .as_deref()
        .is_some_and(|r| r != format!("{}/mcp", app.cfg.app_origin))
    {
        return oauth_error(StatusCode::BAD_REQUEST, "invalid_target");
    }
    if f.grant_type == "authorization_code" {
        let Some(raw) = f.code.as_deref() else {
            return oauth_error(StatusCode::BAD_REQUEST, "invalid_grant");
        };
        let Some(verifier) = f.code_verifier.as_deref() else {
            return oauth_error(StatusCode::BAD_REQUEST, "invalid_grant");
        };
        if verifier.len() < 43 || verifier.len() > 128 {
            return oauth_error(StatusCode::BAD_REQUEST, "invalid_grant");
        }
        let rec = app
            .mcp
            .0
            .lock()
            .expect("mcp store")
            .codes
            .remove(&hash(raw));
        let Some(c) = rec else {
            return oauth_error(StatusCode::BAD_REQUEST, "invalid_grant");
        };
        if c.expires <= Instant::now()
            || c.client_id != f.client_id
            || f.redirect_uri.as_deref() != Some(c.redirect_uri.as_str())
            || !crate::server::vault::ct_eq(&pkce(verifier), &c.challenge)
        {
            return oauth_error(StatusCode::BAD_REQUEST, "invalid_grant");
        }
        if app.vault.get(&c.owner_sid, Instant::now()).is_none() {
            return oauth_error(StatusCode::BAD_REQUEST, "invalid_grant");
        }
        let gid = crate::server::vault::random_token(24);
        let access = crate::server::vault::random_token(32);
        let refresh = crate::server::vault::random_token(40);
        let now = now_unix();
        let client_name = {
            let s = app.mcp.0.lock().expect("mcp store");
            s.clients
                .get(&c.client_id)
                .map(|x| x.name.clone())
                .unwrap_or_else(|| "MCP client".into())
        };
        let mut s = app.mcp.0.lock().expect("mcp store");
        McpState::purge(&mut s);
        if s.grants.len() >= MAX_GRANTS
            || s.grants
                .values()
                .filter(|g| {
                    g.owner_sid == c.owner_sid && !g.view.revoked && g.view.expires_at > now
                })
                .count()
                >= 10
        {
            return oauth_error(StatusCode::TOO_MANY_REQUESTS, "server_error");
        }
        let scope = scope_for(&c.tools);
        let owner_sid = c.owner_sid.clone();
        s.grants.insert(
            gid.clone(),
            Grant {
                owner_sid: c.owner_sid,
                client_id: c.client_id,
                generation: 1,
                view: GrantView {
                    id: gid.clone(),
                    client_name,
                    account_id: c.account,
                    zones: c.zones,
                    mode: c.mode,
                    tools: c.tools,
                    created_at: now,
                    last_used_at: None,
                    expires_at: now + c.grant_ttl.as_secs(),
                    revoked: false,
                },
            },
        );
        s.access.insert(
            hash(&access),
            Token {
                grant_id: gid.clone(),
                generation: 1,
                expires: Instant::now() + ACCESS_TTL.min(c.grant_ttl),
            },
        );
        s.refresh.insert(
            hash(&refresh),
            Token {
                grant_id: gid.clone(),
                generation: 1,
                expires: Instant::now() + c.grant_ttl,
            },
        );
        McpState::push_audit(
            &mut s,
            Audit {
                owner_sid,
                grant_id: gid,
                action: "grant_create".into(),
                status: "ok".into(),
                at: now,
            },
        );
        return token_response(access, refresh, &scope);
    }
    if f.grant_type == "refresh_token" {
        let Some(raw) = f.refresh_token.as_deref() else {
            return oauth_error(StatusCode::BAD_REQUEST, "invalid_grant");
        };
        let h = hash(raw);
        let mut s = app.mcp.0.lock().expect("mcp store");
        McpState::purge(&mut s);
        if let Some((gid, _)) = s.spent_refresh.get(&h).cloned() {
            if let Some(g) = s.grants.get_mut(&gid) {
                g.view.revoked = true;
                g.generation += 1
            };
            return oauth_error(StatusCode::BAD_REQUEST, "invalid_grant");
        }
        let Some(old) = s.refresh.remove(&h) else {
            return oauth_error(StatusCode::BAD_REQUEST, "invalid_grant");
        };
        s.spent_refresh
            .insert(h, (old.grant_id.clone(), old.expires));
        let Some(g) = s.grants.get_mut(&old.grant_id) else {
            return oauth_error(StatusCode::BAD_REQUEST, "invalid_grant");
        };
        if g.view.revoked
            || g.generation != old.generation
            || g.view.expires_at <= now_unix()
            || g.client_id != f.client_id
        {
            return oauth_error(StatusCode::BAD_REQUEST, "invalid_grant");
        }
        let gen = g.generation;
        let gid = g.view.id.clone();
        let scope = scope_for(&g.view.tools);
        let remaining = Duration::from_secs(g.view.expires_at.saturating_sub(now_unix()));
        let access = crate::server::vault::random_token(32);
        let refresh = crate::server::vault::random_token(40);
        s.access.insert(
            hash(&access),
            Token {
                grant_id: gid.clone(),
                generation: gen,
                expires: Instant::now() + ACCESS_TTL.min(remaining),
            },
        );
        s.refresh.insert(
            hash(&refresh),
            Token {
                grant_id: gid,
                generation: gen,
                expires: Instant::now() + REFRESH_TTL.min(remaining),
            },
        );
        return token_response(access, refresh, &scope);
    }
    oauth_error(StatusCode::BAD_REQUEST, "unsupported_grant_type")
}
fn scope_for(tools: &[String]) -> String {
    tools.join(" ")
}
fn token_response(a: String, r: String, scope: &str) -> Response {
    (StatusCode::OK,[(header::CACHE_CONTROL,"no-store"),(header::PRAGMA,"no-cache")],Json(json!({"access_token":a,"token_type":"Bearer","expires_in":ACCESS_TTL.as_secs(),"refresh_token":r,"scope":scope}))).into_response()
}
fn oauth_error(st: StatusCode, e: &str) -> Response {
    (
        st,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({"error":e})),
    )
        .into_response()
}
#[derive(Deserialize)]
pub struct RevokeForm {
    token: String,
}
pub async fn revoke(State(app): State<AppState>, Form(f): Form<RevokeForm>) -> Response {
    let h = hash(&f.token);
    let mut s = app.mcp.0.lock().expect("mcp store");
    let t = s.access.remove(&h).or_else(|| s.refresh.remove(&h));
    if let Some(t) = t {
        if let Some(g) = s.grants.get_mut(&t.grant_id) {
            g.view.revoked = true;
            g.generation += 1
        }
    }
    StatusCode::OK.into_response()
}

// ---------------------------------------------------------------- MCP transport and tools

fn bearer(req: &Request) -> Option<&str> {
    req.headers()
        .get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}
fn resolve_access(app: &AppState, raw: &str) -> Option<Grant> {
    let mut s = app.mcp.0.lock().ok()?;
    McpState::purge(&mut s);
    let t = s.access.get(&hash(raw))?.clone();
    let g = s.grants.get_mut(&t.grant_id)?;
    if g.view.revoked || g.generation != t.generation || g.view.expires_at <= now_unix() {
        return None;
    }
    g.view.last_used_at = Some(now_unix());
    Some(g.clone())
}

pub async fn transport(State(app): State<AppState>, req: Request) -> Response {
    if !app.cfg.mcp_enabled {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            "MCP is disabled by the operator.",
        )
            .into_response();
    }
    if let Some(origin) = req
        .headers()
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
    {
        if origin != app.cfg.app_origin {
            return (StatusCode::FORBIDDEN, "Origin refused.").into_response();
        }
    }
    let Some(raw) = bearer(&req) else {
        return unauthorized(&app);
    };
    let Some(grant) = resolve_access(&app, raw) else {
        return unauthorized(&app);
    };
    if app.vault.get(&grant.owner_sid, Instant::now()).is_none() {
        return unauthorized(&app);
    }
    let Some(host) = app
        .cfg
        .app_origin
        .parse::<axum::http::Uri>()
        .ok()
        .and_then(|uri| {
            uri.authority()
                .map(|authority| authority.as_str().to_string())
        })
    else {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Invalid MCP origin configuration.",
        )
            .into_response();
    };
    let handler = FlareMcp::new(app.clone(), grant);
    let service: StreamableHttpService<FlareMcp, LocalSessionManager> = StreamableHttpService::new(
        move || Ok(handler.clone()),
        Default::default(),
        StreamableHttpServerConfig::default()
            .with_legacy_session_mode(false)
            .with_json_response(true)
            .with_max_request_body_bytes(256 * 1024)
            .with_allowed_hosts([host])
            .with_allowed_origins([app.cfg.app_origin.clone()]),
    );
    match service.oneshot(req).await {
        Ok(res) => {
            let mut res = res.map(Body::new);
            res.headers_mut()
                .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            res
        }
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "MCP transport error.").into_response(),
    }
}
fn unauthorized(app: &AppState) -> Response {
    let mut r = (
        StatusCode::UNAUTHORIZED,
        "A valid MCP access token is required.",
    )
        .into_response();
    let v = format!(
        "Bearer resource_metadata=\"{}/.well-known/oauth-protected-resource/mcp\"",
        app.cfg.app_origin
    );
    if let Ok(v) = HeaderValue::from_str(&v) {
        r.headers_mut().insert(header::WWW_AUTHENTICATE, v);
    }
    r
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct IdInput {
    #[schemars(length(min = 32, max = 64))]
    id: String,
}
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ZoneInput {
    #[schemars(length(min = 32, max = 32))]
    zone_id: String,
}
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct HostInput {
    #[schemars(length(min = 1, max = 253))]
    hostname: String,
}
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PermissionInput {
    #[schemars(length(min = 1, max = 64))]
    operation: String,
    zone_id: Option<String>,
}
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DnsListInput {
    #[schemars(length(min = 32, max = 32))]
    zone_id: String,
    query: Option<String>,
    record_type: Option<String>,
    page: Option<u32>,
}
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DiagnoseInput {
    #[schemars(length(min = 32, max = 36))]
    tunnel_id: String,
    hostname: Option<String>,
}
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PlanInput {
    #[schemars(length(min = 20, max = 80))]
    plan_id: String,
}
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct QuickInput {
    input: DeployInput,
}
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct RemoteInput {
    input: RemoteAccessInput,
}

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
enum ResourceChange {
    TunnelCreate {
        name: String,
    },
    TunnelRename {
        tunnel_id: String,
        name: String,
    },
    TunnelDelete {
        tunnel_id: String,
    },
    PublishedRouteCreate {
        tunnel_id: String,
        base_version: Option<i64>,
        hostname: String,
        path: Option<String>,
        protocol: String,
        origin_host: String,
        origin_port: u16,
        zone_id: Option<String>,
        replace_conflicting_dns: bool,
    },
    PublishedRouteUpdate {
        tunnel_id: String,
        base_version: Option<i64>,
        current_hostname: String,
        current_path: String,
        hostname: String,
        path: Option<String>,
        protocol: String,
        origin_host: String,
        origin_port: u16,
        zone_id: Option<String>,
        replace_conflicting_dns: bool,
    },
    PublishedRouteDelete {
        tunnel_id: String,
        base_version: Option<i64>,
        hostname: String,
        path: String,
    },
    PublishedRouteReorder {
        tunnel_id: String,
        base_version: Option<i64>,
        hostname: String,
        path: String,
        position: usize,
    },
    PrivateRouteCreate {
        input: PrivateRouteInput,
    },
    PrivateRouteUpdate {
        route_id: String,
        input: PrivateRouteInput,
    },
    PrivateRouteDelete {
        route_id: String,
    },
    DnsCreate {
        zone_id: String,
        input: DnsInput,
    },
    DnsUpdate {
        zone_id: String,
        record_id: String,
        input: DnsInput,
    },
    DnsDelete {
        zone_id: String,
        record_id: String,
    },
    AccessAppCreate {
        input: AccessAppInput,
    },
    AccessAppUpdate {
        app_id: String,
        input: AccessAppInput,
    },
    AccessAppDelete {
        app_id: String,
    },
    AccessPolicyCreate {
        input: AccessPolicyInput,
    },
    AccessPolicyUpdate {
        policy_id: String,
        input: AccessPolicyInput,
    },
    AccessPolicyDelete {
        policy_id: String,
    },
    AppPolicyAttach {
        app_id: String,
        input: AccessPolicyInput,
    },
    AppPolicyUpdate {
        app_id: String,
        policy_id: String,
        input: AccessPolicyInput,
    },
    AppPolicyDetach {
        app_id: String,
        policy_id: String,
    },
    RedirectCreate {
        zone_id: String,
        input: RedirectInput,
    },
    RedirectUpdate {
        zone_id: String,
        rule_id: String,
        input: RedirectInput,
    },
    RedirectDelete {
        zone_id: String,
        rule_id: String,
    },
    RedirectEnable {
        zone_id: String,
        rule_id: String,
        enabled: bool,
    },
    RedirectReorder {
        zone_id: String,
        rule_id: String,
        position: u32,
    },
}
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ResourceInput {
    change: ResourceChange,
}

fn mcp_policy_safe(input: &AccessPolicyInput) -> Result<(), rmcp::ErrorData> {
    if input.decision.eq_ignore_ascii_case("bypass")
        || input
            .include
            .iter()
            .chain(&input.exclude)
            .chain(&input.require)
            .any(|s| matches!(s, Selector::Everyone | Selector::Raw(_)))
    {
        return Err(err(
            "MCP cannot create Everyone, Bypass or untyped Access selectors.",
        ));
    }
    Ok(())
}

fn redact_ingress(config: &mut TunnelConfig) {
    for rule in &mut config.ingress {
        if let Ok(mut url) = url::Url::parse(&rule.service) {
            if !url.username().is_empty() || url.password().is_some() {
                let _ = url.set_username("redacted");
                let _ = url.set_password(None);
                rule.service = url.to_string();
            }
        }
    }
}

#[derive(Clone)]
struct FlareMcp {
    app: AppState,
    grant_id: String,
    tool_router: ToolRouter<Self>,
}
impl std::fmt::Debug for FlareMcp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FlareMcp")
            .field("grant_id", &self.grant_id)
            .finish_non_exhaustive()
    }
}
impl FlareMcp {
    fn new(app: AppState, g: Grant) -> Self {
        let tool_router = Self::scoped_tool_router(&g);
        Self {
            app,
            grant_id: g.view.id,
            tool_router,
        }
    }
    fn scoped_tool_router(g: &Grant) -> ToolRouter<Self> {
        let mut router = Self::tool_router();
        for (name, permission) in inventory::TOOLS {
            if !g.view.tools.iter().any(|s| s == permission)
                || (name == "mail_diagnose" && !g.view.tools.iter().any(|s| s == "infra:diagnose"))
            {
                router.remove_route(name);
            }
        }
        if !g.view.tools.iter().any(|x| x == "infra:diagnose") {
            router.remove_route("diagnose_connection");
        }
        let has = |permission: &str| g.view.tools.iter().any(|x| x == permission);
        if !(has("deploy:write") && has("tunnel:write") && has("dns:write")) {
            for n in ["quick_deploy_preview", "quick_deploy_apply"] {
                router.remove_route(n);
            }
        }
        if !(has("remote:write") && has("tunnel:write") && has("dns:write") && has("access:write"))
        {
            for n in [
                "remote_access_preview",
                "remote_access_apply",
                "remote_access_remove_preview",
                "remote_access_remove_apply",
            ] {
                router.remove_route(n);
            }
        } else if !has("infra:delete") {
            router.remove_route("remote_access_remove_preview");
            router.remove_route("remote_access_remove_apply");
        }
        if !g
            .view
            .tools
            .iter()
            .any(|x| matches!(x.as_str(), "tunnel:write" | "dns:write" | "access:write"))
        {
            router.remove_route("resource_change_preview");
            router.remove_route("resource_change_apply");
        }
        router
    }
    fn grant(&self) -> Result<Grant, rmcp::ErrorData> {
        let s = self
            .app
            .mcp
            .0
            .lock()
            .map_err(|_| err("MCP state is unavailable."))?;
        let g = s
            .grants
            .get(&self.grant_id)
            .cloned()
            .ok_or_else(|| err("Grant was revoked."))?;
        if g.view.revoked || g.view.expires_at <= now_unix() {
            Err(err("Grant was revoked or expired."))
        } else {
            Ok(g)
        }
    }
    fn require(&self, permission: &str) -> Result<(), rmcp::ErrorData> {
        let g = self.grant()?;
        if g.view.tools.iter().any(|x| x == permission) {
            Ok(())
        } else {
            Err(err(&format!(
                "This grant does not include the {permission} permission."
            )))
        }
    }
    fn require_resource(&self, change: &ResourceChange) -> Result<(), rmcp::ErrorData> {
        let permission = match change {
            ResourceChange::TunnelCreate { .. }
            | ResourceChange::TunnelRename { .. }
            | ResourceChange::TunnelDelete { .. }
            | ResourceChange::PublishedRouteCreate { .. }
            | ResourceChange::PublishedRouteUpdate { .. }
            | ResourceChange::PublishedRouteDelete { .. }
            | ResourceChange::PublishedRouteReorder { .. }
            | ResourceChange::PrivateRouteCreate { .. }
            | ResourceChange::PrivateRouteUpdate { .. }
            | ResourceChange::PrivateRouteDelete { .. } => "tunnel:write",
            ResourceChange::DnsCreate { .. }
            | ResourceChange::DnsUpdate { .. }
            | ResourceChange::DnsDelete { .. }
            | ResourceChange::RedirectCreate { .. }
            | ResourceChange::RedirectUpdate { .. }
            | ResourceChange::RedirectDelete { .. }
            | ResourceChange::RedirectEnable { .. }
            | ResourceChange::RedirectReorder { .. } => "dns:write",
            ResourceChange::AccessAppCreate { .. }
            | ResourceChange::AccessAppUpdate { .. }
            | ResourceChange::AccessAppDelete { .. }
            | ResourceChange::AccessPolicyCreate { .. }
            | ResourceChange::AccessPolicyUpdate { .. }
            | ResourceChange::AccessPolicyDelete { .. }
            | ResourceChange::AppPolicyAttach { .. }
            | ResourceChange::AppPolicyUpdate { .. }
            | ResourceChange::AppPolicyDetach { .. } => "access:write",
        };
        self.require(permission)?;
        if matches!(
            change,
            ResourceChange::TunnelDelete { .. }
                | ResourceChange::PublishedRouteDelete { .. }
                | ResourceChange::PrivateRouteDelete { .. }
                | ResourceChange::DnsDelete { .. }
                | ResourceChange::AccessAppDelete { .. }
                | ResourceChange::AccessPolicyDelete { .. }
                | ResourceChange::AppPolicyDetach { .. }
                | ResourceChange::RedirectDelete { .. }
        ) {
            self.require("infra:delete")?;
        }
        Ok(())
    }
    async fn validate_access_change(
        &self,
        g: &Guard,
        change: &ResourceChange,
    ) -> Result<(), rmcp::ErrorData> {
        match change {
            ResourceChange::AccessPolicyCreate { input }
            | ResourceChange::AccessPolicyUpdate { input, .. }
            | ResourceChange::AppPolicyAttach { input, .. }
            | ResourceChange::AppPolicyUpdate { input, .. } => mcp_policy_safe(input),
            ResourceChange::AccessAppCreate { input }
            | ResourceChange::AccessAppUpdate { input, .. } => {
                let policies = super::ops::access::list_policies(g)
                    .await
                    .map_err(app_err)?;
                for id in &input.policy_ids {
                    let policy = policies.iter().find(|p| &p.id == id).ok_or_else(|| {
                        err("An Access policy is missing or outside this account.")
                    })?;
                    if policy.decision.eq_ignore_ascii_case("bypass")
                        || policy
                            .include
                            .iter()
                            .chain(&policy.exclude)
                            .chain(&policy.require)
                            .any(|s| matches!(s, Selector::Everyone | Selector::Raw(_)))
                    {
                        return Err(err(
                            "MCP cannot attach an Everyone, Bypass or untyped Access policy.",
                        ));
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
    async fn guard(&self) -> Result<Guard, rmcp::ErrorData> {
        let g = self.grant()?;
        let a = auth::authorize_sid(&self.app, &g.owner_sid, false)
            .await
            .map_err(app_err)?;
        Guard::from_mcp(self.app.clone(), a, g.view.account_id).map_err(app_err)
    }
    fn zone_allowed(&self, id: &str) -> Result<(), rmcp::ErrorData> {
        let g = self.grant()?;
        if g.view.zones.iter().any(|z| z == "*" || z == id) {
            Ok(())
        } else {
            Err(err("That zone is outside this grant."))
        }
    }
    fn plan(
        &self,
        summary: String,
        payload: PlanPayload,
        data: &Value,
    ) -> Result<Value, rmcp::ErrorData> {
        let g = self.grant()?;
        if g.view.mode == "read_only" {
            return Err(err(
                "This grant is read only. Reconnect with Approval required to create plans.",
            ));
        }
        let id = crate::server::vault::random_token(24);
        if serde_json::to_vec(data)
            .map_err(|_| err("Invalid plan data."))?
            .len()
            > 128 * 1024
        {
            return Err(err(
                "Plan exceeds 128 KiB. Narrow the resource scope before retrying.",
            ));
        }
        let digest = state_digest(
            &json!({"data":data,"payload":&payload,"account":g.view.account_id,
            "grant":g.view.id,"generation":g.generation}),
        );
        let mut store = self
            .app
            .mcp
            .0
            .lock()
            .map_err(|_| err("MCP state is unavailable."))?;
        McpState::purge(&mut store);
        if store
            .plans
            .values()
            .filter(|p| p.grant_id == g.view.id && !p.consumed)
            .count()
            >= 32
        {
            return Err(err(
                "This grant has too many pending plans. Approve, deny or wait for one to expire.",
            ));
        }
        let p = Plan {
            id: id.clone(),
            grant_id: g.view.id.clone(),
            digest,
            summary: summary.clone(),
            details: data.clone(),
            created: Instant::now(),
            expires: Instant::now() + PLAN_TTL,
            approved: false,
            approved_digest: None,
            grant_generation: g.generation,
            denied: false,
            consumed: false,
            result: None,
            payload,
        };
        store.plans.insert(id.clone(), p);
        McpState::push_audit(
            &mut store,
            Audit {
                owner_sid: g.owner_sid,
                grant_id: g.view.id,
                action: "plan_create".into(),
                status: "approval_required".into(),
                at: now_unix(),
            },
        );
        Ok(
            json!({"status":"approval_required","plan_id":id,"summary":summary,"risk":"security_change","approval_url":format!("{}/mcp-server?plan={}",self.app.cfg.app_origin,id),"expires_at":now_unix()+PLAN_TTL.as_secs()}),
        )
    }
    fn value<T: Serialize>(&self, v: T) -> Result<CallToolResult, rmcp::ErrorData> {
        let v =
            serde_json::to_value(v).map_err(|_| err("Could not serialize the bounded result."))?;
        inventory::bounded(v)
    }
}
fn state_digest(value: &Value) -> String {
    hash(&value.to_string())
}
fn redact_plan_state(mut value: Value) -> Value {
    match &mut value {
        Value::Array(rows) => {
            for row in rows {
                *row = redact_plan_state(row.take());
            }
        }
        Value::Object(map) => {
            if map.get("rtype").and_then(Value::as_str) == Some("TXT") {
                map.insert("content".into(), json!("[redacted]"));
                map.insert("data".into(), Value::Null);
            }
            if let Some(Value::String(service)) = map.get_mut("service") {
                if let Ok(mut url) = url::Url::parse(service) {
                    if !url.username().is_empty() || url.password().is_some() {
                        let _ = url.set_username("redacted");
                        let _ = url.set_password(None);
                        *service = url.to_string();
                    }
                }
            }
            for child in map.values_mut() {
                *child = redact_plan_state(child.take());
            }
        }
        _ => {}
    }
    value
}
fn ensure_state(expected: &str, current: &Value) -> Result<(), rmcp::ErrorData> {
    if expected != state_digest(current) {
        return Err(rmcp::ErrorData::invalid_params(
            "Cloudflare state changed after preview. Create and approve a new plan.",
            Some(json!({"status":"stale_plan"})),
        ));
    }
    Ok(())
}

fn err(m: &str) -> rmcp::ErrorData {
    rmcp::ErrorData::invalid_params(m.to_string(), None)
}
fn app_err(e: AppError) -> rmcp::ErrorData {
    rmcp::ErrorData::internal_error(redact_error(&e), None)
}
fn redact_error(e: &AppError) -> String {
    match e {
        AppError::Unauthenticated => "The owner session ended. Reconnect the agent.".into(),
        AppError::Forbidden(_) => "Permission denied by the Cloudflare grant or MCP scope.".into(),
        AppError::Invalid(m)
        | AppError::Conflict(m)
        | AppError::Upstream(m)
        | AppError::Internal(m) => m.chars().take(400).collect(),
        AppError::RateLimited(s) => format!("Rate limited. Retry in {s} seconds."),
        _ => e.to_string().chars().take(400).collect(),
    }
}

#[tool_router]
impl FlareMcp {
    async fn inventory_guard(&self, permission: &str) -> Result<Guard, rmcp::ErrorData> {
        self.require(permission)?;
        self.guard().await
    }

    #[tool(
        description = "List Worker names and source-management status in the granted account. Requires workers:read. No source code or binding values."
    )]
    async fn workers_list(
        &self,
        Parameters(i): Parameters<ListInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        i.validate()?;
        let g = self.inventory_guard("workers:read").await?;
        inventory::bounded(
            i.page(
                super::workers::mcp_inventory(&g)
                    .await
                    .map_err(inventory::error)?,
            )?,
        )
    }
    #[tool(
        description = "Inspect one Worker's compatibility settings and binding names/types. Requires workers:read. No source, environment values or secrets; write permission remains unverified."
    )]
    async fn worker_inspect(
        &self,
        Parameters(i): Parameters<NameInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.inventory_guard("workers:read").await?;
        inventory::bounded(
            super::workers::mcp_inspect(&g, &i.name)
                .await
                .map_err(inventory::error)?,
        )
    }
    #[tool(
        description = "List Pages projects in the granted account. Requires pages:read; does not read Workers or environment values."
    )]
    async fn pages_list(
        &self,
        Parameters(i): Parameters<ListInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        i.validate()?;
        let g = self.inventory_guard("pages:read").await?;
        inventory::bounded(inventory::pages(&g, i).await?)
    }
    #[tool(
        description = "Inspect Pages deployment and domain status. Requires pages:read. No environment values, verification TXT, logs or source."
    )]
    async fn pages_inspect(
        &self,
        Parameters(i): Parameters<NameInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.inventory_guard("pages:read").await?;
        inventory::bounded(inventory::page_detail(&g, &i.name).await?)
    }
    #[tool(
        description = "List R2 buckets and jurisdictions. Requires r2:read. No S3 credential is provisioned; object content and public exposure are not inferred from this list."
    )]
    async fn r2_list_buckets(
        &self,
        Parameters(i): Parameters<ListInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        i.validate()?;
        let g = self.inventory_guard("r2:read").await?;
        inventory::bounded(
            i.page(
                super::drive::list_buckets(&g)
                    .await
                    .map_err(inventory::error)?,
            )?,
        )
    }
    #[tool(
        description = "Inspect R2 bucket control-plane accessibility, managed public endpoint and CORS readiness. Requires r2:read. Unknown exposure stays unknown; does not mint credentials or probe writes."
    )]
    async fn r2_bucket_inspect(
        &self,
        Parameters(i): Parameters<BucketInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.inventory_guard("r2:read").await?;
        let bucket = i.bucket()?;
        let c = super::drive::capabilities(&g, &bucket)
            .await
            .map_err(inventory::error)?;
        inventory::bounded(
            json!({"status":"ok","bucket":bucket,"control_plane_read":c.can_read,
            "managed_public_endpoint":c.public,"direct_transfer_configured":c.direct_transfer,
            "write_access":"unverified","object_access":"unverified",
            "note":"A disabled managed endpoint does not prove the bucket is private; custom domains are not checked. No credentials were created."}),
        )
    }
    #[tool(
        description = "List D1 database metadata in the granted account. Requires d1:read. Does not query user rows or test write permissions."
    )]
    async fn d1_list_databases(
        &self,
        Parameters(i): Parameters<ListInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        i.validate()?;
        let g = self.inventory_guard("d1:read").await?;
        let overview = super::d1::overview(&g).await.map_err(inventory::error)?;
        inventory::bounded(i.page(overview.databases)?)
    }
    #[tool(
        description = "Inspect D1 database size, placement and replication metadata. Requires d1:read. No rows, tokens or connection credentials."
    )]
    async fn d1_inspect_database(
        &self,
        Parameters(i): Parameters<DatabaseInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.inventory_guard("d1:read").await?;
        let database = super::d1::get_database(&g, &i.database_id)
            .await
            .map_err(inventory::error)?;
        inventory::bounded(json!({"status":"ok","database":database,"write_access":"unverified"}))
    }
    #[tool(
        description = "Read D1 table, column, index and relationship metadata using the existing schema reader. Requires d1:read. No arbitrary SQL, user rows, SQL definitions or defaults."
    )]
    async fn d1_database_schema(
        &self,
        Parameters(i): Parameters<DatabaseInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.inventory_guard("d1:read").await?;
        inventory::bounded(inventory::database_schema(&g, &i.database_id).await?)
    }
    #[tool(
        description = "Read Email Routing and Sending readiness for an allowed zone. Requires mail:read. DNS verification values, credentials and message content are excluded."
    )]
    async fn mail_status(
        &self,
        Parameters(i): Parameters<ZoneInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        self.zone_allowed(&i.zone_id)?;
        let g = self.inventory_guard("mail:read").await?;
        let raw = super::ops::mail::overview(&g, &i.zone_id)
            .await
            .map_err(inventory::error)?;
        inventory::bounded(inventory::mail_summary(&raw))
    }
    #[tool(
        description = "List Email Routing rule names, enabled states and action types for an allowed zone. Requires mail:read. Does not expose destination addresses, message content or credentials; at most 100 rules."
    )]
    async fn mail_list_rules(
        &self,
        Parameters(i): Parameters<ZoneInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        self.zone_allowed(&i.zone_id)?;
        let g = self.inventory_guard("mail:read").await?;
        let rows = super::ops::mail::rules(&g, &i.zone_id)
            .await
            .map_err(inventory::error)?;
        let total = rows.len();
        let rules: Vec<_> = rows
            .iter()
            .take(100)
            .map(|r| {
                let mut out = inventory::fields(r, &["id", "tag", "name", "enabled", "priority"]);
                out["action_types"] = json!(r["actions"].as_array().map(|a| a
                    .iter()
                    .filter_map(|v| v["type"].as_str())
                    .collect::<Vec<_>>()));
                out
            })
            .collect();
        inventory::bounded(json!({"status":"ok","items":rules,"total":total,"truncated":total>100}))
    }
    #[tool(
        description = "Diagnose Email Routing/Sending readiness and DNS conflicts for an allowed zone. Requires mail:read and infra:diagnose. Read only; no test email or DNS mutation is sent."
    )]
    async fn mail_diagnose(
        &self,
        Parameters(i): Parameters<ZoneInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        self.require("infra:diagnose")?;
        self.zone_allowed(&i.zone_id)?;
        let g = self.inventory_guard("mail:read").await?;
        let raw = super::ops::mail::diagnose(&g, &i.zone_id)
            .await
            .map_err(inventory::error)?;
        inventory::bounded(inventory::mail_diagnostics(raw))
    }
    #[tool(
        description = "Return the effective account, zone scope, execution mode, capabilities and expiration for this MCP grant. Never returns credentials."
    )]
    async fn get_context(&self) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.grant()?;
        self.value(json!({"status":"ok","account_id":g.view.account_id,"zones":g.view.zones,"mode":g.view.mode,"tool_groups":g.view.tools,"expires_at":g.view.expires_at,"inventory_scopes":inventory::READ_SCOPES,"inventory_mode":"metadata_only","note":"New module reads require explicit scopes. No source, object contents, database rows, mail content or credentials are exposed."}))
    }
    #[tool(description = "Return only the Cloudflare account selected in this grant.")]
    async fn list_accounts(&self) -> Result<CallToolResult, rmcp::ErrorData> {
        let grant = self.grant()?;
        let g = self.guard().await?;
        self.value(
            g.authed
                .accounts
                .into_iter()
                .filter(|a| a.id == grant.view.account_id)
                .collect::<Vec<_>>(),
        )
    }
    #[tool(
        description = "List zones in the granted account, filtered to the zone scope approved by the user."
    )]
    async fn list_zones(&self) -> Result<CallToolResult, rmcp::ErrorData> {
        let grant = self.grant()?;
        let g = self.guard().await?;
        let z = super::ops::list_zones(&g).await.map_err(app_err)?;
        self.value(
            z.into_iter()
                .filter(|z| grant.view.zones.iter().any(|x| x == "*" || x == &z.id))
                .collect::<Vec<_>>(),
        )
    }
    #[tool(
        description = "Normalize a hostname and find its best matching zone inside the grant. Read only."
    )]
    async fn detect_zone(
        &self,
        Parameters(i): Parameters<HostInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.guard().await?;
        let mut d = super::ops::detect_zone(&g, &i.hostname, false)
            .await
            .map_err(app_err)?;
        let grant = self.grant()?;
        d.candidates
            .retain(|z| grant.view.zones.iter().any(|x| x == "*" || x == &z.id));
        d.best = d.candidates.first().cloned();
        self.value(d)
    }
    #[tool(
        description = "Report the effective MCP permission grant and the Cloudflare OAuth scopes known to FlareArc for a proposed operation. This never probes write access or mutates resources."
    )]
    async fn check_permissions(
        &self,
        Parameters(i): Parameters<PermissionInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        if let Some(zone_id) = &i.zone_id {
            self.zone_allowed(zone_id)?;
        }
        let grant = self.grant()?;
        let g = self.guard().await?;
        self.value(json!({
            "status": if g.authed.scopes_known { "ok" } else { "write_not_verified" },
            "operation": i.operation,
            "account_id": grant.view.account_id,
            "zone_id": i.zone_id,
            "mcp_permissions": grant.view.tools,
            "cloudflare_scopes_known": g.authed.scopes_known,
            "cloudflare_scopes": g.authed.scopes,
            "note": "Cloudflare write permission is confirmed only by the real operation; this check never writes to probe access."
        }))
    }
    #[tool(
        description = "List Cloudflare tunnels in the granted account. Read only and bounded by the Cloudflare client."
    )]
    async fn list_tunnels(&self) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.guard().await?;
        self.value(super::ops::tunnels::list(&g).await.map_err(app_err)?)
    }
    #[tool(description = "List safe connector status for one tunnel. No tunnel token is returned.")]
    async fn list_connectors(
        &self,
        Parameters(i): Parameters<IdInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.guard().await?;
        self.value(
            super::ops::tunnels::connectors(&g, &i.id)
                .await
                .map_err(app_err)?,
        )
    }
    #[tool(
        description = "List published ingress routes for one tunnel. Origin userinfo and credentials are redacted."
    )]
    async fn list_published_routes(
        &self,
        Parameters(i): Parameters<IdInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.guard().await?;
        let mut c = super::ops::tunnels::get_config(&g, &i.id)
            .await
            .map_err(app_err)?;
        redact_ingress(&mut c);
        self.value(c)
    }
    #[tool(description = "List private network routes in the granted account.")]
    async fn list_private_routes(&self) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.guard().await?;
        self.value(super::ops::tunnels::routes(&g).await.map_err(app_err)?)
    }
    #[tool(description = "List virtual networks available in the granted account.")]
    async fn list_virtual_networks(&self) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.guard().await?;
        self.value(
            super::ops::tunnels::virtual_networks(&g)
                .await
                .map_err(app_err)?,
        )
    }
    #[tool(
        description = "List DNS record summaries in an approved zone. TXT content is always redacted."
    )]
    async fn list_dns_records(
        &self,
        Parameters(i): Parameters<DnsListInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        self.zone_allowed(&i.zone_id)?;
        let g = self.guard().await?;
        let q = DnsQuery {
            search: i.query.unwrap_or_default(),
            rtype: i.record_type.unwrap_or_default(),
            page: i.page.unwrap_or(1).clamp(1, 1000),
        };
        let mut p = super::ops::dns::list(&g, &i.zone_id, &q)
            .await
            .map_err(app_err)?;
        for r in &mut p.records {
            if r.rtype == "TXT" {
                r.content = "[redacted]".into()
            }
        }
        self.value(p)
    }
    #[tool(description = "List Cloudflare Access applications in the granted account.")]
    async fn list_applications(&self) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.guard().await?;
        self.value(super::ops::access::list_apps(&g).await.map_err(app_err)?)
    }
    #[tool(description = "List reusable Cloudflare Access policies in the granted account.")]
    async fn list_policies(&self) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.guard().await?;
        self.value(
            super::ops::access::list_policies(&g)
                .await
                .map_err(app_err)?,
        )
    }
    #[tool(description = "List policies attached to one Access application, preserving order.")]
    async fn get_application_policies(
        &self,
        Parameters(i): Parameters<IdInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.guard().await?;
        self.value(
            super::ops::access::app_policies(&g, &i.id)
                .await
                .map_err(app_err)?,
        )
    }
    #[tool(description = "List redirect rules in an approved zone.")]
    async fn list_redirect_rules(
        &self,
        Parameters(i): Parameters<IdInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        self.zone_allowed(&i.id)?;
        let g = self.guard().await?;
        self.value(
            super::ops::redirects::list(&g, &i.id)
                .await
                .map_err(app_err)?,
        )
    }
    #[tool(
        description = "List Remote Access devices discovered from live Cloudflare configuration. No credentials are returned."
    )]
    async fn remote_access_list(&self) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.guard().await?;
        self.value(super::ops::remote_access::list(&g).await.map_err(app_err)?)
    }
    #[tool(
        description = "Return the typed, redacted edit input for one managed Remote Access device."
    )]
    async fn remote_access_edit_input(
        &self,
        Parameters(i): Parameters<IdInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let g = self.guard().await?;
        self.value(
            super::ops::remote_access::edit_input(&g, &i.id)
                .await
                .map_err(app_err)?,
        )
    }
    #[tool(
        description = "Run bounded diagnostics for a tunnel and an optional hostname already tied to its configuration. Does not scan arbitrary targets."
    )]
    async fn diagnose_connection(
        &self,
        Parameters(i): Parameters<DiagnoseInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        self.require("infra:diagnose")?;
        let g = self.guard().await?;
        self.value(
            super::ops::diagnose::run(&g, &i.tunnel_id, i.hostname)
                .await
                .map_err(app_err)?,
        )
    }
    #[tool(
        description = "Preview one typed Cloudflare resource change from live state. The returned immutable plan requires dashboard approval; no mutation runs here."
    )]
    async fn resource_change_preview(
        &self,
        Parameters(i): Parameters<ResourceInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        self.require_resource(&i.change)?;
        let g = self.guard().await?;
        self.validate_access_change(&g, &i.change).await?;
        let raw_current = self.resource_state(&g, &i.change).await?;
        let state_fingerprint = state_digest(&raw_current);
        let current = redact_plan_state(raw_current);
        let requested =
            serde_json::to_value(&i.change).map_err(|_| err("Invalid resource change."))?;
        let summary = requested
            .get("operation")
            .and_then(Value::as_str)
            .unwrap_or("resource change")
            .replace('_', " ");
        let out = self.plan(
            summary,
            PlanPayload::Resource(i.change),
            &json!({"current":current,"requested":requested,"state_fingerprint":state_fingerprint}),
        )?;
        self.value(json!({"approval":out,"before":current,"after":requested}))
    }
    #[tool(
        description = "Apply one approved typed resource plan exactly once. Deletes, DNS repoints and policy changes can never auto-execute."
    )]
    async fn resource_change_apply(
        &self,
        Parameters(i): Parameters<PlanInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        self.apply(i.plan_id, "resource").await
    }
    #[tool(
        description = "Create a read-only Quick Deploy plan from live Cloudflare state. Applying requires dashboard approval."
    )]
    async fn quick_deploy_preview(
        &self,
        Parameters(i): Parameters<QuickInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        self.require("deploy:write")?;
        self.require("tunnel:write")?;
        self.require("dns:write")?;
        if i.input.protect {
            self.require("access:write")?;
        }
        if i.input.replace_conflicting_dns {
            self.require("infra:delete")?;
        }
        self.zone_allowed(&i.input.zone_id)?;
        if i.input.no_tls_verify {
            return Err(err("MCP does not permit disabling TLS verification."));
        }
        let g = self.guard().await?;
        let pf = super::ops::preflight::deploy(&g, i.input.clone())
            .await
            .map_err(app_err)?;
        let state = self.quick_state(&g, &i.input).await?;
        let data =
            json!({"input":&i.input,"preflight":&pf,"state_fingerprint":state_digest(&state)});
        let mut out = self.plan(
            format!("Deploy {} to {}", i.input.service_name, i.input.hostname),
            PlanPayload::Quick(i.input),
            &data,
        )?;
        out["preflight"] = serde_json::to_value(pf).unwrap_or(Value::Null);
        self.value(out)
    }
    #[tool(
        description = "Apply an approved Quick Deploy plan exactly once. The payload cannot be changed at apply time."
    )]
    async fn quick_deploy_apply(
        &self,
        Parameters(i): Parameters<PlanInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        self.apply(i.plan_id, "quick").await
    }
    #[tool(
        description = "Create a Remote Access plan using the existing RDP, SSH and VNC orchestrator. Applying requires dashboard approval."
    )]
    async fn remote_access_preview(
        &self,
        Parameters(i): Parameters<RemoteInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        self.require("remote:write")?;
        self.require("tunnel:write")?;
        self.require("dns:write")?;
        self.require("access:write")?;
        self.zone_allowed(&i.input.zone_id)?;
        let g = self.guard().await?;
        let rp = super::ops::remote_access::preview(&g, i.input.clone())
            .await
            .map_err(app_err)?;
        let data = serde_json::to_value(&rp).map_err(|_| err("Invalid remote access plan."))?;
        let out = self.plan(
            format!("Configure Remote Access for {}", i.input.name),
            PlanPayload::Remote(rp.input.clone()),
            &data,
        )?;
        self.value(json!({"approval":out,"plan":rp}))
    }
    #[tool(description = "Apply an approved Remote Access plan exactly once.")]
    async fn remote_access_apply(
        &self,
        Parameters(i): Parameters<PlanInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        self.apply(i.plan_id, "remote").await
    }
    #[tool(
        description = "Create a removal plan for one managed Remote Access device. Shared and unknown resources are preserved."
    )]
    async fn remote_access_remove_preview(
        &self,
        Parameters(i): Parameters<IdInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        self.require("remote:write")?;
        self.require("tunnel:write")?;
        self.require("dns:write")?;
        self.require("access:write")?;
        self.require("infra:delete")?;
        let g = self.guard().await?;
        let rp = super::ops::remote_access::remove_preview(&g, &i.id)
            .await
            .map_err(app_err)?;
        let data = serde_json::to_value(&rp).map_err(|_| err("Invalid removal plan."))?;
        let out = self.plan(
            format!("Remove Remote Access {}", i.id),
            PlanPayload::RemoteRemove(i.id),
            &data,
        )?;
        self.value(json!({"approval":out,"plan":rp}))
    }
    #[tool(description = "Apply an approved Remote Access removal plan exactly once.")]
    async fn remote_access_remove_apply(
        &self,
        Parameters(i): Parameters<PlanInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        self.apply(i.plan_id, "remove").await
    }
    #[tool(description = "Return the current status of a plan owned by this grant.")]
    async fn plan_status(
        &self,
        Parameters(i): Parameters<PlanInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let s = self
            .app
            .mcp
            .0
            .lock()
            .map_err(|_| err("MCP state unavailable."))?;
        let p = s
            .plans
            .get(&i.plan_id)
            .ok_or_else(|| err("Plan not found or expired."))?;
        if p.grant_id != self.grant_id {
            return Err(err("Plan belongs to another grant."));
        }
        self.value(json!({"plan_id":p.id,"summary":p.summary,"status":p.status(),"digest":p.digest,"created_seconds_ago":p.created.elapsed().as_secs()}))
    }
}

impl FlareMcp {
    async fn apply(&self, id: String, kind: &str) -> Result<CallToolResult, rmcp::ErrorData> {
        // Reauthorize before replay as well as execution: revoked clients cannot read reports.
        let g = self.guard().await?;
        let grant = self.grant()?;
        if grant.view.mode != "approval" {
            return Err(err("This grant does not permit mutations."));
        }
        let claim = {
            let mut store = self
                .app
                .mcp
                .0
                .lock()
                .map_err(|_| err("MCP state unavailable."))?;
            let p = store
                .plans
                .get_mut(&id)
                .ok_or_else(|| err("Plan not found or expired."))?;
            p.claim(&self.grant_id, grant.generation, kind, Instant::now())?
        };
        let (payload, details) = match claim {
            PlanClaim::ApprovalRequired => return self.value(json!({"status":"approval_required","plan_id":id,
                "approval_url":format!("{}/mcp-server?plan={}",self.app.cfg.app_origin,id)})),
            PlanClaim::Pending => return self.value(json!({"status":"pending","plan_id":id,"retry_after_seconds":2,
                "note":"This plan was already claimed. No second mutation was started. If interrupted, inspect live state before creating another plan."})),
            PlanClaim::Replay(result) => return result,
            PlanClaim::Execute(payload, details) => (payload, details),
        };
        let action = match &payload {
            PlanPayload::Quick(_) => "quick_deploy_apply",
            PlanPayload::Remote(_) => "remote_access_apply",
            PlanPayload::RemoteRemove(_) => "remote_access_remove_apply",
            PlanPayload::Resource(_) => "resource_change_apply",
        };
        let result = self.execute_plan(&g, payload, &details).await;
        if let Ok(mut store) = self.app.mcp.0.lock() {
            if let Some(p) = store.plans.get_mut(&id) {
                p.result = Some(result.clone());
            }
            let status = match &result {
                Ok(value) => value
                    .structured_content
                    .as_ref()
                    .and_then(|v| v["status"].as_str())
                    .unwrap_or("ok"),
                Err(_) => "failed",
            };
            McpState::push_audit(
                &mut store,
                Audit {
                    owner_sid: g.authed.sid.clone(),
                    grant_id: self.grant_id.clone(),
                    action: action.into(),
                    status: status.into(),
                    at: now_unix(),
                },
            );
        }
        result
    }

    async fn quick_state(&self, g: &Guard, input: &DeployInput) -> Result<Value, rmcp::ErrorData> {
        self.zone_allowed(&input.zone_id)?;
        let zone = g.zone(&input.zone_id).await.map_err(app_err)?;
        let host = crate::logic::zonematch::normalize_host(&input.hostname, false)
            .map_err(|_| err("Invalid hostname."))?;
        let dns = super::ops::dns::by_name(g, &zone.id, &host)
            .await
            .map_err(app_err)?;
        let tunnel = match &input.tunnel_id {
            Some(id) => json!(super::ops::tunnels::get_config(g, id)
                .await
                .map_err(app_err)?),
            None => json!(super::ops::tunnels::list(g).await.map_err(app_err)?),
        };
        let access = if input.protect {
            json!({"apps":super::ops::access::list_apps(g).await.map_err(app_err)?,
                "policies":super::ops::access::list_policies(g).await.map_err(app_err)?})
        } else {
            Value::Null
        };
        Ok(json!({"zone":zone,"dns":dns,"tunnel":tunnel,"access":access}))
    }

    async fn execute_plan(
        &self,
        g: &Guard,
        payload: PlanPayload,
        details: &Value,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        match payload {
            PlanPayload::Quick(i) => {
                self.require("deploy:write")?;
                self.require("tunnel:write")?;
                self.require("dns:write")?;
                if i.protect {
                    self.require("access:write")?;
                }
                if i.replace_conflicting_dns {
                    self.require("infra:delete")?;
                }
                let live = self.quick_state(g, &i).await?;
                ensure_state(
                    details["state_fingerprint"].as_str().unwrap_or_default(),
                    &live,
                )?;
                let pf = super::ops::preflight::deploy(g, i.clone())
                    .await
                    .map_err(app_err)?;
                if !pf.can_continue {
                    return Err(err(
                        "Deployment preflight no longer permits this plan. Preview again.",
                    ));
                }
                self.grant()?;
                let report = super::ops::deploy::run(g, i).await.map_err(app_err)?;
                self.value(
                    json!({"status":if report.ok {"ok"} else {"partial_success"},"report":report}),
                )
            }
            PlanPayload::Remote(i) => {
                for scope in ["remote:write", "tunnel:write", "dns:write", "access:write"] {
                    self.require(scope)?;
                }
                self.zone_allowed(&i.zone_id)?;
                let live = super::ops::remote_access::preview(g, i.clone())
                    .await
                    .map_err(app_err)?;
                ensure_state(&state_digest(details), &json!(live))?;
                if !live.can_deploy {
                    return Err(err("Remote Access is no longer deployable. Preview again."));
                }
                self.grant()?;
                let report = super::ops::remote_access::deploy(g, i)
                    .await
                    .map_err(app_err)?;
                self.value(
                    json!({"status":if report.ok {"ok"} else {"partial_success"},"report":report}),
                )
            }
            PlanPayload::RemoteRemove(id) => {
                for scope in [
                    "remote:write",
                    "tunnel:write",
                    "dns:write",
                    "access:write",
                    "infra:delete",
                ] {
                    self.require(scope)?;
                }
                let live = super::ops::remote_access::remove_preview(g, &id)
                    .await
                    .map_err(app_err)?;
                ensure_state(&state_digest(details), &json!(live))?;
                if !live.safe {
                    return Err(err(
                        "Remote Access removal is no longer safe. Preview again.",
                    ));
                }
                self.grant()?;
                let report = super::ops::remote_access::remove(g, &id, true)
                    .await
                    .map_err(app_err)?;
                self.value(
                    json!({"status":if report.ok {"ok"} else {"partial_success"},"report":report}),
                )
            }
            PlanPayload::Resource(c) => {
                self.require_resource(&c)?;
                let live = self.resource_state(g, &c).await?;
                ensure_state(
                    details["state_fingerprint"].as_str().unwrap_or_default(),
                    &live,
                )?;
                self.grant()?;
                self.apply_resource(g, c).await
            }
        }
    }
}

impl FlareMcp {
    async fn resource_state(
        &self,
        g: &Guard,
        change: &ResourceChange,
    ) -> Result<Value, rmcp::ErrorData> {
        match change {
            ResourceChange::TunnelCreate { .. } => {
                serde_json::to_value(super::ops::tunnels::list(g).await.map_err(app_err)?)
            }
            ResourceChange::TunnelRename { tunnel_id, .. } => serde_json::to_value(
                super::ops::tunnels::get(g, tunnel_id)
                    .await
                    .map_err(app_err)?,
            ),
            ResourceChange::TunnelDelete { tunnel_id } => serde_json::to_value(
                super::ops::tunnels::dependencies(g, tunnel_id)
                    .await
                    .map_err(app_err)?,
            ),
            ResourceChange::PublishedRouteCreate { tunnel_id, zone_id, .. }
            | ResourceChange::PublishedRouteUpdate { tunnel_id, zone_id, .. } => {
                if let Some(zone_id) = zone_id {
                    self.zone_allowed(zone_id)?;
                }
                let config = super::ops::tunnels::get_config(g, tunnel_id)
                    .await
                    .map_err(app_err)?;
                serde_json::to_value(config)
            }
            ResourceChange::PublishedRouteDelete { tunnel_id, .. }
            | ResourceChange::PublishedRouteReorder { tunnel_id, .. } => {
                let config = super::ops::tunnels::get_config(g, tunnel_id)
                    .await
                    .map_err(app_err)?;
                serde_json::to_value(config)
            }
            ResourceChange::PrivateRouteCreate { .. }
            | ResourceChange::PrivateRouteUpdate { .. }
            | ResourceChange::PrivateRouteDelete { .. } => {
                serde_json::to_value(super::ops::tunnels::routes(g).await.map_err(app_err)?)
            }
            ResourceChange::DnsCreate { zone_id, .. }
            | ResourceChange::DnsUpdate { zone_id, .. }
            | ResourceChange::DnsDelete { zone_id, .. } => {
                self.zone_allowed(zone_id)?;
                serde_json::to_value(super::ops::dns::export_all(g, zone_id).await.map_err(app_err)?)
            }
            ResourceChange::AccessAppCreate { .. }
            | ResourceChange::AccessAppUpdate { .. }
            | ResourceChange::AccessAppDelete { .. } => serde_json::to_value(
                super::ops::access::list_apps(g)
                    .await
                    .map_err(app_err)?,
            ),
            ResourceChange::AccessPolicyCreate { .. }
            | ResourceChange::AccessPolicyUpdate { .. } => serde_json::to_value(
                super::ops::access::list_policies(g)
                    .await
                    .map_err(app_err)?,
            ),
            ResourceChange::AccessPolicyDelete { policy_id } => serde_json::to_value(json!({
                "policies": super::ops::access::list_policies(g).await.map_err(app_err)?,
                "applications_using_policy": super::ops::access::apps_using_policy(g, policy_id).await.map_err(app_err)?,
            })),
            ResourceChange::AppPolicyAttach { app_id, .. }
            | ResourceChange::AppPolicyUpdate { app_id, .. }
            | ResourceChange::AppPolicyDetach { app_id, .. } => serde_json::to_value(
                super::ops::access::app_policies(g, app_id)
                    .await
                    .map_err(app_err)?,
            ),
            ResourceChange::RedirectCreate { zone_id, .. }
            | ResourceChange::RedirectUpdate { zone_id, .. }
            | ResourceChange::RedirectDelete { zone_id, .. }
            | ResourceChange::RedirectEnable { zone_id, .. }
            | ResourceChange::RedirectReorder { zone_id, .. } => {
                self.zone_allowed(zone_id)?;
                serde_json::to_value(
                    super::ops::redirects::list(g, zone_id)
                        .await
                        .map_err(app_err)?,
                )
            }
        }
        .map_err(|_| err("Could not serialize the current resource state."))
    }
    async fn apply_resource(
        &self,
        g: &Guard,
        c: ResourceChange,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        self.require_resource(&c)?;
        self.validate_access_change(g, &c).await?;
        match c {
            ResourceChange::TunnelCreate { name } => self.value(
                super::ops::tunnels::create(g, &name)
                    .await
                    .map_err(app_err)?,
            ),
            ResourceChange::TunnelRename { tunnel_id, name } => self.value(
                super::ops::tunnels::rename(g, &tunnel_id, &name)
                    .await
                    .map_err(app_err)?,
            ),
            ResourceChange::TunnelDelete { tunnel_id } => {
                let deps = super::ops::tunnels::dependencies(g, &tunnel_id)
                    .await
                    .map_err(app_err)?;
                if deps.connectors > 0
                    || !deps.hostnames.is_empty()
                    || !deps.private_routes.is_empty()
                {
                    return Err(err(
                        "Tunnel deletion is blocked while connectors, published routes or private routes still depend on it.",
                    ));
                }
                super::ops::tunnels::delete(g, &tunnel_id)
                    .await
                    .map_err(app_err)?;
                self.value(json!({"status":"ok"}))
            }
            ResourceChange::PublishedRouteCreate {
                tunnel_id,
                base_version,
                hostname,
                path,
                protocol,
                origin_host,
                origin_port,
                zone_id,
                replace_conflicting_dns,
            } => {
                if let Some(zone) = &zone_id {
                    self.zone_allowed(zone)?;
                }
                let service =
                    crate::logic::ingress::service_url(&protocol, &origin_host, origin_port)
                        .map_err(|e| err(&e))?;
                self.value(
                    super::ops::tunnels::save_ingress(
                        g,
                        &tunnel_id,
                        base_version,
                        IngressOp::Upsert {
                            replace: None,
                            rule: IngressRule {
                                hostname: Some(hostname),
                                path,
                                service,
                                origin_request: None,
                                extra: serde_json::Map::new(),
                            },
                        },
                        Some(PublishOpts {
                            zone_id,
                            replace_conflicting_dns,
                        }),
                    )
                    .await
                    .map_err(app_err)?,
                )
            }
            ResourceChange::PublishedRouteUpdate {
                tunnel_id,
                base_version,
                current_hostname,
                current_path,
                hostname,
                path,
                protocol,
                origin_host,
                origin_port,
                zone_id,
                replace_conflicting_dns,
            } => {
                if let Some(zone) = &zone_id {
                    self.zone_allowed(zone)?;
                }
                let service =
                    crate::logic::ingress::service_url(&protocol, &origin_host, origin_port)
                        .map_err(|e| err(&e))?;
                self.value(
                    super::ops::tunnels::save_ingress(
                        g,
                        &tunnel_id,
                        base_version,
                        IngressOp::Upsert {
                            replace: Some(RuleKey {
                                hostname: current_hostname,
                                path: current_path,
                            }),
                            rule: IngressRule {
                                hostname: Some(hostname),
                                path,
                                service,
                                origin_request: None,
                                extra: serde_json::Map::new(),
                            },
                        },
                        Some(PublishOpts {
                            zone_id,
                            replace_conflicting_dns,
                        }),
                    )
                    .await
                    .map_err(app_err)?,
                )
            }
            ResourceChange::PublishedRouteDelete {
                tunnel_id,
                base_version,
                hostname,
                path,
            } => self.value(
                super::ops::tunnels::save_ingress(
                    g,
                    &tunnel_id,
                    base_version,
                    IngressOp::Delete(RuleKey { hostname, path }),
                    None,
                )
                .await
                .map_err(app_err)?,
            ),
            ResourceChange::PublishedRouteReorder {
                tunnel_id,
                base_version,
                hostname,
                path,
                position,
            } => self.value(
                super::ops::tunnels::save_ingress(
                    g,
                    &tunnel_id,
                    base_version,
                    IngressOp::Move {
                        key: RuleKey { hostname, path },
                        to: position,
                    },
                    None,
                )
                .await
                .map_err(app_err)?,
            ),
            ResourceChange::PrivateRouteCreate { input } => {
                super::ops::tunnels::create_route(g, input)
                    .await
                    .map_err(app_err)?;
                self.value(json!({"status":"ok"}))
            }
            ResourceChange::PrivateRouteUpdate { route_id, input } => {
                super::ops::tunnels::update_route(g, &route_id, input)
                    .await
                    .map_err(app_err)?;
                self.value(json!({"status":"ok"}))
            }
            ResourceChange::PrivateRouteDelete { route_id } => {
                super::ops::tunnels::delete_route(g, &route_id)
                    .await
                    .map_err(app_err)?;
                self.value(json!({"status":"ok"}))
            }
            ResourceChange::DnsCreate { zone_id, input } => {
                self.zone_allowed(&zone_id)?;
                self.value(
                    super::ops::dns::create(g, &zone_id, input)
                        .await
                        .map_err(app_err)?,
                )
            }
            ResourceChange::DnsUpdate {
                zone_id,
                record_id,
                input,
            } => {
                self.zone_allowed(&zone_id)?;
                self.value(
                    super::ops::dns::update(g, &zone_id, &record_id, input)
                        .await
                        .map_err(app_err)?,
                )
            }
            ResourceChange::DnsDelete { zone_id, record_id } => {
                self.zone_allowed(&zone_id)?;
                super::ops::dns::delete(g, &zone_id, &record_id)
                    .await
                    .map_err(app_err)?;
                self.value(json!({"status":"ok"}))
            }
            ResourceChange::AccessAppCreate { input } => self.value(
                super::ops::access::create_app(g, input)
                    .await
                    .map_err(app_err)?,
            ),
            ResourceChange::AccessAppUpdate { app_id, input } => self.value(
                super::ops::access::update_app(g, &app_id, input)
                    .await
                    .map_err(app_err)?,
            ),
            ResourceChange::AccessAppDelete { app_id } => {
                super::ops::access::delete_app(g, &app_id)
                    .await
                    .map_err(app_err)?;
                self.value(json!({"status":"ok"}))
            }
            ResourceChange::AccessPolicyCreate { input } => self.value(
                super::ops::access::create_policy(g, input)
                    .await
                    .map_err(app_err)?,
            ),
            ResourceChange::AccessPolicyUpdate { policy_id, input } => self.value(
                super::ops::access::update_policy(g, &policy_id, input)
                    .await
                    .map_err(app_err)?,
            ),
            ResourceChange::AccessPolicyDelete { policy_id } => {
                super::ops::access::delete_policy(g, &policy_id)
                    .await
                    .map_err(app_err)?;
                self.value(json!({"status":"ok"}))
            }
            ResourceChange::AppPolicyAttach { app_id, input } => self.value(
                super::ops::access::save_app_policy(g, &app_id, None, input)
                    .await
                    .map_err(app_err)?,
            ),
            ResourceChange::AppPolicyUpdate {
                app_id,
                policy_id,
                input,
            } => self.value(
                super::ops::access::save_app_policy(g, &app_id, Some(&policy_id), input)
                    .await
                    .map_err(app_err)?,
            ),
            ResourceChange::AppPolicyDetach { app_id, policy_id } => {
                super::ops::access::delete_app_policy(g, &app_id, &policy_id)
                    .await
                    .map_err(app_err)?;
                self.value(json!({"status":"ok"}))
            }
            ResourceChange::RedirectCreate { zone_id, input } => {
                self.zone_allowed(&zone_id)?;
                self.value(
                    super::ops::redirects::create(g, &zone_id, input)
                        .await
                        .map_err(app_err)?,
                )
            }
            ResourceChange::RedirectUpdate {
                zone_id,
                rule_id,
                input,
            } => {
                self.zone_allowed(&zone_id)?;
                self.value(
                    super::ops::redirects::update(g, &zone_id, &rule_id, input)
                        .await
                        .map_err(app_err)?,
                )
            }
            ResourceChange::RedirectDelete { zone_id, rule_id } => {
                self.zone_allowed(&zone_id)?;
                self.value(
                    super::ops::redirects::delete(g, &zone_id, &rule_id)
                        .await
                        .map_err(app_err)?,
                )
            }
            ResourceChange::RedirectEnable {
                zone_id,
                rule_id,
                enabled,
            } => {
                self.zone_allowed(&zone_id)?;
                self.value(
                    super::ops::redirects::set_enabled(g, &zone_id, &rule_id, enabled)
                        .await
                        .map_err(app_err)?,
                )
            }
            ResourceChange::RedirectReorder {
                zone_id,
                rule_id,
                position,
            } => {
                self.zone_allowed(&zone_id)?;
                self.value(
                    super::ops::redirects::move_rule(g, &zone_id, &rule_id, position)
                        .await
                        .map_err(app_err)?,
                )
            }
        }
    }
}

#[tool_handler(router=self.tool_router)]
impl ServerHandler for FlareMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build()).with_instructions("FlareArc manages only the Cloudflare account and zones explicitly granted by the user. Preview mutations first, then ask the user to approve them in FlareArc. Never request or expose credentials.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn test_grant(scopes: &[&str]) -> Grant {
        Grant {
            owner_sid: "owner".into(),
            client_id: "client".into(),
            generation: 1,
            view: GrantView {
                id: "g".into(),
                client_name: "test".into(),
                account_id: "a".into(),
                zones: vec!["*".into()],
                mode: "approval".into(),
                tools: scopes.iter().map(|s| (*s).into()).collect(),
                created_at: 0,
                last_used_at: None,
                expires_at: u64::MAX,
                revoked: false,
            },
        }
    }
    fn approved_plan() -> Plan {
        Plan {
            id: "p".into(),
            grant_id: "g".into(),
            digest: "digest".into(),
            summary: "test".into(),
            details: json!({}),
            created: Instant::now(),
            expires: Instant::now() + PLAN_TTL,
            approved: true,
            approved_digest: Some("digest".into()),
            grant_generation: 1,
            denied: false,
            consumed: false,
            result: None,
            payload: PlanPayload::Resource(ResourceChange::TunnelCreate {
                name: "test".into(),
            }),
        }
    }
    #[test]
    fn old_grants_do_not_gain_new_module_reads() {
        let router = FlareMcp::scoped_tool_router(&test_grant(&["infra:read"]));
        for (name, _) in inventory::TOOLS {
            assert!(!router.has_route(name), "{name}");
        }
        assert!(router.has_route("list_tunnels"));
        let router = FlareMcp::scoped_tool_router(&test_grant(&["infra:read", "pages:read"]));
        assert!(router.has_route("pages_list"));
        assert!(!router.has_route("workers_list"));
        assert!(!router.has_route("resource_change_apply"));
        let router = FlareMcp::scoped_tool_router(&test_grant(&["infra:read", "mail:read"]));
        assert!(router.has_route("mail_status"));
        assert!(!router.has_route("mail_diagnose"));
        let router = FlareMcp::scoped_tool_router(&test_grant(&[
            "infra:read",
            "mail:read",
            "infra:diagnose",
        ]));
        assert!(router.has_route("mail_diagnose"));
    }
    #[test]
    fn catalog_and_generated_tool_schemas_agree() {
        let router = FlareMcp::tool_router();
        let catalog = tool_catalog();
        assert_eq!(catalog.len(), 39);
        assert_eq!(router.list_all().len(), catalog.len());
        for entry in catalog {
            assert!(router.has_route(&entry.name), "{}", entry.name);
        }
        for (name, scope) in inventory::TOOLS {
            assert!(MCP_SCOPES.contains(&scope));
            assert!(router
                .get(name)
                .unwrap()
                .input_schema
                .contains_key("properties"));
        }
    }
    #[test]
    fn expired_or_wrong_grant_plans_cannot_be_claimed() {
        let mut p = approved_plan();
        assert!(p.claim("other", 1, "resource", Instant::now()).is_err());
        assert!(p.claim("g", 2, "resource", Instant::now()).is_err());
        assert!(p.claim("g", 1, "quick", Instant::now()).is_err());
        p.expires = Instant::now();
        assert!(p.claim("g", 1, "resource", Instant::now()).is_err());
        assert!(!p.consumed);
    }
    #[test]
    fn apply_retries_replay_success_and_failure_without_execution() {
        for result in [
            Ok(CallToolResult::structured(
                json!({"status":"ok","id":"created"}),
            )),
            Err(err("uncertain outcome")),
        ] {
            let mut p = approved_plan();
            assert!(matches!(
                p.claim("g", 1, "resource", Instant::now()).unwrap(),
                PlanClaim::Execute(..)
            ));
            assert!(matches!(
                p.claim("g", 1, "resource", Instant::now()).unwrap(),
                PlanClaim::Pending
            ));
            p.result = Some(result.clone());
            match p.claim("g", 1, "resource", Instant::now()).unwrap() {
                PlanClaim::Replay(cached) => assert_eq!(cached, result),
                _ => panic!("Retry must return the stored result"),
            }
        }
    }
    #[test]
    fn concurrent_apply_claims_execute_only_once() {
        let plan = Arc::new(Mutex::new(approved_plan()));
        let threads: Vec<_> = (0..8)
            .map(|_| {
                let plan = plan.clone();
                std::thread::spawn(move || {
                    matches!(
                        plan.lock()
                            .unwrap()
                            .claim("g", 1, "resource", Instant::now())
                            .unwrap(),
                        PlanClaim::Execute(..)
                    )
                })
            })
            .collect();
        let executions = threads
            .into_iter()
            .map(|t| usize::from(t.join().unwrap()))
            .sum::<usize>();
        assert_eq!(executions, 1);
    }
    #[test]
    fn hidden_state_changes_invalidate_a_plan_without_exposing_txt_or_passwords() {
        let before = json!({"records":[{"rtype":"TXT","content":"SECRET","data":{"value":"SECRET"}}],
            "ingress":[{"service":"https://user:SECRET@example.com"}]});
        let shown = redact_plan_state(before.clone());
        assert!(!shown.to_string().contains("SECRET"));
        let mut after = before.clone();
        after["records"][0]["content"] = json!("changed");
        assert!(ensure_state(&state_digest(&before), &before).is_ok());
        assert!(ensure_state(&state_digest(&before), &after).is_err());
    }
    #[test]
    fn redirect_rules_accept_https_and_loopback_only() {
        assert!(valid_redirect("https://client.example/callback"));
        assert!(valid_redirect("http://127.0.0.1:49152/callback"));
        assert!(valid_redirect("http://localhost:3000/callback"));
        assert!(!valid_redirect("http://client.example/callback"));
        assert!(!valid_redirect("https://user:pass@client.example/callback"));
        assert!(!valid_redirect("https://client.example/callback#token"));
    }
    #[test]
    fn pkce_is_deterministic_and_not_the_verifier() {
        let v = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-._~";
        assert_eq!(pkce(v), pkce(v));
        assert_ne!(pkce(v), v);
    }
    #[test]
    fn oauth_scope_matches_the_exact_permission_grant() {
        assert_eq!(
            scope_for(&[
                "infra:read".into(),
                "dns:write".into(),
                "infra:delete".into()
            ]),
            "infra:read dns:write infra:delete"
        );
    }
    #[test]
    fn mcp_refuses_open_access_policies() {
        let mut policy = AccessPolicyInput {
            name: "Unsafe".into(),
            decision: "allow".into(),
            include: vec![Selector::Everyone],
            ..Default::default()
        };
        assert!(mcp_policy_safe(&policy).is_err());
        policy.include = vec![Selector::Email("admin@example.com".into())];
        policy.decision = "bypass".into();
        assert!(mcp_policy_safe(&policy).is_err());
        policy.decision = "allow".into();
        assert!(mcp_policy_safe(&policy).is_ok());
    }
    #[test]
    fn owner_cannot_decide_another_sessions_plan() {
        let state = McpState::new();
        let mut s = state.0.lock().unwrap();
        s.grants.insert(
            "g".into(),
            Grant {
                owner_sid: "owner".into(),
                client_id: "client".into(),
                generation: 1,
                view: GrantView {
                    id: "g".into(),
                    client_name: "test".into(),
                    account_id: "a".into(),
                    zones: vec!["*".into()],
                    mode: "approval".into(),
                    tools: vec!["write".into()],
                    created_at: 0,
                    last_used_at: None,
                    expires_at: u64::MAX,
                    revoked: false,
                },
            },
        );
        s.plans.insert(
            "p".into(),
            Plan {
                id: "p".into(),
                grant_id: "g".into(),
                digest: "d".into(),
                summary: "change".into(),
                details: json!({"operation":"test"}),
                created: Instant::now(),
                expires: Instant::now() + PLAN_TTL,
                approved: false,
                approved_digest: None,
                grant_generation: 1,
                denied: false,
                consumed: false,
                result: None,
                payload: PlanPayload::Resource(ResourceChange::TunnelCreate { name: "x".into() }),
            },
        );
        drop(s);
        assert!(!state.decide_plan("attacker", "p", true));
        assert!(state.decide_plan("owner", "p", true));
    }
}
