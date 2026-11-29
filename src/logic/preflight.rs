//! Permission preflight: pure decisions over what the server read. Nothing here writes to
//! Cloudflare; a "ready" result is a snapshot, not a promise that the later write succeeds.

use super::dns::{plan_tunnel_cname, DnsPlan};
use crate::model::{AppError, CheckStatus, DnsRecord, Preflight, PreflightCheck, TunnelConfig};

pub fn check(
    key: &str,
    label: &str,
    status: CheckStatus,
    detail: impl Into<String>,
) -> PreflightCheck {
    PreflightCheck {
        key: key.into(),
        label: label.into(),
        status,
        detail: detail.into(),
    }
}

/// Which checks stop the operation. `unverified_write`, rate limits and outages do not:
/// the API itself decides when the write happens.
pub fn blocks(s: CheckStatus) -> bool {
    matches!(
        s,
        CheckStatus::MissingPermission
            | CheckStatus::ReadOnly
            | CheckStatus::Conflict
            | CheckStatus::NotFound
            | CheckStatus::ExpiredSession
    )
}

pub fn summarize(checks: Vec<PreflightCheck>) -> Preflight {
    let can_continue = !checks.iter().any(|c| blocks(c.status));
    Preflight {
        checks,
        can_continue,
    }
}

/// Evidence about a write permission from the scopes the token response listed.
/// `known` is false when Cloudflare did not list scopes, in which case nothing can be concluded.
pub fn write_status(
    granted: &[String],
    known: bool,
    read: &[&str],
    write: &[&str],
) -> (CheckStatus, String) {
    if !known {
        return (CheckStatus::UnverifiedWrite, "Cloudflare did not list the granted scopes. Write access will be confirmed when the change is made.".into());
    }
    let has = |ids: &[&str]| ids.iter().any(|id| granted.iter().any(|g| g == id));
    if has(write) {
        (CheckStatus::Ready, "Write permission is granted.".into())
    } else if has(read) {
        (CheckStatus::ReadOnly, format!("Only read access is granted (missing {}). Disconnect and connect again to approve write access.", write.join(" or ")))
    } else {
        (CheckStatus::MissingPermission, format!("The authorization does not include {}. Disconnect and connect again after the operator adds it to the OAuth client.", write.join(" or ")))
    }
}

pub fn classify_error(e: &AppError) -> (CheckStatus, String) {
    match e {
        AppError::Unauthenticated => (
            CheckStatus::ExpiredSession,
            "Your Cloudflare session ended. Connect again.".into(),
        ),
        AppError::Forbidden(m) => (CheckStatus::MissingPermission, m.clone()),
        AppError::NotFound(m) => (CheckStatus::NotFound, m.clone()),
        AppError::Conflict(m) => (CheckStatus::Conflict, m.clone()),
        AppError::RateLimited(s) => (
            CheckStatus::RateLimited,
            format!("Cloudflare is rate limiting requests. Retry in {s}s."),
        ),
        AppError::Invalid(m) | AppError::Upstream(m) | AppError::Internal(m) => {
            (CheckStatus::Unavailable, m.clone())
        }
    }
}

/// DNS state for the hostname. `tunnel` is None when the tunnel is about to be created.
pub fn dns_check(
    existing: &[DnsRecord],
    hostname: &str,
    tunnel: Option<&str>,
    replace: bool,
) -> (CheckStatus, String) {
    match tunnel {
        Some(t) => match plan_tunnel_cname(existing, hostname, t) {
            DnsPlan::Create => (CheckStatus::Ready, format!("{hostname} has no conflicting record. A proxied CNAME will be created.")),
            DnsPlan::AlreadyOk { proxied_ok, .. } => (CheckStatus::Ready, if proxied_ok { "The CNAME already points to this tunnel.".into() } else { "The CNAME points to this tunnel but is not proxied. It will be switched to proxied.".into() }),
            DnsPlan::Conflict { content, .. } if replace => (CheckStatus::Ready, format!("The existing CNAME ({content}) will be repointed to this tunnel, as you chose.")),
            DnsPlan::Conflict { content, .. } => (CheckStatus::Conflict, format!("{hostname} already has a CNAME to {content}. Choose \"replace the existing record\" to repoint it.")),
            DnsPlan::Blocked { rtype, .. } => (CheckStatus::Conflict, format!("{hostname} already has a {rtype} record. A CNAME cannot share a name; remove it first.")),
        },
        None => match existing.iter().find(|r| !matches!(r.rtype.as_str(), "TXT" | "CAA")) {
            None => (CheckStatus::Ready, format!("{hostname} has no conflicting record.")),
            Some(r) if r.rtype == "CNAME" && replace => (CheckStatus::Ready, format!("The existing CNAME ({}) will be repointed to the new tunnel, as you chose.", r.content)),
            Some(r) => (CheckStatus::Conflict, format!("{hostname} already has a {} record ({}).", r.rtype, r.content)),
        },
    }
}

/// Ingress state: a rule for this exact hostname that points elsewhere is a conflict.
pub fn ingress_check(cfg: &TunnelConfig, hostname: &str, service: &str) -> (CheckStatus, String) {
    match cfg.ingress.iter().find(|r| {
        r.hostname
            .as_deref()
            .is_some_and(|h| h.eq_ignore_ascii_case(hostname))
            && r.path.is_none()
    }) {
        None => (
            CheckStatus::Ready,
            "No route exists for this hostname yet.".into(),
        ),
        Some(r) if r.service == service => (
            CheckStatus::Ready,
            "The tunnel already routes this hostname to the same origin.".into(),
        ),
        Some(r) => (
            CheckStatus::Conflict,
            format!(
                "{hostname} already routes to {}. Edit it under Tunnels instead.",
                r.service
            ),
        ),
    }
}

pub fn access_check(app_covering: Option<&str>) -> (CheckStatus, String) {
    match app_covering {
        Some(name) => (CheckStatus::Conflict, format!("An Access application (\"{name}\") already covers this hostname. Edit it under Applications instead.")),
        None => (CheckStatus::Ready, "No Access application covers this hostname yet.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::IngressRule;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    fn rec(t: &str, name: &str, content: &str) -> DnsRecord {
        DnsRecord {
            id: "r".into(),
            rtype: t.into(),
            name: name.into(),
            content: content.into(),
            ttl: 1,
            proxied: Some(true),
            proxiable: true,
            priority: None,
            comment: None,
            data: None,
            tunnel_id: None,
        }
    }

    #[test]
    fn read_scope_is_not_write_evidence() {
        let (st, msg) = write_status(&s(&["dns.read"]), true, &["dns.read"], &["dns.write"]);
        assert_eq!(st, CheckStatus::ReadOnly);
        assert!(msg.contains("dns.write"));
        assert_eq!(
            write_status(&s(&["dns.write"]), true, &["dns.read"], &["dns.write"]).0,
            CheckStatus::Ready
        );
        assert_eq!(
            write_status(&s(&["zone.read"]), true, &["dns.read"], &["dns.write"]).0,
            CheckStatus::MissingPermission
        );
    }

    #[test]
    fn unknown_scopes_never_become_ready_or_blocking() {
        let (st, _) = write_status(&[], false, &["dns.read"], &["dns.write"]);
        assert_eq!(st, CheckStatus::UnverifiedWrite);
        assert!(!blocks(st));
        // Even if the (unreliable) list happens to contain the scope, unknown stays unverified.
        assert_eq!(
            write_status(&s(&["dns.write"]), false, &[], &["dns.write"]).0,
            CheckStatus::UnverifiedWrite
        );
    }

    #[test]
    fn http_errors_are_not_confused_with_each_other() {
        assert_eq!(
            classify_error(&AppError::Unauthenticated).0,
            CheckStatus::ExpiredSession
        );
        assert_eq!(
            classify_error(&AppError::Forbidden("no".into())).0,
            CheckStatus::MissingPermission
        );
        assert_eq!(
            classify_error(&AppError::NotFound("gone".into())).0,
            CheckStatus::NotFound
        );
        assert_eq!(
            classify_error(&AppError::RateLimited(9)).0,
            CheckStatus::RateLimited
        );
        assert!(classify_error(&AppError::RateLimited(9)).1.contains("9s"));
        assert_eq!(
            classify_error(&AppError::Upstream("timeout".into())).0,
            CheckStatus::Unavailable
        );
        assert_ne!(
            classify_error(&AppError::Forbidden("x".into())).0,
            CheckStatus::NotFound,
            "403 is not 404"
        );
        assert_ne!(
            classify_error(&AppError::Upstream("x".into())).0,
            CheckStatus::MissingPermission,
            "an outage is not a missing scope"
        );
    }

    #[test]
    fn only_certain_failures_block_continuing() {
        for st in [
            CheckStatus::MissingPermission,
            CheckStatus::ReadOnly,
            CheckStatus::Conflict,
            CheckStatus::NotFound,
            CheckStatus::ExpiredSession,
        ] {
            assert!(
                !summarize(vec![check("k", "l", st, "")]).can_continue,
                "{st:?} must block"
            );
        }
        for st in [
            CheckStatus::Ready,
            CheckStatus::UnverifiedWrite,
            CheckStatus::RateLimited,
            CheckStatus::Unavailable,
            CheckStatus::NotRequired,
        ] {
            assert!(
                summarize(vec![check("k", "l", st, "")]).can_continue,
                "{st:?} must not block"
            );
        }
        let mixed = summarize(vec![
            check("a", "a", CheckStatus::Ready, ""),
            check("b", "b", CheckStatus::Conflict, ""),
        ]);
        assert!(!mixed.can_continue);
        assert!(summarize(vec![]).can_continue);
    }

    #[test]
    fn dns_conflicts_with_existing_tunnel() {
        let t = "11111111-2222-3333-4444-555555555555";
        let h = "app.example.com";
        assert_eq!(dns_check(&[], h, Some(t), false).0, CheckStatus::Ready);
        assert_eq!(
            dns_check(&[rec("TXT", h, "v=spf1")], h, Some(t), false).0,
            CheckStatus::Ready
        );
        assert_eq!(
            dns_check(
                &[rec("CNAME", h, &format!("{t}.cfargotunnel.com"))],
                h,
                Some(t),
                false
            )
            .0,
            CheckStatus::Ready
        );
        assert_eq!(
            dns_check(&[rec("CNAME", h, "other.net")], h, Some(t), false).0,
            CheckStatus::Conflict
        );
        assert_eq!(
            dns_check(&[rec("CNAME", h, "other.net")], h, Some(t), true).0,
            CheckStatus::Ready
        );
        assert_eq!(
            dns_check(&[rec("A", h, "1.2.3.4")], h, Some(t), true).0,
            CheckStatus::Conflict,
            "replace never overwrites an A record"
        );
    }

    #[test]
    fn dns_conflicts_before_a_tunnel_exists() {
        let h = "app.example.com";
        assert_eq!(dns_check(&[], h, None, false).0, CheckStatus::Ready);
        assert_eq!(
            dns_check(&[rec("A", h, "1.2.3.4")], h, None, false).0,
            CheckStatus::Conflict
        );
        assert_eq!(
            dns_check(&[rec("CNAME", h, "x.net")], h, None, false).0,
            CheckStatus::Conflict
        );
        assert_eq!(
            dns_check(&[rec("CNAME", h, "x.net")], h, None, true).0,
            CheckStatus::Ready
        );
    }

    #[test]
    fn ingress_conflicts_only_for_a_different_origin() {
        let cfg = TunnelConfig {
            version: Some(1),
            ingress: vec![
                IngressRule {
                    hostname: Some("app.example.com".into()),
                    service: "http://localhost:80".into(),
                    ..Default::default()
                },
                IngressRule {
                    service: "http_status:404".into(),
                    ..Default::default()
                },
            ],
            other: Default::default(),
        };
        assert_eq!(
            ingress_check(&cfg, "APP.example.com", "http://localhost:80").0,
            CheckStatus::Ready
        );
        assert_eq!(
            ingress_check(&cfg, "app.example.com", "http://localhost:81").0,
            CheckStatus::Conflict
        );
        assert_eq!(
            ingress_check(&cfg, "new.example.com", "http://localhost:81").0,
            CheckStatus::Ready
        );
    }

    #[test]
    fn access_overlap_is_a_conflict() {
        assert_eq!(access_check(Some("Grafana")).0, CheckStatus::Conflict);
        assert_eq!(access_check(None).0, CheckStatus::Ready);
    }
}
