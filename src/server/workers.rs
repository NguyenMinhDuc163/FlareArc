//! Workers Studio. OAuth control plane only: uploaded source is never executed here.
use super::{auth, guard::Guard, routes::RouterState, vault::ct_eq};
use crate::model::{AppError, Ctx};
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    io::{Cursor, Read, Write},
    sync::Mutex,
    time::{Duration, Instant},
};
use tower_sessions::Session;

const MAX_FILE: usize = 8 * 1024 * 1024;
const MAX_TOTAL: usize = 32 * 1024 * 1024;
const MAX_FILES: usize = 256;
const MAX_ZIP: usize = 16 * 1024 * 1024;

#[derive(Default)]
pub struct StudioState {
    mutations: Mutex<HashSet<String>>,
    tails: Mutex<HashSet<String>>,
}
struct Lease {
    state: super::AppState,
    key: String,
    tail: bool,
}
impl Drop for Lease {
    fn drop(&mut self) {
        let map = if self.tail {
            &self.state.workers.tails
        } else {
            &self.state.workers.mutations
        };
        if let Ok(mut keys) = map.lock() {
            keys.remove(&self.key);
        }
    }
}
fn lease(g: &Guard, name: &str, tail: bool) -> Result<Lease, AppError> {
    let key = if tail {
        g.authed.sid.clone()
    } else {
        format!("{}:{name}", g.account)
    };
    let map = if tail {
        &g.app.workers.tails
    } else {
        &g.app.workers.mutations
    };
    let mut keys = map
        .lock()
        .map_err(|_| AppError::Internal("Studio lock unavailable.".into()))?;
    if tail && keys.len() >= 64 {
        return Err(AppError::RateLimited(30));
    }
    if !keys.insert(key.clone()) {
        return Err(AppError::Conflict(
            if tail {
                "Stop the current tail before opening another."
            } else {
                "Another change is in progress. Refresh before retrying."
            }
            .into(),
        ));
    }
    Ok(Lease {
        state: g.app.clone(),
        key,
        tail,
    })
}

// Deliberately no Debug on anything that may contain source or write-only secrets.
#[derive(Deserialize)]
pub struct StudioRequest {
    ctx: Ctx,
    action: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    input: Value,
}
#[derive(Clone, Serialize, Deserialize)]
struct ModuleFile {
    path: String,
    content_type: String,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    base64: Option<String>,
}
#[derive(Deserialize)]
struct Draft {
    name: String,
    entrypoint: String,
    compatibility_date: String,
    #[serde(default)]
    compatibility_flags: Vec<String>,
    files: Vec<ModuleFile>,
    #[serde(default)]
    base: Option<String>,
    #[serde(default)]
    bindings: Vec<Value>,
    #[serde(default)]
    secrets: Vec<SecretInput>,
    #[serde(default)]
    public: bool,
    #[serde(default)]
    confirmed: bool,
    #[serde(default)]
    template: String,
    #[serde(default)]
    cron: Option<String>,
    #[serde(default)]
    schema_ready: bool,
    #[serde(default)]
    crons: Vec<String>,
}
#[derive(Deserialize)]
struct SecretInput {
    name: String,
    value: String,
}
fn invalid(message: impl Into<String>) -> AppError {
    AppError::Invalid(message.into())
}
fn field<'a>(value: &'a Value, name: &str) -> &'a str {
    value.get(name).and_then(Value::as_str).unwrap_or("")
}
fn name(raw: &str) -> Result<String, AppError> {
    if raw.is_empty()
        || raw.len() > 63
        || raw.starts_with('-')
        || raw.ends_with('-')
        || !raw
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
    {
        return Err(invalid(
            "Use 1–63 lowercase letters, digits or interior hyphens for the Worker name.",
        ));
    }
    Ok(raw.into())
}
fn worker_name(raw: &str) -> Result<String, AppError> {
    if raw.is_empty()
        || raw.len() > 64
        || !raw
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
    {
        return Err(invalid("Invalid existing Worker name."));
    }
    Ok(raw.into())
}
fn identifier(raw: &str) -> Result<String, AppError> {
    let mut chars = raw.bytes();
    if !chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_' || c == b'$')
        || !chars.all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'$')
        || raw.len() > 128
    {
        return Err(invalid(
            "Binding names must be JavaScript identifiers (up to 128 characters).",
        ));
    }
    Ok(raw.into())
}
fn uuid(raw: &str) -> Result<String, AppError> {
    if raw.len() != 36
        || !raw.bytes().enumerate().all(|(i, c)| {
            if [8, 13, 18, 23].contains(&i) {
                c == b'-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
    {
        return Err(invalid("Invalid resource/version identifier."));
    }
    Ok(raw.into())
}
fn module_path(raw: &str) -> Result<String, AppError> {
    if raw.is_empty()
        || raw.len() > 240
        || raw.contains(['\\', '\0', ':'])
        || raw.starts_with('/')
        || raw.split('/').any(|s| {
            s.is_empty()
                || s == "."
                || s == ".."
                || s.starts_with('.')
                || matches!(s, "node_modules" | "metadata")
        })
    {
        return Err(invalid("Module paths must be relative POSIX paths without hidden files, traversal or node_modules."));
    }
    Ok(raw.into())
}
fn bytes(file: &ModuleFile) -> Result<Vec<u8>, AppError> {
    let data = match (&file.text, &file.base64) {
        (Some(text), None) => text.as_bytes().to_vec(),
        (None, Some(data)) if data.len() <= MAX_FILE * 4 / 3 + 8 => STANDARD
            .decode(data)
            .map_err(|_| invalid("Invalid module encoding."))?,
        _ => {
            return Err(invalid(
                "A module needs exactly one text or binary representation.",
            ))
        }
    };
    if data.len() > MAX_FILE {
        return Err(invalid("A module exceeds the 8 MiB Studio limit."));
    }
    Ok(data)
}
fn mime(path: &str) -> Result<&'static str, AppError> {
    match path.rsplit('.').next().unwrap_or("") {
        "js" | "mjs" => Ok("application/javascript+module"),
        "wasm" => Ok("application/wasm"), "txt" | "html" | "css" | "json" => Ok("text/plain"),
        "bin" => Ok("application/octet-stream"),
        _ => Err(invalid("Only JS/MJS, WASM, text/JSON and binary runtime modules can be deployed. Use Git Deploy for TypeScript or npm projects.")),
    }
}
fn validate_files(
    files: &[ModuleFile],
    entrypoint: &str,
    flags: &[String],
) -> Result<(), AppError> {
    if files.is_empty() || files.len() > MAX_FILES {
        return Err(invalid("Choose 1–256 module files."));
    }
    let mut seen = HashSet::new();
    let mut total = 0usize;
    for file in files {
        module_path(&file.path)?;
        if !seen.insert(file.path.clone()) {
            return Err(invalid("Duplicate module path."));
        }
        let expected = mime(&file.path)?;
        if expected != file.content_type {
            return Err(invalid("Module MIME does not match its filename."));
        }
        total = total.saturating_add(bytes(file)?.len());
    }
    if total > MAX_TOTAL {
        return Err(invalid("Expanded modules exceed the 32 MiB Studio limit; provider compressed bundle limits apply separately."));
    }
    if !seen.contains(entrypoint) || !entrypoint.ends_with(".js") && !entrypoint.ends_with(".mjs") {
        return Err(invalid(
            "Select a JavaScript module entrypoint present in the upload.",
        ));
    }
    // Conservative import guard. Code is data: this neither evaluates nor downloads imports.
    let imports = regex::Regex::new(
        r#"(?:\b(?:import|export)\s+(?:[^;\n]*?\s+from\s*)?|\bimport\s*\(\s*)["']([^"']+)["']"#,
    )
    .map_err(|_| AppError::Internal("Import validator unavailable.".into()))?;
    let dynamic = regex::Regex::new(r#"\bimport\s*\(\s*[^\s"']|\brequire\s*\("#)
        .map_err(|_| AppError::Internal("Import validator unavailable.".into()))?;
    for file in files
        .iter()
        .filter(|f| f.path.ends_with(".js") || f.path.ends_with(".mjs"))
    {
        let source = file
            .text
            .as_deref()
            .ok_or_else(|| invalid("JavaScript modules must be UTF-8 text."))?;
        if dynamic.is_match(source) {
            return Err(invalid(
                "Non-literal imports and require() need a bundled artifact or Git Deploy.",
            ));
        }
        for capture in imports.captures_iter(source) {
            let spec = &capture[1];
            if matches!(spec, "cloudflare:workers" | "cloudflare:email")
                || spec.starts_with("node:") && flags.iter().any(|f| f == "nodejs_compat")
            {
                continue;
            }
            if !spec.starts_with("./") && !spec.starts_with("../") {
                return Err(invalid(format!("Unsupported package or remote import {spec}. Upload a bundled artifact or use Git Deploy.")));
            }
            let mut parts: Vec<&str> = file.path.split('/').collect();
            parts.pop();
            for part in spec.split('/') {
                match part {
                    "." => {}
                    ".." => {
                        if parts.pop().is_none() {
                            return Err(invalid("Import escapes the module root."));
                        }
                    }
                    p => parts.push(p),
                }
            }
            if !seen.contains(&parts.join("/")) {
                return Err(invalid(format!("Missing local module: {spec}")));
            }
        }
    }
    Ok(())
}
fn validate_cron(raw: &str) -> Result<String, AppError> {
    let parts: Vec<_> = raw.split_whitespace().collect();
    if parts.len() != 5
        || raw.len() > 100
        || !raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" */,-?#".contains(&b))
    {
        return Err(invalid("Enter a five-field Cloudflare cron expression in UTC. Cloudflare validates ranges and supported extensions."));
    }
    Ok(parts.join(" "))
}
fn base(g: &Guard, worker: &str) -> String {
    format!("/accounts/{}/workers/scripts/{worker}", g.account)
}
async fn rows(g: &Guard) -> Result<Vec<Value>, AppError> {
    super::ops::cloud_deploy::worker_rows(g).await
}
async fn target(g: &Guard, worker: &str) -> Result<Value, AppError> {
    let worker = worker_name(worker)?;
    rows(g)
        .await?
        .into_iter()
        .find(|v| field(v, "id") == worker)
        .ok_or_else(|| AppError::NotFound("Worker not found in this account.".into()))
}
fn source_kind(row: &Value) -> &'static str {
    match field(row, "last_deployed_from") {
        "workers-builds" | "workersci" | "github" | "gitlab" => "Git",
        _ if row.pointer("/source/type").and_then(Value::as_str) == Some("direct") => "Direct",
        _ => "Unknown",
    }
}

/// MCP metadata reads bypass Studio dispatch so an agent cannot select a write action,
/// download source, or expose binding/environment values through a generic request.
pub async fn mcp_inventory(g: &Guard) -> Result<Vec<Value>, AppError> {
    let mut workers: Vec<_> = rows(g).await?.iter().map(|row| json!({
        "name":field(row,"id"),"source":source_kind(row),"modified_on":row.get("modified_on")
    })).collect();
    workers.sort_by(|a, b| field(a, "name").cmp(field(b, "name")));
    Ok(workers)
}

pub async fn mcp_inspect(g: &Guard, raw_name: &str) -> Result<Value, AppError> {
    let worker = worker_name(raw_name)?;
    let row = target(g, &worker).await?;
    let settings = get(g, &format!("{}/settings", base(g, &worker))).await?;
    Ok(mcp_metadata(&row, &settings))
}

fn mcp_metadata(row: &Value, settings: &Value) -> Value {
    let bindings: Vec<_> = settings
        .get("bindings")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .take(100)
        .map(|v| json!({"name":v.get("name"),"type":v.get("type")}))
        .collect();
    json!({"status":"ok","name":field(row,"id"),"source":source_kind(row),
        "modified_on":row.get("modified_on"),"compatibility_date":settings.get("compatibility_date"),
        "compatibility_flags":settings.get("compatibility_flags"),"bindings":bindings,
        "write_access":"unverified","note":"Metadata only. Source, binding values and secrets are excluded; binding names are limited to 100."})
}

#[cfg(test)]
mod mcp_tests {
    use super::*;
    #[test]
    fn metadata_omits_code_and_binding_values() {
        let out = mcp_metadata(
            &json!({"id":"api","source":{"code":"SECRET"}}),
            &json!({"compatibility_date":"2026-01-01","bindings":[
                {"name":"API_KEY","type":"secret_text","text":"SECRET"},
                {"name":"CONFIG","type":"plain_text","text":"SECRET"}
            ],"source":"SECRET"}),
        )
        .to_string();
        assert!(out.contains("API_KEY"));
        assert!(out.contains("2026-01-01"));
        assert!(!out.contains("SECRET"));
    }
}
fn safe_settings(settings: &Value, row: &Value) -> Result<(), AppError> {
    if source_kind(row) == "Git" {
        return Err(AppError::Conflict(
            "Git-managed: edit the repository in Deploy. A Git build can overwrite direct changes."
                .into(),
        ));
    }
    if settings.as_object().is_some_and(|o| {
        o.iter().any(|(k, v)| {
            !v.is_null()
                && !matches!(
                    k.as_str(),
                    "bindings"
                        | "compatibility_date"
                        | "compatibility_flags"
                        | "annotations"
                        | "cache_options"
                        | "exports_reconciliation"
                        | "limits"
                        | "logpush"
                        | "observability"
                        | "placement"
                        | "tags"
                        | "tail_consumers"
                        | "usage_model"
                )
        })
    }) {
        return Err(invalid("Cloudflare returned an unrecognized configuration field. Direct editing is blocked to preserve it; use Deploy/Dashboard."));
    }
    if !settings.is_object() {
        return Err(invalid(
            "Settings are unavailable; direct editing cannot preserve configuration.",
        ));
    }
    for key in [
        "assets",
        "migrations",
        "containers",
        "unsafe",
        "capnp_schema",
        "limits",
    ] {
        if settings
            .get(key)
            .is_some_and(|v| !v.is_null() && v != &json!([]))
        {
            return Err(invalid(format!(
                "This Worker uses {key}; use Deploy/Dashboard to preserve its configuration."
            )));
        }
    }
    if settings
        .get("placement")
        .is_some_and(|v| !v.is_null() && v.get("mode").and_then(Value::as_str) != Some("off"))
    {
        return Err(invalid("Smart placement cannot be round-tripped through this version-upload contract. Use Deploy/Dashboard."));
    }
    if settings
        .get("bindings")
        .and_then(Value::as_array)
        .is_some_and(|a| {
            a.iter().any(|b| {
                matches!(
                    field(b, "type"),
                    "durable_object_namespace" | "assets" | "workflow"
                )
            })
        })
    {
        return Err(invalid("This Worker has complex assets, Durable Objects or Workflow bindings. Direct upload is read-only."));
    }
    Ok(())
}
async fn get(g: &Guard, path: &str) -> Result<Value, AppError> {
    g.app
        .cf
        .get_value(g.az(), path, &[])
        .await
        .map_err(|e| g.map(e))
}
async fn snapshot(g: &Guard, worker: &str) -> Result<Value, AppError> {
    let row = target(g, worker).await?;
    let path = base(g, worker);
    let settings_path = format!("{path}/settings");
    let deployments_path = format!("{path}/deployments");
    let (settings, versions, deployments) = tokio::join!(
        get(g, &settings_path),
        versions(g, worker),
        get(g, &deployments_path)
    );
    let (settings, versions, deployments) = (settings?, versions?, deployments?);
    let version_detail = if let Some(v) = items(&versions).first() {
        let id = uuid(field(v, "id"))?;
        get(g, &format!("{path}/versions/{id}")).await?
    } else {
        Value::Null
    };
    Ok(
        json!({"worker":row,"settings":settings,"versions":versions,"deployments":deployments,"version_detail":version_detail}),
    )
}
fn digest(snapshot: &Value) -> String {
    format!("{:x}", Sha256::digest(snapshot.to_string().as_bytes()))
}
fn items(value: &Value) -> Vec<Value> {
    value
        .as_array()
        .cloned()
        .or_else(|| value.get("items").and_then(Value::as_array).cloned())
        .or_else(|| value.get("deployments").and_then(Value::as_array).cloned())
        .unwrap_or_default()
}
fn latest(snapshot: &Value) -> String {
    items(&snapshot["versions"])
        .first()
        .map(|v| field(v, "id").to_owned())
        .unwrap_or_default()
}
fn active(snapshot: &Value) -> Option<String> {
    let list = items(&snapshot["deployments"]);
    let deployment = list.first()?;
    let versions = deployment.get("versions")?.as_array()?;
    (versions.len() == 1 && versions[0].get("percentage").and_then(Value::as_f64) == Some(100.0))
        .then(|| field(&versions[0], "version_id").to_owned())
}
fn editable(snapshot: &Value) -> Result<(), AppError> {
    safe_settings(&snapshot["settings"], &snapshot["worker"])?;
    let resources = &snapshot["version_detail"]["resources"];
    if resources.get("assets").is_some_and(|v| !v.is_null())
        || resources["script_runtime"]
            .get("migration_tag")
            .is_some_and(|v| !v.is_null())
    {
        return Err(invalid("This version contains assets or migration state that cannot be safely reproduced. Use Deploy/Dashboard."));
    }
    if resources["script_runtime"]
        .get("exports")
        .and_then(Value::as_object)
        .is_some_and(|v| v.values().any(|e| field(e, "type") != "worker"))
    {
        return Err(invalid(
            "Complex declarative exports must be managed in Deploy/Dashboard.",
        ));
    }
    let latest = latest(snapshot);
    if latest.is_empty() || active(snapshot).as_deref() != Some(latest.as_str()) {
        return Err(AppError::Conflict("Active production must be a single 100% version matching the latest upload. Promote the intended base or use Deploy/Dashboard before editing; strict inheritance uses latest uploaded bindings.".into()));
    }
    Ok(())
}
fn error_value(error: AppError) -> Value {
    json!({"state":match &error { AppError::Forbidden(_) => "permission_required", AppError::NotFound(_) => "setup_required", AppError::Unauthenticated => "permission_required", _ => "unavailable" },"error":sanitize_log(&json!(error.to_string()),0)})
}
async fn optional(g: &Guard, path: &str) -> Value {
    match get(g, path).await {
        Ok(v) => json!({"state":"available","data":v}),
        Err(e) => error_value(e),
    }
}

// Account address absence is confirmed only by a successful, recognizable response.
async fn account_address(g: &Guard) -> Value {
    match get(g, &format!("/accounts/{}/workers/subdomain", g.account)).await {
        Ok(v)
            if v.get("subdomain")
                .is_some_and(|s| s.is_string() || s.is_null()) =>
        {
            json!({"state":"available","data":v})
        }
        Ok(_) => json!({"state":"unavailable"}),
        Err(AppError::NotFound(_)) => json!({"state":"unavailable"}),
        Err(e) => error_value(e),
    }
}

pub async fn handle(
    State(state): State<RouterState>,
    session: Session,
    Json(request): Json<StudioRequest>,
) -> Response {
    let result = async {
        let authed = auth::authorize(&state.app, &session).await?;
        if !ct_eq(&authed.entry.csrf, &request.ctx.csrf) {
            return Err(AppError::Forbidden(
                "Reload the page before making changes.".into(),
            ));
        }
        let g = Guard::from_mcp(state.app.clone(), authed, request.ctx.account.clone())?;
        dispatch(&g, &request).await
    }
    .await;
    match result {
        Ok(value) => Json(json!({"ok":true,"data":scrub_secret_values(value)})).into_response(),
        Err(error) => {
            let status = match &error {
                AppError::Unauthenticated => StatusCode::UNAUTHORIZED,
                AppError::Forbidden(_) => StatusCode::FORBIDDEN,
                AppError::Invalid(_) => StatusCode::BAD_REQUEST,
                AppError::NotFound(_) => StatusCode::NOT_FOUND,
                AppError::Conflict(_) => StatusCode::CONFLICT,
                AppError::RateLimited(_) => StatusCode::TOO_MANY_REQUESTS,
                _ => StatusCode::BAD_GATEWAY,
            };
            (status, Json(json!({"ok":false,"error":error_value(error)}))).into_response()
        }
    }
}

async fn dispatch(g: &Guard, request: &StudioRequest) -> Result<Value, AppError> {
    let input = &request.input;
    let action = request.action.as_str();
    match action {
        "recover" => {
            let mut pending = g
                .authed
                .entry
                .workers
                .pending
                .lock()
                .map_err(|_| AppError::Internal("Operation journal unavailable.".into()))?;
            pending.retain(|_, (at, _)| at.elapsed() < Duration::from_secs(1800));
            let records: Vec<Value> = pending
                .iter()
                .filter(|(key, _)| key.starts_with(&format!("{}:", g.account)))
                .map(|(_, (_, v))| v.clone())
                .collect();
            return Ok(
                json!({"operations":records,"note":"Session RAM only. Read Cloudflare state before retrying an uncertain mutation. Restart/relogin may clear this journal."}),
            );
        }
        "list" => {
            let workers = rows(g).await?.into_iter().map(|row| json!({"name":field(&row,"id"),"source":source_kind(&row),"modified_on":row.get("modified_on"),"handlers":row.get("handlers")})).collect::<Vec<_>>();
            return Ok(
                json!({"workers":workers,"compatibility_date":time::OffsetDateTime::now_utc().date().to_string(),"subdomain":account_address(g).await,"scopes":g.authed.scopes,"scopes_known":g.authed.scopes_known,"write":"unverified","dashboard":format!("https://dash.cloudflare.com/{}/workers-and-pages",g.account)}),
            );
        }
        "permissions" => {
            return Ok(
                json!({"granted":g.authed.scopes,"known":g.authed.scopes_known,"configured":g.app.cfg.scopes,"optional":g.app.cfg.workers_scopes,"registry":optional(g,"/oauth/scopes").await,"note":"Scope presence does not prove resource-level write access. No write probe is performed."}),
            )
        }
        "resources" => return resource_list(g, field(input, "kind")).await,
        "schema_init" => {
            if input["confirmed"] != true {
                return Err(invalid("Confirm the displayed example schema."));
            }
            let id = uuid(field(input, "database_id"))?;
            let _lease = lease(g, &format!("schema-{id}"), false)?;
            return super::d1::execute_sql(g,crate::d1::SqlRequest{database_id:id,sql:"CREATE TABLE IF NOT EXISTS flarearc_studio_items (id INTEGER PRIMARY KEY AUTOINCREMENT, title TEXT NOT NULL);".into(),params:vec![],raw:false,explain:false,confirmed_write:true}).await.map(|v|json!(v));
        }
        "resource_create" => {
            let _lease = lease(g, "resources", false)?;
            return resource_create(g, input).await;
        }
        "import" => return import_source(input),
        "export" => return export_source(g, &request.name, input).await,
        "validate" => {
            let draft: Draft =
                serde_json::from_value(input.clone()).map_err(|_| invalid("Invalid draft."))?;
            return plan(g, &draft).await;
        }
        "upload" => {
            let draft: Draft =
                serde_json::from_value(input.clone()).map_err(|_| invalid("Invalid draft."))?;
            let _lease = lease(g, &draft.name, false)?;
            return upload(g, draft).await;
        }
        "account_subdomain" => {
            let _lease = lease(g, "account-subdomain", false)?;
            let path = format!("/accounts/{}/workers/subdomain", g.account);
            match get(g, &path).await {
                Ok(v) if !field(&v, "subdomain").is_empty() => {
                    return Err(AppError::Conflict(
                        "Account subdomain already exists. It will not be renamed.".into(),
                    ))
                }
                Ok(_) | Err(AppError::NotFound(_)) => {}
                Err(e) => return Err(e),
            }
            if input["confirmed"] != true {
                return Err(invalid("Confirm this public account subdomain."));
            }
            let sub = name(field(input, "subdomain"))?;
            g.app
                .cf
                .put(g.az(), &path, &json!({"subdomain":sub}))
                .await
                .map_err(|e| g.map(e))?;
            return get(g, &path).await;
        }
        _ => {}
    }
    let worker = worker_name(&request.name)?;
    let row = target(g, &worker).await?;
    let path = base(g, &worker);
    if action == "detail" {
        let (snapshot, reason, issues) = match snapshot(g, &worker).await {
            Ok(s) => {
                let reason = editable(&s).err().map(|e| e.to_string());
                (s, reason, vec![])
            }
            Err(error) => {
                let sp = format!("{path}/settings");
                let vp = format!("{path}/versions");
                let dp = format!("{path}/deployments");
                let (settings, versions, deployments) =
                    tokio::join!(optional(g, &sp), optional(g, &vp), optional(g, &dp));
                let issues = vec![settings.clone(), versions.clone(), deployments.clone()];
                (
                    json!({"worker":row,"settings":settings.get("data").cloned().unwrap_or(json!({})),"versions":versions.get("data").cloned().unwrap_or(json!({"items":[]})),"deployments":deployments.get("data").cloned().unwrap_or(json!([]))}),
                    Some(error.to_string()),
                    issues,
                )
            }
        };
        return Ok(
            json!({"snapshot":snapshot,"base":digest(&snapshot),"edit_blocker":reason,"issues":issues,"domains":optional(g,&format!("/accounts/{}/workers/domains",g.account)).await,"source":source_kind(&row),"dashboard":format!("https://dash.cloudflare.com/{}/workers/services/view/{worker}/production",g.account),"subdomain":optional(g,&format!("{path}/subdomain")).await,"account_subdomain":account_address(g).await}),
        );
    }
    if action == "source" {
        return source(g, &worker).await;
    }
    if action == "versions" {
        return Ok(
            json!({"versions":versions(g,&worker).await?,"deployments":get(g,&format!("{path}/deployments")).await?}),
        );
    }
    if action == "routes" {
        let zone = g.zone(field(input, "zone_id")).await?;
        return g
            .app
            .cf
            .get_all(g.az(), &format!("/zones/{}/workers/routes", zone.id), &[])
            .await
            .map(|v| json!(v))
            .map_err(|e| g.map(e));
    }
    if action == "triggers" {
        return triggers(g, &worker).await;
    }
    if action == "secrets" {
        return get(g, &format!("{path}/secrets")).await;
    }
    if action == "analytics" {
        return analytics(g, &worker, field(input, "window")).await;
    }
    let _lease = lease(g, &worker, false)?;
    if g.authed.entry.is_dead() {
        return Err(AppError::Unauthenticated);
    }
    target(g, &worker).await?;
    match action {
        "promote" => promote(g, &worker, input).await,
        "delete" => {
            super::ops::cloud_deploy::delete_project(
                g,
                crate::cloud_deploy::DeployPlatform::Workers,
                &worker,
                field(input, "confirmation"),
            )
            .await?;
            match target(g, &worker).await {
                Err(AppError::NotFound(_)) => Ok(json!({"deleted":true})),
                Ok(_) => Err(AppError::Upstream(
                    "Delete accepted but the Worker is still listed. Refresh before retrying."
                        .into(),
                )),
                Err(e) => Err(e),
            }
        }
        "endpoint" => {
            if input["confirmed"] != true {
                return Err(invalid(
                    "Review public workers.dev and preview exposure first.",
                ));
            }
            let enabled = input
                .get("enabled")
                .and_then(Value::as_bool)
                .ok_or_else(|| invalid("Choose production endpoint state."))?;
            let previews = input
                .get("previews_enabled")
                .and_then(Value::as_bool)
                .ok_or_else(|| invalid("Choose preview endpoint state independently."))?;
            g.app
                .cf
                .post(
                    g.az(),
                    &format!("{path}/subdomain"),
                    &json!({"enabled":enabled,"previews_enabled":previews}),
                )
                .await
                .map_err(|e| g.map(e))?;
            get(g, &format!("{path}/subdomain")).await
        }
        "secret_put" | "secret_delete" => {
            if input["confirmed"] != true {
                return Err(invalid(
                    "Secret changes can deploy immediately. Confirm Save and deploy.",
                ));
            }
            let snap = snapshot(g, &worker).await?;
            editable(&snap)?;
            if field(input, "base") != digest(&snap) {
                return Err(AppError::Conflict(
                    "Worker changed. Reload before changing secrets.".into(),
                ));
            }
            let key = identifier(field(input, "name"))?;
            if action == "secret_put" {
                let value = field(input, "value");
                if value.is_empty() || value.len() > 16 * 1024 {
                    return Err(invalid("Secret must contain 1–16384 bytes."));
                }
                if snap["settings"]["bindings"].as_array().is_some_and(|a| {
                    a.iter()
                        .any(|b| field(b, "name") == key && field(b, "type") != "secret_text")
                }) {
                    return Err(invalid("This name is already used by another binding."));
                }
                g.app
                    .cf
                    .put(
                        g.az(),
                        &format!("{path}/secrets"),
                        &json!({"name":key,"text":value,"type":"secret_text"}),
                    )
                    .await
                    .map_err(|e| g.map(e))?;
            } else {
                g.app
                    .cf
                    .delete(g.az(), &format!("{path}/secrets/{key}"))
                    .await
                    .map_err(|e| g.map(e))?;
            }
            Ok(
                json!({"secrets":get(g,&format!("{path}/secrets")).await?,"snapshot":snapshot(g,&worker).await?}),
            )
        }
        "cron" => update_cron(g, &worker, input).await,
        "domain_add" | "domain_delete" | "route_add" | "route_delete" => {
            domain_mutation(g, &worker, action, input).await
        }
        _ => Err(invalid("Unknown Studio operation.")),
    }
}

async fn plan(g: &Guard, draft: &Draft) -> Result<Value, AppError> {
    if draft.base.is_none() {
        name(&draft.name)?;
    } else {
        worker_name(&draft.name)?;
    }
    module_path(&draft.entrypoint)?;
    let date = time::Date::parse(
        &draft.compatibility_date,
        &time::format_description::parse("[year]-[month]-[day]")
            .map_err(|_| invalid("Date format unavailable."))?,
    )
    .map_err(|_| invalid("Use a valid YYYY-MM-DD compatibility date."))?;
    if date > time::OffsetDateTime::now_utc().date() {
        return Err(invalid("Compatibility date cannot be in the future."));
    }
    if draft.compatibility_flags.len() > 64
        || draft
            .compatibility_flags
            .iter()
            .any(|f| f.len() > 100 || !f.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'))
    {
        return Err(invalid("Invalid compatibility flags."));
    }
    validate_files(&draft.files, &draft.entrypoint, &draft.compatibility_flags)?;
    if draft.bindings.len() > 128 || draft.secrets.len() > 128 {
        return Err(invalid("Too many binding/secret changes."));
    }
    let mut changes = HashSet::new();
    for change in &draft.bindings {
        if !changes.insert(field(change, "name")) {
            return Err(invalid("Duplicate binding change."));
        }
    }
    let mut bindings = Vec::new();
    let mut settings = json!({});
    if let Some(base_digest) = draft.base.as_ref() {
        let snap = snapshot(g, &draft.name).await?;
        editable(&snap)?;
        if &digest(&snap) != base_digest {
            return Err(AppError::Conflict(
                "Cloudflare state changed since this draft opened. Reload/compare before saving."
                    .into(),
            ));
        }
        settings = snap["settings"].clone();
        if let Some(exports) = snap["version_detail"]["resources"]["script_runtime"].get("exports")
        {
            settings["exports"] = exports.clone();
        }
        if settings["compatibility_date"] != draft.compatibility_date
            || settings["compatibility_flags"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                != draft
                    .compatibility_flags
                    .iter()
                    .map(|f| json!(f))
                    .collect::<Vec<_>>()
        {
            return Err(invalid("Existing compatibility date and flags are preserved. Change them in Dashboard with a production review."));
        }
        bindings = settings["bindings"].as_array().cloned().unwrap_or_default();
    } else if rows(g)
        .await?
        .iter()
        .any(|row| field(row, "id") == draft.name)
    {
        return Err(AppError::Conflict(
            "A Worker with this name already exists. Choose another name or open it explicitly."
                .into(),
        ));
    }
    let mut names: HashSet<String> = bindings
        .iter()
        .filter_map(|b| b.get("name").and_then(Value::as_str).map(str::to_owned))
        .collect();
    for change in &draft.bindings {
        let key = identifier(field(change, "name"))?;
        match field(change, "op") {
            "remove" => {
                if !names.remove(&key) {
                    return Err(invalid("Cannot remove a binding that does not exist."));
                }
                bindings.retain(|b| field(b, "name") != key);
            }
            "upsert" => {
                if bindings
                    .iter()
                    .any(|b| field(b, "name") == key && field(b, "type") == "secret_text")
                {
                    return Err(invalid(
                        "Use the separate secret action for secret bindings.",
                    ));
                }
                let mut binding = change["binding"].clone();
                if !binding.is_object() {
                    return Err(invalid("Binding definition must be an object."));
                }
                binding["name"] = json!(key);
                validate_binding(g, &binding).await?;
                bindings.retain(|b| field(b, "name") != key);
                bindings.push(binding);
                names.insert(key);
            }
            _ => return Err(invalid("Binding changes must explicitly upsert or remove.")),
        }
    }
    for secret in &draft.secrets {
        identifier(&secret.name)?;
        if secret.value.is_empty()
            || secret.value.len() > 16384
            || !names.insert(secret.name.clone())
        {
            return Err(invalid(
                "Secret is empty, too large, or duplicates a binding name.",
            ));
        }
    }
    for required in match draft.template.as_str() {
        "d1" => vec!["DB", "API_KEY"],
        "r2" => vec!["BUCKET", "API_KEY"],
        "kv" | "shortener" => vec!["CACHE", "API_KEY"],
        "webhook" => vec!["WEBHOOK_SECRET"],
        "email" => vec!["EMAIL", "API_KEY", "EMAIL_FROM", "EMAIL_TO"],
        "gateway" => vec!["SERVICE", "API_KEY"],
        "auth" | "rest" => vec!["API_KEY"],
        _ => vec![],
    } {
        if !names.contains(required) {
            return Err(invalid(format!(
                "Template needs {required}. Choose a resource or supply the write-only secret."
            )));
        }
    }
    if draft.template == "email" {
        validate_email_sender(g, &bindings).await?;
    }
    if draft.template == "d1" && !draft.schema_ready {
        return Err(invalid(
            "Confirm the D1 example schema exists before deploying the CRUD template.",
        ));
    }
    if draft.base.is_none() && !draft.public {
        const CRON:&str="export default { async scheduled(controller, env, ctx) { console.log({ event: 'scheduled', cron: controller.cron, time: controller.scheduledTime }); } };";
        if draft.files.len() != 1 || draft.files[0].text.as_deref() != Some(CRON) {
            return Err(invalid("Stable script creation and endpoint exposure are separate API operations. Studio cannot guarantee a private arbitrary Worker during first upload. Create it privately in Dashboard, then open it here, or review and explicitly enable public exposure with runtime authentication."));
        }
    }
    if draft.base.is_none() && draft.public {
        let sub = get(g, &format!("/accounts/{}/workers/subdomain", g.account)).await?;
        if field(&sub, "subdomain").is_empty() {
            return Err(invalid("Set up your account workers.dev subdomain, then retry. A custom domain is not required."));
        }
    }
    if draft.crons.len() > 64 {
        return Err(invalid(
            "Too many cron schedules. Provider plan limits apply.",
        ));
    }
    let mut crons = HashSet::new();
    for cron in draft.crons.iter().chain(draft.cron.iter()) {
        if !crons.insert(validate_cron(cron)?) {
            return Err(invalid("Duplicate cron schedule."));
        }
    }
    Ok(
        json!({"valid":true,"bindings":bindings,"settings":settings,"public":draft.public,"warnings":["Uploads run on Cloudflare. Provider plan/bundle limits and permissions are validated by Cloudflare.","Local locking cannot prevent a simultaneous Dashboard or Git mutation.","Binding removal detaches a resource; it does not delete its data."],"effects":if draft.base.is_some(){"Upload an inactive version; production changes only after Promote."}else{"Create and immediately deploy this Worker. Configure workers.dev and cron afterward; incomplete setup is reported separately."}}),
    )
}

async fn validate_binding(g: &Guard, binding: &Value) -> Result<(), AppError> {
    identifier(field(binding, "name"))?;
    let kind = field(binding, "type");
    let resources=match kind {"d1"=>Some(("d1","id")),"kv_namespace"=>Some(("kv","namespace_id")),"r2_bucket"=>Some(("r2","bucket_name")),"service"=>Some(("service","service")),"plain_text"=>None,"send_email"=>None,_=>return Err(invalid("This binding type is read-only. Existing bindings are preserved by strict inheritance."))};
    if let Some((resource, key)) = resources {
        let value = field(binding, key);
        let rows = resource_list(g, resource).await?;
        if value.is_empty()
            || !items(&rows).iter().any(|row| match resource {
                "d1" => field(row, "uuid") == value,
                "kv" => field(row, "id") == value,
                "r2" => {
                    field(row, "name") == value
                        && field(row, "jurisdiction")
                            == if field(binding, "jurisdiction").is_empty() {
                                "default"
                            } else {
                                field(binding, "jurisdiction")
                            }
                }
                "service" => field(row, "id") == value,
                _ => false,
            })
        {
            return Err(invalid("Select an existing resource from this account; resource ownership could not be verified."));
        }
        let allowed = match kind {
            "d1" => vec!["type", "name", "id"],
            "kv_namespace" => vec!["type", "name", "namespace_id"],
            "r2_bucket" => vec!["type", "name", "bucket_name", "jurisdiction"],
            _ => vec!["type", "name", "service", "environment"],
        };
        if binding
            .as_object()
            .is_none_or(|b| b.keys().any(|k| !allowed.contains(&k.as_str())))
        {
            return Err(invalid("Unsupported binding fields."));
        }
    } else if kind == "plain_text" {
        if binding.get("text").and_then(Value::as_str).is_none()
            || binding.as_object().is_none_or(|b| {
                b.keys()
                    .any(|k| !matches!(k.as_str(), "type" | "name" | "text"))
            })
        {
            return Err(invalid("Invalid plain text variable."));
        }
        if field(binding, "text").len() > 16384 {
            return Err(invalid("Variable exceeds 16 KiB."));
        }
    } else {
        // Email onboarding remains authoritative in the shared Mail module.
        let destinations = super::ops::mail::destinations(g).await?;
        if !destinations.iter().any(|v| {
            field(v, "email") == field(binding, "destination_address")
                && v.get("verified")
                    .is_some_and(|x| !x.is_null() && x != false)
        }) {
            return Err(invalid(
                "Choose a verified Mail destination in this account.",
            ));
        }
        if field(binding, "destination_address").is_empty()
            || !field(binding, "destination_address").contains('@')
        {
            return Err(invalid("Email bindings require a verified destination address. Complete Mail onboarding first."));
        }
        if binding.as_object().is_none_or(|b| {
            b.keys()
                .any(|k| !matches!(k.as_str(), "name" | "type" | "destination_address"))
        }) {
            return Err(invalid("Unsupported Email binding fields."));
        }
    }
    Ok(())
}

async fn upload(g: &Guard, draft: Draft) -> Result<Value, AppError> {
    let plan = plan(g, &draft).await?;
    if !draft.confirmed {
        return Err(invalid(
            "Review and confirm the deployment effects and exposure.",
        ));
    }
    let mut metadata = json!({"main_module":draft.entrypoint,"compatibility_date":draft.compatibility_date,"compatibility_flags":draft.compatibility_flags,"annotations":{"workers/message":"FlareArc Studio"}});
    let mut bindings = items(&plan["bindings"]);
    if draft.base.is_some() {
        let changed: HashSet<&str> = draft.bindings.iter().map(|b| field(b, "name")).collect();
        bindings = bindings
            .into_iter()
            .map(|b| {
                if changed.contains(field(&b, "name")) {
                    b
                } else {
                    json!({"type":"inherit","name":field(&b,"name")})
                }
            })
            .collect();
        for key in ["usage_model", "cache_options", "exports"] {
            if let Some(v) = plan["settings"].get(key) {
                if !v.is_null() {
                    metadata[key] = v.clone();
                }
            }
        }
    }
    for secret in &draft.secrets {
        bindings.push(json!({"type":"secret_text","name":secret.name,"text":secret.value}));
    }
    metadata["bindings"] = json!(bindings);
    let part = reqwest::multipart::Part::text(metadata.to_string())
        .mime_str("application/json")
        .map_err(|_| invalid("Invalid metadata MIME."))?;
    let mut form = reqwest::multipart::Form::new().part("metadata", part);
    for file in &draft.files {
        let part = reqwest::multipart::Part::bytes(bytes(file)?)
            .file_name(file.path.clone())
            .mime_str(&file.content_type)
            .map_err(|_| invalid("Invalid module MIME."))?;
        form = form.part(file.path.clone(), part);
    }
    // Reconcile immediately before mutation; version inheritance is never allowed against a stale base.
    if let Some(expected) = &draft.base {
        if digest(&snapshot(g, &draft.name).await?) != *expected {
            return Err(AppError::Conflict(
                "Worker changed during review. Reload the draft.".into(),
            ));
        }
    } else if rows(g).await?.iter().any(|v| field(v, "id") == draft.name) {
        return Err(AppError::Conflict(
            "Worker name was taken during review.".into(),
        ));
    }
    if g.authed.entry.is_dead() {
        return Err(AppError::Unauthenticated);
    }
    let path = base(g, &draft.name);
    let existing = draft.base.is_some();
    remember(
        g,
        &draft.name,
        json!({"phase":"upload_submitted","uncertain":true}),
    );
    let uploaded = g
        .app
        .cf
        .multipart(
            g.az(),
            if existing {
                reqwest::Method::POST
            } else {
                reqwest::Method::PUT
            },
            &if existing {
                format!("{path}/versions")
            } else {
                path.clone()
            },
            &if existing {
                vec![("bindings_inherit", "strict".into())]
            } else {
                vec![]
            },
            form,
        )
        .await
        .map_err(|e| g.map(e))?;
    if existing {
        remember(
            g,
            &draft.name,
            json!({"phase":"version_saved","version_id":uploaded.get("id")}),
        );
        return Ok(
            json!({"state":"version_saved","version_id":uploaded.get("id"),"uploaded":uploaded,"message":"Version uploaded; production has not been promoted. Select Deploy on this version."}),
        );
    }
    remember(
        g,
        &draft.name,
        json!({"phase":"worker_uploaded","worker_id":draft.name}),
    );
    // PUT deploys immediately; user has already confirmed exposure. Templates fail closed.
    let mut steps = Vec::new();
    match g
        .app
        .cf
        .post(
            g.az(),
            &format!("{path}/subdomain"),
            &json!({"enabled":draft.public,"previews_enabled":false}),
        )
        .await
    {
        Ok(_) => match get(g,&format!("{path}/subdomain")).await {
            Ok(state) if state["enabled"]==draft.public && state["previews_enabled"]==false => steps.push(json!({"step":"workers.dev","state":"saved","verification":state})),
            Ok(state)=>steps.push(json!({"step":"workers.dev","state":"failed","verification":state,"error":"Endpoint exposure differs from the requested state. Review Triggers & Domains; do not assume private/public readiness."})),
            Err(error)=>steps.push(json!({"step":"workers.dev","state":"failed","error":error.to_string()})),
        },
        Err(e) => steps.push(json!({"step":"workers.dev","state":"failed","error":e.to_string()})),
    }
    let schedules: Vec<Value> = draft
        .crons
        .iter()
        .chain(draft.cron.iter())
        .map(|cron| json!({"cron":cron}))
        .collect();
    if !schedules.is_empty() {
        match g
            .app
            .cf
            .put(g.az(), &format!("{path}/schedules"), &json!(schedules))
            .await
        {
            Ok(_) => match get(g,&format!("{path}/schedules")).await {
                Ok(state) if schedules.iter().all(|wanted|items(&state).iter().any(|actual|actual["cron"]==wanted["cron"])) => steps.push(json!({"step":"cron","state":"saved"})),
                Ok(_)=>steps.push(json!({"step":"cron","state":"failed","error":"Schedule update accepted but not verified. Refresh Triggers before retrying."})),
                Err(error)=>steps.push(json!({"step":"cron","state":"failed","error":error.to_string()})),
            },
            Err(e) => steps.push(json!({"step":"cron","state":"failed","error":e.to_string()})),
        }
    }
    let state = match snapshot(g, &draft.name).await {
        Ok(s) => json!({"snapshot":s}),
        Err(e) => error_value(e),
    };
    Ok(
        json!({"state":"created","worker":draft.name,"steps":steps,"verification":state,"message":"Worker uploaded and immediately deployed. Verify active deployment and endpoint state; retry incomplete endpoint/cron steps separately."}),
    )
}

async fn promote(g: &Guard, worker: &str, input: &Value) -> Result<Value, AppError> {
    if input["confirmed"] != true {
        return Err(invalid("Confirm production traffic change. Rollback does not restore database, storage, domains or cron."));
    }
    let snap = snapshot(g, worker).await?;
    if field(input, "base") != digest(&snap) {
        return Err(AppError::Conflict(
            "Deployment state changed. Reload before changing traffic.".into(),
        ));
    }
    let requested = input["versions"]
        .as_array()
        .ok_or_else(|| invalid("Choose one or two versions."))?;
    if requested.is_empty() || requested.len() > 2 {
        return Err(invalid("A deployment accepts one or two versions."));
    }
    let available = items(&snap["versions"]);
    let mut total = 0f64;
    let mut seen = HashSet::new();
    let mut versions = Vec::new();
    for version in requested {
        let id = uuid(field(version, "version_id"))?;
        let percentage = version["percentage"]
            .as_f64()
            .ok_or_else(|| invalid("Invalid traffic percentage."))?;
        if !percentage.is_finite()
            || percentage <= 0.0
            || percentage > 100.0
            || (percentage * 1000.0).fract().abs() > 0.000001
            || !seen.insert(id.clone())
            || !available.iter().any(|v| field(v, "id") == id)
        {
            return Err(invalid("Choose distinct available versions and positive percentages (at most three decimal places)."));
        }
        get(g, &format!("{}/versions/{id}", base(g, worker))).await?;
        total += percentage;
        versions.push(json!({"version_id":id,"percentage":percentage}));
    }
    if (total - 100.0).abs() > 0.000001 {
        return Err(invalid("Traffic percentages must total 100."));
    }
    remember(
        g,
        worker,
        json!({"phase":"promotion_submitted","versions":versions,"uncertain":true}),
    );
    let deployment = g
        .app
        .cf
        .post(
            g.az(),
            &format!("{}/deployments", base(g, worker)),
            &json!({"strategy":"percentage","versions":versions}),
        )
        .await
        .map_err(|e| g.map(e))?;
    remember(
        g,
        worker,
        json!({"phase":"deployment_accepted","deployment_id":deployment.get("id"),"versions":versions}),
    );
    let verified = optional(g, &format!("{}/deployments", base(g, worker))).await;
    Ok(json!({"deployment":deployment,"verification":verified}))
}

async fn resource_list(g: &Guard, kind: &str) -> Result<Value, AppError> {
    let path = match kind {
        "d1" => format!("/accounts/{}/d1/database", g.account),
        "kv" => format!("/accounts/{}/storage/kv/namespaces", g.account),
        "r2" => format!("/accounts/{}/r2/buckets", g.account),
        "service" => return rows(g).await.map(|v| json!(v)),
        "email" => return super::ops::mail::destinations(g).await.map(|v| json!(v)),
        _ => return Err(invalid("Unknown resource type.")),
    };
    if kind == "r2" {
        return super::drive::list_buckets(g).await.map(|rows| {
            json!(rows
                .into_iter()
                .map(|v| json!({"name":v.bucket.name,"jurisdiction":v.bucket.jurisdiction.code()}))
                .collect::<Vec<_>>())
        });
    }
    g.app
        .cf
        .get_all(g.az(), &path, &[])
        .await
        .map(|v| json!(v))
        .map_err(|e| g.map(e))
}
async fn resource_create(g: &Guard, input: &Value) -> Result<Value, AppError> {
    if input["confirmed"] != true {
        return Err(invalid("Confirm creation and provider costs. Resources are retained if a later deployment fails."));
    }
    let resource_name = name(field(input, "name"))?;
    match field(input, "kind") {
        "d1" => super::d1::create_database(
            g,
            crate::d1::CreateDatabase {
                name: resource_name,
                primary_location_hint: None,
                jurisdiction: None,
            },
        )
        .await
        .map(|v| json!(v)),
        "kv" => g
            .app
            .cf
            .post(
                g.az(),
                &format!("/accounts/{}/storage/kv/namespaces", g.account),
                &json!({"title":resource_name}),
            )
            .await
            .map_err(|e| g.map(e)),
        "r2" => super::drive::create_bucket(
            g,
            crate::drive::BucketRef {
                name: resource_name,
                jurisdiction: crate::drive::Jurisdiction::Default,
            },
            false,
        )
        .await
        .map(|v| json!({"name":v.bucket.name,"jurisdiction":v.bucket.jurisdiction.code()})),
        _ => Err(invalid(
            "Create this resource in its own module, then refresh the picker.",
        )),
    }
}

async fn source(g: &Guard, worker: &str) -> Result<Value, AppError> {
    let (snap, provenance_blocker) = match snapshot(g, worker).await {
        Ok(snapshot) => (snapshot, None),
        Err(error) => {
            let row = target(g, worker).await?;
            let settings = optional(g, &format!("{}/settings", base(g, worker))).await;
            (
                json!({"worker":row,"settings":settings.get("data").cloned().unwrap_or(json!({})),"versions":{"items":[]},"deployments":[]}),
                Some(format!(
                    "Version provenance unavailable: {error}. Downloaded source is read-only."
                )),
            )
        }
    };
    let (mime_type, data, entrypoint) = g
        .app
        .cf
        .raw(
            g.az(),
            reqwest::Method::GET,
            &format!("{}/content/v2", base(g, worker)),
            None,
            MAX_TOTAL,
        )
        .await
        .map_err(|e| g.map(e))?;
    let mut files = Vec::new();
    let modules = mime_type.starts_with("multipart/");
    if modules {
        let boundary = multer::parse_boundary(&mime_type)
            .map_err(|_| invalid("Cloudflare returned invalid multipart content."))?;
        let stream = futures_util::stream::once(async move { Ok::<_, std::io::Error>(data) });
        let mut multipart = multer::Multipart::new(stream, boundary);
        while let Some(part) = multipart
            .next_field()
            .await
            .map_err(|_| invalid("Unable to parse deployed multipart source."))?
        {
            if files.len() >= MAX_FILES {
                return Err(invalid("Deployed source exceeds file-count limit."));
            }
            let path = part
                .file_name()
                .or_else(|| part.name())
                .unwrap_or("")
                .to_string();
            module_path(&path)?;
            let content_type = part
                .content_type()
                .map(ToString::to_string)
                .unwrap_or_else(|| mime(&path).unwrap_or("application/octet-stream").into());
            let content_type = if matches!(
                content_type.as_str(),
                "text/javascript+module" | "application/javascript" | "text/javascript"
            ) && (path.ends_with(".js") || path.ends_with(".mjs"))
            {
                "application/javascript+module".to_string()
            } else {
                content_type
            };
            let data = part
                .bytes()
                .await
                .map_err(|_| invalid("Source part interrupted."))?;
            if data.len() > MAX_FILE {
                return Err(invalid("Deployed module exceeds size limit."));
            }
            let text = if content_type == "application/wasm"
                || content_type == "application/octet-stream"
            {
                None
            } else {
                String::from_utf8(data.to_vec()).ok()
            };
            files.push(ModuleFile {
                path,
                content_type,
                text: text.clone(),
                base64: if text.is_none() {
                    Some(STANDARD.encode(data))
                } else {
                    None
                },
            });
        }
    } else {
        let path = entrypoint
            .clone()
            .unwrap_or_else(|| "deployed-bundle.js".into());
        if data.len() > MAX_FILE {
            return Err(invalid(
                "Deployed bundle exceeds the 8 MiB editor file limit. Use Dashboard download.",
            ));
        }
        let text = String::from_utf8(data)
            .map_err(|_| invalid("Legacy/non-UTF8 script is read-only in Dashboard."))?;
        files.push(ModuleFile {
            path,
            content_type: "application/javascript+module".into(),
            text: Some(text),
            base64: None,
        });
    }
    let reason=provenance_blocker.clone().or_else(||editable(&snap).err().map(|e|e.to_string())).or_else(||if entrypoint.is_none() || !modules {Some("Entrypoint/provenance was not returned. Downloaded bundle is read-only; no conversion of legacy service-worker syntax.".into())}else{None});
    let changed = if provenance_blocker.is_none() {
        digest(&snap) != digest(&snapshot(g, worker).await?)
    } else {
        snap["worker"] != target(g, worker).await?
    };
    if changed {
        return Err(AppError::Conflict(
            "Worker changed while downloading source. Reload.".into(),
        ));
    }
    Ok(
        json!({"files":files,"entrypoint":entrypoint,"base":digest(&snap),"provenance":"Provider modules/bundle, not the original Git/TypeScript project","settings":snap["settings"],"read_only":reason}),
    )
}

fn import_source(input: &Value) -> Result<Value, AppError> {
    let mut files: Vec<ModuleFile> = Vec::new();
    let mut config = Value::Null;
    let mut ignored = Vec::new();
    if let Some(encoded) = input.get("zip").and_then(Value::as_str) {
        if encoded.len() > MAX_ZIP * 4 / 3 + 8 {
            return Err(invalid("ZIP exceeds 16 MiB compressed limit."));
        }
        let data = STANDARD
            .decode(encoded)
            .map_err(|_| invalid("Invalid ZIP encoding."))?;
        if data.len() > MAX_ZIP {
            return Err(invalid("ZIP exceeds 16 MiB compressed limit."));
        }
        let mut archive =
            zip::ZipArchive::new(Cursor::new(data)).map_err(|_| invalid("Invalid ZIP archive."))?;
        if archive.len() > MAX_FILES {
            return Err(invalid("ZIP exceeds 256 entries."));
        }
        let mut total = 0u64;
        let mut seen = HashSet::new();
        for index in 0..archive.len() {
            let mut entry = archive
                .by_index(index)
                .map_err(|_| invalid("Invalid ZIP entry."))?;
            let path = entry.name().to_string();
            if entry.is_dir() {
                module_path(path.trim_end_matches('/'))?;
                continue;
            }
            if path == "README.md" || path == ".dev.vars.example" {
                ignored.push(path);
                continue;
            }
            module_path(&path)?;
            if !seen.insert(path.clone())
                || entry.unix_mode().is_some_and(|m| m & 0o170000 == 0o120000)
            {
                return Err(invalid("ZIP has duplicate files or a symlink."));
            }
            total = total.saturating_add(entry.size());
            if entry.size() > MAX_FILE as u64
                || total > MAX_TOTAL as u64
                || entry.size() > entry.compressed_size().max(1) * 200
            {
                return Err(invalid(
                    "ZIP exceeds file/expanded-size/compression-ratio guardrails.",
                ));
            }
            let mut data = Vec::new();
            entry
                .by_ref()
                .take(MAX_FILE as u64 + 1)
                .read_to_end(&mut data)
                .map_err(|_| invalid("ZIP entry could not be read."))?;
            if data.len() > MAX_FILE {
                return Err(invalid("ZIP entry exceeds size limit."));
            }
            if path == "wrangler.toml" {
                if !config.is_null() {
                    return Err(invalid("Multiple Wrangler configs are ambiguous."));
                }
                config = serde_json::to_value(
                    toml::from_str::<toml::Value>(
                        &String::from_utf8(data).map_err(|_| invalid("Config must be UTF-8."))?,
                    )
                    .map_err(|_| invalid("Invalid wrangler.toml."))?,
                )
                .map_err(|_| invalid("Unsupported TOML config."))?;
                continue;
            }
            if path == "wrangler.json" || path == "wrangler.jsonc" {
                if !config.is_null() {
                    return Err(invalid("Multiple Wrangler configs are ambiguous."));
                }
                config = json5::from_str(
                    &String::from_utf8(data).map_err(|_| invalid("Config must be UTF-8."))?,
                )
                .map_err(|_| invalid("Invalid Wrangler JSON/JSONC."))?;
                continue;
            }
            let content_type = mime(&path)?.to_string();
            let text = if content_type == "application/wasm"
                || content_type == "application/octet-stream"
            {
                None
            } else {
                String::from_utf8(data.clone()).ok()
            };
            files.push(ModuleFile {
                path,
                content_type,
                text: text.clone(),
                base64: if text.is_none() {
                    Some(STANDARD.encode(data))
                } else {
                    None
                },
            });
        }
    } else {
        files = serde_json::from_value(input["files"].clone())
            .map_err(|_| invalid("Invalid source files."))?;
        config = if let Some(raw) = input.get("toml").and_then(Value::as_str) {
            serde_json::to_value(
                toml::from_str::<toml::Value>(raw)
                    .map_err(|_| invalid("Invalid wrangler.toml."))?,
            )
            .map_err(|_| invalid("Unsupported TOML config."))?
        } else {
            input.get("config").cloned().unwrap_or(Value::Null)
        };
    }
    let unsupported = validate_config(&config)?;
    let entry = field(&config, "main");
    let main = if !entry.is_empty() {
        entry.to_string()
    } else if files.iter().any(|f| f.path == "index.js") {
        "index.js".into()
    } else {
        files
            .iter()
            .find(|f| f.path.ends_with(".js") || f.path.ends_with(".mjs"))
            .map(|f| f.path.clone())
            .ok_or_else(|| {
                invalid("A Worker artifact needs a JavaScript entrypoint, not just WASM.")
            })?
    };
    let flags: Vec<String> = config["compatibility_flags"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    validate_files(&files, &main, &flags)?;
    Ok(
        json!({"files":files,"entrypoint":main,"config":config,"unsupported":unsupported,"ignored":ignored}),
    )
}
fn validate_config(config: &Value) -> Result<Vec<String>, AppError> {
    if config.is_null() {
        return Ok(vec![]);
    }
    let object = config
        .as_object()
        .ok_or_else(|| invalid("Wrangler configuration must be an object."))?;
    let supported = [
        "$schema",
        "name",
        "main",
        "compatibility_date",
        "compatibility_flags",
        "vars",
        "d1_databases",
        "kv_namespaces",
        "r2_buckets",
        "services",
        "triggers",
        "send_email",
    ];
    let unsupported: Vec<String> = object
        .keys()
        .filter(|k| !supported.contains(&k.as_str()))
        .cloned()
        .collect();
    if !unsupported.is_empty() {
        return Err(invalid(format!(
            "Config contains fields requiring Git Deploy or Dashboard: {}. Nothing was imported.",
            unsupported.join(", ")
        )));
    }
    for (key, allowed) in [
        (
            "d1_databases",
            vec!["binding", "database_id", "database_name"],
        ),
        ("kv_namespaces", vec!["binding", "id"]),
        ("r2_buckets", vec!["binding", "bucket_name", "jurisdiction"]),
        ("services", vec!["binding", "service", "environment"]),
        ("send_email", vec!["name", "destination_address"]),
    ] {
        if let Some(value) = config.get(key) {
            let rows = value
                .as_array()
                .ok_or_else(|| invalid(format!("{key} must be an array.")))?;
            if rows.iter().any(|v| {
                v.as_object()
                    .is_none_or(|o| o.keys().any(|k| !allowed.contains(&k.as_str())))
            }) {
                return Err(invalid(format!("Unsupported nested field in {key}. Use Git Deploy; configuration was not imported.")));
            }
        }
    }
    if config
        .get("triggers")
        .is_some_and(|v| v.as_object().is_none_or(|o| o.keys().any(|k| k != "crons")))
    {
        return Err(invalid("Unsupported trigger configuration."));
    }
    Ok(unsupported)
}
async fn export_source(g: &Guard, worker: &str, input: &Value) -> Result<Value, AppError> {
    let draft = input.get("draft").cloned();
    let (files, mut config, secrets) = if let Some(draft) = draft {
        let files: Vec<ModuleFile> = serde_json::from_value(draft["files"].clone())
            .map_err(|_| invalid("Invalid draft files."))?;
        let flags: Vec<String> = draft["compatibility_flags"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        validate_files(&files, field(&draft, "entrypoint"), &flags)?;
        let mut cfg = json!({"name":field(&draft,"name"),"main":field(&draft,"entrypoint"),"compatibility_date":field(&draft,"compatibility_date"),"compatibility_flags":flags,"vars":{}});
        for change in items(&draft["bindings"]) {
            if field(&change, "op") == "upsert" {
                let binding = &change["binding"];
                validate_binding(g, binding).await?;
                config_binding(&mut cfg, binding);
            }
        }
        let crons: Vec<Value> = items(&draft["crons"])
            .into_iter()
            .chain(draft.get("cron").filter(|v| v.is_string()).cloned())
            .collect();
        if !crons.is_empty() {
            cfg["triggers"] = json!({"crons":crons});
        }
        let names: Vec<String> = items(&draft["secret_names"])
            .iter()
            .filter_map(Value::as_str)
            .map(identifier)
            .collect::<Result<_, _>>()?;
        (files, cfg, names)
    } else {
        worker_name(worker)?;
        let data = source(g, worker).await?;
        let files: Vec<ModuleFile> = serde_json::from_value(data["files"].clone())
            .map_err(|_| invalid("Invalid source response."))?;
        let settings = &data["settings"];
        let bindings = items(&settings["bindings"]);
        let secret_names = bindings
            .iter()
            .filter(|b| field(b, "type") == "secret_text")
            .map(|b| field(b, "name").to_string())
            .collect();
        let mut cfg = json!({"name":worker,"main":data["entrypoint"].as_str().or_else(||files.first().map(|f|f.path.as_str())),"compatibility_date":settings["compatibility_date"],"compatibility_flags":settings["compatibility_flags"],"vars":{}});
        for binding in bindings {
            let key = field(&binding, "name");
            match field(&binding, "type") {
                "plain_text" => {
                    cfg["vars"][key] = binding["text"].clone();
                }
                "d1" => {
                    push_config(
                        &mut cfg,
                        "d1_databases",
                        json!({"binding":key,"database_id":binding["id"]}),
                    );
                }
                "kv_namespace" => {
                    push_config(
                        &mut cfg,
                        "kv_namespaces",
                        json!({"binding":key,"id":binding["namespace_id"]}),
                    );
                }
                "r2_bucket" => {
                    push_config(
                        &mut cfg,
                        "r2_buckets",
                        json!({"binding":key,"bucket_name":binding["bucket_name"]}),
                    );
                }
                "service" => {
                    push_config(
                        &mut cfg,
                        "services",
                        json!({"binding":key,"service":binding["service"],"environment":binding["environment"]}),
                    );
                }
                _ => {}
            }
        }
        (files, cfg, secret_names)
    };
    let cron = if !worker.is_empty() {
        optional(g, &format!("{}/schedules", base(g, &worker_name(worker)?))).await
    } else {
        Value::Null
    };
    if cron["state"] == "available" {
        config["triggers"] = json!({"crons":items(&cron["data"]).iter().filter_map(|v|v.get("cron")).collect::<Vec<_>>()});
    }
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let mut total = 0usize;
    for file in files {
        module_path(&file.path)?;
        let data = bytes(&file)?;
        total += data.len();
        if total > MAX_TOTAL {
            return Err(invalid("Export exceeds 32 MiB."));
        }
        zip.start_file(&file.path, options)
            .map_err(|_| invalid("Cannot create export."))?;
        zip.write_all(&data)
            .map_err(|_| invalid("Cannot write export."))?;
    }
    for (path,text) in [("wrangler.jsonc",serde_json::to_string_pretty(&config).map_err(|_|invalid("Cannot encode export config."))?),(".dev.vars.example",secrets.iter().map(|s|format!("{s}=REPLACE_ME\n")).collect()),("README.md","Exported Cloudflare deployed modules or an in-memory draft, not the original project. Secret values are excluded. Review bindings, plan, unsupported settings, domains/routes and cron before using Wrangler. Unknown/complex configuration is not reproduced; consult Cloudflare Dashboard.\n".into())]{zip.start_file(path,options).map_err(|_|invalid("Cannot create export config."))?;zip.write_all(text.as_bytes()).map_err(|_|invalid("Cannot write export config."))?;}
    let data = zip
        .finish()
        .map_err(|_| invalid("Cannot finish export."))?
        .into_inner();
    Ok(
        json!({"filename":format!("{}-source.zip",if worker.is_empty(){"worker-draft"}else{worker}),"base64":STANDARD.encode(data)}),
    )
}
fn push_config(config: &mut Value, key: &str, value: Value) {
    if config.get(key).is_none() {
        config[key] = json!([]);
    }
    if let Some(a) = config[key].as_array_mut() {
        a.push(value);
    }
}

async fn triggers(g: &Guard, worker: &str) -> Result<Value, AppError> {
    let path = base(g, worker);
    let mut schedules = optional(g, &format!("{path}/schedules")).await;
    if schedules["state"] == "available" {
        schedules["digest"] = json!(digest(&json!(items(&schedules["data"]))));
    }
    Ok(
        json!({"schedules":schedules,"endpoint":optional(g,&format!("{path}/subdomain")).await,"domains":optional(g,&format!("/accounts/{}/workers/domains",g.account)).await,"zones":g.app.cf.get_all(g.az(),"/zones",&[("account.id",g.account.clone())]).await.map(|v|json!(v)).unwrap_or_else(error_value)}),
    )
}
async fn update_cron(g: &Guard, worker: &str, input: &Value) -> Result<Value, AppError> {
    if input["confirmed"] != true {
        return Err(invalid(
            "Confirm cron change in UTC; propagation may take several minutes.",
        ));
    }
    let path = format!("{}/schedules", base(g, worker));
    let old = items(&get(g, &path).await?);
    if field(input, "base") != digest(&json!(old)) {
        return Err(AppError::Conflict(
            "Cron schedules changed. Refresh before saving.".into(),
        ));
    }
    let remove = field(input, "remove");
    let add = field(input, "add");
    let mut schedules = Vec::new();
    for row in &old {
        let cron = field(row, "cron");
        if cron != remove {
            schedules.push(json!({"cron":cron}));
        }
    }
    if !add.is_empty() {
        let cron = validate_cron(add)?;
        if schedules.iter().any(|v| field(v, "cron") == cron) {
            return Err(invalid("Duplicate cron schedule."));
        }
        schedules.push(json!({"cron":cron}));
    }
    g.app
        .cf
        .put(g.az(), &path, &json!(schedules))
        .await
        .map_err(|e| g.map(e))?;
    get(g, &path).await
}
async fn domain_mutation(
    g: &Guard,
    worker: &str,
    action: &str,
    input: &Value,
) -> Result<Value, AppError> {
    if input["confirmed"] != true {
        return Err(invalid(
            "Confirm this routing change after reviewing DNS and public exposure.",
        ));
    }
    let zone = g.zone(field(input, "zone_id")).await?;
    if zone.status != "active" {
        return Err(invalid("Choose an active zone in this account."));
    }
    let routes_path = format!("/zones/{}/workers/routes", zone.id);
    if action == "route_delete" {
        let id = crate::logic::validate::cf_id("Route", field(input, "id")).map_err(invalid)?;
        let routes = g
            .app
            .cf
            .get_all(g.az(), &routes_path, &[])
            .await
            .map_err(|e| g.map(e))?;
        if !routes
            .iter()
            .any(|v| field(v, "id") == id && field(v, "script") == worker)
        {
            return Err(invalid("Route is not owned by this Worker."));
        }
        return g
            .app
            .cf
            .delete(g.az(), &format!("{routes_path}/{id}"))
            .await
            .map_err(|e| g.map(e));
    }
    let domain =
        crate::logic::validate::hostname(field(input, "hostname"), false).map_err(invalid)?;
    if domain != zone.name && !domain.ends_with(&format!(".{}", zone.name)) {
        return Err(invalid("Hostname is outside the selected zone."));
    }
    if domain.contains(['/', ':', '*', '@', ' ']) || domain.len() > 253 {
        return Err(invalid("Enter a DNS hostname without a scheme or path."));
    }
    let domains = get(g, &format!("/accounts/{}/workers/domains", g.account)).await?;
    let routes = g
        .app
        .cf
        .get_all(g.az(), &format!("/zones/{}/workers/routes", zone.id), &[])
        .await
        .map_err(|e| g.map(e))?;
    if action == "domain_delete" {
        let id = field(input, "id");
        if !items(&domains).iter().any(|v| {
            field(v, "id") == id && field(v, "service") == worker && field(v, "hostname") == domain
        }) {
            return Err(invalid("Domain is not owned by this Worker."));
        }
        let id = crate::logic::validate::cf_id("Domain", id).map_err(invalid)?;
        return g
            .app
            .cf
            .delete(
                g.az(),
                &format!("/accounts/{}/workers/domains/{id}", g.account),
            )
            .await
            .map_err(|e| g.map(e));
    }
    if action == "route_delete" {
        let id = crate::logic::validate::cf_id("Route", field(input, "id")).map_err(invalid)?;
        if !routes
            .iter()
            .any(|v| field(v, "id") == id && field(v, "script") == worker)
        {
            return Err(invalid("Route is not owned by this Worker."));
        }
        return g
            .app
            .cf
            .delete(g.az(), &format!("/zones/{}/workers/routes/{id}", zone.id))
            .await
            .map_err(|e| g.map(e));
    }
    let dns = g
        .app
        .cf
        .get_all(
            g.az(),
            &format!("/zones/{}/dns_records", zone.id),
            &[("name", domain.clone())],
        )
        .await
        .map_err(|e| g.map(e))?;
    if items(&domains)
        .iter()
        .any(|v| field(v, "hostname") == domain)
        || routes
            .iter()
            .any(|v| route_covers(field(v, "pattern"), &domain))
    {
        return Err(AppError::Conflict("A domain/route already covers this hostname. Review it in Dashboard; Studio will not replace it.".into()));
    }
    if action == "domain_add" {
        // Conservatively block any existing DNS: this protects Tunnel/Pages/origin records.
        if !dns.is_empty() {
            return Err(AppError::Conflict("DNS records already exist for this hostname. Review the existing origin/Tunnel/Pages association in Dashboard; no records were changed.".into()));
        }
        g.app.cf.put(g.az(),&format!("/accounts/{}/workers/domains",g.account),&json!({"hostname":domain,"service":worker,"environment":"production","zone_id":zone.id})).await.map_err(|e|g.map(e))
    } else {
        if dns.iter().any(|v| {
            field(v, "content").ends_with(".cfargotunnel.com")
                || field(v, "content").ends_with(".pages.dev")
        }) {
            return Err(AppError::Conflict("This hostname points to Tunnel or Pages. Review routing in the existing module; no route was added.".into()));
        }
        if !dns.iter().any(|v| v["proxied"] == true) {
            return Err(invalid("A Worker route requires an existing proxied origin record. Configure and review DNS first; Studio will not create a placeholder origin."));
        }
        let pattern = field(input, "pattern");
        if !pattern.starts_with(&format!("{domain}/"))
            && !pattern.starts_with(&format!("https://{domain}/"))
        {
            return Err(invalid(
                "Route pattern must start with the selected hostname and a path.",
            ));
        }
        g.app
            .cf
            .post(
                g.az(),
                &format!("/zones/{}/workers/routes", zone.id),
                &json!({"pattern":pattern,"script":worker}),
            )
            .await
            .map_err(|e| g.map(e))
    }
}
async fn analytics(g: &Guard, worker: &str, window: &str) -> Result<Value, AppError> {
    let cache_key = format!("{}:{worker}:{window}", g.account);
    {
        let mut cache = g
            .authed
            .entry
            .workers
            .metrics
            .lock()
            .map_err(|_| AppError::Internal("Metrics cache unavailable.".into()))?;
        cache.retain(|_, (at, _)| at.elapsed() < Duration::from_secs(30));
        if let Some((_, value)) = cache.get(&cache_key) {
            return Ok(value.clone());
        }
    }
    let hours = match window {
        "1h" => 1,
        "24h" => 24,
        "7d" => 168,
        _ => return Err(invalid("Choose 1h, 24h or 7d.")),
    };
    let end = time::OffsetDateTime::now_utc();
    let start = end - time::Duration::hours(hours);
    let format = &time::format_description::well_known::Rfc3339;
    let query="query Studio($accountTag: string, $datetimeStart: string, $datetimeEnd: string, $scriptName: string) { viewer { accounts(filter: {accountTag: $accountTag}) { workersInvocationsAdaptive(limit: 100, filter: {scriptName: $scriptName, datetime_geq: $datetimeStart, datetime_leq: $datetimeEnd}) { sum { requests errors subrequests } quantiles { cpuTimeP50 cpuTimeP99 } dimensions { datetime scriptName status } } } } }";
    let (_,bytes,_)=g.app.cf.raw(g.az(),reqwest::Method::POST,"/graphql",Some(&json!({"query":query,"variables":{"accountTag":g.account,"scriptName":worker,"datetimeStart":start.format(format).map_err(|_|invalid("Time unavailable."))?,"datetimeEnd":end.format(format).map_err(|_|invalid("Time unavailable."))?}})),2*1024*1024).await.map_err(|e|g.map(e))?;
    let result: Value =
        serde_json::from_slice(&bytes).map_err(|_| invalid("Unreadable GraphQL response."))?;
    let value = json!({"data":result.get("data"),"errors":result.get("errors"),"window":window,"note":"Adaptive sampled data; ingestion lag and plan retention apply. Percentiles belong to individual returned groups and must not be summed. No rows means no data, not healthy. These are not personal quota counters."});
    if let Ok(mut cache) = g.authed.entry.workers.metrics.lock() {
        if cache.len() < 64 {
            cache.insert(cache_key, (Instant::now(), value.clone()));
        }
    }
    Ok(value)
}

/// Same-origin authenticated relay. The capability URL never crosses the client boundary.
pub async fn tail_upgrade(
    State(state): State<RouterState>,
    session: Session,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    if headers.get("origin").and_then(|v| v.to_str().ok())
        != Some(state.app.cfg.app_origin.as_str())
    {
        return (StatusCode::FORBIDDEN, "Origin refused").into_response();
    }
    if auth::authorize(&state.app, &session).await.is_err() {
        return (StatusCode::UNAUTHORIZED, "Reconnect Cloudflare").into_response();
    }
    ws.max_message_size(16 * 1024)
        .max_frame_size(16 * 1024)
        .on_upgrade(move |socket| tail_session(state.app, session, socket))
        .into_response()
}
async fn tail_session(app: super::AppState, session: Session, mut socket: WebSocket) {
    let result = async {
        let message = tokio::time::timeout(Duration::from_secs(10), socket.recv())
            .await
            .map_err(|_| invalid("Tail authorization timed out."))?
            .ok_or_else(|| invalid("Tail closed."))?
            .map_err(|_| invalid("Tail closed."))?;
        let request: StudioRequest = match message {
            Message::Text(text) => serde_json::from_str(text.as_str())
                .map_err(|_| invalid("Invalid tail authorization."))?,
            _ => return Err(invalid("Invalid tail authorization.")),
        };
        let authed = auth::authorize(&app, &session).await?;
        if !ct_eq(&authed.entry.csrf, &request.ctx.csrf) {
            return Err(AppError::Forbidden("Reload the page.".into()));
        }
        let g = Guard::from_mcp(app.clone(), authed, request.ctx.account)?;
        let worker = worker_name(&request.name)?;
        target(&g, &worker).await?;
        let _lease = lease(&g, &worker, true)?;
        let path = format!("{}/tails", base(&g, &worker));
        let record = g
            .app
            .cf
            .post(g.az(), &path, &json!({}))
            .await
            .map_err(|e| g.map(e))?;
        let id = crate::logic::validate::cf_id("Tail", field(&record, "id")).map_err(invalid)?;
        let relay = relay_tail(&g, &session, &record, &mut socket).await;
        // Delete only this session's newly-created tail, including handshake failures.
        let cleanup_auth = auth::authorize(&app, &session).await.ok();
        let az = cleanup_auth
            .as_ref()
            .map(|a| &a.az)
            .unwrap_or_else(|| g.az());
        let _ = g.app.cf.delete(az, &format!("{path}/{id}")).await;
        relay
    }
    .await;
    if let Err(error) = result {
        let _=tokio::time::timeout(Duration::from_secs(2),socket.send(Message::Text(json!({"type":"error","error":error.to_string(),"recovery":"Open Cloudflare Dashboard → Real-time logs, or reconnect and start again."}).to_string().into()))).await;
    }
    let _ = socket.close().await;
}
async fn relay_tail(
    g: &Guard,
    session: &Session,
    record: &Value,
    socket: &mut WebSocket,
) -> Result<(), AppError> {
    use tokio_tungstenite::tungstenite::{
        client::IntoClientRequest, protocol::WebSocketConfig, Message as UpMessage,
    };
    let url = url::Url::parse(field(record, "url"))
        .map_err(|_| invalid("Tail API returned an invalid URL."))?;
    if url.scheme() != "wss"
        || url.host_str() != Some("tail.developers.workers.dev")
        || url.port().is_some_and(|p| p != 443)
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err(invalid("Unsupported Cloudflare tail host. Use Dashboard Real-time logs; no connection was opened."));
    }
    let expiry = time::OffsetDateTime::parse(
        field(record, "expires_at"),
        &time::format_description::well_known::Rfc3339,
    )
    .map_err(|_| invalid("Tail expiry unavailable."))?;
    let mut request = url
        .as_str()
        .into_client_request()
        .map_err(|_| invalid("Invalid tail handshake."))?;
    request.headers_mut().insert(
        "Sec-WebSocket-Protocol",
        http::HeaderValue::from_static("trace-v1"),
    );
    // No Authorization header: this is a provider-issued capability URL.
    let config = WebSocketConfig::default()
        .max_message_size(Some(256 * 1024))
        .max_frame_size(Some(256 * 1024));
    let (mut upstream, response) = tokio::time::timeout(
        Duration::from_secs(12),
        tokio_tungstenite::connect_async_with_config(request, Some(config), true),
    )
    .await
    .map_err(|_| invalid("Tail connection timed out."))?
    .map_err(|_| invalid("Cloudflare tail handshake failed. Use Dashboard Real-time logs."))?;
    if response
        .headers()
        .get("Sec-WebSocket-Protocol")
        .and_then(|v| v.to_str().ok())
        != Some("trace-v1")
    {
        return Err(invalid("Cloudflare tail protocol was not accepted."));
    }
    upstream
        .send(UpMessage::Text(json!({"debug":false}).to_string().into()))
        .await
        .map_err(|_| invalid("Tail setup failed."))?;
    socket.send(Message::Text(json!({"type":"ready","expires_at":field(record,"expires_at"),"note":"Logs may be sampled. No events does not imply health. Sensitive values can escape automated redaction."}).to_string().into())).await.map_err(|_|invalid("Client disconnected."))?;
    let mut close = g.authed.entry.close.subscribe();
    let mut tick = tokio::time::interval(Duration::from_secs(20));
    loop {
        tokio::select! {
            _=close.changed()=>break,
            _=tick.tick()=>{
                if g.authed.entry.is_dead()||time::OffsetDateTime::now_utc()>=expiry||auth::authorize(&g.app,session).await.is_err(){break;}
                if tokio::time::timeout(Duration::from_secs(2),socket.send(Message::Ping(Vec::new().into()))).await.is_err(){break;}
            }
            message=socket.recv()=>match message{None|Some(Err(_))|Some(Ok(Message::Close(_)))=>break,Some(Ok(Message::Text(_)))=>break,_=>{}},
            event=upstream.next()=>{
                let Some(Ok(event))=event else{break};
                let raw=match event{UpMessage::Text(text)=>text.as_bytes().to_vec(),UpMessage::Binary(data)=>data.to_vec(),UpMessage::Close(_)=>break,_=>continue};
                let Ok(value)=serde_json::from_slice::<Value>(&raw)else{continue};
                let clean=sanitize_log(&value,0);
                match tokio::time::timeout(Duration::from_secs(2),socket.send(Message::Text(json!({"type":"event","event":clean}).to_string().into()))).await{
                    Ok(Ok(()))=>{},_=>return Err(invalid("Log stream stopped due to backpressure; some events were dropped. Reconnect when ready.")),
                }
            }
        }
    }
    let _ = upstream.close(None).await;
    Ok(())
}
fn sanitize_log(value: &Value, depth: usize) -> Value {
    if depth > 8 {
        return json!("[truncated]");
    }
    match value {
        Value::Object(object) => {
            let mut out = serde_json::Map::new();
            for (key, value) in object.iter().take(64) {
                let lower = key.to_ascii_lowercase();
                if [
                    "authorization",
                    "cookie",
                    "set-cookie",
                    "password",
                    "token",
                    "secret",
                    "api_key",
                    "apikey",
                    "body",
                    "headers",
                ]
                .iter()
                .any(|s| lower.contains(s))
                {
                    out.insert(key.clone(), json!("[redacted]"));
                    continue;
                }
                if lower == "url" {
                    let text = value
                        .as_str()
                        .and_then(|s| url::Url::parse(s).ok())
                        .map(|mut u| {
                            u.set_query(None);
                            u.set_fragment(None);
                            let _ = u.set_username("");
                            let _ = u.set_password(None);
                            u.to_string()
                        })
                        .unwrap_or_else(|| "[redacted URL]".into());
                    out.insert(key.clone(), json!(text));
                } else {
                    out.insert(key.clone(), sanitize_log(value, depth + 1));
                }
            }
            Value::Object(out)
        }
        Value::Array(array) => json!(array
            .iter()
            .take(64)
            .map(|v| sanitize_log(v, depth + 1))
            .collect::<Vec<_>>()),
        Value::String(text) => {
            let text: String = text
                .chars()
                .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
                .take(8192)
                .collect();
            let redacted=regex::Regex::new(r#"(?i)(bearer\s+[^\s,;"']+|(?:token|secret|password|api[_-]?key|authorization|cookie)\s*[=:]\s*[^\s,;]+|[A-Za-z0-9_\-]{40,})"#).map(|r|r.replace_all(&text,"[redacted]").into_owned()).unwrap_or_else(|_|"[redacted]".into());
            json!(redacted)
        }
        _ => value.clone(),
    }
}

async fn versions(g: &Guard, worker: &str) -> Result<Value, AppError> {
    // Explicit bounded pagination: the versions API returns result.items rather than a flat list.
    let mut out = Vec::new();
    for page in 1..=4 {
        let response = g
            .app
            .cf
            .send(
                g.az(),
                reqwest::Method::GET,
                &format!("{}/versions", base(g, worker)),
                &[("page", page.to_string()), ("per_page", "25".into())],
                None,
            )
            .await
            .map_err(|e| g.map(e))?;
        let rows = items(&response.result);
        let count = rows.len();
        out.extend(rows);
        if count < 25 || response.total_pages().is_some_and(|pages| page >= pages) {
            break;
        }
    }
    out.truncate(100);
    Ok(json!({"items":out}))
}
fn scrub_secret_values(value: Value) -> Value {
    match value {
        Value::Object(mut map) => {
            if map.get("type").and_then(Value::as_str) == Some("secret_text") {
                map.remove("text");
                map.remove("value");
            }
            for value in map.values_mut() {
                *value = scrub_secret_values(value.take());
            }
            Value::Object(map)
        }
        Value::Array(values) => Value::Array(values.into_iter().map(scrub_secret_values).collect()),
        other => other,
    }
}

fn config_binding(config: &mut Value, binding: &Value) {
    let key = field(binding, "name");
    match field(binding, "type") {
        "plain_text" => config["vars"][key] = binding["text"].clone(),
        "d1" => push_config(
            config,
            "d1_databases",
            json!({"binding":key,"database_id":binding.get("database_id").unwrap_or(&binding["id"])}),
        ),
        "kv_namespace" => push_config(
            config,
            "kv_namespaces",
            json!({"binding":key,"id":binding["namespace_id"]}),
        ),
        "r2_bucket" => push_config(
            config,
            "r2_buckets",
            json!({"binding":key,"bucket_name":binding["bucket_name"]}),
        ),
        "service" => push_config(
            config,
            "services",
            json!({"binding":key,"service":binding["service"]}),
        ),
        "send_email" => push_config(
            config,
            "send_email",
            json!({"name":key,"destination_address":binding["destination_address"]}),
        ),
        _ => {}
    }
}

fn route_covers(pattern: &str, hostname: &str) -> bool {
    let raw = pattern
        .strip_prefix("https://")
        .or_else(|| pattern.strip_prefix("http://"))
        .unwrap_or(pattern);
    let host = raw.split('/').next().unwrap_or("");
    host == hostname
        || host == "*"
        || host
            .strip_prefix("*.")
            .is_some_and(|suffix| hostname == suffix || hostname.ends_with(&format!(".{suffix}")))
}

async fn validate_email_sender(g: &Guard, bindings: &[Value]) -> Result<(), AppError> {
    let variable = |key: &str| {
        bindings
            .iter()
            .find(|b| field(b, "name") == key && field(b, "type") == "plain_text")
            .map(|b| field(b, "text"))
            .unwrap_or("")
    };
    let from = variable("EMAIL_FROM");
    let to = variable("EMAIL_TO");
    if from.len() > 254
        || to.len() > 254
        || from.chars().any(char::is_whitespace)
        || to.chars().any(char::is_whitespace)
    {
        return Err(invalid(
            "Choose valid verified sender and destination addresses.",
        ));
    }
    let domain = from
        .rsplit_once('@')
        .filter(|(local, _)| !local.is_empty())
        .map(|(_, domain)| domain)
        .ok_or_else(|| invalid("Choose a verified sender in Mail."))?;
    crate::logic::validate::hostname(domain, false).map_err(invalid)?;
    let destination = bindings
        .iter()
        .find(|b| field(b, "name") == "EMAIL")
        .map(|b| field(b, "destination_address"))
        .unwrap_or("");
    if destination != to {
        return Err(invalid(
            "EMAIL_TO must match the selected verified EMAIL destination.",
        ));
    }
    let zones = g
        .app
        .cf
        .get_all(g.az(), "/zones", &[("account.id", g.account.clone())])
        .await
        .map_err(|e| g.map(e))?;
    let zone = zones
        .iter()
        .filter(|z| {
            domain == field(z, "name") || domain.ends_with(&format!(".{}", field(z, "name")))
        })
        .max_by_key(|z| field(z, "name").len())
        .ok_or_else(|| invalid("The sender domain needs an account zone and Mail onboarding."))?;
    let status = super::ops::mail::overview(g, field(zone, "id")).await?;
    if !items(&status["sending"]["value"])
        .iter()
        .any(|d| field(d, "name") == domain && d["enabled"] == true)
    {
        return Err(invalid("Cloudflare has not confirmed the exact sender domain enabled. Complete Email Sending setup in Mail; no message was sent."));
    }
    Ok(())
}

#[derive(Default)]
pub struct StudioSession {
    pending: Mutex<std::collections::HashMap<String, (Instant, Value)>>,
    metrics: Mutex<std::collections::HashMap<String, (Instant, Value)>>,
}
impl StudioSession {
    pub fn clear(&self) {
        if let Ok(mut pending) = self.pending.lock() {
            pending.clear();
        }
        if let Ok(mut metrics) = self.metrics.lock() {
            metrics.clear();
        }
    }
}
fn remember(g: &Guard, worker: &str, mut value: Value) {
    value["worker"] = json!(worker);
    value["account"] = json!(g.account);
    if let Ok(mut pending) = g.authed.entry.workers.pending.lock() {
        pending.retain(|_, (at, _)| at.elapsed() < Duration::from_secs(1800));
        if pending.len() < 128 {
            pending.insert(format!("{}:{worker}", g.account), (Instant::now(), value));
        }
    }
}

/// Deploy's existing rollback action shares Studio's ownership/version checks and mutation lock.
pub(crate) async fn rollback_from_deploy(
    g: &Guard,
    worker: &str,
    version: &str,
) -> Result<Value, AppError> {
    let worker = worker_name(worker)?;
    let _lease = lease(g, &worker, false)?;
    let snap = snapshot(g, &worker).await?;
    let result=promote(g,&worker,&json!({"versions":[{"version_id":version,"percentage":100}],"base":digest(&snap),"confirmed":true})).await?;
    let id = field(&result["deployment"], "id");
    items(&result["verification"]["data"]).into_iter().find(|v|field(v,"id")==id).ok_or_else(||AppError::Upstream(format!("Rollback deployment {id} accepted; active read-back is unavailable. Refresh before retrying.")))
}
