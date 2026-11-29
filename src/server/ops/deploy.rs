//! Quick Deploy: tunnel -> Access -> ingress -> DNS, in that order, stopping at the first failure.

use super::{access, dns as dnsops, tunnels};
use crate::logic::dns::{plan_tunnel_cname, DnsPlan};
use crate::logic::{deploy as plan, ingress};
use crate::model::*;
use crate::server::guard::Guard;
use plan::{Reporter, StepKey};
use serde_json::json;

fn msg(e: AppError) -> String {
    e.to_string()
}

pub async fn run(g: &Guard, input: DeployInput) -> Result<DeployReport, AppError> {
    let zone = g.zone(&input.zone_id).await?;
    let input = plan::validate_input(input, &zone.name).map_err(AppError::Invalid)?;
    let service = ingress::service_url(&input.protocol, &input.origin_host, input.origin_port)
        .map_err(AppError::Invalid)?;

    // ---- preflight: only reads. Anything that would make a later step fail is reported before we change anything.
    if let Some(id) = &input.tunnel_id {
        let t = tunnels::get(g, id).await?;
        if t.config_src != "cloudflare" {
            return Err(AppError::Invalid("That tunnel is managed locally. Pick a remotely managed tunnel or create a new one.".into()));
        }
    }
    let existing_dns = dnsops::by_name(g, &zone.id, &input.hostname).await?;
    if input.tunnel_id.is_some() {
        let tid = input.tunnel_id.as_deref().unwrap_or_default();
        match plan_tunnel_cname(&existing_dns, &input.hostname, tid) {
            DnsPlan::Blocked { rtype, .. } => return Err(AppError::Conflict(format!("{} already has a {rtype} record. Remove it first; a CNAME cannot share a name.", input.hostname))),
            DnsPlan::Conflict { content, .. } if !input.replace_conflicting_dns => return Err(AppError::Conflict(format!("{} already has a CNAME pointing to {content}. Enable \"replace the existing record\" to repoint it.", input.hostname))),
            _ => {}
        }
    } else if let Some(r) = existing_dns.iter().find(|r| {
        !matches!(r.rtype.as_str(), "TXT" | "CAA")
            && !(r.rtype == "CNAME" && input.replace_conflicting_dns)
    }) {
        return Err(AppError::Conflict(format!("{} already has a {} record. Enable \"replace the existing record\" for CNAMEs, or remove it first.", input.hostname, r.rtype)));
    }
    if input.protect {
        let apps = access::list_apps(g).await?;
        if let Some(a) = apps.iter().find(|a| {
            a.destinations.iter().any(|d| {
                d.split('/')
                    .next()
                    .is_some_and(|h| h.eq_ignore_ascii_case(&input.hostname))
            })
        }) {
            return Err(AppError::Conflict(format!("An Access application (\"{}\") already covers {}. Edit it under Applications instead.", a.name, input.hostname)));
        }
    }

    // ---- run
    let mut r = Reporter::new(&input);
    let mut tunnel_id = input.tunnel_id.clone();
    let mut tunnel_name = None;
    let mut app_id = None;

    if tunnel_id.is_none() {
        match tunnels::create(g, &input.new_tunnel_name).await {
            Ok(t) => {
                r.report.tunnel_created = true;
                tunnel_name = Some(t.name.clone());
                tunnel_id = Some(t.id.clone());
                r.record(
                    StepKey::Tunnel,
                    Ok((format!("Created \"{}\"", t.name), Some(t.id))),
                );
            }
            Err(e) => r.record(StepKey::Tunnel, Err(msg(e))),
        }
    } else if let Some(id) = &tunnel_id {
        tunnel_name = tunnels::get(g, id).await.ok().map(|t| t.name);
    }

    if input.protect && r.should_run() {
        let outcome = protect(g, &input).await;
        match &outcome {
            Ok((_, id)) => app_id = id.clone(),
            Err(_) => {}
        }
        r.record(StepKey::Access, outcome.map_err(msg));
    }

    if r.should_run() {
        let tid = tunnel_id.clone().unwrap_or_default();
        let outcome = route(g, &tid, &input, &service).await;
        r.record(StepKey::Ingress, outcome.map_err(msg));
    }

    if r.should_run() {
        let tid = tunnel_id.clone().unwrap_or_default();
        let outcome = dnsops::publish_tunnel_cname(
            g,
            &zone.id,
            &input.hostname,
            &tid,
            input.replace_conflicting_dns,
        )
        .await;
        r.record(
            StepKey::Dns,
            outcome
                .map(|o| (format!("DNS record {}", o.action), o.record_id))
                .map_err(msg),
        );
    }

    let mut report = r.finish();
    report.tunnel_id = tunnel_id;
    report.tunnel_name = tunnel_name;
    report.app_id = app_id;
    Ok(report)
}

async fn protect(g: &Guard, i: &DeployInput) -> Result<(String, Option<String>), AppError> {
    let mut policy_ids = i.existing_policy_ids.clone();
    if !i.emails.is_empty() || !i.email_domains.is_empty() {
        let include = i
            .emails
            .iter()
            .cloned()
            .map(Selector::Email)
            .chain(i.email_domains.iter().cloned().map(Selector::EmailDomain))
            .collect();
        let p = access::create_policy(
            g,
            AccessPolicyInput {
                name: format!("{} allow list", i.service_name),
                decision: "allow".into(),
                include,
                ..Default::default()
            },
        )
        .await?;
        policy_ids.push(p.id);
    }
    let app_type = if i.browser_access {
        i.protocol.clone()
    } else {
        "self_hosted".into()
    };
    let app = access::create_app(
        g,
        AccessAppInput {
            name: i.service_name.clone(),
            app_type,
            destinations: vec![i.hostname.clone()],
            session_duration: i.session_duration.clone(),
            allowed_idps: vec![],
            app_launcher_visible: true,
            auto_redirect_to_identity: false,
            policy_ids,
        },
    )
    .await?;
    Ok((
        format!("Access application \"{}\" created", app.name),
        Some(app.id),
    ))
}

async fn route(
    g: &Guard,
    tunnel_id: &str,
    i: &DeployInput,
    service: &str,
) -> Result<(String, Option<String>), AppError> {
    let cfg = tunnels::get_config(g, tunnel_id).await?;
    if let Some(r) = cfg.ingress.iter().find(|r| {
        r.hostname
            .as_deref()
            .is_some_and(|h| h.eq_ignore_ascii_case(&i.hostname))
            && r.path.is_none()
    }) {
        return if r.service == service {
            Ok(("Already routed to this origin".into(), None))
        } else {
            Err(AppError::Conflict(format!(
                "{} already routes to {}. Edit it under Tunnels instead.",
                i.hostname, r.service
            )))
        };
    }
    let origin_request =
        (i.no_tls_verify && i.protocol == "https").then(|| json!({"noTLSVerify": true}));
    let rule = IngressRule {
        hostname: Some(i.hostname.clone()),
        path: None,
        service: service.to_string(),
        origin_request,
        extra: Default::default(),
    };
    tunnels::save_ingress(
        g,
        tunnel_id,
        cfg.version,
        IngressOp::Upsert {
            replace: None,
            rule,
        },
        None,
    )
    .await?;
    Ok((format!("{} -> {service}", i.hostname), None))
}
