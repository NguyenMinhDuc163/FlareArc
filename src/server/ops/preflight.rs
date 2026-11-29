//! Permission preflight for Quick Deploy. Reads only: it never creates, changes or deletes
//! anything on Cloudflare. The result is a snapshot; the deploy re-reads what it needs.

use super::{access, dns as dnsops, tunnels};
use crate::logic::preflight::{
    access_check, check, classify_error, dns_check, ingress_check, summarize, write_status,
};
use crate::logic::{deploy as plan, ingress, validate, zonematch};
use crate::model::*;
use crate::server::guard::Guard;
use std::future::Future;
use std::time::Duration;

const READ_TIMEOUT: Duration = Duration::from_secs(8);

async fn timed<T>(f: impl Future<Output = Result<T, AppError>>) -> Result<T, AppError> {
    tokio::time::timeout(READ_TIMEOUT, f)
        .await
        .unwrap_or_else(|_| {
            Err(AppError::Upstream(
                "Cloudflare did not answer in time.".into(),
            ))
        })
}

fn from_err(key: &str, label: &str, e: &AppError) -> PreflightCheck {
    let (st, detail) = classify_error(e);
    check(key, label, st, detail)
}

fn permission(g: &Guard, key: &str, label: &str, read: &[&str], write: &[&str]) -> PreflightCheck {
    let (st, detail) = write_status(&g.authed.scopes, g.authed.scopes_known, read, write);
    check(key, label, st, detail)
}

pub async fn deploy(g: &Guard, input: DeployInput) -> Result<Preflight, AppError> {
    let mut checks = Vec::new();

    // Session and account come from the server's own state; no request needed.
    checks.push(check(
        "session",
        "Cloudflare session",
        CheckStatus::Ready,
        if g.authed.scopes_known {
            "Signed in. Access renews automatically while the refresh token is valid."
        } else {
            "Signed in."
        },
    ));
    checks.push(check(
        "account",
        "Account",
        CheckStatus::Ready,
        format!(
            "Working in {}.",
            g.authed
                .accounts
                .iter()
                .find(|a| a.id == g.account)
                .map(|a| a.name.as_str())
                .unwrap_or("the selected account")
        ),
    ));

    // Input that can never work is an input error, not a finding.
    let hostname = zonematch::normalize_host(&input.hostname, false).map_err(AppError::Invalid)?;
    if hostname.starts_with("*.") {
        return Err(AppError::Invalid(
            "Quick Deploy publishes one exact hostname, not a wildcard.".into(),
        ));
    }
    let service = ingress::service_url(&input.protocol, &input.origin_host, input.origin_port)
        .map_err(AppError::Invalid)?;

    // Zone: GET it (also proves it belongs to this account) and confirm the hostname is inside.
    let zone = match g.zone(&input.zone_id).await {
        Ok(z) if validate::in_zone(&hostname, &z.name) => {
            checks.push(check(
                "zone",
                "Zone",
                CheckStatus::Ready,
                format!("{hostname} is inside {}.", z.name),
            ));
            Some(z)
        }
        Ok(z) => {
            checks.push(check(
                "zone",
                "Zone",
                CheckStatus::Conflict,
                format!(
                    "{hostname} is not inside the zone {}. Pick the zone that covers it.",
                    z.name
                ),
            ));
            None
        }
        Err(e) => {
            checks.push(from_err("zone", "Zone", &e));
            None
        }
    };

    // Write permissions the plan needs, judged from the scopes Cloudflare reported.
    let creating = input.tunnel_id.is_none();
    checks.push(permission(
        g,
        "perm_tunnel",
        if creating {
            "Create tunnel and edit routes"
        } else {
            "Edit tunnel routes"
        },
        &["argotunnel.read"],
        &["argotunnel.write"],
    ));
    checks.push(permission(
        g,
        "perm_dns",
        "Write DNS records",
        &["dns.read"],
        &["dns.write"],
    ));
    if input.protect {
        checks.push(permission(
            g,
            "perm_access",
            "Create Access application and policy",
            &["access.read"],
            &["access.write"],
        ));
    } else {
        checks.push(check(
            "perm_access",
            "Access protection",
            CheckStatus::NotRequired,
            "This service is deployed without Access.",
        ));
    }

    // Read the live state concurrently: at most four requests, each with a timeout.
    let tid = input.tunnel_id.clone();
    let zone_id = zone.as_ref().map(|z| z.id.clone());
    let (tunnel_res, cfg_res, dns_res, apps_res) = tokio::join!(
        async {
            match &tid {
                Some(id) => Some(timed(tunnels::get(g, id)).await),
                None => None,
            }
        },
        async {
            match &tid {
                Some(id) => Some(timed(tunnels::get_config(g, id)).await),
                None => None,
            }
        },
        async {
            match &zone_id {
                Some(z) => Some(timed(dnsops::by_name(g, z, &hostname)).await),
                None => None,
            }
        },
        async {
            if input.protect {
                Some(timed(access::list_apps(g)).await)
            } else {
                None
            }
        },
    );

    match tunnel_res {
        None => checks.push(check(
            "tunnel",
            "Tunnel",
            CheckStatus::Ready,
            "A new tunnel will be created. It needs a connector before traffic flows.",
        )),
        Some(Ok(t)) if t.config_src != "cloudflare" => checks.push(check(
            "tunnel",
            "Tunnel",
            CheckStatus::Conflict,
            format!(
                "\"{}\" is managed locally. Choose a remotely managed tunnel or create a new one.",
                t.name
            ),
        )),
        Some(Ok(t)) => checks.push(check(
            "tunnel",
            "Tunnel",
            CheckStatus::Ready,
            format!("\"{}\" is remotely managed (status: {}).", t.name, t.status),
        )),
        Some(Err(e)) => checks.push(from_err("tunnel", "Tunnel", &e)),
    }
    match cfg_res {
        None => checks.push(check(
            "ingress",
            "Route",
            CheckStatus::NotRequired,
            "A new tunnel has no routes yet.",
        )),
        Some(Ok(cfg)) => {
            let (st, d) = ingress_check(&cfg, &hostname, &service);
            checks.push(check("ingress", "Route", st, d));
        }
        Some(Err(e)) => checks.push(from_err("ingress", "Route", &e)),
    }
    match dns_res {
        None => checks.push(check(
            "dns",
            "DNS record",
            CheckStatus::NotRequired,
            "Skipped because the zone could not be confirmed.",
        )),
        Some(Ok(records)) => {
            let (st, d) = dns_check(
                &records,
                &hostname,
                input.tunnel_id.as_deref(),
                input.replace_conflicting_dns,
            );
            checks.push(check("dns", "DNS record", st, d));
        }
        Some(Err(e)) => checks.push(from_err("dns", "DNS record", &e)),
    }
    match apps_res {
        None => checks.push(check(
            "access",
            "Access overlap",
            CheckStatus::NotRequired,
            "Access protection is off.",
        )),
        Some(Ok(apps)) => {
            let covering = apps
                .iter()
                .find(|a| {
                    a.destinations.iter().any(|d| {
                        d.split('/')
                            .next()
                            .is_some_and(|h| h.eq_ignore_ascii_case(&hostname))
                    })
                })
                .map(|a| a.name.as_str());
            let (st, d) = access_check(covering);
            checks.push(check("access", "Access overlap", st, d));
        }
        Some(Err(e)) => checks.push(from_err("access", "Access overlap", &e)),
    }

    // The same validation the deploy runs, so the user learns about bad input here.
    if let Some(z) = &zone {
        if let Err(m) = plan::validate_input(
            DeployInput {
                hostname: hostname.clone(),
                ..input.clone()
            },
            &z.name,
        ) {
            checks.push(check("input", "Form", CheckStatus::Conflict, m));
        }
    }
    Ok(summarize(checks))
}
