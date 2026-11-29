//! Connection diagnostics: pure evaluation of what the server observed, layer by layer.
//! A healthy tunnel says nothing about the origin, and these functions keep the two apart.

use super::dns::tunnel_from_target;
use super::ingress::split_service;
use crate::model::{DiagStatus, DiagStep, DnsRecord, IngressRule, TunnelConfig};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

pub fn step(
    key: &str,
    label: &str,
    status: DiagStatus,
    detail: impl Into<String>,
    hint: impl Into<String>,
    ms: u64,
) -> DiagStep {
    DiagStep {
        key: key.into(),
        label: label.into(),
        status,
        detail: detail.into(),
        hint: hint.into(),
        ms,
    }
}

// ------------------------------------------------------------------ address policy

/// Addresses a public HTTPS probe may connect to. Everything private, local, reserved or
/// special-purpose is refused, including IPv4 hidden inside IPv6 forms.
pub fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => public_v4(v),
        IpAddr::V6(v) => public_v6(v),
    }
}

fn public_v4(v: Ipv4Addr) -> bool {
    let o = v.octets();
    !(v.is_unspecified()
        || v.is_loopback()
        || v.is_private()
        || v.is_link_local()
        || v.is_multicast()
        || v.is_broadcast()
        || v.is_documentation()
        || o[0] == 0
        || (o[0] == 100 && (64..=127).contains(&o[1])) // CGNAT 100.64/10
        || (o[0] == 192 && o[1] == 0 && o[2] == 0) // IETF protocol assignments
        || (o[0] == 198 && (o[1] == 18 || o[1] == 19)) // benchmarking
        || o[0] >= 240) // reserved and broadcast
}

fn public_v6(v: Ipv6Addr) -> bool {
    if let Some(m) = v.to_ipv4_mapped() {
        return public_v4(m);
    }
    let s = v.segments();
    !(v.is_unspecified()
        || v.is_loopback()
        || v.is_multicast()
        || s[0] & 0xffc0 == 0xfe80 // link-local
        || s[0] & 0xffc0 == 0xfec0 // site-local (deprecated)
        || s[0] & 0xfe00 == 0xfc00 // unique local
        || (s[0] == 0x2001 && s[1] == 0x0db8) // documentation
        || (s[0] == 0x0064 && s[1] == 0xff9b) // NAT64 can embed private IPv4
        || (s[0] == 0x0100 && s[1] == 0 && s[2] == 0 && s[3] == 0)) // discard-only
}

// ------------------------------------------------------------------ evaluations

/// `cloudflared` connectivity only. Says nothing about the origin.
pub fn eval_tunnel(status: &str, connectors: usize) -> (DiagStatus, String, String) {
    match status {
        "healthy" => (
            DiagStatus::Ok,
            format!(
                "cloudflared is connected to Cloudflare ({} running).",
                count(connectors, "connector")
            ),
            "This does not show that the service behind the tunnel is healthy.".into(),
        ),
        "degraded" => (
            DiagStatus::Warning,
            "The tunnel is connected but degraded, so some connections are down.".into(),
            "Check that every cloudflared replica can reach Cloudflare.".into(),
        ),
        "down" | "inactive" => (
            DiagStatus::Failed,
            "No cloudflared connector is connected to this tunnel.".into(),
            "Start cloudflared with the tunnel token (Install tab) and check its logs.".into(),
        ),
        other => (
            DiagStatus::Unknown,
            format!("Cloudflare reported the status \"{other}\"."),
            String::new(),
        ),
    }
}

fn count(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

fn host_matches(rule_host: &str, host: &str) -> bool {
    let (r, h) = (rule_host.to_ascii_lowercase(), host.to_ascii_lowercase());
    match r.strip_prefix("*.") {
        Some(root) => h.ends_with(&format!(".{root}")),
        None => r == h,
    }
}

/// First rule that matches the hostname, in order, as cloudflared evaluates them.
pub fn find_rule<'a>(cfg: &'a TunnelConfig, hostname: &str) -> Option<&'a IngressRule> {
    cfg.ingress.iter().find(|r| {
        r.hostname
            .as_deref()
            .is_some_and(|h| host_matches(h, hostname))
    })
}

pub fn eval_ingress(cfg: &TunnelConfig, hostname: &str) -> (DiagStatus, String, String) {
    let has_catch_all = cfg.ingress.last().is_some_and(IngressRule::is_catch_all);
    match find_rule(cfg, hostname) {
        Some(r) if has_catch_all => (
            DiagStatus::Ok,
            format!("{hostname} routes to {}.", r.service),
            String::new(),
        ),
        Some(r) => (
            DiagStatus::Warning,
            format!(
                "{hostname} routes to {}, but the configuration has no catch-all rule at the end.",
                r.service
            ),
            "Add a catch-all rule such as http_status:404 as the last entry.".into(),
        ),
        None => (
            DiagStatus::Failed,
            format!("No ingress rule matches {hostname}."),
            "Requests reach the catch-all response. Add a published route for this hostname."
                .into(),
        ),
    }
}

pub fn eval_dns(
    records: &[DnsRecord],
    hostname: &str,
    tunnel_id: &str,
) -> (DiagStatus, String, String) {
    let same_name = records
        .iter()
        .filter(|r| r.name.eq_ignore_ascii_case(hostname));
    let mut cname = None;
    let mut other = None;
    for r in same_name {
        if r.rtype == "CNAME" {
            cname = Some(r);
        } else if !matches!(r.rtype.as_str(), "TXT" | "CAA") {
            other = Some(r);
        }
    }
    match (cname, other) {
        (Some(r), _) if tunnel_from_target(&r.content).as_deref() == Some(tunnel_id) => {
            if r.proxied == Some(true) {
                (DiagStatus::Ok, "A proxied CNAME points to this tunnel.".into(), String::new())
            } else {
                (DiagStatus::Warning, "The CNAME points to this tunnel but is DNS only.".into(), "Tunnel hostnames must be proxied (orange cloud) to reach the tunnel.".into())
            }
        }
        (Some(r), _) => (DiagStatus::Failed, format!("The CNAME points to {}, not to this tunnel.", r.content), "Point it to <tunnel-id>.cfargotunnel.com with proxy on.".into()),
        (None, Some(r)) => (DiagStatus::Failed, format!("{hostname} has a {} record and no CNAME to the tunnel.", r.rtype), "A tunnel hostname needs a CNAME. Remove or replace the record.".into()),
        (None, None) => (DiagStatus::Warning, format!("No record named {hostname} exists in this zone."), "A wildcard record would not appear in this exact-name check. Otherwise create the CNAME.".into()),
    }
}

/// Maps an HTTP response seen from the backend to a verdict. `location_host` is the host of a
/// redirect, which is reported but never followed.
pub fn classify_http(status: u16, location_host: Option<&str>) -> (DiagStatus, String, String) {
    let loc = location_host.unwrap_or("another location");
    match status {
        200..=299 => (DiagStatus::Ok, format!("HTTP {status}: the hostname answers over HTTPS."), String::new()),
        300..=399 => match location_host {
            Some(h) if h.ends_with("cloudflareaccess.com") => (DiagStatus::Ok, format!("HTTP {status}: redirected to the Access login ({h}). The hostname is reachable and protected."), "The request was not authenticated, so the origin itself was not exercised.".into()),
            _ => (DiagStatus::Warning, format!("HTTP {status}: redirects to {loc}. FlareArc does not follow redirects."), "Test the redirect target separately if needed.".into()),
        },
        401 | 403 => (DiagStatus::Warning, format!("HTTP {status}: the request was refused without credentials."), "This is expected when Cloudflare Access or the app requires login. It does not show the origin is down.".into()),
        404 => (DiagStatus::Warning, "HTTP 404: something answered, but not for this path.".into(), "Check the route's origin path and the application's own routing.".into()),
        530 => (DiagStatus::Failed, "HTTP 530: Cloudflare could not reach the tunnel for this hostname (this status is often tied to Cloudflare error 1033).".into(), "Check that cloudflared is running and connected.".into()),
        502 | 504 | 520..=527 => (DiagStatus::Failed, format!("HTTP {status}: Cloudflare reached the edge but the connection to the origin failed."), "Check the origin address and port in the route, and whether the service is listening.".into()),
        500..=599 => (DiagStatus::Failed, format!("HTTP {status}: the service returned a server error."), "Look at the application's own logs.".into()),
        _ => (DiagStatus::Warning, format!("HTTP {status}."), String::new()),
    }
}

/// Host part of a `Location` header, nothing else (no path, no query that could hold secrets).
pub fn location_host(loc: &str) -> Option<String> {
    let rest = loc
        .strip_prefix("https://")
        .or_else(|| loc.strip_prefix("http://"))?;
    let auth = rest.split(['/', '?', '#']).next()?.rsplit('@').next()?;
    Some(auth.split(':').next()?.to_ascii_lowercase()).filter(|h| !h.is_empty())
}

/// `(host, port)` of the route's origin when the operator allowlisted it for this account.
/// Anything else is "not testable from FlareArc".
pub fn allowed_origin(
    account: &str,
    service: &str,
    allow: &[(String, String, u16)],
) -> Option<(String, u16)> {
    let (_, host, port) = split_service(service)?;
    allow
        .iter()
        .any(|(a, h, p)| a == account && h.eq_ignore_ascii_case(&host) && *p == port)
        .then_some((host, port))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    fn rec(t: &str, content: &str, proxied: bool) -> DnsRecord {
        DnsRecord {
            id: "r".into(),
            rtype: t.into(),
            name: "app.example.com".into(),
            content: content.into(),
            ttl: 1,
            proxied: Some(proxied),
            proxiable: true,
            priority: None,
            comment: None,
            data: None,
            tunnel_id: None,
        }
    }

    fn cfg(rules: Vec<(&str, &str)>, catch_all: bool) -> TunnelConfig {
        let mut ingress: Vec<IngressRule> = rules
            .into_iter()
            .map(|(h, s)| IngressRule {
                hostname: Some(h.into()),
                service: s.into(),
                ..Default::default()
            })
            .collect();
        if catch_all {
            ingress.push(IngressRule {
                service: "http_status:404".into(),
                ..Default::default()
            });
        }
        TunnelConfig {
            version: Some(1),
            ingress,
            other: Default::default(),
        }
    }

    #[test]
    fn blocks_private_local_reserved_and_hidden_ipv4() {
        for a in [
            "0.0.0.0",
            "10.0.0.1",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.1.1",
            "127.0.0.1",
            "169.254.169.254",
            "100.64.0.1",
            "100.127.255.254",
            "192.0.0.5",
            "192.0.2.1",
            "198.18.0.1",
            "198.51.100.1",
            "203.0.113.9",
            "224.0.0.1",
            "240.0.0.1",
            "255.255.255.255",
            "::",
            "::1",
            "fe80::1",
            "fc00::1",
            "fd12:3456::1",
            "fec0::1",
            "ff02::1",
            "2001:db8::1",
            "::ffff:127.0.0.1",
            "::ffff:10.0.0.1",
            "::ffff:169.254.169.254",
            "64:ff9b::a00:1",
            "100::1",
        ] {
            assert!(!is_public_ip(ip(a)), "{a} must be refused");
        }
    }

    #[test]
    fn allows_public_addresses() {
        for a in [
            "1.1.1.1",
            "104.16.0.1",
            "172.67.1.1",
            "8.8.8.8",
            "2606:4700::1111",
            "2a06:98c1:3120::3",
            "::ffff:104.16.0.1",
            "100.63.255.255",
            "100.128.0.1",
        ] {
            assert!(is_public_ip(ip(a)), "{a} should be allowed");
        }
    }

    #[test]
    fn healthy_tunnel_is_not_a_healthy_origin() {
        let (st, detail, hint) = eval_tunnel("healthy", 2);
        assert_eq!(st, DiagStatus::Ok);
        assert!(detail.contains("2 connectors"));
        assert!(hint.contains("does not show"));
        assert_eq!(eval_tunnel("degraded", 1).0, DiagStatus::Warning);
        assert_eq!(eval_tunnel("down", 0).0, DiagStatus::Failed);
        assert_eq!(eval_tunnel("inactive", 0).0, DiagStatus::Failed);
        assert_eq!(eval_tunnel("weird", 0).0, DiagStatus::Unknown);
    }

    #[test]
    fn tunnel_ok_and_http_failure_are_reported_separately() {
        assert_eq!(eval_tunnel("healthy", 1).0, DiagStatus::Ok);
        assert_eq!(classify_http(502, None).0, DiagStatus::Failed);
    }

    #[test]
    fn ingress_matching_follows_rule_order_and_wildcards() {
        let c = cfg(
            vec![
                ("*.example.com", "http://wild:1"),
                ("app.example.com", "http://exact:2"),
            ],
            true,
        );
        assert_eq!(
            find_rule(&c, "app.example.com").unwrap().service,
            "http://wild:1",
            "first match wins, as cloudflared does"
        );
        let c = cfg(
            vec![
                ("app.example.com", "http://exact:2"),
                ("*.example.com", "http://wild:1"),
            ],
            true,
        );
        assert_eq!(
            find_rule(&c, "APP.example.com").unwrap().service,
            "http://exact:2"
        );
        assert_eq!(
            find_rule(&c, "x.example.com").unwrap().service,
            "http://wild:1"
        );
        assert!(
            find_rule(&c, "example.com").is_none(),
            "a wildcard does not cover the apex"
        );
    }

    #[test]
    fn ingress_verdicts() {
        assert_eq!(
            eval_ingress(
                &cfg(vec![("a.example.com", "http://x:1")], true),
                "a.example.com"
            )
            .0,
            DiagStatus::Ok
        );
        assert_eq!(
            eval_ingress(
                &cfg(vec![("a.example.com", "http://x:1")], false),
                "a.example.com"
            )
            .0,
            DiagStatus::Warning
        );
        assert_eq!(
            eval_ingress(
                &cfg(vec![("a.example.com", "http://x:1")], true),
                "b.example.com"
            )
            .0,
            DiagStatus::Failed
        );
    }

    #[test]
    fn proxied_cname_to_the_tunnel_is_ok_without_public_dns_proof() {
        let t = "11111111-2222-3333-4444-555555555555";
        let target = format!("{t}.cfargotunnel.com");
        assert_eq!(
            eval_dns(&[rec("CNAME", &target, true)], "app.example.com", t).0,
            DiagStatus::Ok
        );
        assert_eq!(
            eval_dns(&[rec("CNAME", &target, false)], "app.example.com", t).0,
            DiagStatus::Warning
        );
        assert_eq!(
            eval_dns(&[rec("CNAME", "other.net", true)], "app.example.com", t).0,
            DiagStatus::Failed
        );
        assert_eq!(
            eval_dns(&[rec("A", "1.2.3.4", true)], "app.example.com", t).0,
            DiagStatus::Failed
        );
        assert_eq!(eval_dns(&[], "app.example.com", t).0, DiagStatus::Warning);
        assert_eq!(
            eval_dns(&[rec("TXT", "v=x", false)], "app.example.com", t).0,
            DiagStatus::Warning
        );
    }

    #[test]
    fn http_status_meaning() {
        assert_eq!(classify_http(200, None).0, DiagStatus::Ok);
        assert_eq!(classify_http(204, None).0, DiagStatus::Ok);
        let access = classify_http(302, Some("team.cloudflareaccess.com"));
        assert_eq!(access.0, DiagStatus::Ok);
        assert!(access.1.contains("protected"));
        assert_eq!(
            classify_http(302, Some("evil.example.net")).0,
            DiagStatus::Warning
        );
        assert_eq!(
            classify_http(401, None).0,
            DiagStatus::Warning,
            "401 is Access, not a dead origin"
        );
        assert_eq!(classify_http(403, None).0, DiagStatus::Warning);
        assert_eq!(classify_http(404, None).0, DiagStatus::Warning);
        assert_eq!(classify_http(530, None).0, DiagStatus::Failed);
        assert!(
            classify_http(530, None).1.contains("often"),
            "wording must not claim certainty"
        );
        assert_eq!(classify_http(522, None).0, DiagStatus::Failed);
        assert_eq!(classify_http(500, None).0, DiagStatus::Failed);
    }

    #[test]
    fn redirect_target_is_reduced_to_a_host() {
        assert_eq!(
            location_host(
                "https://User:pw@Team.CloudflareAccess.com:443/cdn-cgi/access/login?token=SECRET"
            )
            .as_deref(),
            Some("team.cloudflareaccess.com")
        );
        assert_eq!(location_host("/relative/path"), None);
        assert_eq!(location_host("https://").as_deref(), None);
    }

    #[test]
    fn origin_probe_needs_an_operator_allowlist_entry() {
        let acc = "a".repeat(32);
        let allow = vec![(acc.clone(), "192.168.1.20".to_string(), 8080u16)];
        assert_eq!(
            allowed_origin(&acc, "http://192.168.1.20:8080", &allow),
            Some(("192.168.1.20".into(), 8080))
        );
        assert_eq!(
            allowed_origin(&acc, "http://192.168.1.20:9090", &allow),
            None,
            "other port"
        );
        assert_eq!(
            allowed_origin(&acc, "http://192.168.1.21:8080", &allow),
            None,
            "other host"
        );
        assert_eq!(
            allowed_origin(&"b".repeat(32), "http://192.168.1.20:8080", &allow),
            None,
            "other account"
        );
        assert_eq!(allowed_origin(&acc, "http_status:404", &allow), None);
        assert_eq!(
            allowed_origin(&acc, "http://192.168.1.20:8080", &[]),
            None,
            "empty allowlist: never"
        );
    }
}
