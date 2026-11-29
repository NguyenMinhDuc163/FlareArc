//! Tunnel ingress editing. The list is ordered, the catch-all stays last, and fields the UI
//! does not know about travel through untouched.

use super::validate;
use crate::model::{IngressOp, IngressRule, RuleKey};
use serde_json::{json, Value};

pub const CATCH_ALL_SERVICE: &str = "http_status:404";

pub const PROTOCOLS: [&str; 6] = ["http", "https", "ssh", "rdp", "tcp", "vnc"];

/// `service` string for an origin, e.g. `http://localhost:8080`.
pub fn service_url(protocol: &str, host: &str, port: u16) -> Result<String, String> {
    if !PROTOCOLS.contains(&protocol) {
        return Err(format!("Unsupported protocol \"{protocol}\"."));
    }
    let host = host.trim();
    if host.is_empty() || host.contains(['/', ' ', '@', '?', '#']) {
        return Err("Origin host must be a hostname or IP address.".into());
    }
    let host = if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]")
    } else {
        host.to_string()
    };
    validate::port(port as u32)?;
    Ok(format!("{protocol}://{host}:{port}"))
}

/// Inverse of `service_url` for the editor: `(protocol, host, port)` when the service has that shape.
pub fn split_service(service: &str) -> Option<(String, String, u16)> {
    let (scheme, rest) = service.split_once("://")?;
    if !PROTOCOLS.contains(&scheme) {
        return None;
    }
    let hostport = rest.split('/').next()?;
    let (host, port) = hostport.rsplit_once(':')?;
    let host = host.trim_start_matches('[').trim_end_matches(']');
    Some((scheme.to_string(), host.to_string(), port.parse().ok()?))
}

/// Accepts what cloudflared accepts: protocol URLs, `unix:/path`, `http_status:NNN`, `hello_world`, `bastion`.
pub fn validate_service(service: &str) -> Result<(), String> {
    let s = service.trim();
    if s.is_empty() {
        return Err("Service is required.".into());
    }
    if let Some(code) = s.strip_prefix("http_status:") {
        return match code.parse::<u16>() {
            Ok(c) if (100..=599).contains(&c) => Ok(()),
            _ => Err("http_status needs a code between 100 and 599.".into()),
        };
    }
    if matches!(s, "hello_world" | "bastion")
        || s.starts_with("unix:")
        || s.starts_with("unix+tls:")
    {
        return Ok(());
    }
    let (scheme, rest) = s
        .split_once("://")
        .ok_or_else(|| "Service must look like http://host:port.".to_string())?;
    if !PROTOCOLS.contains(&scheme) {
        return Err(format!("Unsupported service protocol \"{scheme}\"."));
    }
    let hostport = rest.split('/').next().unwrap_or("");
    if hostport.is_empty() {
        return Err("Service has no host.".into());
    }
    if let Some((_, p)) = hostport.rsplit_once(':') {
        if !hostport.ends_with(']') {
            let n: u32 = p
                .parse()
                .map_err(|_| "Service port must be a number.".to_string())?;
            validate::port(n)?;
        }
    }
    Ok(())
}

pub fn key_of(r: &IngressRule) -> RuleKey {
    RuleKey {
        hostname: r.hostname.clone().unwrap_or_default(),
        path: r.path.clone().unwrap_or_default(),
    }
}

fn clean(mut r: IngressRule) -> Result<IngressRule, String> {
    r.hostname = r
        .hostname
        .map(|h| h.trim().to_ascii_lowercase())
        .filter(|h| !h.is_empty());
    r.path = r
        .path
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty());
    r.service = r.service.trim().to_string();
    if let Some(h) = &r.hostname {
        validate::hostname(h, true)?;
    }
    if let Some(p) = &r.path {
        regex_like_path(p)?;
    }
    validate_service(&r.service)?;
    if r.is_catch_all() {
        return Err("A rule needs a hostname. The catch-all rule is managed for you.".into());
    }
    Ok(r)
}

fn regex_like_path(p: &str) -> Result<(), String> {
    if p.contains(char::is_whitespace) {
        return Err("Path must not contain spaces.".into());
    }
    Ok(())
}

/// Keeps exactly one catch-all, at the end.
pub fn ensure_catch_all(rules: &mut Vec<IngressRule>) {
    let mut catch: Option<IngressRule> = None;
    let mut kept = Vec::with_capacity(rules.len() + 1);
    for r in rules.drain(..) {
        if r.is_catch_all() {
            catch.get_or_insert(r);
        } else {
            kept.push(r);
        }
    }
    kept.push(catch.unwrap_or_else(|| IngressRule {
        service: CATCH_ALL_SERVICE.into(),
        ..Default::default()
    }));
    *rules = kept;
}

fn position(rules: &[IngressRule], key: &RuleKey) -> Option<usize> {
    rules
        .iter()
        .position(|r| !r.is_catch_all() && &key_of(r) == key)
}

pub fn apply(rules: &mut Vec<IngressRule>, op: IngressOp) -> Result<(), String> {
    ensure_catch_all(rules);
    match op {
        IngressOp::Upsert { replace, rule } => {
            let rule = clean(rule)?;
            let new_key = key_of(&rule);
            match replace {
                None => {
                    if position(rules, &new_key).is_some() {
                        return Err(format!(
                            "A route for {} already exists.",
                            describe(&new_key)
                        ));
                    }
                    let at = rules.len() - 1;
                    rules.insert(at, rule);
                }
                Some(old) => {
                    let i = position(rules, &old).ok_or_else(|| {
                        "The route changed on Cloudflare. Reload and try again.".to_string()
                    })?;
                    if new_key != old && position(rules, &new_key).is_some() {
                        return Err(format!(
                            "A route for {} already exists.",
                            describe(&new_key)
                        ));
                    }
                    // Keep unknown fields from the stored rule when the editor did not send them.
                    let mut merged = rule;
                    for (k, v) in &rules[i].extra {
                        merged.extra.entry(k.clone()).or_insert_with(|| v.clone());
                    }
                    rules[i] = merged;
                }
            }
        }
        IngressOp::Delete(key) => {
            let i =
                position(rules, &key).ok_or_else(|| "That route no longer exists.".to_string())?;
            rules.remove(i);
        }
        IngressOp::Move { key, to } => {
            let i =
                position(rules, &key).ok_or_else(|| "That route no longer exists.".to_string())?;
            let last = rules.len() - 1; // catch-all index
            let to = to.min(last - 1);
            let r = rules.remove(i);
            rules.insert(to, r);
        }
    }
    ensure_catch_all(rules);
    Ok(())
}

pub fn describe(k: &RuleKey) -> String {
    if k.path.is_empty() {
        k.hostname.clone()
    } else {
        format!("{}{}", k.hostname, k.path)
    }
}

/// Merge the editable origin options into an existing `originRequest`, keeping everything else.
pub fn merge_origin_request(
    current: Option<Value>,
    no_tls_verify: bool,
    origin_server_name: &str,
    http_host_header: &str,
    connect_timeout_secs: Option<u32>,
) -> Option<Value> {
    let mut obj = match current {
        Some(Value::Object(m)) => m,
        _ => Default::default(),
    };
    let mut set = |k: &str, v: Option<Value>| match v {
        Some(v) => {
            obj.insert(k.to_string(), v);
        }
        None => {
            obj.remove(k);
        }
    };
    set("noTLSVerify", no_tls_verify.then(|| json!(true)));
    set(
        "originServerName",
        Some(origin_server_name.trim())
            .filter(|s| !s.is_empty())
            .map(|s| json!(s)),
    );
    set(
        "httpHostHeader",
        Some(http_host_header.trim())
            .filter(|s| !s.is_empty())
            .map(|s| json!(s)),
    );
    set(
        "connectTimeout",
        connect_timeout_secs.filter(|n| *n > 0).map(|n| json!(n)),
    );
    if obj.is_empty() {
        None
    } else {
        Some(Value::Object(obj))
    }
}

/// Hostnames that need a DNS record when published (exact names only; wildcards need a wildcard record).
pub fn cname_target(tunnel_id: &str) -> String {
    format!("{tunnel_id}.cfargotunnel.com")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Map;

    fn rule(h: &str, s: &str) -> IngressRule {
        IngressRule {
            hostname: Some(h.into()),
            service: s.into(),
            ..Default::default()
        }
    }

    fn base() -> Vec<IngressRule> {
        vec![
            rule("a.example.com", "http://localhost:80"),
            rule("b.example.com", "http://localhost:81"),
            IngressRule {
                service: CATCH_ALL_SERVICE.into(),
                ..Default::default()
            },
        ]
    }

    #[test]
    fn add_keeps_catch_all_last() {
        let mut r = base();
        apply(
            &mut r,
            IngressOp::Upsert {
                replace: None,
                rule: rule("c.example.com", "http://localhost:82"),
            },
        )
        .unwrap();
        assert_eq!(r.len(), 4);
        assert_eq!(r[2].hostname.as_deref(), Some("c.example.com"));
        assert!(r[3].is_catch_all());
    }

    #[test]
    fn add_creates_catch_all_when_missing() {
        let mut r = vec![rule("a.example.com", "http://x:1")];
        ensure_catch_all(&mut r);
        assert!(r.last().unwrap().is_catch_all());
        assert_eq!(r.last().unwrap().service, CATCH_ALL_SERVICE);
    }

    #[test]
    fn duplicate_hostname_is_rejected_not_overwritten() {
        let mut r = base();
        let err = apply(
            &mut r,
            IngressOp::Upsert {
                replace: None,
                rule: rule("A.example.com", "http://evil:1"),
            },
        )
        .unwrap_err();
        assert!(err.contains("already exists"));
        assert_eq!(r[0].service, "http://localhost:80");
    }

    #[test]
    fn same_host_different_path_is_a_different_route() {
        let mut r = base();
        let mut p = rule("a.example.com", "http://localhost:90");
        p.path = Some("/api".into());
        apply(
            &mut r,
            IngressOp::Upsert {
                replace: None,
                rule: p,
            },
        )
        .unwrap();
        assert_eq!(r.len(), 4);
    }

    #[test]
    fn edit_preserves_unknown_fields_and_position() {
        let mut r = base();
        r[1].extra.insert("futureField".into(), json!({"x": 1}));
        let key = key_of(&r[1]);
        apply(
            &mut r,
            IngressOp::Upsert {
                replace: Some(key),
                rule: rule("b.example.com", "https://localhost:8443"),
            },
        )
        .unwrap();
        assert_eq!(r[1].service, "https://localhost:8443");
        assert_eq!(r[1].extra.get("futureField"), Some(&json!({"x": 1})));
        assert_eq!(r[0].hostname.as_deref(), Some("a.example.com"));
    }

    #[test]
    fn rename_onto_existing_host_conflicts() {
        let mut r = base();
        let key = key_of(&r[0]);
        let err = apply(
            &mut r,
            IngressOp::Upsert {
                replace: Some(key),
                rule: rule("b.example.com", "http://x:1"),
            },
        )
        .unwrap_err();
        assert!(err.contains("already exists"));
    }

    #[test]
    fn delete_and_stale_delete() {
        let mut r = base();
        let key = key_of(&r[0]);
        apply(&mut r, IngressOp::Delete(key.clone())).unwrap();
        assert_eq!(r.len(), 2);
        assert!(apply(&mut r, IngressOp::Delete(key)).is_err());
    }

    #[test]
    fn move_never_passes_catch_all() {
        let mut r = base();
        let key = key_of(&r[0]);
        apply(&mut r, IngressOp::Move { key, to: 99 }).unwrap();
        assert_eq!(r[1].hostname.as_deref(), Some("a.example.com"));
        assert!(r[2].is_catch_all());
    }

    #[test]
    fn service_validation() {
        assert!(validate_service("http://localhost:8080").is_ok());
        assert!(validate_service("ssh://10.0.0.5:22").is_ok());
        assert!(validate_service("http_status:404").is_ok());
        assert!(validate_service("http_status:999").is_err());
        assert!(validate_service("ftp://x:1").is_err());
        assert!(validate_service("http://x:99999").is_err());
        assert!(validate_service("localhost:80").is_err());
        assert_eq!(
            service_url("ssh", "10.0.0.5", 22).unwrap(),
            "ssh://10.0.0.5:22"
        );
        assert_eq!(service_url("http", "::1", 80).unwrap(), "http://[::1]:80");
        assert!(service_url("http", "a/b", 80).is_err());
    }

    #[test]
    fn origin_request_merge_keeps_other_keys() {
        let cur = Some(json!({"http2Origin": true, "noTLSVerify": true}));
        let out = merge_origin_request(cur, false, "origin.internal", "", Some(30)).unwrap();
        assert_eq!(out["http2Origin"], json!(true));
        assert!(out.get("noTLSVerify").is_none());
        assert_eq!(out["originServerName"], json!("origin.internal"));
        assert_eq!(out["connectTimeout"], json!(30));
        assert!(
            merge_origin_request(Some(Value::Object(Map::new())), false, "", "", None).is_none()
        );
    }

    #[test]
    fn split_service_round_trips() {
        assert_eq!(
            split_service("http://localhost:8080"),
            Some(("http".into(), "localhost".into(), 8080))
        );
        assert_eq!(
            split_service("http://[::1]:80"),
            Some(("http".into(), "::1".into(), 80))
        );
        assert_eq!(
            split_service(&service_url("ssh", "10.0.0.5", 22).unwrap()),
            Some(("ssh".into(), "10.0.0.5".into(), 22))
        );
        assert_eq!(split_service("http_status:404"), None);
        assert_eq!(split_service("unix:/tmp/x.sock"), None);
        assert_eq!(split_service("http://nohostport"), None);
    }

    #[test]
    fn rule_without_hostname_is_rejected() {
        let mut r = base();
        let bad = IngressRule {
            service: "http://x:1".into(),
            ..Default::default()
        };
        assert!(apply(
            &mut r,
            IngressOp::Upsert {
                replace: None,
                rule: bad
            }
        )
        .is_err());
    }
}
