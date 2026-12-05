//! Remote Access orchestration. Cloudflare remains the inventory and source of truth.

use super::{access, dns, id_arg, s, tunnels};
use crate::logic::remote_access as logic;
use crate::model::*;
use crate::server::guard::Guard;
use futures_util::stream::{self, StreamExt};
use ipnet::IpNet;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::net::{IpAddr, Ipv4Addr};

struct MutationGuard {
    app: crate::server::AppState,
    key: String,
}
impl MutationGuard {
    fn acquire(g: &Guard, suffix: &str) -> Result<Self, AppError> {
        let key = format!("{}:{suffix}", g.account);
        let mut locks = g.app.remote_mutations.lock().map_err(|_| {
            AppError::Internal("Remote Access mutation lock is unavailable.".into())
        })?;
        if !locks.insert(key.clone()) {
            return Err(AppError::Conflict("Another Remote Access change for this device is still running. Wait for it to finish, then recheck.".into()));
        }
        drop(locks);
        Ok(Self {
            app: g.app.clone(),
            key,
        })
    }
}
impl Drop for MutationGuard {
    fn drop(&mut self) {
        if let Ok(mut locks) = self.app.remote_mutations.lock() {
            locks.remove(&self.key);
        }
    }
}

fn account_path(g: &Guard, suffix: &str) -> String {
    format!("/accounts/{}/{suffix}", g.account)
}

fn resource(
    key: impl Into<String>,
    kind: &str,
    label: impl Into<String>,
    action: RemoteAction,
    detail: impl Into<String>,
    id: Option<String>,
) -> PlannedResource {
    PlannedResource {
        key: key.into(),
        kind: kind.into(),
        label: label.into(),
        action,
        detail: detail.into(),
        resource_id: id,
    }
}

fn method_from_code(code: &str, host: String, port: u16) -> Option<RemoteMethodInput> {
    let (protocol, mode, local_port) = match code {
        "rdp-browser" => (RemoteProtocol::Rdp, RemoteMode::Browser, 3390),
        "rdp-native" => (RemoteProtocol::Rdp, RemoteMode::Native, 3390),
        "ssh-browser" => (RemoteProtocol::Ssh, RemoteMode::Browser, 2222),
        "ssh-native" => (RemoteProtocol::Ssh, RemoteMode::Native, 2222),
        "vnc-browser" => (RemoteProtocol::Vnc, RemoteMode::Browser, 5901),
        "vnc-native" => (RemoteProtocol::Vnc, RemoteMode::Native, 5901),
        _ => return None,
    };
    Some(RemoteMethodInput {
        protocol,
        mode,
        hostname: host,
        origin_port: port,
        local_port,
        username: String::new(),
    })
}

fn raw_domain(app: &Value) -> String {
    s(app, "domain")
        .or_else(|| {
            app.pointer("/destinations/0/uri")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or_default()
}

fn app_policy_ids(app: &Value) -> Vec<String> {
    app.get("policies")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|p| p.get("id").and_then(Value::as_str).map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

async fn raw_inventory(
    g: &Guard,
) -> Result<
    (
        Vec<Tunnel>,
        Vec<Value>,
        Vec<Value>,
        Vec<PrivateRoute>,
        Vec<VirtualNetwork>,
    ),
    AppError,
> {
    let apps_path = account_path(g, "access/apps");
    let targets_path = account_path(g, "infrastructure/targets");
    let (tunnels_r, apps_r, targets_r, routes_r, vnets_r) = tokio::join!(
        tunnels::list(g),
        g.app.cf.get_all(g.az(), &apps_path, &[]),
        g.app.cf.get_all(g.az(), &targets_path, &[]),
        tunnels::routes(g),
        tunnels::virtual_networks(g),
    );
    let tunnels = tunnels_r?;
    let apps = apps_r.map_err(|e| g.map(e))?;
    // Targets, private routes and VNETs are optional for published methods. A missing Zero Trust
    // scope must not hide working SSH/VNC/native RDP devices.
    let targets = targets_r.unwrap_or_default();
    let routes = routes_r.unwrap_or_default();
    let vnets = vnets_r.unwrap_or_default();
    Ok((tunnels, apps, targets, routes, vnets))
}

fn target_parts(v: &Value) -> Option<(String, String, String, String)> {
    let id = s(v, "id")?;
    let hostname = s(v, "hostname")?;
    let ip = s(v.pointer("/ip/ipv4")?, "ip_addr")?;
    let vnet = s(v.pointer("/ip/ipv4")?, "virtual_network_id").unwrap_or_default();
    Some((id, hostname, ip, vnet))
}

fn route_for<'a>(routes: &'a [PrivateRoute], ip: Ipv4Addr, vnet: &str) -> Option<&'a PrivateRoute> {
    routes
        .iter()
        .filter(|r| r.virtual_network_id.as_deref().unwrap_or("") == vnet)
        .filter_map(|r| {
            r.network
                .parse::<IpNet>()
                .ok()
                .filter(|n| n.contains(&IpAddr::V4(ip)))
                .map(|n| (n.prefix_len(), r))
        })
        .max_by_key(|(p, _)| *p)
        .map(|(_, r)| r)
}

fn fingerprint(input: &RemoteAccessInput) -> String {
    let encoded = serde_json::to_vec(input).unwrap_or_default();
    let mut h = 0xcbf29ce484222325u64;
    for b in encoded {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

pub async fn preview(g: &Guard, input: RemoteAccessInput) -> Result<RemoteAccessPlan, AppError> {
    let zone = g.zone(&input.zone_id).await?;
    if zone.status != "active" {
        return Err(AppError::Conflict(format!(
            "Zone {} is not active.",
            zone.name
        )));
    }
    let input = logic::normalize(input, &zone, &g.account).map_err(AppError::Invalid)?;
    let group = input.group_id.clone().unwrap_or_default();
    let (all_tunnels, apps, targets, routes, vnets) = raw_inventory(g).await?;
    let selected = input
        .tunnel_id
        .as_deref()
        .and_then(|id| all_tunnels.iter().find(|t| t.id == id));
    if input.tunnel_id.is_some() && selected.is_none() {
        return Err(AppError::NotFound(
            "Selected tunnel was not found in this account.".into(),
        ));
    }
    if selected.is_some_and(|t| t.config_src != "cloudflare") {
        return Err(AppError::Conflict(
            "Remote Access needs a remotely managed tunnel.".into(),
        ));
    }
    let tunnel_name = selected
        .map(|t| t.name.clone())
        .unwrap_or_else(|| input.new_tunnel_name.clone());
    let mut resources = vec![resource(
        "tunnel",
        "tunnel",
        tunnel_name.clone(),
        if selected.is_some() {
            RemoteAction::Reuse
        } else {
            RemoteAction::Create
        },
        if selected.is_some() {
            "Use the selected remotely managed tunnel."
        } else {
            "Create a remotely managed tunnel."
        },
        selected.map(|t| t.id.clone()),
    )];
    let mut risks = Vec::new();
    let mut can = true;
    for m in &input.methods {
        let code = logic::method_code(m.protocol, m.mode);
        let app_name = logic::app_marker(&group, input.os, m, &input.name);
        let app = apps
            .iter()
            .find(|a| s(a, "name").as_deref() == Some(&app_name));
        let domain_conflict = apps.iter().find(|a| {
            raw_domain(a).eq_ignore_ascii_case(&m.hostname)
                && s(a, "name").as_deref() != Some(&app_name)
        });
        if let Some(a) = domain_conflict {
            resources.push(resource(
                format!("{code}:app"),
                "access_app",
                &m.hostname,
                RemoteAction::Conflict,
                "Another Access application already covers this hostname.",
                s(a, "id"),
            ));
            can = false;
        } else {
            resources.push(resource(
                format!("{code}:app"),
                "access_app",
                &m.hostname,
                if app.is_some() {
                    RemoteAction::Update
                } else {
                    RemoteAction::Create
                },
                "Protect this method with an exact email allow policy before publication.",
                app.and_then(|a| s(a, "id")),
            ));
        }
        resources.push(resource(
            format!("{code}:policy"),
            "access_policy",
            input.emails.join(", "),
            RemoteAction::Create,
            "Allow only the confirmed email addresses.",
            None,
        ));
        let existing = dns::by_name(g, &zone.id, &m.hostname).await?;
        if existing.is_empty() {
            resources.push(resource(
                format!("{code}:dns"),
                "dns",
                &m.hostname,
                RemoteAction::Create,
                "Create a proxied DNS record after Access is protected.",
                None,
            ));
        } else {
            let wanted = if m.protocol == RemoteProtocol::Rdp && m.mode == RemoteMode::Browser {
                existing
                    .iter()
                    .find(|d| d.rtype == "A" && d.content == "240.0.0.0" && d.proxied == Some(true))
            } else {
                input.tunnel_id.as_deref().and_then(|tid| {
                    existing.iter().find(|d| {
                        d.rtype == "CNAME"
                            && d.tunnel_id.as_deref() == Some(tid)
                            && d.proxied == Some(true)
                    })
                })
            };
            if let Some(d) = wanted {
                resources.push(resource(
                    format!("{code}:dns"),
                    "dns",
                    &m.hostname,
                    RemoteAction::Reuse,
                    "The protected DNS record already matches.",
                    Some(d.id.clone()),
                ));
            } else {
                resources.push(resource(format!("{code}:dns"),"dns",&m.hostname,RemoteAction::Conflict,"A DNS record already uses this hostname. Import it or choose another hostname.",existing.first().map(|d|d.id.clone())));
                can = false;
            }
        }
        if m.protocol == RemoteProtocol::Rdp && m.mode == RemoteMode::Browser {
            let vnet = input
                .virtual_network_id
                .as_deref()
                .and_then(|id| vnets.iter().find(|v| v.id == id))
                .or_else(|| vnets.iter().find(|v| v.is_default));
            if vnet.is_none() {
                resources.push(resource(
                    format!("{code}:vnet"),
                    "vnet",
                    "Virtual network",
                    RemoteAction::Conflict,
                    "No readable default VNET is available. Create or select one in Cloudflare.",
                    None,
                ));
                can = false;
                continue;
            }
            let vnet = vnet.unwrap();
            let ip: Ipv4Addr = input
                .origin_host
                .parse()
                .map_err(|_| AppError::Invalid("Browser RDP needs an IPv4 address.".into()))?;
            if let Some(r) = route_for(&routes, ip, &vnet.id) {
                let action = if input
                    .tunnel_id
                    .as_deref()
                    .is_none_or(|tid| r.tunnel_id.as_deref() == Some(tid))
                {
                    RemoteAction::Reuse
                } else {
                    RemoteAction::Conflict
                };
                if action == RemoteAction::Conflict {
                    can = false;
                }
                resources.push(resource(
                    format!("{code}:route"),
                    "private_route",
                    r.network.clone(),
                    action,
                    "Longest-prefix route covering the target in this VNET.",
                    Some(r.id.clone()),
                ));
            } else {
                resources.push(resource(
                    format!("{code}:route"),
                    "private_route",
                    format!("{ip}/32"),
                    RemoteAction::Create,
                    "Create a host-only private route.",
                    None,
                ));
            }
            let matches: Vec<_> = targets
                .iter()
                .filter_map(target_parts)
                .filter(|(_, _, tip, tv)| tip == &ip.to_string() && tv == &vnet.id)
                .collect();
            if matches.len() > 1 {
                resources.push(resource(
                    format!("{code}:target"),
                    "target",
                    "Infrastructure target",
                    RemoteAction::Conflict,
                    "More than one target matches the same IP and VNET.",
                    None,
                ));
                can = false;
            } else if let Some((id, _, _, _)) = matches.first() {
                resources.push(resource(
                    format!("{code}:target"),
                    "target",
                    "Infrastructure target",
                    RemoteAction::Reuse,
                    "Reuse the unique target for this IP and VNET.",
                    Some(id.clone()),
                ));
            } else {
                resources.push(resource(
                    format!("{code}:target"),
                    "target",
                    "Infrastructure target",
                    RemoteAction::Create,
                    "Create one exact target with a FlareArc tag.",
                    None,
                ));
            }
            resources.push(resource(format!("{code}:gateway"),"gateway","Access Infrastructure Target is Present",if input.confirm_gateway{RemoteAction::Create}else{RemoteAction::Manual},"Account-wide network allow rule using access.target. Explicit confirmation is required.",None));
            if !input.confirm_gateway {
                risks.push("Browser RDP may need an account-wide Gateway Network Allow rule. Review and confirm its scope before creation.".into());
            }
        } else {
            resources.push(resource(
                format!("{code}:ingress"),
                "ingress",
                format!("{} → {}", m.hostname, logic::service(m, &input.origin_host)),
                RemoteAction::Create,
                "Publish the origin only after its Access application exists.",
                None,
            ));
        }
    }
    Ok(RemoteAccessPlan {
        group_id: group,
        input: input.clone(),
        zone,
        tunnel_id: selected.map(|t| t.id.clone()),
        tunnel_name,
        resources,
        risks,
        can_deploy: can,
        fingerprint: fingerprint(&input),
    })
}

async fn ensure_policy(
    g: &Guard,
    group: &str,
    m: &RemoteMethodInput,
    emails: &[String],
) -> Result<(AccessPolicy, RemoteStepState), AppError> {
    let name = logic::policy_marker(group, m);
    let all = access::list_policies(g).await?;
    let input = AccessPolicyInput {
        name: name.clone(),
        decision: "allow".into(),
        include: emails.iter().cloned().map(Selector::Email).collect(),
        exclude: vec![],
        require: vec![],
        confirm_open: false,
    };
    if let Some(p) = all.into_iter().find(|p| p.name == name) {
        let mut current: Vec<String> = p
            .include
            .iter()
            .filter_map(|s| {
                if let Selector::Email(e) = s {
                    Some(e.clone())
                } else {
                    None
                }
            })
            .collect();
        current.sort();
        let mut wanted = emails.to_vec();
        wanted.sort();
        if current == wanted && p.decision == "allow" {
            Ok((p, RemoteStepState::Reused))
        } else {
            Ok((
                access::update_policy(g, &p.id, input).await?,
                RemoteStepState::Updated,
            ))
        }
    } else {
        Ok((
            access::create_policy(g, input).await?,
            RemoteStepState::Created,
        ))
    }
}

async fn ensure_standard_app(
    g: &Guard,
    name: &str,
    m: &RemoteMethodInput,
    policy: &str,
    duration: &str,
    existing: Option<&Value>,
) -> Result<(AccessApp, RemoteStepState), AppError> {
    let app_type = match (m.protocol, m.mode) {
        (RemoteProtocol::Ssh, RemoteMode::Browser) => "ssh",
        (RemoteProtocol::Vnc, RemoteMode::Browser) => "vnc",
        _ => "self_hosted",
    };
    let input = AccessAppInput {
        name: name.into(),
        app_type: app_type.into(),
        destinations: vec![m.hostname.clone()],
        session_duration: duration.into(),
        allowed_idps: vec![],
        app_launcher_visible: true,
        auto_redirect_to_identity: false,
        policy_ids: vec![policy.into()],
    };
    if let Some(v) = existing {
        let id =
            s(v, "id").ok_or_else(|| AppError::Upstream("Access application has no id.".into()))?;
        Ok((
            access::update_app(g, &id, input).await?,
            RemoteStepState::Updated,
        ))
    } else {
        Ok((
            access::create_app(g, input).await?,
            RemoteStepState::Created,
        ))
    }
}

async fn ensure_rdp_app(
    g: &Guard,
    name: &str,
    m: &RemoteMethodInput,
    target_hostname: &str,
    policy: &str,
    duration: &str,
    existing: Option<&Value>,
) -> Result<(String, RemoteStepState), AppError> {
    let body = json!({"type":"rdp","name":name,"domain":m.hostname,"session_duration":duration,"app_launcher_visible":true,"allow_authenticate_via_warp":false,"target_criteria":[{"port":m.origin_port,"protocol":"RDP","include":{"target_attributes":{"hostname":[target_hostname]}}}],"policies":[{"id":policy,"precedence":1}]});
    let path = account_path(g, "access/apps");
    let (v, state) = if let Some(a) = existing {
        let id = id_arg("Application", &s(a, "id").unwrap_or_default())?;
        (
            g.app
                .cf
                .put(g.az(), &format!("{path}/{id}"), &body)
                .await
                .map_err(|e| g.map(e))?,
            RemoteStepState::Updated,
        )
    } else {
        (
            g.app
                .cf
                .post(g.az(), &path, &body)
                .await
                .map_err(|e| g.map(e))?,
            RemoteStepState::Created,
        )
    };
    let id = s(&v, "id").ok_or_else(|| {
        AppError::Upstream("Cloudflare accepted the RDP application but returned no id.".into())
    })?;
    Ok((id, state))
}

async fn ensure_target(
    g: &Guard,
    group: &str,
    ip: &str,
    vnet: &str,
    targets: &[Value],
) -> Result<(String, String, RemoteStepState), AppError> {
    let hostname = format!("remote-{group}");
    let same: Vec<_> = targets
        .iter()
        .filter_map(target_parts)
        .filter(|(_, _, tip, tv)| tip == ip && tv == vnet)
        .collect();
    if same.len() > 1 {
        return Err(AppError::Conflict(
            "Multiple Infrastructure Targets use this IP and VNET.".into(),
        ));
    }
    if let Some((id, h, _, _)) = same.first() {
        if h != &hostname {
            return Err(AppError::Conflict("This IP and VNET are already assigned to another Infrastructure Target. Import that target or choose another address.".into()));
        }
        return Ok((id.clone(), h.clone(), RemoteStepState::Reused));
    }
    if targets
        .iter()
        .filter_map(target_parts)
        .any(|(_, h, _, _)| h == hostname)
    {
        return Err(AppError::Conflict(
            "The generated target hostname is already used by another target.".into(),
        ));
    }
    let v=g.app.cf.post(g.az(),&account_path(g,"infrastructure/targets"),&json!({"hostname":hostname,"ip":{"ipv4":{"ip_addr":ip,"virtual_network_id":vnet}},"tags":{"flarearc.remote":group}})).await.map_err(|e|g.map(e))?;
    Ok((
        s(&v, "id")
            .ok_or_else(|| AppError::Upstream("Target created but no id was returned.".into()))?,
        hostname,
        RemoteStepState::Created,
    ))
}

async fn ensure_gateway(
    g: &Guard,
    confirm: bool,
) -> Result<(Option<String>, RemoteStepState, String), AppError> {
    let path = account_path(g, "gateway/rules");
    let rules = g
        .app
        .cf
        .get_all(g.az(), &path, &[])
        .await
        .map_err(|e| g.map(e))?;
    if let Some(r) = rules.iter().find(|r| {
        s(r, "action").as_deref() == Some("allow")
            && r.get("filters")
                .and_then(Value::as_array)
                .is_some_and(|a| a.iter().any(|v| v == "l4"))
            && s(r, "traffic").is_some_and(|v| v.trim() == "access.target")
            && r.pointer("/rule_settings/check_session/enforce")
                .and_then(Value::as_bool)
                != Some(true)
    }) {
        return Ok((s(r,"id"),RemoteStepState::Reused,"Existing Gateway rule allows Access infrastructure targets without enforcing a client session.".into()));
    }
    if !confirm {
        return Ok((None,RemoteStepState::NeedsAction,"Review and confirm the account-wide Gateway rule, or create it in the Zero Trust dashboard.".into()));
    }
    let v=g.app.cf.post(g.az(),&path,&json!({"name":"FlareArc Remote — Access targets","description":"Allow routing to targets protected by Access applications","action":"allow","enabled":true,"filters":["l4"],"traffic":"access.target","rule_settings":{"check_session":{"enforce":false}}})).await.map_err(|e|g.map(e))?;
    Ok((
        s(&v, "id"),
        RemoteStepState::Created,
        "Created the confirmed account-wide Gateway Network Allow rule.".into(),
    ))
}

async fn ensure_dns(
    g: &Guard,
    zone: &ZoneInfo,
    m: &RemoteMethodInput,
    tunnel: &str,
    group: &str,
) -> Result<(String, RemoteStepState), AppError> {
    let rows = dns::by_name(g, &zone.id, &m.hostname).await?;
    if m.protocol == RemoteProtocol::Rdp && m.mode == RemoteMode::Browser {
        if let Some(r) = rows
            .iter()
            .find(|r| r.rtype == "A" && r.content == "240.0.0.0" && r.proxied == Some(true))
        {
            return Ok((r.id.clone(), RemoteStepState::Reused));
        }
        if !rows.is_empty() {
            return Err(AppError::Conflict(format!(
                "{} already has a conflicting DNS record.",
                m.hostname
            )));
        }
        let r = dns::create(
            g,
            &zone.id,
            DnsInput {
                rtype: "A".into(),
                name: m.hostname.clone(),
                content: "240.0.0.0".into(),
                ttl: 1,
                proxied: true,
                comment: format!("{}:{group}", logic::MARKER),
                ..Default::default()
            },
        )
        .await?;
        return Ok((r.id, RemoteStepState::Created));
    }
    if !rows.is_empty()
        && !rows
            .iter()
            .any(|r| r.rtype == "CNAME" && r.tunnel_id.as_deref() == Some(tunnel))
    {
        return Err(AppError::Conflict(format!(
            "{} already has a conflicting DNS record.",
            m.hostname
        )));
    }
    let o = dns::publish_tunnel_cname(g, &zone.id, &m.hostname, tunnel, false).await?;
    Ok((
        o.record_id.unwrap_or_default(),
        if o.action == "created" {
            RemoteStepState::Created
        } else {
            RemoteStepState::Reused
        },
    ))
}

pub async fn deploy(g: &Guard, input: RemoteAccessInput) -> Result<RemoteAccessReport, AppError> {
    let plan = preview(g, input).await?;
    if !plan.can_deploy {
        return Err(AppError::Conflict(
            "Resolve the conflicts in the preview before deploying.".into(),
        ));
    }
    let _mutation = MutationGuard::acquire(g, &plan.group_id)?;
    let mut report = RemoteAccessReport {
        group_id: plan.group_id.clone(),
        ok: false,
        steps: vec![],
        device: None,
    };
    let tunnel = if let Some(id) = &plan.tunnel_id {
        tunnels::get(g, id).await?
    } else {
        tunnels::create(g, &plan.tunnel_name).await?
    };
    report.steps.push(RemoteReportStep {
        key: "tunnel".into(),
        label: tunnel.name.clone(),
        state: if plan.tunnel_id.is_some() {
            RemoteStepState::Reused
        } else {
            RemoteStepState::Created
        },
        detail: "Remotely managed tunnel selected.".into(),
        resource_id: Some(tunnel.id.clone()),
    });
    let apps_path = account_path(g, "access/apps");
    let mut apps = g
        .app
        .cf
        .get_all(g.az(), &apps_path, &[])
        .await
        .map_err(|e| g.map(e))?;
    let targets_path = account_path(g, "infrastructure/targets");
    let mut targets = g
        .app
        .cf
        .get_all(g.az(), &targets_path, &[])
        .await
        .unwrap_or_default();
    let mut routes = tunnels::routes(g).await.unwrap_or_default();
    let vnets = tunnels::virtual_networks(g).await.unwrap_or_default();
    for m in &plan.input.methods {
        let code = logic::method_code(m.protocol, m.mode);
        let name = logic::app_marker(&plan.group_id, plan.input.os, m, &plan.input.name);
        let (policy, pstate) = ensure_policy(g, &plan.group_id, m, &plan.input.emails).await?;
        report.steps.push(RemoteReportStep {
            key: format!("{code}:policy"),
            label: policy.name.clone(),
            state: pstate,
            detail: "Exact email Allow policy verified.".into(),
            resource_id: Some(policy.id.clone()),
        });
        let existing = apps
            .iter()
            .find(|a| s(a, "name").as_deref() == Some(&name))
            .cloned();
        let mut vnet_id = None;
        let mut target_id = None;
        let app_id;
        if m.protocol == RemoteProtocol::Rdp && m.mode == RemoteMode::Browser {
            let vnet = plan
                .input
                .virtual_network_id
                .as_deref()
                .and_then(|id| vnets.iter().find(|v| v.id == id))
                .or_else(|| vnets.iter().find(|v| v.is_default))
                .ok_or_else(|| {
                    AppError::Conflict("No default or selected VNET is available.".into())
                })?;
            vnet_id = Some(vnet.id.clone());
            let ip: Ipv4Addr = plan
                .input
                .origin_host
                .parse()
                .map_err(|_| AppError::Invalid("Browser RDP needs IPv4.".into()))?;
            let route = route_for(&routes, ip, &vnet.id).cloned();
            let route_state;
            if let Some(r) = route {
                if r.tunnel_id.as_deref() != Some(&tunnel.id) {
                    return Err(AppError::Conflict(
                        "The longest-prefix route for this target uses another tunnel.".into(),
                    ));
                }
                route_state = RemoteStepState::Reused;
            } else {
                tunnels::create_route(
                    g,
                    PrivateRouteInput {
                        network: format!("{ip}/32"),
                        tunnel_id: tunnel.id.clone(),
                        comment: format!("{}:{}", logic::MARKER, plan.group_id),
                        virtual_network_id: Some(vnet.id.clone()),
                    },
                )
                .await?;
                routes = tunnels::routes(g).await?;
                route_state = RemoteStepState::Created;
            }
            report.steps.push(RemoteReportStep {
                key: format!("{code}:route"),
                label: format!("{ip}/32"),
                state: route_state,
                detail: "Host-only route verified in the selected VNET.".into(),
                resource_id: route_for(&routes, ip, &vnet.id).map(|r| r.id.clone()),
            });
            let (tid, target_host, tstate) =
                ensure_target(g, &plan.group_id, &ip.to_string(), &vnet.id, &targets).await?;
            target_id = Some(tid.clone());
            report.steps.push(RemoteReportStep {
                key: format!("{code}:target"),
                label: target_host.clone(),
                state: tstate,
                detail: "Unique Infrastructure Target verified.".into(),
                resource_id: Some(tid),
            });
            let (id, astate) = ensure_rdp_app(
                g,
                &name,
                m,
                &target_host,
                &policy.id,
                &plan.input.session_duration,
                existing.as_ref(),
            )
            .await?;
            app_id = id;
            report.steps.push(RemoteReportStep {
                key: format!("{code}:app"),
                label: m.hostname.clone(),
                state: astate,
                detail: "Browser RDP application and target criteria verified.".into(),
                resource_id: Some(app_id.clone()),
            });
            let (did, dstate) = ensure_dns(g, &plan.zone, m, &tunnel.id, &plan.group_id).await?;
            report.steps.push(RemoteReportStep {
                key: format!("{code}:dns"),
                label: m.hostname.clone(),
                state: dstate,
                detail: "Proxied RDP placeholder DNS verified.".into(),
                resource_id: Some(did),
            });
            let (gid, gstate, detail) = ensure_gateway(g, plan.input.confirm_gateway).await?;
            report.steps.push(RemoteReportStep {
                key: format!("{code}:gateway"),
                label: "Access Infrastructure Target".into(),
                state: gstate,
                detail,
                resource_id: gid,
            });
        } else {
            let (a, astate) = ensure_standard_app(
                g,
                &name,
                m,
                &policy.id,
                &plan.input.session_duration,
                existing.as_ref(),
            )
            .await?;
            app_id = a.id.clone();
            report.steps.push(RemoteReportStep {
                key: format!("{code}:app"),
                label: m.hostname.clone(),
                state: astate,
                detail: "Access application verified before publication.".into(),
                resource_id: Some(a.id),
            });
            let cfg = tunnels::get_config(g, &tunnel.id).await?;
            let wanted = logic::service(m, &plan.input.origin_host);
            if let Some(r) = cfg
                .ingress
                .iter()
                .find(|r| r.hostname.as_deref() == Some(&m.hostname) && r.path.is_none())
            {
                if r.service != wanted {
                    return Err(AppError::Conflict(format!(
                        "{} already routes to another origin.",
                        m.hostname
                    )));
                }
                report.steps.push(RemoteReportStep {
                    key: format!("{code}:ingress"),
                    label: m.hostname.clone(),
                    state: RemoteStepState::Reused,
                    detail: "Published route already matches.".into(),
                    resource_id: None,
                });
            } else {
                tunnels::save_ingress(
                    g,
                    &tunnel.id,
                    cfg.version,
                    IngressOp::Upsert {
                        replace: None,
                        rule: IngressRule {
                            hostname: Some(m.hostname.clone()),
                            path: None,
                            service: wanted,
                            origin_request: None,
                            extra: Default::default(),
                        },
                    },
                    None,
                )
                .await?;
                report.steps.push(RemoteReportStep {
                    key: format!("{code}:ingress"),
                    label: m.hostname.clone(),
                    state: RemoteStepState::Created,
                    detail: "Published route created after Access protection.".into(),
                    resource_id: None,
                });
            }
            let (did, dstate) = ensure_dns(g, &plan.zone, m, &tunnel.id, &plan.group_id).await?;
            report.steps.push(RemoteReportStep {
                key: format!("{code}:dns"),
                label: m.hostname.clone(),
                state: dstate,
                detail: "Proxied tunnel CNAME verified.".into(),
                resource_id: Some(did),
            });
        }
        apps = g
            .app
            .cf
            .get_all(g.az(), &apps_path, &[])
            .await
            .map_err(|e| g.map(e))?;
        targets = g
            .app
            .cf
            .get_all(g.az(), &targets_path, &[])
            .await
            .unwrap_or_default();
        let _ = (app_id, target_id, vnet_id);
    }
    report.ok = !report
        .steps
        .iter()
        .any(|s| matches!(s.state, RemoteStepState::Failed | RemoteStepState::Unknown));
    report.device = list(g)
        .await?
        .into_iter()
        .find(|d| d.group_id == report.group_id);
    Ok(report)
}

pub async fn list(g: &Guard) -> Result<Vec<RemoteDevice>, AppError> {
    let (tuns, apps, targets, routes, _vnets) = raw_inventory(g).await?;
    let mut groups: BTreeMap<String, RemoteDevice> = BTreeMap::new();
    let services = if apps.iter().any(|app| {
        !raw_domain(app).is_empty()
            && (logic::parse_marker(&s(app, "name").unwrap_or_default()).is_some()
                || matches!(
                    s(app, "type").as_deref(),
                    Some("self_hosted" | "ssh" | "vnc")
                ))
    }) {
        tunnel_services(g, &tuns).await
    } else {
        HashMap::new()
    };
    let tunmap: HashMap<String, Tunnel> = tuns.into_iter().map(|t| (t.id.clone(), t)).collect();
    for app in apps {
        let name = s(&app, "name").unwrap_or_default();
        let parsed = logic::parse_marker(&name);
        let managed = parsed.is_some();
        let (group, os, mut code, label) = parsed.unwrap_or_else(|| {
            let id = s(&app, "id").unwrap_or_default();
            (
                format!("import-{}", id.chars().take(12).collect::<String>()),
                RemoteOs::Unknown,
                match s(&app, "type").as_deref() {
                    Some("rdp") => "rdp-browser",
                    Some("ssh") => "ssh-browser",
                    Some("vnc") => "vnc-browser",
                    _ => "unknown",
                }
                .into(),
                name.clone(),
            )
        });
        let host = raw_domain(&app);
        if host.is_empty() {
            continue;
        }
        let discovered = services.get(&host).cloned();
        if code == "unknown" && s(&app, "type").as_deref() == Some("self_hosted") {
            code = match discovered.as_ref().map(|(_, service)| service.as_str()) {
                Some(service) if service.starts_with("rdp://") => "rdp-native",
                Some(service) if service.starts_with("ssh://") => "ssh-native",
                Some(service) if service.starts_with("vnc://") => "vnc-native",
                _ => "unknown",
            }
            .into();
        }
        if code == "unknown" {
            continue;
        }
        let port = app
            .pointer("/target_criteria/0/port")
            .and_then(Value::as_u64)
            .map(|p| p as u16)
            .unwrap_or_else(|| {
                if code.starts_with("ssh") {
                    22
                } else if code.starts_with("vnc") {
                    5900
                } else {
                    3389
                }
            });
        let Some(method) = method_from_code(&code, host.clone(), port) else {
            continue;
        };
        let app_id = s(&app, "id");
        let policies = app_policy_ids(&app);
        let (vnet, tip, target_id) =
            if method.protocol == RemoteProtocol::Rdp && method.mode == RemoteMode::Browser {
                let th = app
                    .pointer("/target_criteria/0/include/target_attributes/hostname/0")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                targets
                    .iter()
                    .filter_map(target_parts)
                    .find(|(_, h, _, _)| h == th)
                    .map(|(id, _, ip, v)| (Some(v), ip, Some(id)))
                    .unwrap_or((None, String::new(), None))
            } else {
                (None, String::new(), None)
            };
        let route_id = if let (Ok(ip), Some(v)) = (tip.parse::<Ipv4Addr>(), vnet.as_deref()) {
            route_for(&routes, ip, v).map(|r| r.id.clone())
        } else {
            None
        };
        let (url, command) = logic::connect(&method, vnet.as_deref(), &tip);
        let tunnel = if method.mode == RemoteMode::Native || method.protocol != RemoteProtocol::Rdp
        {
            discovered.map(|(id, _)| id)
        } else {
            route_id
                .as_ref()
                .and_then(|rid| routes.iter().find(|r| &r.id == rid))
                .and_then(|r| r.tunnel_id.clone())
        };
        let t = tunnel.as_ref().and_then(|id| tunmap.get(id));
        let connected = t.is_some_and(|t| matches!(t.status.as_str(), "healthy" | "active"));
        let state = if app_id.is_none() {
            RemoteConfigState::Partial
        } else if t.is_none() {
            RemoteConfigState::Unknown
        } else if connected {
            RemoteConfigState::Ready
        } else {
            RemoteConfigState::WaitingConnector
        };
        let status = RemoteMethodStatus {
            method,
            state,
            app_id,
            policy_ids: policies,
            dns_id: None,
            route_id,
            target_id,
            virtual_network_id: vnet,
            connect_url: url,
            command,
            detail: if connected {
                "Configured. Tunnel connected; remote service not verified.".into()
            } else {
                "Configured — waiting for connector.".into()
            },
        };
        let entry = groups.entry(group.clone()).or_insert(RemoteDevice {
            group_id: group,
            name: label,
            os,
            managed,
            tunnel_id: tunnel.clone(),
            tunnel_name: t.map(|t| t.name.clone()),
            tunnel_status: t.map(|t| t.status.clone()),
            methods: vec![],
        });
        entry.methods.push(status);
    }
    Ok(groups.into_values().collect())
}

/// Reconstruct an editable form from Cloudflare's live inventory. Nothing is persisted locally;
/// resource markers only identify the group and Cloudflare remains the source of truth.
pub async fn edit_input(g: &Guard, group: &str) -> Result<RemoteAccessInput, AppError> {
    let device = list(g)
        .await?
        .into_iter()
        .find(|d| d.group_id == group)
        .ok_or_else(|| AppError::NotFound("Remote device was not found.".into()))?;
    if !device.managed {
        return Err(AppError::Conflict(
            "Imported resources must be adopted from their source modules before editing.".into(),
        ));
    }
    let (_, apps, targets, _, _) = raw_inventory(g).await?;
    let zones = super::list_zones(g).await?;
    let policies = access::list_policies(g).await?;
    let mut methods = Vec::new();
    let mut emails = Vec::new();
    let mut origin = String::new();
    let mut duration = "24h".to_string();
    for status in &device.methods {
        let mut method = status.method.clone();
        if let Some(app) = apps.iter().find(|a| {
            s(a, "name")
                .and_then(|n| logic::parse_marker(&n))
                .is_some_and(|(id, _, code, _)| {
                    id == group && code == logic::method_code(method.protocol, method.mode)
                })
        }) {
            if let Some(d) = s(app, "session_duration") {
                duration = d;
            }
            for id in app_policy_ids(app) {
                if let Some(policy) = policies.iter().find(|p| p.id == id) {
                    emails.extend(policy.include.iter().filter_map(|selector| match selector {
                        Selector::Email(email) => Some(email.clone()),
                        _ => None,
                    }));
                }
            }
            if method.protocol == RemoteProtocol::Rdp && method.mode == RemoteMode::Browser {
                let target_hostname = app
                    .pointer("/target_criteria/0/include/target_attributes/hostname/0")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                if let Some((_, _, ip, _)) = targets
                    .iter()
                    .filter_map(target_parts)
                    .find(|(_, hostname, _, _)| hostname == target_hostname)
                {
                    origin = ip;
                }
            }
        }
        if origin.is_empty() {
            if let Some(tunnel_id) = &device.tunnel_id {
                if let Ok(config) = tunnels::get_config(g, tunnel_id).await {
                    if let Some(rule) = config
                        .ingress
                        .iter()
                        .find(|r| r.hostname.as_deref() == Some(&method.hostname))
                    {
                        if let Some((_, address)) = rule.service.split_once("://") {
                            if let Some((host, port)) = address.rsplit_once(':') {
                                origin = host.to_string();
                                if let Ok(port) = port.parse() {
                                    method.origin_port = port;
                                }
                            }
                        }
                    }
                }
            }
        }
        methods.push(method);
    }
    emails.sort();
    emails.dedup();
    let zone = methods
        .first()
        .and_then(|m| {
            zones
                .iter()
                .filter(|z| crate::logic::validate::in_zone(&m.hostname, &z.name))
                .max_by_key(|z| z.name.len())
        })
        .ok_or_else(|| AppError::NotFound("No active zone covers this remote device.".into()))?;
    let same_machine = origin.eq_ignore_ascii_case("localhost");
    Ok(RemoteAccessInput {
        group_id: Some(group.to_string()),
        name: device.name,
        os: device.os,
        origin_host: origin,
        same_machine,
        emails,
        zone_id: zone.id.clone(),
        tunnel_id: device.tunnel_id,
        new_tunnel_name: String::new(),
        virtual_network_id: device
            .methods
            .iter()
            .find_map(|m| m.virtual_network_id.clone()),
        session_duration: duration,
        methods,
        confirm_gateway: false,
    })
}

async fn tunnel_services(g: &Guard, tuns: &[Tunnel]) -> HashMap<String, (String, String)> {
    // Build concrete futures with owned IDs before buffering. An async closure over
    // &Tunnel leaves the borrowed stream's lifetime too narrow for Send handlers
    // generated by both Leptos server functions and the MCP tool macros.
    let requests: Vec<_> = tuns
        .iter()
        .map(|tunnel| tunnel_ingress(g, tunnel.id.clone()))
        .collect();
    let configs = stream::iter(requests).buffered(6).collect::<Vec<_>>().await;
    let mut services = HashMap::new();
    for (id, ingress) in configs.into_iter().flatten() {
        for rule in ingress {
            if let Some(hostname) = rule.hostname {
                services
                    .entry(hostname)
                    .or_insert_with(|| (id.clone(), rule.service));
            }
        }
    }
    services
}

async fn tunnel_ingress(g: &Guard, id: String) -> Option<(String, Vec<IngressRule>)> {
    let config = tunnels::get_config(g, &id).await.ok()?;
    Some((id, config.ingress))
}

pub async fn remove_preview(g: &Guard, group: &str) -> Result<RemoteRemovePlan, AppError> {
    let devices = list(g).await?;
    let d = devices
        .into_iter()
        .find(|d| d.group_id == group)
        .ok_or_else(|| AppError::NotFound("Remote device was not found.".into()))?;
    if !d.managed {
        return Ok(RemoteRemovePlan{group_id:group.into(),resources:vec![],safe:false,detail:"Imported resources are not marked as owned by FlareArc. Remove them from their source modules after reviewing references.".into()});
    }
    let mut resources = Vec::new();
    for m in d.methods {
        let code = logic::method_code(m.method.protocol, m.method.mode);
        resources.push(resource(
            format!("{code}:dns"),
            "dns",
            m.method.hostname.clone(),
            RemoteAction::Manual,
            "Remove public DNS first.",
            m.dns_id,
        ));
        resources.push(resource(
            format!("{code}:ingress"),
            "ingress",
            m.method.hostname.clone(),
            RemoteAction::Manual,
            "Remove the published route before Access protection.",
            None,
        ));
        resources.push(resource(
            format!("{code}:app"),
            "access_app",
            m.method.hostname,
            RemoteAction::Manual,
            "Remove the method-specific Access application.",
            m.app_id,
        ));
        for id in m.policy_ids {
            resources.push(resource(
                format!("{code}:policy:{id}"),
                "access_policy",
                "Email allow policy",
                RemoteAction::Manual,
                "Delete only after the application no longer references it.",
                Some(id),
            ));
        }
    }
    Ok(RemoteRemovePlan{group_id:group.into(),resources,safe:true,detail:"Tunnel, connector, VNET, private route, Infrastructure Target and Gateway rules are kept because they may be shared.".into()})
}

pub async fn remove(g: &Guard, group: &str, confirm: bool) -> Result<RemoteAccessReport, AppError> {
    if !confirm {
        return Err(AppError::Invalid(
            "Confirm removal after reviewing the resource list.".into(),
        ));
    }
    let plan = remove_preview(g, group).await?;
    if !plan.safe {
        return Err(AppError::Conflict(plan.detail));
    }
    let _mutation = MutationGuard::acquire(g, group)?;
    let devices = list(g).await?;
    let d = devices
        .into_iter()
        .find(|d| d.group_id == group)
        .ok_or_else(|| AppError::NotFound("Remote device was not found.".into()))?;
    let zones = super::list_zones(g).await?;
    let mut steps = Vec::new();
    for m in &d.methods {
        for z in &zones {
            if crate::logic::validate::in_zone(&m.method.hostname, &z.name) {
                for rec in dns::by_name(g, &z.id, &m.method.hostname)
                    .await
                    .unwrap_or_default()
                {
                    dns::delete(g, &z.id, &rec.id).await?;
                    steps.push(RemoteReportStep {
                        key: "dns".into(),
                        label: m.method.hostname.clone(),
                        state: RemoteStepState::Updated,
                        detail: "DNS removed before protection.".into(),
                        resource_id: Some(rec.id),
                    });
                }
            }
        }
        if let Some(tid) = &d.tunnel_id {
            let cfg = tunnels::get_config(g, tid).await?;
            if let Some(r) = cfg
                .ingress
                .iter()
                .find(|r| r.hostname.as_deref() == Some(&m.method.hostname))
            {
                tunnels::save_ingress(
                    g,
                    tid,
                    cfg.version,
                    IngressOp::Delete(RuleKey {
                        hostname: r.hostname.clone().unwrap_or_default(),
                        path: r.path.clone().unwrap_or_default(),
                    }),
                    None,
                )
                .await?;
                steps.push(RemoteReportStep {
                    key: "ingress".into(),
                    label: m.method.hostname.clone(),
                    state: RemoteStepState::Updated,
                    detail: "Published route removed.".into(),
                    resource_id: None,
                });
            }
        }
        if let Some(id) = &m.app_id {
            access::delete_app(g, id).await?;
            steps.push(RemoteReportStep {
                key: "app".into(),
                label: m.method.hostname.clone(),
                state: RemoteStepState::Updated,
                detail: "Access application removed.".into(),
                resource_id: Some(id.clone()),
            });
        }
        for id in &m.policy_ids {
            if access::apps_using_policy(g, id)
                .await
                .unwrap_or_default()
                .is_empty()
            {
                let _ = access::delete_policy(g, id).await;
            }
        }
    }
    Ok(RemoteAccessReport {
        group_id: group.into(),
        ok: true,
        steps,
        device: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn longest_prefix_wins() {
        let routes = vec![
            PrivateRoute {
                id: "a".into(),
                network: "10.0.0.0/8".into(),
                tunnel_id: None,
                tunnel_name: None,
                comment: None,
                virtual_network_id: Some("v".into()),
                virtual_network_name: None,
            },
            PrivateRoute {
                id: "b".into(),
                network: "10.2.3.4/32".into(),
                tunnel_id: None,
                tunnel_name: None,
                comment: None,
                virtual_network_id: Some("v".into()),
                virtual_network_name: None,
            },
        ];
        assert_eq!(
            route_for(&routes, "10.2.3.4".parse().unwrap(), "v")
                .unwrap()
                .id,
            "b"
        );
    }
}
