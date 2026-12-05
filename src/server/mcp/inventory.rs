//! Read-only control-plane adapters. Never download code/data, provision credentials,
//! return environment values, or pass arbitrary provider paths from an MCP client.
use super::*;

pub(super) const READ_SCOPES: [&str; 5] = [
    "workers:read",
    "pages:read",
    "r2:read",
    "d1:read",
    "mail:read",
];
pub(super) const TOOLS: [(&str, &str); 12] = [
    ("workers_list", "workers:read"),
    ("worker_inspect", "workers:read"),
    ("pages_list", "pages:read"),
    ("pages_inspect", "pages:read"),
    ("r2_list_buckets", "r2:read"),
    ("r2_bucket_inspect", "r2:read"),
    ("d1_list_databases", "d1:read"),
    ("d1_inspect_database", "d1:read"),
    ("d1_database_schema", "d1:read"),
    ("mail_status", "mail:read"),
    ("mail_list_rules", "mail:read"),
    ("mail_diagnose", "mail:read"),
];

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ListInput {
    #[serde(default)]
    pub offset: usize,
    /// Number of items, from 1 to 100 (default 50).
    pub limit: Option<usize>,
}
impl ListInput {
    pub fn validate(&self) -> Result<(), rmcp::ErrorData> {
        let limit = self.limit.unwrap_or(50);
        if !(1..=100).contains(&limit) || self.offset > 20_000 {
            return Err(err("Use limit 1–100 and offset 0–20000."));
        }
        Ok(())
    }
    pub fn page<T: Serialize>(&self, rows: Vec<T>) -> Result<Value, rmcp::ErrorData> {
        self.validate()?;
        let limit = self.limit.unwrap_or(50);
        let total = rows.len();
        let items: Vec<_> = rows.into_iter().skip(self.offset).take(limit).collect();
        let next = self.offset.saturating_add(items.len());
        Ok(
            json!({"status":"ok","items":items,"total":total,"next_offset":(next < total).then_some(next)}),
        )
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct NameInput {
    pub name: String,
}
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct DatabaseInput {
    pub database_id: String,
}
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct BucketInput {
    pub name: String,
    /// default, eu, us, or fedramp.
    #[serde(default = "default_jurisdiction")]
    pub jurisdiction: String,
}
fn default_jurisdiction() -> String {
    "default".into()
}
impl BucketInput {
    pub fn bucket(self) -> Result<crate::drive::BucketRef, rmcp::ErrorData> {
        use crate::drive::Jurisdiction;
        let jurisdiction = match self.jurisdiction.as_str() {
            "default" => Jurisdiction::Default,
            "eu" => Jurisdiction::Eu,
            "us" => Jurisdiction::Us,
            "fedramp" => Jurisdiction::Fedramp,
            _ => return Err(err("Unknown R2 jurisdiction.")),
        };
        Ok(crate::drive::BucketRef {
            name: self.name,
            jurisdiction,
        })
    }
}

/// Provider errors can echo credentials or SQL. Keep those out of agent context.
pub(super) fn error(e: AppError) -> rmcp::ErrorData {
    let (status, message) = match e {
        AppError::Unauthenticated => (
            "unavailable",
            "The owner session ended. Reconnect the agent.",
        ),
        AppError::Forbidden(_) => (
            "permission_denied",
            "Cloudflare denied this read. Review OAuth permissions.",
        ),
        AppError::NotFound(_) => (
            "unavailable",
            "The resource was not found in the granted account.",
        ),
        AppError::Invalid(_) => (
            "invalid_input",
            "Invalid resource identifier or read parameters.",
        ),
        AppError::RateLimited(_) => (
            "rate_limited",
            "Cloudflare rate limited this read. Retry later.",
        ),
        _ => (
            "unavailable",
            "The provider read could not be verified. Review the resource in FlareArc.",
        ),
    };
    rmcp::ErrorData::internal_error(message, Some(json!({"status":status})))
}

pub(super) fn fields(value: &Value, names: &[&str]) -> Value {
    let mut out = serde_json::Map::new();
    for name in names {
        if let Some(v) = value.get(*name) {
            out.insert((*name).into(), v.clone());
        }
    }
    Value::Object(out)
}

pub(super) fn bounded(value: Value) -> Result<CallToolResult, rmcp::ErrorData> {
    let bytes = serde_json::to_vec(&value).map_err(|_| err("Could not encode inventory."))?;
    if bytes.len() > 128 * 1024 {
        return Err(err(
            "Inventory exceeds 128 KiB. Use a smaller page or inspect one resource.",
        ));
    }
    Ok(CallToolResult::structured(value))
}

pub(super) async fn pages(g: &Guard, input: ListInput) -> Result<Value, rmcp::ErrorData> {
    let rows = super::super::ops::cloud_deploy::pages_projects(g)
        .await
        .map_err(error)?;
    input.page(rows)
}

pub(super) async fn page_detail(g: &Guard, name: &str) -> Result<Value, rmcp::ErrorData> {
    let detail = super::super::ops::cloud_deploy::project(
        g,
        crate::cloud_deploy::DeployPlatform::Pages,
        name,
    )
    .await
    .map_err(error)?;
    Ok(page_metadata(detail))
}

fn page_metadata(detail: crate::cloud_deploy::DeployProjectDetail) -> Value {
    // Deliberately omit variables, TXT verification values, hooks and build logs.
    let deployments: Vec<_> = detail
        .deployments
        .into_iter()
        .take(20)
        .map(|v| {
            json!({
                "id":v.id,"status":v.status,"outcome":v.outcome,"environment":v.environment,
                "created_on":v.created_on,"live":v.live,"version_id":v.version_id
            })
        })
        .collect();
    let domains: Vec<_> = detail
        .domains
        .into_iter()
        .take(100)
        .map(|v| {
            json!({
                "name":v.name,"status":v.status,"validation_status":v.validation_status,
                "verification_status":v.verification_status
            })
        })
        .collect();
    json!({"status":"ok","project":detail.project,"deployments":deployments,"domains":domains,
        "note":"Metadata only. Environment values, verification TXT values, source and logs are excluded. Deployment history is limited to 20 and domains to 100."})
}

pub(super) async fn database_schema(g: &Guard, id: &str) -> Result<Value, rmcp::ErrorData> {
    let schema = super::super::d1::schema(g, id).await.map_err(error)?;
    let tables: Vec<_> = schema
        .tables
        .into_iter()
        .map(|t| {
            let columns: Vec<_> = t
                .columns
                .into_iter()
                .map(|c| {
                    json!({
                        "name":c.name,"declared_type":c.declared_type,"not_null":c.not_null,
                        "pk_order":c.pk_order,"generated":c.generated
                    })
                })
                .collect();
            json!({"name":t.name,"object_type":t.object_type,"columns":columns})
        })
        .collect();
    let indexes: Vec<_> = schema
        .indexes
        .into_iter()
        .map(|i| {
            json!({
                "name":i.name,"table":i.table,"unique":i.unique,"columns":i.columns
            })
        })
        .collect();
    Ok(
        json!({"status":"ok","database_id":id,"tables":tables,"indexes":indexes,
        "relationships":schema.relationships,"fingerprint":schema.fingerprint,
        "note":"Schema metadata only; no rows, SQL definitions or default values."}),
    )
}

pub(super) fn mail_summary(raw: &Value) -> Value {
    let section = |name: &str| {
        let value = &raw[name];
        if value.get("error").is_some() {
            return json!({"status":"unavailable"});
        }
        match value.get("value") {
            Some(v) if name == "sending" => {
                json!({"status":"ok","domains":v.as_array().map(|rows| rows.iter().take(100).map(|r| fields(r,&["name","enabled","status"])).collect::<Vec<_>>())})
            }
            Some(v) => {
                json!({"status":"ok","settings":fields(v,&["enabled","status","name","skip_wizard"])})
            }
            None => json!({"status":"unavailable"}),
        }
    };
    json!({"status":"ok","zone":raw["zone"],"zone_status":raw["zone_status"],
        "routing":section("routing"),"sending":section("sending"),
        "note":"DNS values, verification tokens and email message content are excluded. At most 100 sending domains are shown; use the dashboard for the full inventory."})
}

pub(super) fn mail_diagnostics(mut raw: Value) -> Value {
    if let Some(checks) = raw.get_mut("checks").and_then(Value::as_array_mut) {
        for c in checks {
            // The backend embeds upstream errors in diagnostic detail strings.
            if c["status"] == "unknown" {
                c["detail"] = json!("This check could not be verified. Review permissions and provider status in FlareArc.");
            }
        }
    }
    raw
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_pagination_is_bounded_and_reports_remaining_items() {
        let input = ListInput {
            offset: 1,
            limit: Some(1),
        };
        let out = input.page(vec!["a", "b", "c"]).unwrap();
        assert_eq!(out["items"], json!(["b"]));
        assert_eq!(out["next_offset"], 2);
        assert!(ListInput {
            offset: 0,
            limit: Some(101)
        }
        .page(vec![1])
        .is_err());
    }

    #[test]
    fn mail_projection_excludes_dns_tokens_and_provider_errors() {
        let raw = json!({"zone":"example.com","routing":{"value":{"status":"ready","token":"SECRET"}},
            "routing_dns":{"value":[{"content":"SECRET"}]},"sending":{"error":"Bearer SECRET"}});
        let out = mail_summary(&raw).to_string();
        assert!(out.contains("ready"));
        assert!(!out.contains("SECRET"));
        let out =
            mail_diagnostics(json!({"checks":[{"status":"unknown","detail":"Bearer SECRET"}]}));
        assert!(!out.to_string().contains("SECRET"));
    }

    #[test]
    fn upstream_errors_and_oversized_results_do_not_leak() {
        assert!(!error(AppError::Upstream("Bearer SECRET".into()))
            .to_string()
            .contains("SECRET"));
        assert!(bounded(json!({"data":"x".repeat(129 * 1024)})).is_err());
    }

    #[test]
    fn pages_projection_excludes_variables_and_domain_verification_values() {
        let mut detail = crate::cloud_deploy::DeployProjectDetail::default();
        detail.variables.push(crate::cloud_deploy::DeployVariable {
            value: Some("SECRET".into()),
            ..Default::default()
        });
        detail.domains.push(crate::cloud_deploy::DomainStatus {
            name: "example.com".into(),
            txt_value: Some("SECRET".into()),
            ..Default::default()
        });
        let out = page_metadata(detail).to_string();
        assert!(out.contains("example.com"));
        assert!(!out.contains("SECRET"));
    }
}
