//! DEVELOPMENT ONLY (feature `dev-fixture`, env FLAREARC_DEV_FIXTURE=1, loopback origin).
//! A tiny local stand-in for the Cloudflare API so the interface can be reviewed visually without
//! any real account. It is compiled out of normal builds and never reachable in production.

use super::auth::session_id;
use super::routes::RouterState;
use super::vault::Auth;
use crate::model::AccountInfo;
use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{any, get};
use axum::{Json, Router};
use secrecy::SecretString;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::time::Instant;
use tower_sessions::Session;

const ACCOUNT: &str = "0123456789abcdef0123456789abcdef";
const ZONE: &str = "fedcba9876543210fedcba9876543210";
const HOME_ZONE: &str = "11112222333344445555666677778888";
const T1: &str = "11111111-1111-4111-8111-111111111111";
const T2: &str = "22222222-2222-4222-8222-222222222222";
const T3: &str = "33333333-3333-4333-8333-333333333333";

pub fn mount(r: Router<RouterState>) -> Router<RouterState> {
    r.route("/dev/login", get(dev_login))
        .route("/__fixture/client/v4/{*rest}", any(api))
}

async fn dev_login(
    State(s): State<RouterState>,
    Query(query): Query<HashMap<String, String>>,
    session: Session,
) -> Response {
    let Ok(sid) = session_id(&session).await else {
        return Redirect::to("/login?e=internal").into_response();
    };
    let Ok(entry) = s.app.vault.get_or_create(&sid, Instant::now()) else {
        return Redirect::to("/login?e=busy").into_response();
    };
    *entry.auth.lock().await = Some(Auth {
        access: SecretString::from("fixture-token".to_string()),
        refresh: None,
        expires_at: None,
        accounts: vec![AccountInfo {
            id: ACCOUNT.into(),
            name: "Studio Nguyen".into(),
        }],
        scopes: vec![
            "account.read".into(),
            "dns.write".into(),
            "tunnel.write".into(),
            "access.write".into(),
        ],
        scopes_known: true,
        verified_zones: HashSet::new(),
    });
    entry
        .authed
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let next = query
        .get("next")
        .filter(|next| next.starts_with('/') && !next.starts_with("//"))
        .map(String::as_str)
        .unwrap_or("/");
    Redirect::to(next).into_response()
}

fn env(result: Value) -> Json<Value> {
    Json(
        json!({"success": true, "errors": [], "messages": [], "result": result, "result_info": {"page": 1, "per_page": 50, "total_pages": 1, "count": 0, "total_count": 0}}),
    )
}

async fn api(Path(rest): Path<String>, method: axum::http::Method) -> Response {
    if method != axum::http::Method::GET {
        return env(json!({"id": "99999999999999999999999999999999", "name": "created", "status": "inactive", "config_src": "cloudflare"})).into_response();
    }
    let p = rest.trim_end_matches('/');
    let v = match p {
        "accounts" => json!([{"id": ACCOUNT, "name": "Studio Nguyen", "type": "standard"}]),
        "zones" => {
            json!([{"id": HOME_ZONE, "name": "home.example.com", "status": "active", "account": {"id": ACCOUNT, "name": "Studio Nguyen"}}, {"id": ZONE, "name": "example.com", "status": "active", "account": {"id": ACCOUNT, "name": "Studio Nguyen"}}, {"id": "abcdefabcdefabcdefabcdefabcdefab", "name": "nguyen.dev", "status": "active", "account": {"id": ACCOUNT, "name": "Studio Nguyen"}}])
        }
        x if x == format!("zones/{HOME_ZONE}") => {
            json!({"id": HOME_ZONE, "name": "home.example.com", "status": "active", "account": {"id": ACCOUNT, "name": "Studio Nguyen"}})
        }
        x if x.contains("/cfd_tunnel/") && [T1, T2, T3].iter().any(|t| x.ends_with(t)) => {
            let id = x.rsplit('/').next().unwrap_or(T1);
            let (name, status) = match id {
                T1 => ("home-lab", "healthy"),
                T2 => ("edge-api", "healthy"),
                _ => ("staging", "degraded"),
            };
            json!({"id": id, "name": name, "status": status, "config_src": "cloudflare", "tun_type": "cfd_tunnel", "created_at": "2026-09-02T09:14:00Z", "conns_active_at": "2026-11-29T06:41:12Z"})
        }
        x if x == format!("zones/{ZONE}") => {
            json!({"id": ZONE, "name": "example.com", "status": "active", "account": {"id": ACCOUNT, "name": "Studio Nguyen"}})
        }
        x if x.ends_with("/cfd_tunnel") => json!([
            {"id": T1, "name": "home-lab", "status": "healthy", "config_src": "cloudflare", "tun_type": "cfd_tunnel", "created_at": "2026-09-02T09:14:00Z", "conns_active_at": "2026-11-29T06:41:12Z"},
            {"id": T2, "name": "edge-api", "status": "healthy", "config_src": "cloudflare", "tun_type": "cfd_tunnel", "created_at": "2026-10-11T15:02:00Z", "conns_active_at": "2026-11-29T07:02:40Z"},
            {"id": T3, "name": "staging", "status": "degraded", "config_src": "cloudflare", "tun_type": "cfd_tunnel", "created_at": "2026-11-01T11:30:00Z", "conns_active_at": "2026-11-28T22:10:00Z"}]),
        x if x.contains("/cfd_tunnel/") && x.ends_with("/connections") => {
            json!([{"id": "c1c1c1c1-0000-4000-8000-000000000001", "version": "2026.11.0", "arch": "linux_amd64", "run_at": "2026-11-29T06:40:00Z", "conns": [{"colo_name": "SIN", "origin_ip": "203.0.113.4", "opened_at": "2026-11-29T06:41:12Z"}, {"colo_name": "HKG", "origin_ip": "203.0.113.4", "opened_at": "2026-11-29T06:41:13Z"}]}])
        }
        x if x.contains("/cfd_tunnel/") && x.ends_with("/configurations") => {
            json!({"version": 12, "config": {"ingress": [
            {"hostname": "grafana.example.com", "service": "http://localhost:3000"},
            {"hostname": "git.example.com", "service": "ssh://10.0.0.8:22"},
            {"hostname": "files.example.com", "service": "https://nas.lan:8443", "originRequest": {"noTLSVerify": true}},
            {"service": "http_status:404"}]}})
        }
        x if x.contains("/cfd_tunnel/") && x.ends_with("/token") => {
            json!("eyJhIjoiMDEyMzQ1Njc4OWFiY2RlZiIsInQiOiJmaXh0dXJlIiwicyI6IlpYaDBhV2R1In0=")
        }
        x if x.ends_with("/teamnet/routes") => {
            json!([{"id": "r1000000-0000-4000-8000-000000000001", "network": "10.0.0.0/24", "tunnel_id": T1, "tunnel_name": "home-lab", "comment": "LAN"}])
        }
        x if x.ends_with("/teamnet/virtual_networks") => {
            json!([{"id": "v1000000-0000-4000-8000-000000000001", "name": "default", "is_default_network": true, "comment": "", "created_at": "2026-01-01T00:00:00Z"}])
        }
        x if x.ends_with("/access/apps") => json!([
            {"id": "a1000000-0000-4000-8000-000000000001", "name": "Grafana", "type": "self_hosted", "domain": "grafana.example.com", "destinations": [{"type": "public", "uri": "grafana.example.com"}], "session_duration": "24h", "policies": [{"id": "p1000000-0000-4000-8000-000000000001", "name": "Team", "decision": "allow", "precedence": 1, "reusable": true}]},
            {"id": "a1000000-0000-4000-8000-000000000002", "name": "Git SSH", "type": "ssh", "domain": "git.example.com", "destinations": [{"type": "public", "uri": "git.example.com"}], "session_duration": "6h", "policies": []}]),
        x if x.ends_with("/access/policies") => {
            json!([{"id": "p1000000-0000-4000-8000-000000000001", "name": "Team", "decision": "allow", "reusable": true, "include": [{"email_domain": {"domain": "example.com"}}], "exclude": [], "require": []}])
        }
        x if x.ends_with("/access/identity_providers") => {
            json!([{"id": "i1000000-0000-4000-8000-000000000001", "name": "Google", "type": "google"}])
        }
        x if x.ends_with("/access/groups") => {
            json!([{"id": "g1000000-0000-4000-8000-000000000001", "name": "Engineering"}])
        }
        x if x.ends_with("/access/service_tokens") => json!([]),
        x if x.ends_with("/dns_records") => json!([
            {"id": "d1", "type": "CNAME", "name": "grafana.example.com", "content": format!("{T1}.cfargotunnel.com"), "ttl": 1, "proxied": true, "proxiable": true},
            {"id": "d2", "type": "A", "name": "example.com", "content": "203.0.113.10", "ttl": 300, "proxied": true, "proxiable": true, "comment": "Marketing site"},
            {"id": "d3", "type": "MX", "name": "example.com", "content": "mail.example.net", "priority": 10, "ttl": 3600, "proxied": false, "proxiable": false},
            {"id": "d4", "type": "TXT", "name": "example.com", "content": "v=spf1 include:_spf.example.net -all", "ttl": 3600, "proxied": false, "proxiable": false}]),
        x if x.contains("/rulesets/phases/") && x.ends_with("/entrypoint") => {
            json!({"id": "e1000000000000000000000000000001", "name": "default", "rules": [
            {"id": "f1000000000000000000000000000001", "action": "redirect", "description": "Old blog", "enabled": true, "expression": "(http.host eq \"old.example.com\")", "action_parameters": {"from_value": {"status_code": 301, "target_url": {"value": "https://example.com/blog"}, "preserve_query_string": true}}},
            {"id": "f1000000000000000000000000000002", "action": "redirect", "description": "Docs path", "enabled": false, "expression": "(http.host eq \"example.com\" and starts_with(http.request.uri.path, \"/docs\"))", "action_parameters": {"from_value": {"status_code": 302, "target_url": {"expression": "concat(\"https://docs.example.com\", substring(http.request.uri.path, 5))"}, "preserve_query_string": false}}}]})
        }
        _ => json!([]),
    };
    env(v).into_response()
}
