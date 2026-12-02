use super::id_arg;
use crate::model::AppError;
use crate::server::guard::Guard;
use serde_json::{json, Value};

struct MutationLease {
    app: crate::server::AppState,
    key: String,
}

impl Drop for MutationLease {
    fn drop(&mut self) {
        if let Ok(mut active) = self.app.mail_mutations.lock() {
            active.remove(&self.key);
        }
    }
}

fn mutation(g: &Guard, action: &str) -> Result<MutationLease, AppError> {
    let key = format!("{}:{}:{action}", g.authed.sid, g.account);
    let mut active = g
        .app
        .mail_mutations
        .lock()
        .map_err(|_| AppError::Internal("Mail action guard is unavailable.".into()))?;
    if !active.insert(key.clone()) {
        return Err(AppError::RateLimited(2));
    }
    drop(active);
    Ok(MutationLease {
        app: g.app.clone(),
        key,
    })
}

fn email(s: &str) -> bool {
    if s.is_empty() || s.len() > 254 || s.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return false;
    }
    let mut parts = s.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !local.is_empty()
        && local.len() <= 64
        && !local.starts_with('.')
        && !local.ends_with('.')
        && !local.contains("..")
        && local.bytes().all(|c| {
            c.is_ascii_alphanumeric()
                || matches!(
                    c,
                    b'.' | b'!'
                        | b'#'
                        | b'$'
                        | b'%'
                        | b'&'
                        | b'\''
                        | b'*'
                        | b'+'
                        | b'-'
                        | b'/'
                        | b'='
                        | b'?'
                        | b'^'
                        | b'_'
                        | b'`'
                        | b'{'
                        | b'|'
                        | b'}'
                        | b'~'
                )
        })
        && hostname(domain)
}

fn hostname(value: &str) -> bool {
    value.len() <= 253
        && value.contains('.')
        && value.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
}
fn routing(z: &str) -> String {
    format!("/zones/{z}/email/routing")
}
fn sending(z: &str) -> String {
    format!("/zones/{z}/email/sending/subdomains")
}
fn addresses(a: &str) -> String {
    format!("/accounts/{a}/email/routing/addresses")
}

pub async fn overview(g: &Guard, zone: &str) -> Result<Value, AppError> {
    let z = g.zone(zone).await?;
    let root = routing(&z.id);
    let dns = crate::server::ops::dns::by_name(g, &z.id, &z.name).await?;
    let mx: Vec<_> = dns
        .iter()
        .filter(|r| r.rtype == "MX")
        .map(|r| json!({"content":r.content,"priority":r.priority}))
        .collect();
    let cf = &g.app.cf;
    let route_dns_path = format!("{root}/dns");
    let (route, route_dns, domains) = tokio::join!(
        cf.get_value(g.az(), &root, &[]),
        cf.get_value(g.az(), &route_dns_path, &[]),
        async {
            cf.get_all(g.az(), &sending(&z.id), &[])
                .await
                .map(Value::Array)
        },
    );
    let result = |r: Result<Value, AppError>| match r {
        Ok(value) => json!({"value":value}),
        Err(error) => json!({"error":g.map(error).to_string()}),
    };
    Ok(
        json!({"zone":z.name,"zone_status":z.status,"routing":result(route),"routing_dns":result(route_dns),"mx":mx,"sending":result(domains)}),
    )
}
pub async fn diagnose(g: &Guard, zone: &str) -> Result<Value, AppError> {
    let z = g.zone(zone).await?;
    let mut checks = vec![json!({
        "status": if z.status == "active" { "pass" } else { "error" },
        "label": "Cloudflare DNS zone",
        "detail": if z.status == "active" { "The zone is active." } else { "The zone is not active; DNS onboarding is unsafe." },
        "cta": "Review zone status"
    })];
    let mut routing_ready = false;
    match g
        .app
        .cf
        .get_value(g.az(), &routing(&z.id), &[])
        .await
    {
        Ok(settings) => {
            routing_ready = settings["status"] == "ready";
            checks.push(json!({
                "status": if routing_ready { "pass" } else { "warning" },
                "label": "Email Routing",
                "detail": format!("Cloudflare status: {}", settings["status"].as_str().unwrap_or("unknown")),
                "cta": "Open Routing"
            }));
        }
        Err(AppError::Forbidden(_)) => checks.push(json!({"status":"unknown","label":"Email Routing permission","detail":"The OAuth grant cannot read Routing settings.","cta":"Reconnect with Routing read permission"})),
        Err(error) => checks.push(json!({"status":"unknown","label":"Email Routing","detail":error.to_string(),"cta":"Refresh status"})),
    }
    match g
        .app
        .cf
        .get_value(g.az(), &format!("{}/dns", routing(&z.id)), &[])
        .await
    {
        Ok(dns) => checks.push(json!({
            "status": if routing_ready { "pass" } else { "warning" },
            "label": "Routing DNS",
            "detail": format!("Cloudflare requires {} native locked DNS records; Routing status is {}.", dns.as_array().map_or(0, Vec::len), if routing_ready { "ready" } else { "not ready" }),
            "cta": "Review MX records"
        })),
        Err(error) => checks.push(json!({"status":"unknown","label":"Routing DNS","detail":error.to_string(),"cta":"Review Routing"})),
    }
    match destinations(g).await {
        Ok(rows) => {
            let verified = rows
                .iter()
                .filter(|row| row["verified"].as_str().is_some())
                .count();
            checks.push(json!({"status":if verified>0{"pass"}else{"warning"},"label":"Verified destinations","detail":format!("{verified} of {} destinations are verified.",rows.len()),"cta":"Open Routing"}));
        }
        Err(error) => checks.push(json!({"status":"unknown","label":"Destination access","detail":error.to_string(),"cta":"Review permissions"})),
    }
    match rules(g, &z.id).await {
        Ok(rows) => {
            let enabled = rows.iter().filter(|row| row["enabled"] == true).count();
            let advanced = rows
                .iter()
                .filter(|row| !row["actions"].is_array() || !row["matchers"].is_array())
                .count();
            checks.push(json!({
                "status": if advanced == 0 { "pass" } else { "warning" },
                "label": "Routing rules",
                "detail": format!("{enabled} of {} rules enabled; {advanced} use an unfamiliar shape.", rows.len()),
                "cta": "Open Routing"
            }));
        }
        Err(error) => checks.push(json!({"status":"unknown","label":"Routing rules","detail":error.to_string(),"cta":"Review Routing permission"})),
    }
    match g.app.cf.get_all(g.az(), &sending(&z.id), &[]).await {
        Ok(domains) => {
            if domains.is_empty() {
                checks.push(json!({"status":"not_applicable","label":"Email Sending","detail":"No sending domain is configured in this zone.","cta":"Open Sending"}));
            } else {
                for domain in domains.iter().take(10) {
                    let mut status = if domain["enabled"] == true { "pass" } else { "warning" };
                    let mut detail = if domain["enabled"] == true {
                        "Cloudflare reports this exact domain enabled.".to_string()
                    } else {
                        "Setup or DNS verification is still pending.".to_string()
                    };
                    if let Some(tag) = domain["tag"].as_str() {
                        match sending_dns(g, &z.id, tag).await {
                            Ok(rows) => {
                                let requirements = rows.as_array().cloned().unwrap_or_default();
                                let missing = requirements.iter().filter(|row| row["status"] == "missing").count();
                                let conflicts = requirements.iter().filter(|row| row["status"] == "conflict").count();
                                if missing > 0 || conflicts > 0 {
                                    status = "warning";
                                }
                                detail = format!("{detail} DNS: {missing} missing, {conflicts} conflicting records.");
                            }
                            Err(error) => {
                                status = "unknown";
                                detail = format!("{detail} DNS check unavailable: {error}");
                            }
                        }
                    }
                    checks.push(json!({"status":status,"label":format!("Sending: {}",domain["name"].as_str().unwrap_or("unknown")),"detail":detail,"cta":"Review DNS health"}));
                }
                if domains.len() > 10 {
                    checks.push(json!({"status":"unknown","label":"Additional sending domains","detail":format!("{} more domains were not expanded to keep this diagnostic bounded.",domains.len()-10),"cta":"Review each domain in Sending"}));
                }
            }
        }
        Err(error) => checks.push(json!({"status":"unknown","label":"Email Sending","detail":error.to_string(),"cta":"Review permissions"})),
    }
    match suppressions(g).await {
        Ok(rows) => checks.push(json!({"status":"pass","label":"Suppression access","detail":format!("Cloudflare returned {} suppression entries; provider-managed entries remain read-only.",rows.len()),"cta":"Open Suppressions"})),
        Err(error) => checks.push(json!({"status":"unknown","label":"Suppression access","detail":error.to_string(),"cta":"Review Email Sending permission"})),
    }
    checks.push(json!({"status":"unknown","label":"Plan and daily quota","detail":"Cloudflare does not expose authoritative plan, billing usage or dynamic reputation quota in this flow.","cta":"Open published limits"}));
    Ok(
        json!({"checked_at":time::OffsetDateTime::now_utc().replace_nanosecond(0).ok().and_then(|value|value.format(&time::format_description::well_known::Rfc3339).ok()),"checks":checks}),
    )
}
pub async fn destinations(g: &Guard) -> Result<Vec<Value>, AppError> {
    g.app
        .cf
        .get_all(g.az(), &addresses(&g.account), &[])
        .await
        .map_err(|e| g.map(e))
}
pub async fn add_destination(g: &Guard, address: &str) -> Result<Value, AppError> {
    let _lease = mutation(g, "destination-create")?;
    let address = address.trim();
    if !email(address) {
        return Err(AppError::Invalid(
            "Enter a valid destination email address.".into(),
        ));
    }
    if let Some(found) = destinations(g).await?.into_iter().find(|v| {
        v["email"]
            .as_str()
            .is_some_and(|s| s.eq_ignore_ascii_case(address))
    }) {
        return Ok(found);
    }
    g.app
        .cf
        .post(g.az(), &addresses(&g.account), &json!({"email":address}))
        .await
        .map_err(|e| g.map(e))
}
pub async fn remove_destination(g: &Guard, id: &str) -> Result<(), AppError> {
    let id = id_arg("Destination", id)?;
    let path = format!("{}/{id}", addresses(&g.account));
    let current = g
        .app
        .cf
        .get_value(g.az(), &path, &[])
        .await
        .map_err(|e| g.map(e))?;
    let address = current["email"].as_str().ok_or_else(|| {
        AppError::Conflict("Cloudflare did not return the destination address.".into())
    })?;
    let zones = super::list_zones(g).await?;
    if zones.len() > 100 {
        return Err(AppError::Conflict(
            "This account has too many zones for a safe dependency check. Remove the destination in Cloudflare Dashboard."
                .into(),
        ));
    }
    for zone in zones {
        let used_by_rule = rules(g, &zone.id).await?.iter().any(|rule| {
            rule["actions"].as_array().is_some_and(|actions| {
                actions.iter().any(|action| {
                    action["value"].as_array().is_some_and(|values| {
                        values.iter().any(|value| {
                            value
                                .as_str()
                                .is_some_and(|value| value.eq_ignore_ascii_case(address))
                        })
                    })
                })
            })
        });
        let catch = catch_all(g, &zone.id).await?;
        let used_by_catch_all = catch["actions"].as_array().is_some_and(|actions| {
            actions.iter().any(|action| {
                action["value"].as_array().is_some_and(|values| {
                    values.iter().any(|value| {
                        value
                            .as_str()
                            .is_some_and(|value| value.eq_ignore_ascii_case(address))
                    })
                })
            })
        });
        if used_by_rule || used_by_catch_all {
            return Err(AppError::Conflict(format!(
                "This destination is still used by routing in {}. Update those rules first.",
                zone.name
            )));
        }
    }
    g.app.cf.delete(g.az(), &path).await.map_err(|e| g.map(e))?;
    Ok(())
}
pub async fn rules(g: &Guard, zone: &str) -> Result<Vec<Value>, AppError> {
    let z = g.zone(zone).await?;
    g.app
        .cf
        .get_all(g.az(), &format!("{}/rules", routing(&z.id)), &[])
        .await
        .map_err(|e| g.map(e))
}
pub async fn workers(g: &Guard) -> Result<Vec<Value>, AppError> {
    g.app
        .cf
        .get_all(
            g.az(),
            &format!("/accounts/{}/workers/scripts", g.account),
            &[],
        )
        .await
        .map_err(|e| g.map(e))
}
pub async fn add_rule(
    g: &Guard,
    zone: &str,
    local: &str,
    action: &str,
    target: &str,
) -> Result<Value, AppError> {
    let _lease = mutation(g, "rule-create")?;
    let z = g.zone(zone).await?;
    if local.is_empty()
        || local.len() > 64
        || local.contains('@')
        || local.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(AppError::Invalid("Invalid address name.".into()));
    }
    let alias = format!("{local}@{}", z.name);
    if !email(&alias) {
        return Err(AppError::Invalid("Invalid address name.".into()));
    }
    let action_value = match action {
        "forward" => {
            let ready = email(target)
                && destinations(g).await?.iter().any(|v| {
                    v["email"]
                        .as_str()
                        .is_some_and(|s| s.eq_ignore_ascii_case(target))
                        && v["verified"].as_str().is_some()
                });
            if !ready {
                return Err(AppError::Conflict(
                    "Verify the destination in your inbox before creating a forwarding rule."
                        .into(),
                ));
            }
            json!({"type":"forward","value":[target]})
        }
        "worker" => {
            if target.is_empty()
                || !workers(g).await?.iter().any(|worker| {
                    worker["id"].as_str() == Some(target) || worker["name"].as_str() == Some(target)
                })
            {
                return Err(AppError::Invalid(
                    "Choose an existing Worker in this account.".into(),
                ));
            }
            json!({"type":"worker","value":[target]})
        }
        "drop" => json!({"type":"drop"}),
        _ => return Err(AppError::Invalid("Choose a routing action.".into())),
    };
    if rules(g, zone).await?.iter().any(|v| {
        v["matchers"].as_array().is_some_and(|m| {
            m.iter().any(|x| {
                x["field"] == "to"
                    && x["value"]
                        .as_str()
                        .is_some_and(|value| value.eq_ignore_ascii_case(&alias))
            })
        })
    }) {
        return Err(AppError::Conflict(
            "An address rule already exists, including disabled rules.".into(),
        ));
    }
    let state = g
        .app
        .cf
        .get_value(g.az(), &routing(&z.id), &[])
        .await
        .map_err(|e| g.map(e))?;
    if state["status"] != "ready" {
        return Err(AppError::Conflict(
            "Email Routing is not ready. Check DNS before creating the rule.".into(),
        ));
    }
    g.app.cf.post(g.az(), &format!("{}/rules",routing(&z.id)), &json!({"name":alias,"enabled":true,"matchers":[{"type":"literal","field":"to","value":alias}],"actions":[action_value]})).await.map_err(|e|g.map(e))
}
pub async fn remove_rule(g: &Guard, zone: &str, id: &str) -> Result<(), AppError> {
    let z = g.zone(zone).await?;
    let id = id_arg("Rule", id)?;
    let p = format!("{}/rules/{id}", routing(&z.id));
    let current = g
        .app
        .cf
        .get_value(g.az(), &p, &[])
        .await
        .map_err(|e| g.map(e))?;
    if current["source"] == "wrangler" {
        return Err(AppError::Forbidden(
            "Edit this rule in its Wrangler configuration.".into(),
        ));
    }
    g.app.cf.delete(g.az(), &p).await.map_err(|e| g.map(e))?;
    Ok(())
}

pub async fn set_rule_enabled(
    g: &Guard,
    zone: &str,
    id: &str,
    enabled: bool,
) -> Result<Value, AppError> {
    let z = g.zone(zone).await?;
    let id = id_arg("Rule", id)?;
    let path = format!("{}/rules/{id}", routing(&z.id));
    let mut current = g
        .app
        .cf
        .get_value(g.az(), &path, &[])
        .await
        .map_err(|e| g.map(e))?;
    if current["source"] == "wrangler" {
        return Err(AppError::Forbidden(
            "Edit this rule in its Wrangler configuration.".into(),
        ));
    }
    if !current["actions"].is_array() || !current["matchers"].is_array() {
        return Err(AppError::Conflict(
            "Cloudflare returned an unfamiliar rule; it was not changed.".into(),
        ));
    }
    current["enabled"] = json!(enabled);
    let mut body =
        json!({"actions":current["actions"], "matchers":current["matchers"], "enabled":enabled});
    for key in ["name", "priority"] {
        if !current[key].is_null() {
            body[key] = current[key].clone();
        }
    }
    g.app
        .cf
        .put(g.az(), &path, &body)
        .await
        .map_err(|e| g.map(e))
}

pub async fn update_rule_action(
    g: &Guard,
    zone: &str,
    id: &str,
    action: &str,
    target: &str,
) -> Result<Value, AppError> {
    let z = g.zone(zone).await?;
    let id = id_arg("Rule", id)?;
    let path = format!("{}/rules/{id}", routing(&z.id));
    let current = g
        .app
        .cf
        .get_value(g.az(), &path, &[])
        .await
        .map_err(|e| g.map(e))?;
    if current["source"] == "wrangler" {
        return Err(AppError::Forbidden(
            "Edit this rule in its Wrangler configuration.".into(),
        ));
    }
    if !current["matchers"].is_array() || current["actions"].as_array().map_or(0, Vec::len) != 1 {
        return Err(AppError::Conflict(
            "Cloudflare returned an advanced rule; FlareArc will not overwrite it.".into(),
        ));
    }
    let action_value = match action {
        "forward" => {
            if !email(target)
                || !destinations(g).await?.iter().any(|value| {
                    value["email"]
                        .as_str()
                        .is_some_and(|address| address.eq_ignore_ascii_case(target))
                        && value["verified"].as_str().is_some()
                })
            {
                return Err(AppError::Conflict(
                    "Choose a verified forwarding destination.".into(),
                ));
            }
            json!({"type":"forward","value":[target]})
        }
        "worker" => {
            if target.is_empty()
                || !workers(g).await?.iter().any(|worker| {
                    worker["id"].as_str() == Some(target) || worker["name"].as_str() == Some(target)
                })
            {
                return Err(AppError::Invalid(
                    "Choose an existing Worker in this account.".into(),
                ));
            }
            json!({"type":"worker","value":[target]})
        }
        "drop" => json!({"type":"drop"}),
        _ => return Err(AppError::Invalid("Choose a routing action.".into())),
    };
    let mut body = json!({
        "actions":[action_value],
        "matchers":current["matchers"],
        "enabled":current["enabled"].as_bool().unwrap_or(false)
    });
    for key in ["name", "priority"] {
        if !current[key].is_null() {
            body[key] = current[key].clone();
        }
    }
    g.app
        .cf
        .put(g.az(), &path, &body)
        .await
        .map_err(|e| g.map(e))
}

pub async fn catch_all(g: &Guard, zone: &str) -> Result<Value, AppError> {
    let z = g.zone(zone).await?;
    g.app
        .cf
        .get_value(g.az(), &format!("{}/rules/catch_all", routing(&z.id)), &[])
        .await
        .map_err(|e| g.map(e))
}

pub async fn set_catch_all(
    g: &Guard,
    zone: &str,
    enabled: bool,
    action: &str,
    target: &str,
) -> Result<Value, AppError> {
    let z = g.zone(zone).await?;
    let current = catch_all(g, zone).await?;
    if current["source"] == "wrangler" {
        return Err(AppError::Forbidden("Edit this rule in Wrangler.".into()));
    }
    if current["matchers"].as_array().map_or(0, Vec::len) != 1
        || current["actions"].as_array().map_or(0, Vec::len) != 1
        || !current["actions"][0]["type"]
            .as_str()
            .is_some_and(|kind| matches!(kind, "forward" | "worker" | "drop"))
    {
        return Err(AppError::Conflict(
            "Cloudflare returned an advanced catch-all rule; FlareArc will not overwrite it."
                .into(),
        ));
    }
    let actions = match action {
        "forward" => {
            if !email(target)
                || !destinations(g).await?.iter().any(|v| {
                    v["email"]
                        .as_str()
                        .is_some_and(|s| s.eq_ignore_ascii_case(target))
                        && v["verified"].as_str().is_some()
                })
            {
                return Err(AppError::Conflict(
                    "Choose a verified forwarding destination.".into(),
                ));
            }
            json!([{"type":"forward","value":[target]}])
        }
        "worker" => {
            if target.is_empty()
                || !workers(g).await?.iter().any(|worker| {
                    worker["id"].as_str() == Some(target) || worker["name"].as_str() == Some(target)
                })
            {
                return Err(AppError::Invalid(
                    "Choose an existing Worker in this account.".into(),
                ));
            }
            json!([{"type":"worker","value":[target]}])
        }
        "drop" => json!([{"type":"drop"}]),
        _ => return Err(AppError::Invalid("Choose a routing action.".into())),
    };
    let body = json!({"actions":actions,"matchers":[{"type":"all"}],"enabled":enabled,"name":current["name"].as_str().unwrap_or("Catch-all")});
    g.app
        .cf
        .put(
            g.az(),
            &format!("{}/rules/catch_all", routing(&z.id)),
            &body,
        )
        .await
        .map_err(|e| g.map(e))
}

pub async fn set_plus_addressing(g: &Guard, zone: &str, enabled: bool) -> Result<Value, AppError> {
    let z = g.zone(zone).await?;
    g.app
        .cf
        .patch(
            g.az(),
            &routing(&z.id),
            &json!({"support_subaddress":enabled}),
        )
        .await
        .map_err(|e| g.map(e))
}
pub async fn activate_routing(g: &Guard, zone: &str) -> Result<Value, AppError> {
    let _lease = mutation(g, "routing-activate")?;
    let z = g.zone(zone).await?;
    if z.status != "active" {
        return Err(AppError::Conflict("Zone DNS is not active.".into()));
    }
    let mx = crate::server::ops::dns::by_name(g, &z.id, &z.name).await?;
    if mx.iter().any(|r| {
        r.rtype == "MX"
            && !r
                .content
                .to_ascii_lowercase()
                .ends_with(".mx.cloudflare.net")
    }) {
        return Err(AppError::Conflict(
            "Existing mail provider MX records need a planned migration. No DNS was changed."
                .into(),
        ));
    }
    let p = format!("{}/dns", routing(&z.id));
    let current = g
        .app
        .cf
        .get_value(g.az(), &routing(&z.id), &[])
        .await
        .map_err(|e| g.map(e))?;
    if current["status"] == "ready" {
        return Ok(current);
    }
    let required = g
        .app
        .cf
        .get_value(g.az(), &p, &[])
        .await
        .map_err(|e| g.map(e))?;
    if !required.is_array() {
        return Err(AppError::Upstream(
            "Cloudflare returned an unfamiliar Routing DNS response; no DNS was changed.".into(),
        ));
    }
    if required
        .as_array()
        .is_some_and(|records| records.len() > 20)
    {
        return Err(AppError::Upstream(
            "Cloudflare returned too many Routing DNS requirements; no DNS was changed.".into(),
        ));
    }
    for expected in required.as_array().into_iter().flatten().take(20) {
        let raw_owner = expected["name"]
            .as_str()
            .unwrap_or("@")
            .trim_end_matches('.')
            .to_ascii_lowercase();
        let owner = if raw_owner == "@" || raw_owner == z.name {
            z.name.clone()
        } else if raw_owner.ends_with(&format!(".{}", z.name)) {
            raw_owner
        } else {
            format!("{raw_owner}.{}", z.name)
        };
        if owner != z.name && !owner.ends_with(&format!(".{}", z.name)) {
            return Err(AppError::Conflict(
                "Cloudflare returned a Routing DNS owner outside the selected zone; no DNS was changed."
                    .into(),
            ));
        }
        let kind = expected["type"].as_str().unwrap_or("");
        let content = expected["content"].as_str().unwrap_or("");
        let actual = crate::server::ops::dns::by_name(g, &z.id, &owner).await?;
        let equal = |left: &str, right: &str| {
            left.trim_matches('"')
                .trim_end_matches('.')
                .eq_ignore_ascii_case(right.trim_matches('"').trim_end_matches('.'))
        };
        let conflict = if kind == "TXT" && content.to_ascii_lowercase().starts_with("v=spf1") {
            actual.iter().any(|record| {
                record.rtype == "TXT"
                    && record
                        .content
                        .trim_matches('"')
                        .to_ascii_lowercase()
                        .starts_with("v=spf1")
                    && !equal(&record.content, content)
            })
        } else if !matches!(kind, "MX" | "TXT") {
            let same_type = actual
                .iter()
                .filter(|record| record.rtype == kind)
                .collect::<Vec<_>>();
            !same_type.is_empty()
                && !same_type
                    .iter()
                    .any(|record| equal(&record.content, content))
        } else {
            false
        };
        if conflict {
            return Err(AppError::Conflict(format!(
                "Existing {kind} record at {owner} conflicts with Email Routing. No DNS was changed."
            )));
        }
    }
    g.app
        .cf
        .post(g.az(), &p, &json!({"name":z.name}))
        .await
        .map_err(|e| g.map(e))
}
pub async fn deactivate_routing(g: &Guard, zone: &str, confirmed: bool) -> Result<Value, AppError> {
    if !confirmed {
        return Err(AppError::Invalid(
            "Confirm that incoming mail for this domain will stop routing.".into(),
        ));
    }
    let z = g.zone(zone).await?;
    g.app
        .cf
        .delete(g.az(), &format!("{}/dns", routing(&z.id)))
        .await
        .map_err(|e| g.map(e))
}
pub async fn create_sending(g: &Guard, zone: &str, name: &str) -> Result<Value, AppError> {
    let _lease = mutation(g, "sending-create")?;
    let z = g.zone(zone).await?;
    if z.status != "active" {
        return Err(AppError::Conflict(
            "The selected Cloudflare DNS zone is not active; no sending domain was created.".into(),
        ));
    }
    let n = idna::domain_to_ascii(name.trim().trim_end_matches('.'))
        .map_err(|_| AppError::Invalid("Choose a valid internationalized domain name.".into()))?
        .to_ascii_lowercase();
    if !hostname(&n) || (n != z.name && !n.ends_with(&format!(".{}", z.name))) {
        return Err(AppError::Invalid(
            "Choose a domain in the selected zone.".into(),
        ));
    }
    let p = sending(&z.id);
    let existing = g
        .app
        .cf
        .get_all(g.az(), &p, &[])
        .await
        .map_err(|e| g.map(e))?;
    if let Some(v) = existing.iter().find(|v| v["name"] == n) {
        return Ok(v.clone());
    }
    g.app
        .cf
        .post(g.az(), &p, &json!({"name":n}))
        .await
        .map_err(|e| g.map(e))
}
pub async fn remove_sending(g: &Guard, zone: &str, tag: &str) -> Result<(), AppError> {
    let z = g.zone(zone).await?;
    let tag = id_arg("Sending domain", tag)?;
    let path = format!("{}/{tag}", sending(&z.id));
    let current = g
        .app
        .cf
        .get_value(g.az(), &path, &[])
        .await
        .map_err(|e| g.map(e))?;
    if current["tag"].as_str() != Some(&*tag) && current["id"].as_str() != Some(&*tag) {
        return Err(AppError::Conflict(
            "Cloudflare returned a different sending domain; nothing was deleted.".into(),
        ));
    }
    g.app.cf.delete(g.az(), &path).await.map_err(|e| g.map(e))?;
    Ok(())
}
pub async fn set_sending_preferences(
    g: &Guard,
    zone: &str,
    tag: &str,
    preview_enabled: bool,
    drop_suppressed_recipients: bool,
    confirmed: bool,
) -> Result<Value, AppError> {
    if !confirmed {
        return Err(AppError::Invalid(
            "Confirm the message retention and partial-delivery behavior.".into(),
        ));
    }
    let z = g.zone(zone).await?;
    let tag = id_arg("Sending domain", tag)?;
    let path = format!("{}/{tag}", sending(&z.id));
    let current = g
        .app
        .cf
        .get_value(g.az(), &path, &[])
        .await
        .map_err(|e| g.map(e))?;
    if current["tag"].as_str() != Some(&*tag) && current["id"].as_str() != Some(&*tag) {
        return Err(AppError::Conflict(
            "Cloudflare returned a different sending domain; nothing was changed.".into(),
        ));
    }
    g.app
        .cf
        .patch(
            g.az(),
            &path,
            &json!({
                "preview_enabled": preview_enabled,
                "drop_suppressed_recipients": drop_suppressed_recipients
            }),
        )
        .await
        .map_err(|e| g.map(e))
}
pub async fn sending_dns(g: &Guard, zone: &str, tag: &str) -> Result<Value, AppError> {
    let z = g.zone(zone).await?;
    let tag = id_arg("Sending domain", tag)?;
    let required = g
        .app
        .cf
        .get_value(g.az(), &format!("{}/{tag}/dns", sending(&z.id)), &[])
        .await
        .map_err(|e| g.map(e))?;
    let rows = required.as_array().ok_or_else(|| {
        AppError::Upstream("Cloudflare returned an unfamiliar sending DNS response.".into())
    })?;
    if rows.len() > 30 {
        return Err(AppError::Upstream(
            "Cloudflare returned too many sending DNS requirements.".into(),
        ));
    }
    let mut checks = Vec::with_capacity(rows.len());
    for expected in rows {
        let raw_name = expected["name"].as_str().unwrap_or("");
        let normalized_name = raw_name.trim_end_matches('.').to_ascii_lowercase();
        let owner = if normalized_name == "@" || normalized_name == z.name {
            z.name.clone()
        } else if normalized_name.ends_with(&format!(".{}", z.name)) {
            normalized_name
        } else {
            format!("{normalized_name}.{}", z.name)
        };
        if owner != z.name && !owner.ends_with(&format!(".{}", z.name)) {
            checks.push(json!({"expected":expected,"status":"unknown","actual":[],"reason":"Cloudflare returned a DNS name outside this zone."}));
            continue;
        }
        let actual = crate::server::ops::dns::by_name(g, &z.id, &owner).await?;
        let kind = expected["type"].as_str().unwrap_or("");
        let content = expected["content"].as_str().unwrap_or("");
        let same_type: Vec<_> = actual.iter().filter(|r| r.rtype == kind).collect();
        let equal = |a: &str, b: &str| {
            a.trim_matches('"')
                .trim_end_matches('.')
                .eq_ignore_ascii_case(b.trim_matches('"').trim_end_matches('.'))
        };
        let pass = same_type.iter().any(|r| {
            equal(&r.content, content)
                && (kind != "MX" || expected["priority"].as_u64() == r.priority.map(u64::from))
        });
        let status = if pass {
            "pass"
        } else if same_type.is_empty() {
            "missing"
        } else {
            "conflict"
        };
        let observed: Vec<_> = same_type
            .iter()
            .map(|r| json!({"id":r.id,"content":r.content,"priority":r.priority}))
            .collect();
        checks.push(json!({"expected":expected,"status":status,"actual":observed}));
    }
    Ok(Value::Array(checks))
}

pub async fn send_mail(g: &Guard, input: crate::model::MailSendInput) -> Result<Value, AppError> {
    use base64::Engine;

    let _lease = mutation(g, "send")?;

    let z = g.zone(&input.zone).await?;
    let sender_domain = input
        .from
        .rsplit_once('@')
        .map(|(_, d)| d.to_ascii_lowercase())
        .ok_or_else(|| AppError::Invalid("Invalid From address.".into()))?;
    if !email(&input.from)
        || input.from.chars().any(|c| c.is_control())
        || !email(&format!("x@{sender_domain}"))
    {
        return Err(AppError::Invalid("Invalid From address.".into()));
    }
    if sender_domain != z.name && !sender_domain.ends_with(&format!(".{}", z.name)) {
        return Err(AppError::Forbidden(
            "Sender domain is outside the selected zone.".into(),
        ));
    }
    let domains = g
        .app
        .cf
        .get_all(g.az(), &sending(&z.id), &[])
        .await
        .map_err(|e| g.map(e))?;
    if !domains
        .iter()
        .any(|d| d["name"] == sender_domain && d["enabled"] == true)
    {
        return Err(AppError::Conflict(
            "The exact sending domain is not enabled.".into(),
        ));
    }
    let count = input.to.len() + input.cc.len() + input.bcc.len();
    if input.to.is_empty()
        || count > 50
        || input
            .to
            .iter()
            .chain(&input.cc)
            .chain(&input.bcc)
            .any(|a| !email(a))
    {
        return Err(AppError::Invalid(
            "Provide 1–50 valid recipients, including at least one To address.".into(),
        ));
    }
    if input.reply_to.as_ref().is_some_and(|a| !email(a))
        || input.subject.is_empty()
        || input.subject.chars().count() > 998
        || input.subject.chars().any(|c| c.is_control())
    {
        return Err(AppError::Invalid(
            "Invalid subject or Reply-To address.".into(),
        ));
    }
    if input.text.is_empty() && input.html.as_deref().unwrap_or("").is_empty() {
        return Err(AppError::Invalid(
            "Write a plain text or HTML message.".into(),
        ));
    }
    if input.attachments.len() > 10 {
        return Err(AppError::Invalid(
            "A message can contain at most 10 attachments in FlareArc.".into(),
        ));
    }
    let encoded_attachments = input
        .attachments
        .iter()
        .try_fold(0usize, |total, attachment| {
            if attachment.filename.is_empty()
                || attachment.filename.len() > 255
                || attachment
                    .filename
                    .chars()
                    .any(|c| c.is_control() || matches!(c, '/' | '\\'))
                || attachment.content_type.len() > 127
                || attachment.content_type.chars().any(char::is_control)
            {
                return Err(AppError::Invalid("Invalid attachment metadata.".into()));
            }
            total
                .checked_add(attachment.content.len())
                .and_then(|n| n.checked_add(2_048))
                .ok_or_else(|| AppError::Invalid("Message is too large.".into()))
        })?;
    let estimated = input.text.len()
        + input.html.as_ref().map_or(0, String::len)
        + input.subject.len()
        + encoded_attachments;
    if estimated > 24 * 1024 * 1024 {
        return Err(AppError::Invalid(
            "Message exceeds the application size limit.".into(),
        ));
    }
    for attachment in &input.attachments {
        base64::engine::general_purpose::STANDARD
            .decode(&attachment.content)
            .map_err(|_| AppError::Invalid("Invalid attachment content.".into()))?;
    }
    let mut body = json!({"from":input.from,"to":input.to,"subject":input.subject});
    if !input.cc.is_empty() {
        body["cc"] = json!(input.cc)
    }
    if !input.bcc.is_empty() {
        body["bcc"] = json!(input.bcc)
    }
    if let Some(reply) = input.reply_to {
        body["reply_to"] = json!(reply)
    }
    if !input.text.is_empty() {
        body["text"] = json!(input.text)
    }
    if let Some(html) = input.html.filter(|s| !s.is_empty()) {
        body["html"] = json!(html)
    }
    if !input.attachments.is_empty() {
        body["attachments"] = Value::Array(
            input
                .attachments
                .into_iter()
                .map(|attachment| {
                    let content_type = if attachment.content_type.is_empty() {
                        "application/octet-stream".to_string()
                    } else {
                        attachment.content_type
                    };
                    json!({
                        "content": attachment.content,
                        "filename": attachment.filename,
                        "type": content_type,
                        "disposition": "attachment"
                    })
                })
                .collect(),
        )
    }
    g.app
        .cf
        .post(
            g.az(),
            &format!("/accounts/{}/email/sending/send", g.account),
            &body,
        )
        .await
        .map_err(|e| match e {
            AppError::Upstream(_) => AppError::Upstream(
                "Send outcome is unknown. Check Activity before sending again.".into(),
            ),
            other => g.map(other),
        })
}

pub async fn suppressions(g: &Guard) -> Result<Vec<Value>, AppError> {
    g.app
        .cf
        .get_all(
            g.az(),
            &format!("/accounts/{}/email/sending/suppressions", g.account),
            &[],
        )
        .await
        .map_err(|e| g.map(e))
}
pub async fn add_suppression(
    g: &Guard,
    zone: &str,
    address: &str,
    note: &str,
    scope_type: &str,
    scope_value: &str,
    expires_at: &str,
) -> Result<Value, AppError> {
    let _lease = mutation(g, "suppression-create")?;
    let address = address.trim();
    if !email(address) || note.len() > 1000 || note.chars().any(|c| c.is_control() && c != '\n') {
        return Err(AppError::Invalid(
            "Invalid suppression address or note.".into(),
        ));
    }
    let scope = match scope_type {
        "account" => json!({"type":"account"}),
        "sending_domain" => {
            let z = g.zone(zone).await?;
            let domain = scope_value
                .trim()
                .trim_end_matches('.')
                .to_ascii_lowercase();
            if domain.is_empty()
                || !g
                    .app
                    .cf
                    .get_all(g.az(), &sending(&z.id), &[])
                    .await
                    .map_err(|e| g.map(e))?
                    .iter()
                    .any(|item| item["name"].as_str() == Some(&domain))
            {
                return Err(AppError::Invalid(
                    "Choose an existing exact sending domain.".into(),
                ));
            }
            json!({"type":"sending_domain","value":domain})
        }
        _ => return Err(AppError::Invalid("Choose a suppression scope.".into())),
    };
    let mut body = json!({"email":address,"note":note,"scope":scope});
    if !expires_at.trim().is_empty() {
        let expiry = time::OffsetDateTime::parse(
            expires_at.trim(),
            &time::format_description::well_known::Rfc3339,
        )
        .map_err(|_| AppError::Invalid("Expiration must be an RFC 3339 timestamp.".into()))?;
        if expiry <= time::OffsetDateTime::now_utc() {
            return Err(AppError::Invalid(
                "Expiration must be in the future.".into(),
            ));
        }
        body["expires_at"] = json!(expires_at.trim());
    }
    g.app
        .cf
        .post(
            g.az(),
            &format!("/accounts/{}/email/sending/suppressions", g.account),
            &body,
        )
        .await
        .map_err(|e| g.map(e))
}
pub async fn remove_suppression(g: &Guard, id: &str) -> Result<(), AppError> {
    let id = id_arg("Suppression", id)?;
    let path = format!("/accounts/{}/email/sending/suppressions/{id}", g.account);
    let current = g
        .app
        .cf
        .get_value(g.az(), &path, &[])
        .await
        .map_err(|e| g.map(e))?;
    if current["read_only"] != false {
        return Err(AppError::Forbidden(
            "Cloudflare did not confirm this suppression is customer managed.".into(),
        ));
    }
    g.app.cf.delete(g.az(), &path).await.map_err(|e| g.map(e))?;
    Ok(())
}

pub async fn update_suppression(
    g: &Guard,
    id: &str,
    note: &str,
    expires_at: &str,
) -> Result<Value, AppError> {
    if note.len() > 1000 || note.chars().any(|c| c.is_control() && c != '\n') {
        return Err(AppError::Invalid("Invalid suppression note.".into()));
    }
    let id = id_arg("Suppression", id)?;
    let path = format!("/accounts/{}/email/sending/suppressions/{id}", g.account);
    let current = g
        .app
        .cf
        .get_value(g.az(), &path, &[])
        .await
        .map_err(|e| g.map(e))?;
    if current["read_only"] != false {
        return Err(AppError::Forbidden(
            "Cloudflare did not confirm this suppression is customer managed.".into(),
        ));
    }
    let mut body = json!({"note":note,"expires_at":Value::Null});
    if !expires_at.trim().is_empty() {
        let expiry = time::OffsetDateTime::parse(
            expires_at.trim(),
            &time::format_description::well_known::Rfc3339,
        )
        .map_err(|_| AppError::Invalid("Expiration must be an RFC 3339 timestamp.".into()))?;
        if expiry <= time::OffsetDateTime::now_utc() {
            return Err(AppError::Invalid(
                "Expiration must be in the future.".into(),
            ));
        }
        body["expires_at"] = json!(expires_at.trim());
    }
    g.app
        .cf
        .patch(g.az(), &path, &body)
        .await
        .map_err(|e| g.map(e))
}

async fn sending_permission_group(g: &Guard) -> Result<String, AppError> {
    let groups = g
        .app
        .cf
        .get_all(
            g.az(),
            &format!("/accounts/{}/tokens/permission_groups", g.account),
            &[],
        )
        .await
        .map_err(|e| g.map(e))?;
    groups
        .iter()
        .find(|v| {
            matches!(
                v["name"].as_str(),
                Some("Email Sending Edit" | "Email Sending Write")
            ) && v["is_selectable"].as_bool().unwrap_or(true)
                && v["scopes"].as_array().is_some_and(|a| {
                    a.iter()
                        .any(|s| s.as_str() == Some("com.cloudflare.api.account"))
                })
        })
        .and_then(|v| v["id"].as_str())
        .map(str::to_string)
        .ok_or_else(|| {
            AppError::Forbidden(
                "Cloudflare did not offer an account-scoped Email Sending permission group.".into(),
            )
        })
}

pub async fn create_mail_token(
    g: &Guard,
    name: &str,
    days: u32,
    confirmed: bool,
) -> Result<crate::model::MailTokenSecret, AppError> {
    let _lease = mutation(g, "token-create")?;
    if !confirmed {
        return Err(AppError::Invalid(
            "Confirm account-wide Email Sending token access.".into(),
        ));
    }
    if !(1..=365).contains(&days)
        || name.is_empty()
        || name.len() > 80
        || name.chars().any(|c| c.is_control())
    {
        return Err(AppError::Invalid(
            "Choose a name and an expiry from 1 to 365 days.".into(),
        ));
    }
    let group = sending_permission_group(g).await?;
    let expires_on = (time::OffsetDateTime::now_utc() + time::Duration::days(days as i64))
        .replace_nanosecond(0)
        .map_err(|_| AppError::Internal("Could not normalize token expiry.".into()))?
        .format(&time::format_description::well_known::Rfc3339)
        .map_err(|_| AppError::Internal("Could not format token expiry.".into()))?;
    let safe_name = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == ' ')
        .take(60)
        .collect::<String>();
    let path = format!("/accounts/{}/tokens", g.account);
    let value=g.app.cf.post(g.az(),&path,&json!({"name":format!("flarearc-mail-{}-{}",safe_name,crate::server::vault::random_token(4)),"expires_on":expires_on,"policies":[{"effect":"allow","resources":{format!("com.cloudflare.api.account.{}",g.account):"*"},"permission_groups":[{"id":group}]}]})).await.map_err(|e|g.map(e))?;
    let id = value["id"].as_str().ok_or_else(|| {
        AppError::Upstream(
            "Token was created but Cloudflare did not return its id. Review tokens in Dashboard."
                .into(),
        )
    })?;
    let raw = value["value"].as_str().ok_or_else(|| {
        AppError::Upstream(
            "Token was created without a one-time secret. Review it in Dashboard.".into(),
        )
    })?;
    Ok(crate::model::MailTokenSecret {
        id: id.into(),
        name: value["name"].as_str().unwrap_or(name).into(),
        value: raw.into(),
        expires_on,
    })
}

pub async fn mail_tokens(g: &Guard) -> Result<Vec<Value>, AppError> {
    let group = sending_permission_group(g).await?;
    let rows = g
        .app
        .cf
        .get_all(g.az(), &format!("/accounts/{}/tokens", g.account), &[])
        .await
        .map_err(|e| g.map(e))?;
    Ok(rows
        .into_iter()
        .filter(|v| v["policies"].as_array().is_some_and(|policies| policies.iter().any(|p| p["permission_groups"].as_array().is_some_and(|gs| gs.iter().any(|x| x["id"] == group)))))
        .map(|v| {
            let account_resource = format!("com.cloudflare.api.account.{}", g.account);
            let mail_only = v["policies"].as_array().is_some_and(|policies| {
                policies.len() == 1
                    && policies[0]["permission_groups"].as_array().is_some_and(|gs| gs.len() == 1 && gs[0]["id"] == group)
                    && policies[0]["resources"].as_object().is_some_and(|resources| resources.len() == 1 && resources.get(&account_resource) == Some(&json!("*")))
            });
            let managed = mail_only && v["name"].as_str().is_some_and(|name| name.starts_with("flarearc-mail-"));
            json!({"id":v["id"],"name":v["name"],"status":v["status"],"expires_on":v["expires_on"],"managed":managed})
        })
        .collect())
}

pub async fn revoke_mail_token(g: &Guard, id: &str) -> Result<(), AppError> {
    let id = id_arg("Token", id)?;
    if !mail_tokens(g)
        .await?
        .iter()
        .any(|v| v["id"] == id && v["managed"] == true)
    {
        return Err(AppError::Forbidden(
            "Only Mail tokens with a dedicated Email Sending policy can be revoked here.".into(),
        ));
    }
    g.app
        .cf
        .delete(g.az(), &format!("/accounts/{}/tokens/{id}", g.account))
        .await
        .map_err(|e| g.map(e))?;
    Ok(())
}

pub async fn activity(g: &Guard, zone: &str, kind: &str, days: u8) -> Result<Vec<Value>, AppError> {
    use secrecy::ExposeSecret;
    let z = g.zone(zone).await?;
    if !matches!(days, 1 | 7 | 30) || !matches!(kind, "sending" | "routing") {
        return Err(AppError::Invalid(
            "Choose a valid activity range and service.".into(),
        ));
    }
    let dataset = if kind == "sending" {
        "emailSendingAdaptive"
    } else {
        "emailRoutingAdaptive"
    };
    let fields = if kind == "sending" {
        "datetime from to subject status eventType sendingDomain messageId sessionId errorCause errorDetail dkim dmarc spf arc isSpam isLastEvent isVerifiedRecipient"
    } else {
        "datetime from to subject status action messageId sessionId errorDetail dkim dmarc spf arc isSpam isLastEvent ruleMatched"
    };
    let query=format!("query MailActivity($zoneTag: string!, $start: Time!, $end: Time!) {{ viewer {{ zones(filter: {{ zoneTag: $zoneTag }}) {{ {dataset}(filter: {{ datetime_geq: $start, datetime_leq: $end }}, limit: 100, orderBy: [datetime_DESC]) {{ {fields} }} }} }} }}");
    let end = time::OffsetDateTime::now_utc();
    let start = end - time::Duration::days(days as i64);
    let fmt = |t: time::OffsetDateTime| {
        t.replace_nanosecond(0)
            .ok()
            .and_then(|v| {
                v.format(&time::format_description::well_known::Rfc3339)
                    .ok()
            })
            .ok_or_else(|| AppError::Internal("Could not format activity range.".into()))
    };
    let body =
        json!({"query":query,"variables":{"zoneTag":z.id,"start":fmt(start)?,"end":fmt(end)?}});
    let response = g
        .app
        .http
        .post(format!(
            "{}/graphql",
            g.app.cfg.api_base.trim_end_matches('/')
        ))
        .bearer_auth(g.az().token.expose_secret())
        .json(&body)
        .send()
        .await
        .map_err(|_| AppError::Upstream("Could not reach Cloudflare Analytics.".into()))?;
    if response.status() == reqwest::StatusCode::UNAUTHORIZED {
        return Err(AppError::Unauthenticated);
    }
    if response.status() == reqwest::StatusCode::FORBIDDEN {
        return Err(AppError::Forbidden(
            "Analytics Read permission is required.".into(),
        ));
    }
    if !response.status().is_success() {
        return Err(AppError::Upstream(format!(
            "Cloudflare Analytics returned HTTP {}.",
            response.status().as_u16()
        )));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|_| AppError::Upstream("Incomplete Analytics response.".into()))?;
    if bytes.len() > 1024 * 1024 {
        return Err(AppError::Upstream(
            "Analytics response exceeded the safe limit.".into(),
        ));
    }
    let value: Value = serde_json::from_slice(&bytes)
        .map_err(|_| AppError::Upstream("Invalid Analytics response.".into()))?;
    if value["errors"].as_array().is_some_and(|a| !a.is_empty()) {
        return Err(AppError::Upstream("Cloudflare Analytics could not provide this email dataset. Check Analytics Read permission and the selected domain.".into()));
    }
    let data = value
        .pointer(&format!("/data/viewer/zones/0/{dataset}"))
        .and_then(Value::as_array)
        .ok_or_else(|| {
            AppError::Upstream(
                "Cloudflare Analytics returned an unfamiliar dataset response.".into(),
            )
        })?;
    Ok(data.clone())
}

pub async fn metrics(g: &Guard, zone: &str, kind: &str, days: u8) -> Result<Vec<Value>, AppError> {
    use secrecy::ExposeSecret;
    let z = g.zone(zone).await?;
    if !matches!(days, 1 | 7 | 30) || !matches!(kind, "sending" | "routing") {
        return Err(AppError::Invalid(
            "Choose a valid analytics range and service.".into(),
        ));
    }
    let dataset = if kind == "sending" {
        "emailSendingAdaptiveGroups"
    } else {
        "emailRoutingAdaptiveGroups"
    };
    // isLastEvent is a documented uint8 dimension. Filtering to 1 prevents queued and final
    // events for the same recipient from being counted as separate outcomes.
    let query = format!(
        "query MailMetrics($zoneTag: string!, $start: Time!, $end: Time!) {{ viewer {{ zones(filter: {{ zoneTag: $zoneTag }}) {{ {dataset}(filter: {{ datetime_geq: $start, datetime_leq: $end, isLastEvent: 1 }}, limit: 1000) {{ count dimensions {{ status isLastEvent }} }} }} }} }}"
    );
    let end = time::OffsetDateTime::now_utc();
    let start = end - time::Duration::days(days as i64);
    let format_time = |value: time::OffsetDateTime| {
        value
            .replace_nanosecond(0)
            .ok()
            .and_then(|value| {
                value
                    .format(&time::format_description::well_known::Rfc3339)
                    .ok()
            })
            .ok_or_else(|| AppError::Internal("Could not format analytics range.".into()))
    };
    let body = json!({
        "query": query,
        "variables": {"zoneTag": z.id, "start": format_time(start)?, "end": format_time(end)?}
    });
    let response = g
        .app
        .http
        .post(format!(
            "{}/graphql",
            g.app.cfg.api_base.trim_end_matches('/')
        ))
        .bearer_auth(g.az().token.expose_secret())
        .json(&body)
        .send()
        .await
        .map_err(|_| AppError::Upstream("Could not reach Cloudflare Analytics.".into()))?;
    if response.status() == reqwest::StatusCode::UNAUTHORIZED {
        return Err(AppError::Unauthenticated);
    }
    if response.status() == reqwest::StatusCode::FORBIDDEN {
        return Err(AppError::Forbidden(
            "Analytics Read permission is required.".into(),
        ));
    }
    if !response.status().is_success() {
        return Err(AppError::Upstream(format!(
            "Cloudflare Analytics returned HTTP {}.",
            response.status().as_u16()
        )));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|_| AppError::Upstream("Incomplete Analytics response.".into()))?;
    if bytes.len() > 512 * 1024 {
        return Err(AppError::Upstream(
            "Analytics response exceeded the safe limit.".into(),
        ));
    }
    let value: Value = serde_json::from_slice(&bytes)
        .map_err(|_| AppError::Upstream("Invalid Analytics response.".into()))?;
    if value["errors"].as_array().is_some_and(|a| !a.is_empty()) {
        return Err(AppError::Upstream("Cloudflare Analytics could not provide aggregate email metrics for this domain and range.".into()));
    }
    value
        .pointer(&format!("/data/viewer/zones/0/{dataset}"))
        .and_then(Value::as_array)
        .cloned()
        .ok_or_else(|| {
            AppError::Upstream(
                "Cloudflare Analytics returned an unfamiliar metrics response.".into(),
            )
        })
}
