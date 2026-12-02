use super::id_arg;
use crate::logic::dns as logic;
use crate::logic::dns::DnsPlan;
use crate::model::{AppError, DnsImportResult, DnsInput, DnsOutcome, DnsPage, DnsQuery, DnsRecord};
use crate::server::guard::Guard;

fn path(zone: &str) -> String {
    format!("/zones/{zone}/dns_records")
}

pub async fn list(g: &Guard, zone_id: &str, q: &DnsQuery) -> Result<DnsPage, AppError> {
    let z = g.zone(zone_id).await?;
    let mut query = vec![
        ("page", q.page.max(1).to_string()),
        ("per_page", "50".to_string()),
        ("order", "type".to_string()),
    ];
    if !q.search.trim().is_empty() {
        query.push(("search", q.search.trim().chars().take(100).collect()));
    }
    if logic::TYPES.contains(&q.rtype.as_str()) {
        query.push(("type", q.rtype.clone()));
    }
    let env = g
        .app
        .cf
        .send(g.az(), reqwest::Method::GET, &path(&z.id), &query, None)
        .await
        .map_err(|e| g.map(e))?;
    let (total_pages, total_count) = (
        env.total_pages().unwrap_or(1),
        env.total_count().unwrap_or(0),
    );
    let records = env
        .result
        .as_array()
        .map(|a| a.iter().filter_map(logic::from_api).collect())
        .unwrap_or_default();
    Ok(DnsPage {
        records,
        page: q.page.max(1),
        total_pages,
        total_count,
    })
}

pub async fn by_name(g: &Guard, zone_id: &str, name: &str) -> Result<Vec<DnsRecord>, AppError> {
    let rows = g
        .app
        .cf
        .get_all(g.az(), &path(zone_id), &[("name.exact", name.to_string())])
        .await
        .map_err(|e| g.map(e))?;
    Ok(rows.iter().filter_map(logic::from_api).collect())
}

pub async fn create(g: &Guard, zone_id: &str, input: DnsInput) -> Result<DnsRecord, AppError> {
    let z = g.zone(zone_id).await?;
    let input = logic::validate_input(input, &z.name).map_err(AppError::Invalid)?;
    let v = g
        .app
        .cf
        .post(g.az(), &path(&z.id), &logic::payload(&input))
        .await
        .map_err(|e| g.map(e))?;
    logic::from_api(&v).ok_or_else(|| {
        AppError::Upstream(
            "Cloudflare accepted the record but returned an unexpected body. Reload to confirm."
                .into(),
        )
    })
}

/// Edits exactly the chosen record. PATCH leaves unrelated fields (tags, settings) untouched.
pub async fn update(
    g: &Guard,
    zone_id: &str,
    record_id: &str,
    input: DnsInput,
) -> Result<DnsRecord, AppError> {
    let z = g.zone(zone_id).await?;
    let rid = id_arg("Record", record_id)?;
    let input = logic::validate_input(input, &z.name).map_err(AppError::Invalid)?;
    let v = g
        .app
        .cf
        .patch(
            g.az(),
            &format!("{}/{rid}", path(&z.id)),
            &logic::payload(&input),
        )
        .await
        .map_err(|e| g.map(e))?;
    logic::from_api(&v).ok_or_else(|| {
        AppError::Upstream(
            "Cloudflare accepted the change but returned an unexpected body. Reload to confirm."
                .into(),
        )
    })
}

pub async fn delete(g: &Guard, zone_id: &str, record_id: &str) -> Result<(), AppError> {
    let z = g.zone(zone_id).await?;
    let rid = id_arg("Record", record_id)?;
    g.app
        .cf
        .delete(g.az(), &format!("{}/{rid}", path(&z.id)))
        .await
        .map_err(|e| g.map(e))?;
    Ok(())
}

/// Fetches every DNS record in the zone (all pages) for export.
pub async fn export_all(g: &Guard, zone_id: &str) -> Result<Vec<DnsRecord>, AppError> {
    let z = g.zone(zone_id).await?;
    let rows = g
        .app
        .cf
        .get_all(g.az(), &path(&z.id), &[("order", "type".to_string())])
        .await
        .map_err(|e| g.map(e))?;
    Ok(rows.iter().filter_map(logic::from_api).collect())
}

/// Creates a batch of records in a zone. Each record is validated and created independently;
/// failures are collected rather than aborting the whole batch.
pub async fn import_batch(
    g: &Guard,
    zone_id: &str,
    records: Vec<DnsInput>,
) -> Result<DnsImportResult, AppError> {
    const MAX: usize = 500;
    let z = g.zone(zone_id).await?;
    let mut created = 0u32;
    let mut failed = 0u32;
    let mut errors: Vec<String> = Vec::new();

    for input in records.into_iter().take(MAX) {
        let input = match logic::validate_input(input, &z.name) {
            Ok(i) => i,
            Err(e) => {
                failed += 1;
                if errors.len() < 20 {
                    errors.push(e);
                }
                continue;
            }
        };
        match g
            .app
            .cf
            .post(g.az(), &path(&z.id), &logic::payload(&input))
            .await
        {
            Ok(_) => created += 1,
            Err(e) => {
                failed += 1;
                if errors.len() < 20 {
                    errors.push(g.map(e).to_string());
                }
            }
        }
    }

    Ok(DnsImportResult {
        created,
        failed,
        errors,
    })
}

/// Creates (or, with consent, repoints) the proxied CNAME for a tunnel hostname.
pub async fn publish_tunnel_cname(
    g: &Guard,
    zone_id: &str,
    hostname: &str,
    tunnel_id: &str,
    replace: bool,
) -> Result<DnsOutcome, AppError> {
    let z = g.zone(zone_id).await?;
    let hostname = hostname.trim().to_ascii_lowercase();
    if hostname.starts_with("*.") {
        return Ok(DnsOutcome {
            action: "skipped".into(),
            record_id: None,
        });
    }
    if !crate::logic::validate::in_zone(&hostname, &z.name) {
        return Err(AppError::Invalid(format!(
            "{hostname} is not inside the zone {}.",
            z.name
        )));
    }
    let existing = by_name(g, &z.id, &hostname).await?;
    let comment = "Managed by FlareArc";
    match logic::plan_tunnel_cname(&existing, &hostname, tunnel_id) {
        DnsPlan::AlreadyOk { id, proxied_ok } => {
            if !proxied_ok {
                g.app.cf.patch(g.az(), &format!("{}/{id}", path(&z.id)), &serde_json::json!({"proxied": true})).await.map_err(|e| g.map(e))?;
                return Ok(DnsOutcome { action: "updated".into(), record_id: Some(id) });
            }
            Ok(DnsOutcome { action: "unchanged".into(), record_id: Some(id) })
        }
        DnsPlan::Create => {
            let rec = create(g, &z.id, logic::tunnel_cname_input(&hostname, tunnel_id, comment)).await?;
            Ok(DnsOutcome { action: "created".into(), record_id: Some(rec.id) })
        }
        DnsPlan::Conflict { id, content } => {
            if !replace {
                return Err(AppError::Conflict(format!("{hostname} already has a CNAME pointing to {content}. Confirm to point it at this tunnel instead.")));
            }
            let rec = update(g, &z.id, &id, logic::tunnel_cname_input(&hostname, tunnel_id, comment)).await?;
            Ok(DnsOutcome { action: "updated".into(), record_id: Some(rec.id) })
        }
        DnsPlan::Blocked { rtype, .. } => Err(AppError::Conflict(format!("{hostname} already has a {rtype} record. Remove it in DNS first; a CNAME cannot share a name."))),
    }
}
