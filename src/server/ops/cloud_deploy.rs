//! Cloudflare Pages, Workers and public GitHub adapters for FlareArc Deploy.

use crate::cloud_deploy::*;
use crate::logic::{cloud_deploy as logic, validate};
use crate::model::AppError;
use crate::server::guard::Guard;
use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::Method;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

const CF_DASH: &str = "https://dash.cloudflare.com";
const GITHUB_DOCS: &str =
    "https://docs.github.com/en/apps/using-github-apps/installing-your-own-github-app";
const MAX_LOG_LINES: usize = 2_000;
const MAX_REPO_FILES: usize = 24;
const MAX_REPO_FILE_BYTES: usize = 512 * 1024;

/// Shared account-scoped Worker identity list for Deploy and Workers Studio.
pub(crate) async fn worker_rows(g: &Guard) -> Result<Vec<Value>, AppError> {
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

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn at(v: &Value, pointer: &str) -> Option<String> {
    v.pointer(pointer)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn valid_name(label: &str, value: &str) -> Result<String, AppError> {
    let value = value.trim();
    if value.is_empty()
        || value.len() > 64
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(AppError::Invalid(format!(
            "{label} contains unsupported characters."
        )));
    }
    Ok(value.to_string())
}

fn valid_uuid(label: &str, value: &str) -> Result<String, AppError> {
    let value = value.trim();
    if value.len() < 8
        || value.len() > 64
        || !value.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
    {
        return Err(AppError::Invalid(format!("{label} is invalid.")));
    }
    Ok(value.to_string())
}

fn dashboard(account: &str, suffix: &str) -> String {
    format!("{CF_DASH}/{account}/workers-and-pages{suffix}")
}

fn page_project(v: &Value) -> Option<DeployProject> {
    let name = text(v, "name")?;
    let canonical = v.get("canonical_deployment").unwrap_or(&Value::Null);
    let status = at(canonical, "/latest_stage/status")
        .or_else(|| at(canonical, "/stages/4/status"))
        .unwrap_or_else(|| {
            if canonical.is_null() {
                "not deployed".into()
            } else {
                "unknown".into()
            }
        });
    let source = v.get("source").unwrap_or(&Value::Null);
    let owner = at(source, "/config/owner");
    let repo = at(source, "/config/repo_name");
    Some(DeployProject {
        provider_id: text(v, "id").unwrap_or_else(|| name.clone()),
        name: name.clone(),
        platform: DeployPlatform::Pages,
        worker_tag: None,
        status,
        production_url: text(canonical, "url")
            .or_else(|| text(v, "subdomain").map(|s| format!("https://{s}"))),
        repository: owner.zip(repo).map(|(o, r)| format!("{o}/{r}")),
        framework: None,
        branch: text(v, "production_branch").or_else(|| at(source, "/config/production_branch")),
        modified_on: text(v, "modified_on").or_else(|| text(canonical, "modified_on")),
        live_deployment_id: text(canonical, "id"),
        git_connected: !source.is_null(),
    })
}

fn worker_project(v: &Value) -> Option<DeployProject> {
    let name = text(v, "id")?;
    let routes = v
        .get("routes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let url = routes
        .iter()
        .filter_map(|r| text(r, "pattern"))
        .find(|r| !r.contains('*'))
        .map(|r| format!("https://{r}"));
    Some(DeployProject {
        name,
        platform: DeployPlatform::Workers,
        provider_id: text(v, "tag").unwrap_or_default(),
        worker_tag: text(v, "tag"),
        status: "deployed".into(),
        production_url: url,
        repository: None,
        framework: None,
        branch: None,
        modified_on: text(v, "modified_on"),
        live_deployment_id: None,
        git_connected: matches!(
            text(v, "last_deployed_from").as_deref(),
            Some("workers-builds" | "github" | "gitlab")
        ),
    })
}

/// Pages-only inventory for scoped clients. Does not read Workers or environment values.
pub async fn pages_projects(g: &Guard) -> Result<Vec<DeployProject>, AppError> {
    let rows = g
        .app
        .cf
        .get_all(
            g.az(),
            &format!("/accounts/{}/pages/projects", g.account),
            &[("per_page", "10".into())],
        )
        .await
        .map_err(|e| g.map(e))?;
    let mut projects: Vec<_> = rows.iter().filter_map(page_project).collect();
    projects.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(projects)
}

pub async fn projects(g: &Guard) -> Result<DeployProjectList, AppError> {
    let mut out = DeployProjectList::default();
    let pages_path = format!("/accounts/{}/pages/projects", g.account);
    match g
        .app
        .cf
        .get_all(g.az(), &pages_path, &[("per_page", "10".into())])
        .await
    {
        Ok(rows) => out.projects.extend(rows.iter().filter_map(page_project)),
        Err(e) => out.issues.push(ProviderIssue {
            platform: DeployPlatform::Pages,
            message: e.to_string(),
        }),
    }
    match worker_rows(g).await {
        Ok(rows) => out.projects.extend(rows.iter().filter_map(worker_project)),
        Err(e) => out.issues.push(ProviderIssue {
            platform: DeployPlatform::Workers,
            message: e.to_string(),
        }),
    }
    if out.projects.is_empty() && out.issues.len() == 2 {
        return Err(AppError::Forbidden("The OAuth grant cannot read Pages or Workers. Reconnect after the operator adds the official read scopes.".into()));
    }
    out.projects.sort_by(|a, b| {
        b.modified_on
            .cmp(&a.modified_on)
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(out)
}

fn page_deployment(v: &Value, live_id: Option<&str>) -> Option<Deployment> {
    let id = text(v, "id")?;
    let status = at(v, "/latest_stage/status")
        .or_else(|| {
            v.get("stages")
                .and_then(Value::as_array)
                .and_then(|a| a.last())
                .and_then(|s| text(s, "status"))
        })
        .unwrap_or_else(|| "unknown".into());
    let created = text(v, "created_on");
    let modified = text(v, "modified_on");
    let environment = text(v, "environment").unwrap_or_else(|| "preview".into());
    let terminal = matches!(
        status.as_str(),
        "success" | "failure" | "canceled" | "skipped"
    );
    Some(Deployment {
        live: live_id.is_some_and(|x| x == id),
        stages: v
            .get("stages")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|stage| Some((text(stage, "name")?, text(stage, "status")?)))
            .collect(),
        can_cancel: false,
        can_retry: terminal && status != "success",
        can_rollback: environment == "production"
            && status == "success"
            && !live_id.is_some_and(|x| x == id),
        id,
        status,
        outcome: None,
        environment,
        url: text(v, "url"),
        created_on: created.clone(),
        modified_on: modified.clone(),
        duration_ms: duration_ms(created.as_deref(), modified.as_deref()),
        commit: DeployCommit {
            hash: at(v, "/deployment_trigger/metadata/commit_hash"),
            message: at(v, "/deployment_trigger/metadata/commit_message"),
            branch: at(v, "/deployment_trigger/metadata/branch"),
            author: at(v, "/deployment_trigger/metadata/commit_author"),
        },
        version_id: None,
    })
}

fn worker_deployment(v: &Value, first: bool) -> Option<Deployment> {
    let id = text(v, "id")?;
    let versions = v
        .get("versions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let version_id = versions
        .iter()
        .max_by(|a, b| {
            a.get("percentage")
                .and_then(Value::as_f64)
                .partial_cmp(&b.get("percentage").and_then(Value::as_f64))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .and_then(|v| text(v, "version_id"));
    Some(Deployment {
        id,
        status: if first {
            "live".into()
        } else {
            "inactive".into()
        },
        outcome: None,
        environment: "production".into(),
        url: None,
        created_on: text(v, "created_on"),
        modified_on: None,
        duration_ms: None,
        commit: DeployCommit::default(),
        stages: Vec::new(),
        live: first,
        can_cancel: false,
        can_retry: false,
        can_rollback: !first && version_id.is_some(),
        version_id,
    })
}

fn worker_build(v: &Value, live_versions: &[String]) -> Option<Deployment> {
    let id = text(v, "build_uuid")?;
    let status = text(v, "status").unwrap_or_else(|| "stopped".into());
    let outcome = text(v, "build_outcome");
    let meta = v.get("build_trigger_metadata").unwrap_or(&Value::Null);
    let version_id = text(v, "version_id").or_else(|| at(v, "/deployable/version_id"));
    Some(Deployment {
        id,
        status: status.clone(),
        stages: Vec::new(),
        outcome: outcome.clone(),
        environment: if at(meta, "/branch").is_some() {
            "git".into()
        } else {
            "build".into()
        },
        url: text(v, "preview_url"),
        created_on: text(v, "created_on"),
        modified_on: text(v, "stopped_on"),
        duration_ms: duration_ms(
            text(v, "created_on").as_deref(),
            text(v, "stopped_on").as_deref(),
        ),
        commit: DeployCommit {
            hash: text(meta, "commit_hash"),
            message: text(meta, "commit_message"),
            branch: text(meta, "branch"),
            author: text(meta, "author"),
        },
        live: version_id
            .as_ref()
            .is_some_and(|id| live_versions.contains(id)),
        can_cancel: matches!(status.as_str(), "queued" | "initializing" | "running"),
        can_retry: matches!(
            outcome.as_deref(),
            Some("fail" | "cancelled" | "terminated")
        ),
        can_rollback: version_id.is_some()
            && !version_id
                .as_ref()
                .is_some_and(|id| live_versions.contains(id)),
        version_id,
    })
}

fn duration_ms(start: Option<&str>, end: Option<&str>) -> Option<u64> {
    let a =
        time::OffsetDateTime::parse(start?, &time::format_description::well_known::Rfc3339).ok()?;
    let b =
        time::OffsetDateTime::parse(end?, &time::format_description::well_known::Rfc3339).ok()?;
    u64::try_from((b - a).whole_milliseconds()).ok()
}

fn page_domain(v: &Value) -> Option<DomainStatus> {
    Some(DomainStatus {
        name: text(v, "name")?,
        status: text(v, "status").unwrap_or_else(|| "unknown".into()),
        validation_status: at(v, "/validation_data/status"),
        verification_status: at(v, "/verification_data/status"),
        error: at(v, "/validation_data/error_message")
            .or_else(|| at(v, "/verification_data/error_message")),
        txt_name: at(v, "/validation_data/txt_name"),
        txt_value: at(v, "/validation_data/txt_value"),
    })
}

fn variables_from_pages(v: &Value) -> Vec<DeployVariable> {
    let mut out = Vec::new();
    for env in ["production", "preview"] {
        if let Some(vars) = v
            .pointer(&format!("/deployment_configs/{env}/env_vars"))
            .and_then(Value::as_object)
        {
            for (name, item) in vars {
                let secret = text(item, "type").as_deref() == Some("secret_text");
                out.push(DeployVariable {
                    name: name.clone(),
                    environment: env.into(),
                    secret,
                    value: (!secret).then(|| text(item, "value")).flatten(),
                });
            }
        }
    }
    out.sort_by(|a, b| {
        a.environment
            .cmp(&b.environment)
            .then_with(|| a.name.cmp(&b.name))
    });
    out
}

fn bindings_from_settings(v: &Value) -> Vec<DeployBinding> {
    v.get("bindings")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|b| {
            Some(DeployBinding {
                name: text(b, "name")?,
                kind: text(b, "type").unwrap_or_else(|| "unknown".into()),
                resource: text(b, "id")
                    .or_else(|| text(b, "namespace_id"))
                    .or_else(|| text(b, "bucket_name"))
                    .or_else(|| text(b, "database_id")),
            })
        })
        .collect()
}

fn hooks_from(v: &Value) -> Vec<DeployHook> {
    let values: Vec<&Value> = v.as_array().map(|a| a.iter().collect()).unwrap_or_else(|| {
        v.get("deploy_hooks")
            .and_then(Value::as_array)
            .map(|a| a.iter().collect())
            .unwrap_or_default()
    });
    values
        .into_iter()
        .filter_map(|h| {
            Some(DeployHook {
                id: text(h, "deploy_hook_uuid")?,
                name: text(h, "deploy_hook_name").unwrap_or_else(|| "Deploy hook".into()),
                branch: text(h, "branch").unwrap_or_default(),
                created_on: text(h, "created_on"),
            })
        })
        .collect()
}

pub async fn project(
    g: &Guard,
    platform: DeployPlatform,
    raw_name: &str,
) -> Result<DeployProjectDetail, AppError> {
    let name = valid_name("Project", raw_name)?;
    match platform {
        DeployPlatform::Pages => page_detail(g, &name).await,
        DeployPlatform::Workers => worker_detail(g, &name).await,
    }
}

async fn page_detail(g: &Guard, name: &str) -> Result<DeployProjectDetail, AppError> {
    let base = format!("/accounts/{}/pages/projects/{name}", g.account);
    let raw = g
        .app
        .cf
        .get_value(g.az(), &base, &[])
        .await
        .map_err(|e| g.map(e))?;
    let project = page_project(&raw).ok_or_else(|| {
        AppError::Upstream("Cloudflare returned an incomplete Pages project.".into())
    })?;
    let rows = g
        .app
        .cf
        .get_all(
            g.az(),
            &format!("{base}/deployments"),
            &[("per_page", "10".into())],
        )
        .await
        .map_err(|e| g.map(e))?;
    let deployments = rows
        .iter()
        .filter_map(|v| page_deployment(v, project.live_deployment_id.as_deref()))
        .collect();
    let domains = g
        .app
        .cf
        .get_all(
            g.az(),
            &format!("{base}/domains"),
            &[("per_page", "10".into())],
        )
        .await
        .unwrap_or_default()
        .iter()
        .filter_map(page_domain)
        .collect();
    Ok(DeployProjectDetail { variables: variables_from_pages(&raw), project, deployments, domains, bindings: vec![], hooks: vec![], environment_capability: Capability { available:true, ..Default::default() }, domain_capability: Capability { available:true, ..Default::default() }, binding_capability: Capability { available:false, reason:Some("Pages Functions bindings are source/deployment configuration. Manage them in the repository or Cloudflare Dashboard to avoid overwriting provider state.".into()), dashboard_url:Some(dashboard(&g.account,"")) }, hook_capability: Capability { available:false, reason:Some("Pages deploy hook management is not exposed through the OAuth contract used here. Existing native Git deployment continues independently of FlareArc.".into()), dashboard_url:Some(dashboard(&g.account,"")) }, usage_note:"Cloudflare does not expose a stable per-project quota value through this response. Review the Pages limits for the current plan.".into() })
}

async fn worker_detail(g: &Guard, name: &str) -> Result<DeployProjectDetail, AppError> {
    let base = format!("/accounts/{}/workers/scripts/{name}", g.account);
    // The per-script endpoint downloads code (often multipart), so metadata must come from the
    // typed list endpoint. This also avoids ever pulling user source into FlareArc.
    let raw = worker_rows(g)
        .await?
        .into_iter()
        .find(|row| text(row, "id").as_deref() == Some(name))
        .ok_or_else(|| AppError::NotFound("Worker not found in the selected account.".into()))?;
    let mut project = worker_project(&raw)
        .ok_or_else(|| AppError::Upstream("Cloudflare returned an incomplete Worker.".into()))?;
    let deploy_rows = g
        .app
        .cf
        .get_all(g.az(), &format!("{base}/deployments"), &[])
        .await
        .unwrap_or_default();
    let deploy_rows: Vec<Value> = deploy_rows
        .into_iter()
        .flat_map(|row| {
            row.get("deployments")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_else(|| vec![row])
        })
        .collect();
    let worker_deployments: Vec<_> = deploy_rows
        .iter()
        .enumerate()
        .filter_map(|(i, v)| worker_deployment(v, i == 0))
        .collect();
    project.live_deployment_id = worker_deployments.first().map(|d| d.id.clone());
    let live_versions: Vec<String> = worker_deployments
        .iter()
        .filter(|d| d.live)
        .filter_map(|d| d.version_id.clone())
        .collect();
    let tag = project
        .worker_tag
        .clone()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| name.to_string());
    let build_rows = g
        .app
        .cf
        .get_all(
            g.az(),
            &format!("/accounts/{}/builds/workers/{tag}/builds", g.account),
            &[],
        )
        .await
        .unwrap_or_default();
    let deployments = if build_rows.is_empty() {
        worker_deployments
    } else {
        build_rows
            .iter()
            .filter_map(|v| worker_build(v, &live_versions))
            .collect()
    };
    let settings = g
        .app
        .cf
        .get_value(g.az(), &format!("{base}/settings"), &[])
        .await
        .unwrap_or(Value::Null);
    let hooks_raw = g
        .app
        .cf
        .get_value(
            g.az(),
            &format!("/accounts/{}/builds/workers/{name}/deploy_hooks", g.account),
            &[],
        )
        .await
        .unwrap_or(Value::Null);
    Ok(DeployProjectDetail { project, deployments, domains:vec![], variables:vec![], bindings:bindings_from_settings(&settings), hooks:hooks_from(&hooks_raw), environment_capability: Capability { available:false, reason:Some("Workers runtime secrets are write-only and may be owned by Wrangler. Edit the repository configuration or use the Cloudflare Dashboard so an upload does not replace unrelated bindings.".into()), dashboard_url:Some(dashboard(&g.account,"")) }, domain_capability: Capability { available:false, reason:Some("Workers custom domains and routes have different ownership rules. Use the Cloudflare domain UI to review conflicts before changing traffic.".into()), dashboard_url:Some(dashboard(&g.account,"")) }, binding_capability: Capability { available:false, reason:Some("Bindings require a complete version/settings mutation. FlareArc shows the current bindings but does not replace a partial version.".into()), dashboard_url:Some(dashboard(&g.account,"")) }, hook_capability: Capability { available:true, ..Default::default() }, usage_note:"Build quota and Workers usage are unavailable when Cloudflare does not return plan usage for this OAuth grant.".into() })
}

fn redact(line: &str) -> String {
    let mut out = line
        .replace('\0', "")
        .chars()
        .filter(|c| *c == '\n' || *c == '\t' || !c.is_control())
        .take(16_384)
        .collect::<String>();
    for marker in [
        "authorization:",
        "cookie:",
        "set-cookie:",
        "api_token=",
        "token=",
        "password=",
    ] {
        loop {
            let lower = out.to_ascii_lowercase();
            let Some(i) = lower.find(marker) else {
                break;
            };
            let end = out[i..]
                .find(['\n', ' ', '\t'])
                .map(|n| i + n)
                .unwrap_or(out.len());
            out.replace_range(i..end, "[redacted]");
        }
    }
    out
}

pub async fn logs(
    g: &Guard,
    platform: DeployPlatform,
    raw_name: &str,
    raw_id: &str,
    cursor: Option<String>,
) -> Result<DeployLog, AppError> {
    let name = valid_name("Project", raw_name)?;
    let id = valid_uuid("Deployment", raw_id)?;
    let path = match platform {
        DeployPlatform::Pages => format!(
            "/accounts/{}/pages/projects/{name}/deployments/{id}/history/logs",
            g.account
        ),
        DeployPlatform::Workers => format!("/accounts/{}/builds/builds/{id}/logs", g.account),
    };
    let query = cursor
        .filter(|c| c.len() <= 256)
        .map(|c| vec![("cursor", c)])
        .unwrap_or_default();
    let v = g
        .app
        .cf
        .get_value(g.az(), &path, &query)
        .await
        .map_err(|e| g.map(e))?;
    let mut lines = Vec::new();
    if platform == DeployPlatform::Pages {
        let offset = v
            .get("data")
            .and_then(Value::as_array)
            .map(|items| items.len().saturating_sub(MAX_LOG_LINES))
            .unwrap_or(0);
        for item in v
            .get("data")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .skip(offset)
            .take(MAX_LOG_LINES)
        {
            lines.push(format!(
                "{}  {}",
                text(item, "ts").unwrap_or_default(),
                redact(&text(item, "line").unwrap_or_default())
            ));
        }
        Ok(DeployLog {
            cursor: None,
            truncated: v
                .get("total")
                .and_then(Value::as_u64)
                .is_some_and(|n| n as usize > lines.len()),
            lines,
        })
    } else {
        for row in v
            .get("lines")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .take(MAX_LOG_LINES)
        {
            if let Some(parts) = row.as_array() {
                let stamp = parts.first().map(Value::to_string).unwrap_or_default();
                let line = parts.get(1).and_then(Value::as_str).unwrap_or_default();
                lines.push(format!("{stamp}  {}", redact(line)));
            }
        }
        Ok(DeployLog {
            cursor: text(&v, "cursor"),
            truncated: v.get("truncated").and_then(Value::as_bool).unwrap_or(false),
            lines,
        })
    }
}

pub async fn deployment_action(
    g: &Guard,
    platform: DeployPlatform,
    raw_name: &str,
    raw_id: &str,
    action: DeploymentAction,
    version_id: Option<String>,
) -> Result<Deployment, AppError> {
    let name = valid_name("Project", raw_name)?;
    let id = valid_uuid("Deployment", raw_id)?;
    let (method, path, body) = match (platform, &action) {
        (DeployPlatform::Pages, DeploymentAction::Retry) => (
            Method::POST,
            format!(
                "/accounts/{}/pages/projects/{name}/deployments/{id}/retry",
                g.account
            ),
            json!({}),
        ),
        (DeployPlatform::Pages, DeploymentAction::Rollback) => (
            Method::POST,
            format!(
                "/accounts/{}/pages/projects/{name}/deployments/{id}/rollback",
                g.account
            ),
            json!({}),
        ),
        (DeployPlatform::Workers, DeploymentAction::Cancel) => (
            Method::PUT,
            format!("/accounts/{}/builds/builds/{id}/cancel", g.account),
            json!({}),
        ),
        (DeployPlatform::Workers, DeploymentAction::Rollback) => {
            let version = valid_uuid("Version", version_id.as_deref().unwrap_or_default())?;
            let deployed = crate::server::workers::rollback_from_deploy(g, &name, &version).await?;
            return worker_deployment(&deployed,true).ok_or_else(||AppError::Upstream("Rollback was accepted but returned incomplete metadata. Refresh deployment history.".into()));
        }
        _ => {
            return Err(AppError::Invalid(
                "That action is not supported for this provider and deployment state.".into(),
            ))
        }
    };
    let env = g
        .app
        .cf
        .send(g.az(), method, &path, &[], Some(&body))
        .await
        .map_err(|e| g.map(e))?;
    match platform {
        DeployPlatform::Pages => page_deployment(&env.result, None),
        DeployPlatform::Workers => worker_build(&env.result, &[]),
    }
    .ok_or_else(|| {
        AppError::Upstream(
            "Cloudflare accepted the action but returned an incomplete deployment.".into(),
        )
    })
}

pub async fn add_domain(
    g: &Guard,
    platform: DeployPlatform,
    raw_name: &str,
    input: DomainInput,
) -> Result<DomainStatus, AppError> {
    if platform != DeployPlatform::Pages {
        return Err(AppError::Invalid("Workers custom domains must be reviewed in Cloudflare Dashboard because routes and domains have different traffic ownership.".into()));
    }
    let name = valid_name("Project", raw_name)?;
    let domain = validate::hostname(&input.name, false).map_err(AppError::Invalid)?;
    let path = format!("/accounts/{}/pages/projects/{name}/domains", g.account);
    let v = g
        .app
        .cf
        .post(g.az(), &path, &json!({"name":domain}))
        .await
        .map_err(|e| g.map(e))?;
    page_domain(&v).ok_or_else(|| {
        AppError::Upstream("Cloudflare returned an incomplete domain status.".into())
    })
}

pub async fn remove_domain(
    g: &Guard,
    platform: DeployPlatform,
    raw_name: &str,
    raw_domain: &str,
) -> Result<(), AppError> {
    if platform != DeployPlatform::Pages {
        return Err(AppError::Invalid(
            "Workers custom domains must be removed in Cloudflare Dashboard.".into(),
        ));
    }
    let name = valid_name("Project", raw_name)?;
    let domain = validate::hostname(raw_domain, false).map_err(AppError::Invalid)?;
    g.app
        .cf
        .delete(
            g.az(),
            &format!(
                "/accounts/{}/pages/projects/{name}/domains/{domain}",
                g.account
            ),
        )
        .await
        .map_err(|e| g.map(e))?;
    Ok(())
}

pub async fn save_variable(
    g: &Guard,
    platform: DeployPlatform,
    raw_name: &str,
    input: VariableInput,
) -> Result<(), AppError> {
    if platform != DeployPlatform::Pages {
        return Err(AppError::Invalid("Workers variables and secrets must be updated through a complete Worker version or its native build configuration.".into()));
    }
    let name = valid_name("Project", raw_name)?;
    let key = input.name.trim();
    if key.is_empty()
        || key.len() > 100
        || !key
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
    {
        return Err(AppError::Invalid(
            "Variable name must use uppercase letters, numbers and underscores.".into(),
        ));
    }
    if input.value.len() > 16 * 1024 {
        return Err(AppError::Invalid("Variable value is too large.".into()));
    }
    let env = match input.environment.as_str() {
        "production" => "production",
        "preview" => "preview",
        _ => return Err(AppError::Invalid("Choose production or preview.".into())),
    };
    let path = format!("/accounts/{}/pages/projects/{name}", g.account);
    let current = g
        .app
        .cf
        .get_value(g.az(), &path, &[])
        .await
        .map_err(|e| g.map(e))?;
    let mut configs = current
        .get("deployment_configs")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let vars = configs
        .pointer_mut(&format!("/{env}/env_vars"))
        .and_then(Value::as_object_mut)
        .ok_or_else(|| {
            AppError::Upstream(
                "Cloudflare did not return editable deployment environment configuration.".into(),
            )
        })?;
    vars.insert(
        key.into(),
        json!({"type":if input.secret{"secret_text"}else{"plain_text"},"value":input.value}),
    );
    g.app
        .cf
        .patch(g.az(), &path, &json!({"deployment_configs":configs}))
        .await
        .map_err(|e| g.map(e))?;
    Ok(())
}

pub async fn delete_project(
    g: &Guard,
    platform: DeployPlatform,
    raw_name: &str,
    confirmation: &str,
) -> Result<(), AppError> {
    let name = valid_name("Project", raw_name)?;
    if confirmation != name {
        return Err(AppError::Invalid(
            "Type the exact project name to confirm deletion.".into(),
        ));
    }
    let path = match platform {
        DeployPlatform::Pages => format!("/accounts/{}/pages/projects/{name}", g.account),
        DeployPlatform::Workers => format!("/accounts/{}/workers/scripts/{name}", g.account),
    };
    g.app.cf.delete(g.az(), &path).await.map_err(|e| g.map(e))?;
    Ok(())
}

pub async fn create_hook(
    g: &Guard,
    platform: DeployPlatform,
    raw_name: &str,
    input: HookInput,
) -> Result<DeployHook, AppError> {
    if platform != DeployPlatform::Workers {
        return Err(AppError::Invalid(
            "Pages deploy hooks are managed in Cloudflare Dashboard for this OAuth flow.".into(),
        ));
    }
    let name = valid_name("Worker", raw_name)?;
    let hook_name = input.name.trim();
    let branch = input.branch.trim();
    if hook_name.is_empty() || hook_name.len() > 58 || branch.is_empty() || branch.len() > 255 {
        return Err(AppError::Invalid("Enter a hook name and branch.".into()));
    }
    let path = format!("/accounts/{}/builds/workers/{name}/deploy_hooks", g.account);
    let v = g
        .app
        .cf
        .post(
            g.az(),
            &path,
            &json!({"deploy_hook_name":hook_name,"branch":branch}),
        )
        .await
        .map_err(|e| g.map(e))?;
    hooks_from(&json!([v]))
        .into_iter()
        .next()
        .ok_or_else(|| AppError::Upstream("Cloudflare returned an incomplete deploy hook.".into()))
}

pub async fn remove_hook(
    g: &Guard,
    platform: DeployPlatform,
    raw_name: &str,
    raw_id: &str,
) -> Result<(), AppError> {
    if platform != DeployPlatform::Workers {
        return Err(AppError::Invalid(
            "Pages deploy hooks are managed in Cloudflare Dashboard.".into(),
        ));
    }
    let name = valid_name("Worker", raw_name)?;
    let id = valid_uuid("Deploy hook", raw_id)?;
    g.app
        .cf
        .delete(
            g.az(),
            &format!(
                "/accounts/{}/builds/workers/{name}/deploy_hooks/{id}",
                g.account
            ),
        )
        .await
        .map_err(|e| g.map(e))?;
    Ok(())
}

fn github_repo_parts(raw: &str) -> Result<(String, String), AppError> {
    let u = url::Url::parse(raw.trim()).map_err(|_| {
        AppError::Invalid("Enter a full https://github.com/owner/repository URL.".into())
    })?;
    if u.scheme() != "https"
        || u.host_str() != Some("github.com")
        || u.query().is_some()
        || u.fragment().is_some()
    {
        return Err(AppError::Invalid(
            "Only an official https://github.com repository URL is accepted.".into(),
        ));
    }
    let parts: Vec<_> = u
        .path_segments()
        .into_iter()
        .flatten()
        .filter(|p| !p.is_empty())
        .collect();
    if parts.len() != 2 {
        return Err(AppError::Invalid(
            "Repository URL must contain an owner and repository name.".into(),
        ));
    }
    if !parts.iter().all(|p| {
        p.len() <= 100
            && p.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
    }) {
        return Err(AppError::Invalid(
            "Repository owner or name is invalid.".into(),
        ));
    }
    Ok((parts[0].into(), parts[1].trim_end_matches(".git").into()))
}

async fn github_json(g: &Guard, path: &str) -> Result<Value, AppError> {
    let started = Instant::now();
    let url = format!("https://api.github.com{path}");
    tracing::info!(
        provider = "github",
        method = "GET",
        path,
        "outbound API request started"
    );
    let resp = g
        .app
        .http
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2026-03-10")
        .timeout(Duration::from_secs(12))
        .send()
        .await
        .map_err(|error| {
            tracing::error!(
                provider = "github",
                method = "GET",
                path,
                latency_ms = started.elapsed().as_millis(),
                timeout = error.is_timeout(),
                "outbound API request transport failure"
            );
            if error.is_timeout() {
                AppError::Upstream("GitHub did not answer in time.".into())
            } else {
                AppError::Upstream("Could not reach GitHub.".into())
            }
        })?;
    let status = resp.status();
    let request_id = resp
        .headers()
        .get("x-github-request-id")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("unavailable")
        .to_owned();
    let bytes = resp.bytes().await.map_err(|_| {
        tracing::error!(
            provider = "github",
            method = "GET",
            path,
            status = status.as_u16(),
            request_id,
            latency_ms = started.elapsed().as_millis(),
            "outbound API response body was cut off"
        );
        AppError::Upstream("GitHub response was cut off.".into())
    })?;
    let v: Value = serde_json::from_slice(&bytes).map_err(|_| {
        tracing::error!(
            provider = "github",
            method = "GET",
            path,
            status = status.as_u16(),
            request_id,
            latency_ms = started.elapsed().as_millis(),
            response_bytes = bytes.len(),
            "outbound API response was unreadable"
        );
        AppError::Upstream("GitHub returned an unreadable response.".into())
    })?;
    let status = status.as_u16();
    let latency_ms = started.elapsed().as_millis();
    if status >= 400 {
        tracing::error!(
            provider = "github",
            method = "GET",
            path,
            status,
            request_id,
            latency_ms,
            response_bytes = bytes.len(),
            github_error = v
                .get("message")
                .and_then(|value| value.as_str())
                .unwrap_or("No structured error returned"),
            "outbound API request failed"
        );
    } else {
        tracing::info!(
            provider = "github",
            method = "GET",
            path,
            status,
            request_id,
            latency_ms,
            response_bytes = bytes.len(),
            "outbound API request completed"
        );
    }
    match status {
        200 => Ok(v),
        403 => Err(AppError::RateLimited(60)),
        404 => Err(AppError::NotFound("The public repository was not found. Private repositories require the operator GitHub App.".into())),
        status => Err(AppError::Upstream(format!("GitHub returned HTTP {status}."))),
    }
}

pub async fn inspect_public_repo(
    g: &Guard,
    request: PublicRepoRequest,
) -> Result<RepoInspection, AppError> {
    let (owner, name) = github_repo_parts(&request.url)?;
    let repo = github_json(g, &format!("/repos/{owner}/{name}")).await?;
    if repo
        .get("private")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return Err(AppError::Forbidden(format!(
            "Private repositories need the operator GitHub App. See {GITHUB_DOCS}"
        )));
    }
    let default_branch = text(&repo, "default_branch").unwrap_or_else(|| "main".into());
    let branch = request
        .branch
        .filter(|b| !b.trim().is_empty())
        .unwrap_or_else(|| default_branch.clone());
    if branch.len() > 255 || branch.contains("..") || branch.contains(['?', '#']) {
        return Err(AppError::Invalid("Branch is invalid.".into()));
    }
    let root = logic::relative_path("Root directory", &request.root_dir, true)
        .map_err(AppError::Invalid)?;
    let prefix = if root.is_empty() {
        String::new()
    } else {
        format!("{root}/")
    };
    let wanted = [
        "package.json",
        "package-lock.json",
        "pnpm-lock.yaml",
        "yarn.lock",
        "bun.lockb",
        "wrangler.toml",
        "wrangler.json",
        "wrangler.jsonc",
        "next.config.js",
        "next.config.mjs",
        "next.config.ts",
        "astro.config.mjs",
        "nuxt.config.ts",
        "svelte.config.js",
        "vite.config.ts",
        "angular.json",
        "hugo.toml",
        "config.toml",
        ".nvmrc",
        ".env.example",
        "index.html",
        "requirements.txt",
        "manage.py",
        "pom.xml",
    ];
    let mut files = Vec::new();
    for file in wanted.into_iter().take(MAX_REPO_FILES) {
        let encoded = format!("{prefix}{file}")
            .split('/')
            .map(|s| {
                percent_encoding::utf8_percent_encode(s, percent_encoding::NON_ALPHANUMERIC)
                    .to_string()
            })
            .collect::<Vec<_>>()
            .join("/");
        let path = format!(
            "/repos/{owner}/{name}/contents/{encoded}?ref={}",
            percent_encoding::utf8_percent_encode(&branch, percent_encoding::NON_ALPHANUMERIC)
        );
        match github_json(g, &path).await {
            Ok(v) => {
                if text(&v, "encoding").as_deref() != Some("base64") {
                    continue;
                }
                let Some(raw) = text(&v, "content") else {
                    continue;
                };
                let compact = raw.replace(['\n', '\r'], "");
                if let Ok(bytes) = STANDARD.decode(compact) {
                    if bytes.len() <= MAX_REPO_FILE_BYTES {
                        if let Ok(content) = String::from_utf8(bytes) {
                            files.push(RepoFile {
                                path: file.into(),
                                content,
                            });
                        }
                    }
                }
            }
            Err(AppError::NotFound(_)) => {}
            Err(AppError::RateLimited(s)) => return Err(AppError::RateLimited(s)),
            Err(_) => {}
        }
    }
    let sha = github_json(
        g,
        &format!(
            "/repos/{owner}/{name}/commits/{}",
            percent_encoding::utf8_percent_encode(&branch, percent_encoding::NON_ALPHANUMERIC)
        ),
    )
    .await
    .ok()
    .and_then(|v| text(&v, "sha"));
    let repository = GitRepository {
        id: repo.get("id").map(Value::to_string).unwrap_or_default(),
        owner_id: repo
            .pointer("/owner/id")
            .map(Value::to_string)
            .unwrap_or_default(),
        owner: owner.clone(),
        name: name.clone(),
        full_name: format!("{owner}/{name}"),
        default_branch: branch,
        private: false,
        avatar_url: at(&repo, "/owner/avatar_url"),
        html_url: text(&repo, "html_url").unwrap_or(request.url),
        commit_sha: sha,
    };
    Ok(RepoInspection {
        repository,
        detection: logic::detect(&files),
    })
}

pub async fn preflight(g: &Guard, config: ProjectConfig) -> Result<DeployPreflight, AppError> {
    let config = logic::validate_config(config).map_err(AppError::Invalid)?;
    let list = projects(g).await?;
    let exists = list
        .projects
        .iter()
        .any(|p| p.platform == config.platform && p.name == config.name);
    let linked = list.projects.iter().any(|project| {
        project.git_connected
            && project.repository.as_deref().is_some_and(|repo| {
                repo.eq_ignore_ascii_case(&config.repository.full_name)
                    || repo
                        .trim_end_matches(".git")
                        .ends_with(&format!("/{}", config.repository.full_name))
            })
    });
    let mut out=DeployPreflight{valid:true,project_exists:exists,repository_access:"Public repository metadata verified through GitHub.".into(),git_connection:"Cloudflare GitHub App authorization is verified by Cloudflare when the project is created.".into(),platform:config.platform,checks:vec![("Project name".into(),"Valid".into()),("Production branch".into(),config.production_branch.clone()),("Build contract".into(),if config.build_command.is_empty(){"No build command".into()}else{config.build_command.clone()})],blockers:vec![],warnings:vec![]};
    if exists {
        out.valid = false;
        out.blockers.push("A project with this name and platform already exists. Open it instead of creating a duplicate.".into());
    }
    out.git_connection = if linked {
        format!(
            "Repository linked in Cloudflare: {}",
            config.repository.full_name
        )
    } else {
        "Connection not verified. Cloudflare will validate repository access when creating the project.".into()
    };
    out.checks
        .push(("GitHub connection".into(), out.git_connection.clone()));
    if let Some(manager) = config.package_manager.as_ref() {
        out.checks.push((
            "Package manager".into(),
            format!(
                "{manager} {}",
                config
                    .package_manager_version
                    .as_deref()
                    .unwrap_or("(Cloudflare default)")
            ),
        ));
        out.checks.push((
            "Dependencies".into(),
            "Installed before the build command".into(),
        ));
    }
    if config.platform == DeployPlatform::Workers {
        out.valid = false;
        out.blockers.push("Workers Builds needs an existing Worker tag, repository connection and durable build token. FlareArc will not create a public placeholder or substitute the user's OAuth token. Create/connect the Worker in Cloudflare, then refresh to manage it here.".into());
    }
    Ok(out)
}

pub async fn create_project(
    g: &Guard,
    config: ProjectConfig,
) -> Result<CreateProjectResult, AppError> {
    let config = logic::validate_config(config).map_err(AppError::Invalid)?;
    let pf = preflight(g, config.clone()).await?;
    if !pf.valid {
        return Err(AppError::Conflict(pf.blockers.join(" ")));
    }
    if config.platform != DeployPlatform::Pages {
        return Err(AppError::Invalid("Workers project creation is unavailable until Cloudflare returns an existing Worker tag, repository connection and usable build token for this account.".into()));
    }
    let mut body = json!({"name":config.name,"production_branch":config.production_branch,"build_config":{"build_command":config.build_command,"destination_dir":config.output_dir,"root_dir":config.root_dir},"source":{"type":"github","config":{"owner":config.repository.owner,"owner_id":config.repository.owner_id,"repo_name":config.repository.name,"repo_id":config.repository.id,"production_branch":config.production_branch,"deployments_enabled":config.production_deployments||config.preview_deployments,"production_deployments_enabled":config.production_deployments,"preview_deployment_setting":if config.preview_deployments{"all"}else{"none"}}}});
    let mut variables = serde_json::Map::new();
    if let Some(manager) = config.package_manager.as_deref() {
        let install = match manager {
            "npm" => "npm ci",
            "yarn"
                if config
                    .package_manager_version
                    .as_deref()
                    .is_some_and(|version| version.starts_with("1.")) =>
            {
                "yarn install --frozen-lockfile"
            }
            "yarn" => "yarn install --immutable",
            "pnpm" => "pnpm install --frozen-lockfile",
            "bun" => "bun install --frozen-lockfile",
            _ => unreachable!(),
        };
        variables.insert(
            "SKIP_DEPENDENCY_INSTALL".into(),
            json!({"type":"plain_text","value":"1"}),
        );
        body["build_config"]["build_command"] = json!(if config.build_command.trim().is_empty() {
            install.to_string()
        } else {
            format!("{install} && {}", config.build_command)
        });
        if let Some(version) = config.package_manager_version.as_deref() {
            let key = match manager {
                "npm" => "NPM_VERSION",
                "yarn" => "YARN_VERSION",
                "pnpm" => "PNPM_VERSION",
                "bun" => "BUN_VERSION",
                _ => unreachable!(),
            };
            variables.insert(key.into(), json!({"type":"plain_text","value":version}));
        }
    }
    if let Some(version) = config.node_version.as_deref() {
        variables.insert(
            "NODE_VERSION".into(),
            json!({"type":"plain_text","value":version}),
        );
    }
    if !variables.is_empty() {
        body["deployment_configs"] =
            json!({"production":{"env_vars":variables},"preview":{"env_vars":variables}});
    }
    let path = format!("/accounts/{}/pages/projects", g.account);
    let v = g
        .app
        .cf
        .post(g.az(), &path, &body)
        .await
        .map_err(|e| g.map(e))?;
    let project=page_project(&v).ok_or_else(||AppError::Upstream("Cloudflare created the Pages project but returned an incomplete response. Refresh Projects to reconcile it.".into()))?;
    let mut deployment = v
        .get("canonical_deployment")
        .and_then(|d| page_deployment(d, project.live_deployment_id.as_deref()));
    let mut note = None;
    if deployment.is_none() {
        match start_initial_build(g, &project.name).await {
            Ok(value) => deployment = Some(value),
            Err(error) => {
                tracing::error!(error = %error, "Pages project created but initial build failed");
                note = Some(format!("Project created, but the first build could not be started: {error}. Open Build and select Start build to retry."));
            }
        }
    }
    Ok(CreateProjectResult {
        project,
        deployment,
        note,
    })
}

/// Starts the first native Git build only while the project has no deployments.
pub async fn start_initial_build(g: &Guard, raw_name: &str) -> Result<Deployment, AppError> {
    static INITIAL_BUILD_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _initial_build = INITIAL_BUILD_LOCK.lock().await;
    let name = valid_name("Project", raw_name)?;
    let base = format!("/accounts/{}/pages/projects/{name}", g.account);
    let raw = g
        .app
        .cf
        .get_value(g.az(), &base, &[])
        .await
        .map_err(|e| g.map(e))?;
    if at(&raw, "/source/type").as_deref() != Some("github") {
        return Err(AppError::Invalid(
            "This project needs a native GitHub source before starting a Git build.".into(),
        ));
    }
    let rows = g
        .app
        .cf
        .get_all(
            g.az(),
            &format!("{base}/deployments"),
            &[("per_page", "10".into())],
        )
        .await
        .map_err(|e| g.map(e))?;
    if let Some(deployment) = rows.iter().find_map(|row| page_deployment(row, None)) {
        return Ok(deployment);
    }
    let branch = text(&raw, "production_branch")
        .ok_or_else(|| AppError::Invalid("The project has no production branch.".into()))?;
    let form = reqwest::multipart::Form::new().text("branch", branch);
    let result = g
        .app
        .cf
        .post_form(g.az(), &format!("{base}/deployments"), form)
        .await
        .map_err(|e| g.map(e))?;
    page_deployment(&result, None).ok_or_else(|| AppError::Upstream("Cloudflare accepted the build request but returned incomplete deployment metadata. Refresh Build to reconcile its state.".into()))
}
