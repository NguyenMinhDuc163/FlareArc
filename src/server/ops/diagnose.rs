//! Connection diagnostics, run on demand and layer by layer. The only outbound probes are:
//! an HTTPS request to a hostname that the Cloudflare data proves belongs to this tunnel and
//! resolves to public addresses, and a TCP connect to an origin the operator allowlisted.
//! No URL, IP or port ever comes from the browser.

use super::{dns as dnsops, tunnels};
use crate::logic::diagnose::{
    allowed_origin, classify_http, eval_dns, eval_ingress, eval_tunnel, find_rule, is_public_ip,
    location_host, step,
};
use crate::logic::zonematch;
use crate::model::*;
use crate::server::guard::Guard;
use crate::server::ssh::resolve_checked;
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
const PROBE_TIMEOUT: Duration = Duration::from_secs(8);
const MAX_BODY: usize = 16 * 1024;

/// Releases the per-session "diagnosis running" flag, even if the task is cancelled.
struct Running<'a>(&'a std::sync::atomic::AtomicBool);

impl Drop for Running<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

fn ms(t: Instant) -> u64 {
    t.elapsed().as_millis() as u64
}

fn err_step(key: &str, label: &str, e: &AppError, t: Instant) -> DiagStep {
    let (st, detail, hint) = match e {
        AppError::Unauthenticated => (
            DiagStatus::Failed,
            "Your Cloudflare session ended.".to_string(),
            "Connect again.".to_string(),
        ),
        AppError::Forbidden(m) => (
            DiagStatus::Failed,
            format!("Permission denied: {m}"),
            "Disconnect and connect again after the operator adds the missing permission.".into(),
        ),
        AppError::RateLimited(s) => (
            DiagStatus::Unknown,
            format!("Cloudflare is rate limiting requests. Retry in {s}s."),
            String::new(),
        ),
        other => (DiagStatus::Unknown, other.to_string(), "Try again.".into()),
    };
    step(key, label, st, detail, hint, ms(t))
}

fn skipped(key: &str, label: &str, why: &str) -> DiagStep {
    step(key, label, DiagStatus::Skipped, why, "", 0)
}

pub async fn run(
    g: &Guard,
    tunnel_id: &str,
    hostname: Option<String>,
) -> Result<Diagnosis, AppError> {
    let entry = g.authed.entry.clone();
    if entry.diag_running.swap(true, Ordering::SeqCst) {
        return Err(AppError::Conflict(
            "A connection check is already running. Wait for it to finish.".into(),
        ));
    }
    let _running = Running(&entry.diag_running);
    let mut closed = entry.close.subscribe();
    // Stops when the session ends (logout, expiry) instead of finishing for nobody.
    tokio::select! {
        r = inner(g, tunnel_id, hostname) => r,
        _ = closed.wait_for(|c| *c) => Err(AppError::Unauthenticated),
    }
}

async fn inner(
    g: &Guard,
    tunnel_id: &str,
    hostname: Option<String>,
) -> Result<Diagnosis, AppError> {
    let tunnel_id = super::id_arg("Tunnel", tunnel_id)?;
    let host = match hostname.as_deref().filter(|h| !h.trim().is_empty()) {
        Some(h) => {
            let n = zonematch::normalize_host(h, false).map_err(AppError::Invalid)?;
            if n.starts_with("*.") {
                return Err(AppError::Invalid(
                    "Check one exact hostname, not a wildcard.".into(),
                ));
            }
            Some(n)
        }
        None => None,
    };
    let mut d = Diagnosis {
        tunnel_id: tunnel_id.clone(),
        hostname: host.clone(),
        steps: vec![],
    };

    // 1. Cloudflare API with this session.
    let t = Instant::now();
    let tunnel = match tunnels::get(g, &tunnel_id).await {
        Ok(tn) => {
            d.steps.push(step(
                "api",
                "Cloudflare API",
                DiagStatus::Ok,
                format!("Read tunnel \"{}\" with your session.", tn.name),
                "",
                ms(t),
            ));
            tn
        }
        Err(e) => {
            d.steps.push(err_step("api", "Cloudflare API", &e, t));
            for (k, l) in [
                ("tunnel", "Tunnel and connector"),
                ("ingress", "Route"),
                ("dns", "DNS"),
                ("https", "HTTPS"),
                ("origin", "Origin"),
            ] {
                d.steps.push(skipped(
                    k,
                    l,
                    "Needs the Cloudflare API check to pass first.",
                ));
            }
            return Ok(d);
        }
    };

    // 2. Tunnel and connector: cloudflared's link to Cloudflare, nothing more.
    let t = Instant::now();
    match tunnels::connectors(g, &tunnel_id).await {
        Ok(c) => {
            let (st, detail, hint) = eval_tunnel(&tunnel.status, c.len());
            d.steps.push(step(
                "tunnel",
                "Tunnel and connector",
                st,
                detail,
                hint,
                ms(t),
            ));
        }
        Err(e) => d
            .steps
            .push(err_step("tunnel", "Tunnel and connector", &e, t)),
    }

    // 3. Ingress.
    let t = Instant::now();
    if tunnel.config_src != "cloudflare" {
        d.steps.push(skipped(
            "ingress",
            "Route",
            "This tunnel is managed by a local config file, so Cloudflare holds no routes to read.",
        ));
        for (k, l) in [("dns", "DNS"), ("https", "HTTPS"), ("origin", "Origin")] {
            d.steps
                .push(skipped(k, l, "Needs a remotely managed tunnel."));
        }
        return Ok(d);
    }
    let cfg = match tunnels::get_config(g, &tunnel_id).await {
        Ok(c) => c,
        Err(e) => {
            d.steps.push(err_step("ingress", "Route", &e, t));
            return Ok(d);
        }
    };
    let Some(host) = host else {
        let rules = cfg.ingress.iter().filter(|r| !r.is_catch_all()).count();
        let ok = cfg.ingress.last().is_some_and(IngressRule::is_catch_all);
        d.steps.push(step(
            "ingress",
            "Routes",
            if ok {
                DiagStatus::Ok
            } else {
                DiagStatus::Warning
            },
            format!(
                "{rules} published route{}, {}.",
                if rules == 1 { "" } else { "s" },
                if ok {
                    "ending with a catch-all rule"
                } else {
                    "but no catch-all rule at the end"
                }
            ),
            if ok {
                "Use Diagnose on a route to test one hostname end to end."
            } else {
                "Add a catch-all rule such as http_status:404 as the last entry."
            },
            ms(t),
        ));
        return Ok(d);
    };
    let (st, detail, hint) = eval_ingress(&cfg, &host);
    d.steps
        .push(step("ingress", "Route", st, detail, hint, ms(t)));
    let Some(rule) = find_rule(&cfg, &host).cloned() else {
        for (k, l) in [("dns", "DNS"), ("https", "HTTPS"), ("origin", "Origin")] {
            d.steps
                .push(skipped(k, l, "No route matches this hostname."));
        }
        return Ok(d);
    };

    // 4. DNS: Cloudflare's records first, then what public DNS returns for the name.
    let t = Instant::now();
    let zones = super::list_zones(g).await.unwrap_or_default();
    let zone = zonematch::match_zones(&host, &zones).into_iter().next();
    let mut public_ips: Vec<IpAddr> = vec![];
    let mut dns_ok = false;
    match zone {
        None => d.steps.push(step(
            "dns",
            "DNS",
            DiagStatus::Unknown,
            format!("No zone in this account covers {host}."),
            "The record cannot be read. Check the account selector.",
            ms(t),
        )),
        Some(z) => match dnsops::by_name(g, &z.id, &host).await {
            Err(e) => d.steps.push(err_step("dns", "DNS", &e, t)),
            Ok(records) => {
                let (mut st, mut detail, hint) = eval_dns(&records, &host, &tunnel_id);
                dns_ok = st == DiagStatus::Ok;
                // Resolution from this server. A proxied name answers with Cloudflare addresses,
                // not with the CNAME, so a missing CNAME in public DNS is expected and not an error.
                match tokio::time::timeout(
                    CONNECT_TIMEOUT,
                    tokio::net::lookup_host((host.as_str(), 443)),
                )
                .await
                {
                    Ok(Ok(it)) => {
                        let all: Vec<IpAddr> = it.map(|a| a.ip()).collect();
                        public_ips = all.iter().copied().filter(|ip| is_public_ip(*ip)).collect();
                        if all.is_empty() {
                            detail.push_str(" Public DNS returned no address yet.");
                            if st == DiagStatus::Ok {
                                st = DiagStatus::Warning;
                            }
                        } else if public_ips.len() != all.len() {
                            detail.push_str(
                                " Some answers were private or reserved addresses and are ignored.",
                            );
                        } else {
                            detail.push_str(&format!(
                                " Public DNS answers with {} address{}.",
                                all.len(),
                                if all.len() == 1 { "" } else { "es" }
                            ));
                        }
                    }
                    _ => {
                        detail.push_str(" Public DNS did not answer from this server in time.");
                        if st == DiagStatus::Ok {
                            st = DiagStatus::Warning;
                        }
                    }
                }
                d.steps.push(step("dns", "DNS", st, detail, hint, ms(t)));
            }
        },
    }

    // 5. HTTPS: only for a hostname that the data above shows is a proxied tunnel hostname.
    if dns_ok && !public_ips.is_empty() {
        let t = Instant::now();
        let (st, detail, hint) = https_probe(&host, public_ips[0]).await;
        d.steps
            .push(step("https", "HTTPS", st, detail, hint, ms(t)));
    } else {
        d.steps.push(skipped("https", "HTTPS", "Skipped: the hostname is not confirmed as a proxied CNAME to this tunnel that resolves to a public address."));
    }

    // 6. Origin: TCP only, and only for an origin the operator allowlisted for this account.
    let t = Instant::now();
    let allow: Vec<(String, String, u16)> = g
        .app
        .cfg
        .ssh_targets
        .iter()
        .map(|s| (s.account.clone(), s.host.clone(), s.port))
        .collect();
    match allowed_origin(&g.account, &rule.service, &allow) {
        None => d.steps.push(step("origin", "Origin", DiagStatus::Skipped, "Not testable from FlareArc. The origin is reached by cloudflared, usually from another network.", "The operator can allow a specific host and port in SSH_ALLOWED_TARGETS to enable a TCP check from this server.", 0)),
        Some((h, p)) => match resolve_checked(&h, p).await {
            Err(m) => d.steps.push(step("origin", "Origin", DiagStatus::Unknown, m, "", ms(t))),
            Ok(addr) => match tokio::time::timeout(CONNECT_TIMEOUT, tokio::net::TcpStream::connect(addr)).await {
                Ok(Ok(_)) => d.steps.push(step("origin", "Origin", DiagStatus::Ok, format!("TCP port {p} accepts connections from FlareArc's server."), "This shows the port is open, not that the application is healthy.", ms(t))),
                _ => d.steps.push(step("origin", "Origin", DiagStatus::Warning, format!("TCP port {p} did not accept a connection from FlareArc's server."), "cloudflared may still reach it from its own network.", ms(t))),
            },
        },
    }
    Ok(d)
}

/// HEAD (then GET if HEAD is not allowed) over verified TLS, connecting only to `ip`, with no
/// redirects, cookies or credentials, and at most 16 KiB of body read.
async fn https_probe(host: &str, ip: IpAddr) -> (DiagStatus, String, String) {
    let client = match reqwest::Client::builder()
        .resolve(host, SocketAddr::new(ip, 443))
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(PROBE_TIMEOUT)
        .user_agent(format!("FlareArc-diagnose/{}", crate::version::current()))
        .build()
    {
        Ok(c) => c,
        Err(_) => {
            return (
                DiagStatus::Unknown,
                "Could not prepare the HTTPS check.".into(),
                String::new(),
            )
        }
    };
    let url = format!("https://{host}/");
    let mut resp = match client.head(&url).send().await {
        Ok(r) if matches!(r.status().as_u16(), 405 | 501) => match client.get(&url).send().await {
            Ok(r) => r,
            Err(e) => return probe_error(&e),
        },
        Ok(r) => r,
        Err(e) => return probe_error(&e),
    };
    let status = resp.status().as_u16();
    let loc = resp
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .and_then(location_host);
    // Drain a bounded amount so the connection ends cleanly; the body is never kept.
    let mut read = 0usize;
    while read < MAX_BODY {
        match resp.chunk().await {
            Ok(Some(c)) => read += c.len(),
            _ => break,
        }
    }
    classify_http(status, loc.as_deref())
}

fn probe_error(e: &reqwest::Error) -> (DiagStatus, String, String) {
    if e.is_timeout() {
        (
            DiagStatus::Failed,
            "The HTTPS request timed out.".into(),
            "The hostname did not answer within 8 seconds.".into(),
        )
    } else if e.is_connect() {
        (
            DiagStatus::Failed,
            "Could not connect to the hostname over HTTPS (connection or TLS error).".into(),
            "Check the zone's SSL/TLS mode and that the hostname is proxied.".into(),
        )
    } else {
        (
            DiagStatus::Failed,
            "The HTTPS request failed.".into(),
            String::new(),
        )
    }
}
