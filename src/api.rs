//! Server functions: the only door between the browser and Cloudflare. Each call re-checks the
//! session, the CSRF token and that the account belongs to the OAuth grant.

use crate::cloud_deploy::*;
use crate::d1::*;
use crate::drive::*;
use crate::model::*;
use leptos::prelude::*;
use leptos::server_fn::codec::Json;

macro_rules! guarded {
    ($ctx:expr) => {
        crate::server::guard::guard(&$ctx).await?
    };
}

#[server(input = Json)]
pub async fn get_session() -> Result<SessionInfo, AppError> {
    let (app, a) = crate::server::guard::guard_session().await?;
    let g = a.entry.auth.lock().await;
    let auth = g.as_ref().ok_or(AppError::Unauthenticated)?;
    let expires_in = auth
        .expires_at
        .map(|t| {
            t.saturating_duration_since(std::time::Instant::now())
                .as_secs()
        })
        .unwrap_or(0);
    Ok(SessionInfo {
        csrf: a.entry.csrf.clone(),
        accounts: auth.accounts.clone(),
        scopes: auth.scopes.clone(),
        scopes_known: auth.scopes_known,
        optional_scopes_granted: app
            .cfg
            .optional_scopes
            .iter()
            .all(|scope| auth.scopes.contains(scope)),
        expires_in,
        has_refresh: auth.refresh.is_some(),
        dev_fixture: app.cfg.dev_fixture,
    })
}

#[server(input = Json)]
pub async fn list_zones(ctx: Ctx) -> Result<Vec<ZoneInfo>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::list_zones(&g).await
}

#[server(input = Json)]
pub async fn ssh_targets(ctx: Ctx) -> Result<Vec<SshTargetInfo>, AppError> {
    let g = guarded!(ctx);
    Ok(crate::server::ssh::list_for(
        &g.app.cfg.ssh_targets,
        &g.authed.accounts,
        &g.account,
    ))
}

// ------------------------------------------------------------------ tunnels

#[server(input = Json)]
pub async fn list_tunnels(ctx: Ctx) -> Result<Vec<Tunnel>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::tunnels::list(&g).await
}

#[server(input = Json)]
pub async fn create_tunnel(ctx: Ctx, name: String) -> Result<Tunnel, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::tunnels::create(&g, &name).await
}

#[server(input = Json)]
pub async fn rename_tunnel(ctx: Ctx, id: String, name: String) -> Result<Tunnel, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::tunnels::rename(&g, &id, &name).await
}

#[server(input = Json)]
pub async fn deps_of_tunnel(ctx: Ctx, id: String) -> Result<TunnelDeps, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::tunnels::dependencies(&g, &id).await
}

#[server(input = Json)]
pub async fn delete_tunnel(ctx: Ctx, id: String) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::tunnels::delete(&g, &id).await
}

#[server(input = Json)]
pub async fn tunnel_connectors(ctx: Ctx, id: String) -> Result<Vec<Connector>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::tunnels::connectors(&g, &id).await
}

/// Returns the tunnel token only when the user asks to reveal or copy it.
#[server(input = Json)]
pub async fn reveal_tunnel_token(ctx: Ctx, id: String) -> Result<String, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::tunnels::token(&g, &id).await
}

#[server(input = Json)]
pub async fn read_tunnel_config(ctx: Ctx, id: String) -> Result<TunnelConfig, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::tunnels::get_config(&g, &id).await
}

#[server(input = Json)]
pub async fn save_ingress(
    ctx: Ctx,
    id: String,
    base_version: Option<i64>,
    op: IngressOp,
    publish: Option<PublishOpts>,
) -> Result<SaveIngressResult, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::tunnels::save_ingress(&g, &id, base_version, op, publish).await
}

#[server(input = Json)]
pub async fn list_private_routes(ctx: Ctx) -> Result<Vec<PrivateRoute>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::tunnels::routes(&g).await
}

#[server(input = Json)]
pub async fn virtual_networks(ctx: Ctx) -> Result<Vec<VirtualNetwork>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::tunnels::virtual_networks(&g).await
}

#[server(input = Json)]
pub async fn create_private_route(ctx: Ctx, input: PrivateRouteInput) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::tunnels::create_route(&g, input).await
}

#[server(input = Json)]
pub async fn update_private_route(
    ctx: Ctx,
    id: String,
    input: PrivateRouteInput,
) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::tunnels::update_route(&g, &id, input).await
}

#[server(input = Json)]
pub async fn delete_private_route(ctx: Ctx, id: String) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::tunnels::delete_route(&g, &id).await
}

// ------------------------------------------------------------------- access

#[server(input = Json)]
pub async fn access_options(ctx: Ctx) -> Result<AccessLookups, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::access::lookups(&g).await
}

#[server(input = Json)]
pub async fn list_apps(ctx: Ctx) -> Result<Vec<AccessApp>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::access::list_apps(&g).await
}

#[server(input = Json)]
pub async fn create_app(ctx: Ctx, input: AccessAppInput) -> Result<AccessApp, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::access::create_app(&g, input).await
}

#[server(input = Json)]
pub async fn update_app(
    ctx: Ctx,
    id: String,
    input: AccessAppInput,
) -> Result<AccessApp, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::access::update_app(&g, &id, input).await
}

#[server(input = Json)]
pub async fn delete_app(ctx: Ctx, id: String) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::access::delete_app(&g, &id).await
}

#[server(input = Json)]
pub async fn list_policies(ctx: Ctx) -> Result<Vec<AccessPolicy>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::access::list_policies(&g).await
}

#[server(input = Json)]
pub async fn create_policy(ctx: Ctx, input: AccessPolicyInput) -> Result<AccessPolicy, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::access::create_policy(&g, input).await
}

#[server(input = Json)]
pub async fn update_policy(
    ctx: Ctx,
    id: String,
    input: AccessPolicyInput,
) -> Result<AccessPolicy, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::access::update_policy(&g, &id, input).await
}

#[server(input = Json)]
pub async fn delete_policy(ctx: Ctx, id: String) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::access::delete_policy(&g, &id).await
}

#[server(input = Json)]
pub async fn apps_using_policy(ctx: Ctx, id: String) -> Result<Vec<String>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::access::apps_using_policy(&g, &id).await
}

#[server(input = Json)]
pub async fn list_app_policies(ctx: Ctx, app_id: String) -> Result<Vec<AccessPolicy>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::access::app_policies(&g, &app_id).await
}

#[server(input = Json)]
pub async fn save_app_policy(
    ctx: Ctx,
    app_id: String,
    policy_id: Option<String>,
    input: AccessPolicyInput,
) -> Result<AccessPolicy, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::access::save_app_policy(&g, &app_id, policy_id.as_deref(), input).await
}

#[server(input = Json)]
pub async fn delete_app_policy(
    ctx: Ctx,
    app_id: String,
    policy_id: String,
) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::access::delete_app_policy(&g, &app_id, &policy_id).await
}

// ---------------------------------------------------------------------- dns

#[server(input = Json)]
pub async fn dns_list(ctx: Ctx, zone: String, query: DnsQuery) -> Result<DnsPage, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::dns::list(&g, &zone, &query).await
}

#[server(input = Json)]
pub async fn dns_create(ctx: Ctx, zone: String, input: DnsInput) -> Result<DnsRecord, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::dns::create(&g, &zone, input).await
}

#[server(input = Json)]
pub async fn dns_update(
    ctx: Ctx,
    zone: String,
    id: String,
    input: DnsInput,
) -> Result<DnsRecord, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::dns::update(&g, &zone, &id, input).await
}

#[server(input = Json)]
pub async fn dns_delete(ctx: Ctx, zone: String, id: String) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::dns::delete(&g, &zone, &id).await
}

#[server(input = Json)]
pub async fn dns_export_all(ctx: Ctx, zone: String) -> Result<Vec<DnsRecord>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::dns::export_all(&g, &zone).await
}

#[server(input = Json)]
pub async fn dns_import_batch(
    ctx: Ctx,
    zone: String,
    records: Vec<DnsInput>,
) -> Result<DnsImportResult, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::dns::import_batch(&g, &zone, records).await
}

// ---------------------------------------------------------------- redirects

#[server(input = Json)]
pub async fn redirects_list(ctx: Ctx, zone: String) -> Result<RedirectList, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::redirects::list(&g, &zone).await
}

#[server(input = Json)]
pub async fn redirect_create(
    ctx: Ctx,
    zone: String,
    input: RedirectInput,
) -> Result<RedirectList, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::redirects::create(&g, &zone, input).await
}

#[server(input = Json)]
pub async fn redirect_update(
    ctx: Ctx,
    zone: String,
    id: String,
    input: RedirectInput,
) -> Result<RedirectList, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::redirects::update(&g, &zone, &id, input).await
}

#[server(input = Json)]
pub async fn redirect_enable(
    ctx: Ctx,
    zone: String,
    id: String,
    enabled: bool,
) -> Result<RedirectList, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::redirects::set_enabled(&g, &zone, &id, enabled).await
}

#[server(input = Json)]
pub async fn redirect_move(
    ctx: Ctx,
    zone: String,
    id: String,
    position: u32,
) -> Result<RedirectList, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::redirects::move_rule(&g, &zone, &id, position).await
}

#[server(input = Json)]
pub async fn redirect_delete(ctx: Ctx, zone: String, id: String) -> Result<RedirectList, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::redirects::delete(&g, &zone, &id).await
}

// ------------------------------------------------------------------- deploy

#[server(input = Json)]
pub async fn quick_deploy(ctx: Ctx, input: DeployInput) -> Result<DeployReport, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::deploy::run(&g, input).await
}

// ---------------------------------------------------------- FlareArc Deploy

#[server(input = Json)]
pub async fn deploy_projects(ctx: Ctx) -> Result<DeployProjectList, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::cloud_deploy::projects(&g).await
}

#[server(input = Json)]
pub async fn fetch_deploy_project(
    ctx: Ctx,
    platform: DeployPlatform,
    name: String,
) -> Result<DeployProjectDetail, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::cloud_deploy::project(&g, platform, &name).await
}

#[server(input = Json)]
pub async fn deploy_logs(
    ctx: Ctx,
    platform: DeployPlatform,
    name: String,
    deployment_id: String,
    cursor: Option<String>,
) -> Result<DeployLog, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::cloud_deploy::logs(&g, platform, &name, &deployment_id, cursor).await
}

#[server(input = Json)]
pub async fn deploy_run_action(
    ctx: Ctx,
    platform: DeployPlatform,
    name: String,
    deployment_id: String,
    action: DeploymentAction,
    version_id: Option<String>,
) -> Result<Deployment, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::cloud_deploy::deployment_action(
        &g,
        platform,
        &name,
        &deployment_id,
        action,
        version_id,
    )
    .await
}

#[server(input = Json)]
pub async fn deploy_inspect_public_repo(
    ctx: Ctx,
    request: PublicRepoRequest,
) -> Result<RepoInspection, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::cloud_deploy::inspect_public_repo(&g, request).await
}

#[server(input = Json)]
pub async fn validate_deploy_config(
    ctx: Ctx,
    config: ProjectConfig,
) -> Result<DeployPreflight, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::cloud_deploy::preflight(&g, config).await
}

#[server(input = Json)]
pub async fn deploy_start_initial_build(ctx: Ctx, project: String) -> Result<Deployment, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::cloud_deploy::start_initial_build(&g, &project).await
}

#[server(input = Json)]
pub async fn deploy_create_project(
    ctx: Ctx,
    config: ProjectConfig,
) -> Result<CreateProjectResult, AppError> {
    let g = guarded!(ctx);
    let result = crate::server::ops::cloud_deploy::create_project(&g, config).await;
    if let Err(error) = &result {
        tracing::error!(
            error = %error,
            granted_scopes = ?g.authed.scopes,
            scopes_known = g.authed.scopes_known,
            "deploy project creation failed"
        );
    }
    result
}

#[server(input = Json)]
pub async fn deploy_add_domain(
    ctx: Ctx,
    platform: DeployPlatform,
    project: String,
    input: DomainInput,
) -> Result<DomainStatus, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::cloud_deploy::add_domain(&g, platform, &project, input).await
}

#[server(input = Json)]
pub async fn deploy_remove_domain(
    ctx: Ctx,
    platform: DeployPlatform,
    project: String,
    domain: String,
) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::cloud_deploy::remove_domain(&g, platform, &project, &domain).await
}

#[server(input = Json)]
pub async fn deploy_save_variable(
    ctx: Ctx,
    platform: DeployPlatform,
    project: String,
    input: VariableInput,
) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::cloud_deploy::save_variable(&g, platform, &project, input).await
}

#[server(input = Json)]
pub async fn deploy_create_hook(
    ctx: Ctx,
    platform: DeployPlatform,
    project: String,
    input: HookInput,
) -> Result<DeployHook, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::cloud_deploy::create_hook(&g, platform, &project, input).await
}

#[server(input = Json)]
pub async fn deploy_remove_hook(
    ctx: Ctx,
    platform: DeployPlatform,
    project: String,
    hook_id: String,
) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::cloud_deploy::remove_hook(&g, platform, &project, &hook_id).await
}

#[server(input = Json)]
pub async fn deploy_delete_project(
    ctx: Ctx,
    platform: DeployPlatform,
    project: String,
    confirmation: String,
) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::cloud_deploy::delete_project(&g, platform, &project, &confirmation).await
}

// ------------------------------------------------- zone detection, preflight, diagnostics

/// Read-only: finds the zone that covers a hostname. Safe to call while the user types.
#[server(input = Json)]
pub async fn detect_zone(
    ctx: Ctx,
    hostname: String,
    allow_url: bool,
) -> Result<ZoneDetection, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::detect_zone(&g, &hostname, allow_url).await
}

/// Read-only checks before a deploy. Never creates or changes anything.
#[server(input = Json)]
pub async fn preflight_deploy(ctx: Ctx, input: DeployInput) -> Result<Preflight, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::preflight::deploy(&g, input).await
}

/// On-demand, layer by layer connection check for a tunnel or one of its hostnames.
#[server(input = Json)]
pub async fn diagnose_connection(
    ctx: Ctx,
    tunnel_id: String,
    hostname: Option<String>,
) -> Result<Diagnosis, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::diagnose::run(&g, &tunnel_id, hostname).await
}

// ----------------------------------------------------------- remote access

#[server(input = Json)]
pub async fn remote_devices(ctx: Ctx) -> Result<Vec<RemoteDevice>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::remote_access::list(&g).await
}

#[server(input = Json)]
pub async fn remote_preview(
    ctx: Ctx,
    input: RemoteAccessInput,
) -> Result<RemoteAccessPlan, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::remote_access::preview(&g, input).await
}

#[server(input = Json)]
pub async fn remote_deploy(
    ctx: Ctx,
    input: RemoteAccessInput,
) -> Result<RemoteAccessReport, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::remote_access::deploy(&g, input).await
}

#[server(input = Json)]
pub async fn remote_import(ctx: Ctx) -> Result<Vec<RemoteDevice>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::remote_access::list(&g).await
}

#[server(input = Json)]
pub async fn remote_edit_input(ctx: Ctx, group_id: String) -> Result<RemoteAccessInput, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::remote_access::edit_input(&g, &group_id).await
}

#[server(input = Json)]
pub async fn remote_remove_preview(
    ctx: Ctx,
    group_id: String,
) -> Result<RemoteRemovePlan, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::remote_access::remove_preview(&g, &group_id).await
}

#[server(input = Json)]
pub async fn remote_remove(
    ctx: Ctx,
    group_id: String,
    confirm: bool,
) -> Result<RemoteAccessReport, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::remote_access::remove(&g, &group_id, confirm).await
}

// --------------------------------------------------------------- MCP Server

#[server(input = Json)]
pub async fn mcp_dashboard(ctx: Ctx) -> Result<McpDashboardInfo, AppError> {
    let g = guarded!(ctx);
    let grants = g
        .app
        .mcp
        .grants_for(&g.authed.sid)
        .into_iter()
        .map(|x| McpGrantInfo {
            id: x.id,
            client_name: x.client_name,
            account_id: x.account_id,
            zones: x.zones,
            mode: x.mode,
            tools: x.tools,
            created_at: x.created_at,
            last_used_at: x.last_used_at,
            expires_at: x.expires_at,
            revoked: x.revoked,
        })
        .collect();
    let plans = g.app.mcp.pending_plans(&g.authed.sid);
    let activity = g.app.mcp.activity_for(&g.authed.sid);
    Ok(McpDashboardInfo {
        enabled: g.app.cfg.mcp_enabled,
        endpoint: format!("{}/mcp", g.app.cfg.app_origin),
        grants,
        plans,
        tools: crate::server::mcp::tool_catalog(),
        activity,
    })
}

#[server(input = Json)]
pub async fn mcp_revoke_grant(ctx: Ctx, grant_id: String) -> Result<(), AppError> {
    let g = guarded!(ctx);
    if g.app.mcp.revoke(&g.authed.sid, &grant_id) {
        Ok(())
    } else {
        Err(AppError::Forbidden(
            "That agent grant does not belong to this session.".into(),
        ))
    }
}

#[server(input = Json)]
pub async fn mcp_decide_plan(ctx: Ctx, plan_id: String, approve: bool) -> Result<(), AppError> {
    let g = guarded!(ctx);
    if g.app.mcp.decide_plan(&g.authed.sid, &plan_id, approve) {
        Ok(())
    } else {
        Err(AppError::Forbidden(
            "That plan does not belong to this session or has expired.".into(),
        ))
    }
}

// ---------------------------------------------------------------------- Drive

#[server(input = Json)]
pub async fn drive_buckets(ctx: Ctx) -> Result<Vec<BucketInfo>, AppError> {
    let g = guarded!(ctx);
    crate::server::drive::list_buckets(&g).await
}

#[server(input = Json)]
pub async fn drive_create_bucket(
    ctx: Ctx,
    bucket: BucketRef,
    managed: bool,
) -> Result<BucketInfo, AppError> {
    let g = guarded!(ctx);
    crate::server::drive::create_bucket(&g, bucket, managed).await
}

#[server(input = Json)]
pub async fn drive_get_capabilities(
    ctx: Ctx,
    bucket: BucketRef,
) -> Result<DriveCapabilities, AppError> {
    let g = guarded!(ctx);
    crate::server::drive::capabilities(&g, &bucket).await
}

#[server(input = Json)]
pub async fn drive_enable_cors(ctx: Ctx, bucket: BucketRef) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::drive::enable_cors(&g, &bucket).await
}

#[server(input = Json)]
pub async fn drive_objects(
    ctx: Ctx,
    bucket: BucketRef,
    prefix: String,
    cursor: Option<String>,
) -> Result<ObjectPage, AppError> {
    let g = guarded!(ctx);
    crate::server::drive::list_objects(&g, &bucket, &prefix, cursor).await
}

#[server(input = Json)]
pub async fn drive_object_details(
    ctx: Ctx,
    bucket: BucketRef,
    key: String,
) -> Result<ObjectDetails, AppError> {
    let g = guarded!(ctx);
    crate::server::drive::details(&g, &bucket, &key).await
}

#[server(input = Json)]
pub async fn drive_mutate(ctx: Ctx, mutation: ObjectMutation) -> Result<BulkResult, AppError> {
    let g = guarded!(ctx);
    crate::server::drive::mutate(&g, mutation).await
}

#[server(input = Json)]
pub async fn drive_prepare_upload(
    ctx: Ctx,
    request: UploadRequest,
) -> Result<PreparedTransfer, AppError> {
    let g = guarded!(ctx);
    crate::server::drive::prepare_upload(&g, request).await
}

#[server(input = Json)]
pub async fn drive_sign_parts(
    ctx: Ctx,
    request: PartSignRequest,
) -> Result<Vec<SignedPart>, AppError> {
    let g = guarded!(ctx);
    crate::server::drive::sign_parts(&g, request).await
}

#[server(input = Json)]
pub async fn drive_complete_upload(
    ctx: Ctx,
    request: CompleteTransferRequest,
) -> Result<ObjectDetails, AppError> {
    let g = guarded!(ctx);
    crate::server::drive::complete(&g, request).await
}

#[server(input = Json)]
pub async fn drive_abort_upload(ctx: Ctx, transfer_id: String) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::drive::abort(&g, &transfer_id).await
}

#[server(input = Json)]
pub async fn drive_link(
    ctx: Ctx,
    bucket: BucketRef,
    key: String,
    seconds: u64,
    download: bool,
) -> Result<LinkResult, AppError> {
    let g = guarded!(ctx);
    crate::server::drive::link(&g, &bucket, &key, seconds, download).await
}

#[server(input = Json)]
pub async fn drive_trash(ctx: Ctx, bucket: BucketRef) -> Result<Vec<TrashEntry>, AppError> {
    let g = guarded!(ctx);
    crate::server::drive::trash(&g, &bucket).await
}

#[server(input = Json)]
pub async fn drive_restore(
    ctx: Ctx,
    bucket: BucketRef,
    trash_id: String,
    destination: Option<String>,
) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::drive::restore(&g, &bucket, &trash_id, destination).await
}

#[server(input = Json)]
pub async fn drive_purge_trash(
    ctx: Ctx,
    bucket: BucketRef,
    trash_id: String,
) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::drive::purge_trash(&g, &bucket, &trash_id).await
}

#[server(input = Json)]
pub async fn drive_credentials(ctx: Ctx) -> Result<Vec<CredentialSummary>, AppError> {
    let g = guarded!(ctx);
    Ok(crate::server::drive::credentials(&g))
}

#[server(input = Json)]
pub async fn drive_create_credential(
    ctx: Ctx,
    request: CredentialRequest,
) -> Result<CredentialCreated, AppError> {
    let g = guarded!(ctx);
    crate::server::drive::create_credential(&g, request).await
}

#[server(input = Json)]
pub async fn drive_revoke_credential(ctx: Ctx, credential_id: String) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::drive::revoke_credential(&g, &credential_id).await
}

#[server(input = Json)]
pub async fn drive_metrics(ctx: Ctx, bucket: BucketRef) -> Result<StorageMetrics, AppError> {
    let g = guarded!(ctx);
    crate::server::drive::metrics(&g, &bucket).await
}

// ------------------------------------------------------------------ Databases

#[server(input = Json)]
pub async fn d1_overview(ctx: Ctx) -> Result<DatabaseOverview, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::overview(&g).await
}

#[server(input = Json)]
pub async fn d1_database(ctx: Ctx, database_id: String) -> Result<Database, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::get_database(&g, &database_id).await
}

#[server(input = Json)]
pub async fn d1_create_database(ctx: Ctx, input: CreateDatabase) -> Result<Database, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::create_database(&g, input).await
}

#[server(input = Json)]
pub async fn d1_delete_database(
    ctx: Ctx,
    database_id: String,
    confirmation: String,
) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::d1::delete_database(&g, &database_id, &confirmation).await
}

#[server(input = Json)]
pub async fn d1_update_database(
    ctx: Ctx,
    input: DatabaseSettingsRequest,
) -> Result<Database, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::update_database(&g, input).await
}

#[server(input = Json)]
pub async fn d1_schema(ctx: Ctx, database_id: String) -> Result<Schema, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::schema(&g, &database_id).await
}

#[server(input = Json)]
pub async fn d1_page_rows(ctx: Ctx, input: PageRows) -> Result<ResultGrid, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::page_rows(&g, input).await
}

#[server(input = Json)]
pub async fn d1_insert_row(ctx: Ctx, input: RowMutation) -> Result<MutationResult, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::insert_row(&g, input).await
}

#[server(input = Json)]
pub async fn d1_update_row(ctx: Ctx, input: RowMutation) -> Result<MutationResult, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::update_row(&g, input).await
}

#[server(input = Json)]
pub async fn d1_delete_row(ctx: Ctx, input: RowMutation) -> Result<MutationResult, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::delete_row(&g, input).await
}

#[server(input = Json)]
pub async fn d1_bulk_delete_rows(
    ctx: Ctx,
    input: BulkDeleteRequest,
) -> Result<MutationResult, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::bulk_delete_rows(&g, input).await
}

#[server(input = Json)]
pub async fn d1_execute_sql(ctx: Ctx, request: SqlRequest) -> Result<SqlResult, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::execute_sql(&g, request).await
}

#[server(input = Json)]
pub async fn d1_preview_schema(input: SchemaChange) -> Result<SchemaPreview, AppError> {
    crate::server::d1::preview_schema(input)
}

#[server(input = Json)]
pub async fn d1_apply_schema(ctx: Ctx, input: SchemaChange) -> Result<SqlResult, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::apply_schema(&g, input).await
}

#[server(input = Json)]
pub async fn d1_export(ctx: Ctx, input: ExportRequest) -> Result<TransferJob, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::start_export(&g, input).await
}

#[server(input = Json)]
pub async fn d1_import_sql(ctx: Ctx, input: SqlImportRequest) -> Result<TransferJob, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::import_sql(&g, input).await
}

#[server(input = Json)]
pub async fn d1_poll_import(ctx: Ctx, input: ImportPollRequest) -> Result<TransferJob, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::poll_import(&g, input).await
}

#[server(input = Json)]
pub async fn d1_preview_csv_import(
    ctx: Ctx,
    input: CsvImportPreviewRequest,
) -> Result<CsvImportPreview, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::preview_csv_import(&g, input).await
}

#[server(input = Json)]
pub async fn d1_import_csv(ctx: Ctx, input: CsvImportRequest) -> Result<CsvImportResult, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::import_csv(&g, input).await
}

#[server(input = Json)]
pub async fn d1_backup_to_drive(
    ctx: Ctx,
    input: DriveBackupRequest,
) -> Result<DriveBackupResult, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::backup_to_drive(&g, input).await
}

#[server(input = Json)]
pub async fn d1_export_grid(
    ctx: Ctx,
    grid: ResultGrid,
    filename: String,
    format: String,
) -> Result<ExportedData, AppError> {
    let _g = guarded!(ctx);
    crate::server::d1::export_grid(grid, filename, format)
}

#[server(input = Json)]
pub async fn d1_bookmark(
    ctx: Ctx,
    database_id: String,
    timestamp: Option<String>,
) -> Result<Bookmark, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::bookmark(&g, &database_id, timestamp).await
}

#[server(input = Json)]
pub async fn d1_restore(
    ctx: Ctx,
    database_id: String,
    bookmark: String,
    confirmation: String,
) -> Result<RestoreResult, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::restore(&g, &database_id, bookmark, confirmation).await
}

#[server(input = Json)]
pub async fn d1_connect_guide(ctx: Ctx, database_id: String) -> Result<ConnectGuide, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::connect_guide(&g, &database_id).await
}

#[server(input = Json)]
pub async fn d1_create_token(ctx: Ctx, input: D1TokenRequest) -> Result<D1TokenSecret, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::create_d1_token(&g, input).await
}

#[server(input = Json)]
pub async fn d1_managed_tokens(ctx: Ctx) -> Result<Vec<D1TokenSummary>, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::managed_d1_tokens(&g)
}

#[server(input = Json)]
pub async fn d1_revoke_token(ctx: Ctx, id: String) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::d1::revoke_d1_token(&g, &id).await
}

#[server(input = Json)]
pub async fn d1_gateways(ctx: Ctx, database_id: Option<String>) -> Result<Vec<Gateway>, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::list_gateways(&g, database_id).await
}

#[server(input = Json)]
pub async fn d1_deploy_gateway(
    ctx: Ctx,
    input: GatewayDeploy,
) -> Result<GatewayDeployment, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::deploy_gateway(&g, input).await
}

#[server(input = Json)]
pub async fn d1_set_gateway_disabled(
    ctx: Ctx,
    script_name: String,
    disabled: bool,
) -> Result<GatewayDeployment, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::set_gateway_disabled(&g, &script_name, disabled).await
}

#[server(input = Json)]
pub async fn d1_test_gateway(
    ctx: Ctx,
    input: GatewayTestRequest,
) -> Result<GatewayTestResult, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::test_gateway(&g, input).await
}

#[server(input = Json)]
pub async fn d1_publish_query(
    ctx: Ctx,
    input: PublishQueryRequest,
) -> Result<GatewayDeployment, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::publish_query(&g, input).await
}

#[server(input = Json)]
pub async fn d1_delete_gateway(
    ctx: Ctx,
    script_name: String,
    confirmation: String,
) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::d1::delete_gateway(&g, &script_name, &confirmation).await
}

#[server(input = Json)]
pub async fn d1_export_gateway_project(
    ctx: Ctx,
    script_name: Option<String>,
    draft: Option<GatewayDeploy>,
) -> Result<GatewayProject, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::export_gateway_project(&g, script_name, draft).await
}

#[server(input = Json)]
pub async fn d1_analytics(
    ctx: Ctx,
    database_id: String,
    window: String,
) -> Result<Analytics, AppError> {
    let g = guarded!(ctx);
    crate::server::d1::analytics(&g, &database_id, &window).await
}

// ------------------------------------------------------------------- mail
#[server(input = Json)]
pub async fn mail_overview(ctx: Ctx, zone: String) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::overview(&g, &zone).await
}
#[server(input = Json)]
pub async fn mail_diagnose(ctx: Ctx, zone: String) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::diagnose(&g, &zone).await
}
#[server(input = Json)]
pub async fn mail_destinations(ctx: Ctx) -> Result<Vec<serde_json::Value>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::destinations(&g).await
}
#[server(input = Json)]
pub async fn mail_add_destination(
    ctx: Ctx,
    address: String,
) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::add_destination(&g, &address).await
}
#[server(input = Json)]
pub async fn mail_remove_destination(ctx: Ctx, id: String) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::remove_destination(&g, &id).await
}
#[server(input = Json)]
pub async fn mail_rules(ctx: Ctx, zone: String) -> Result<Vec<serde_json::Value>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::rules(&g, &zone).await
}
#[server(input = Json)]
pub async fn mail_workers(ctx: Ctx) -> Result<Vec<serde_json::Value>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::workers(&g).await
}
#[server(input = Json)]
pub async fn mail_add_rule(
    ctx: Ctx,
    zone: String,
    local: String,
    action: String,
    target: String,
) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::add_rule(&g, &zone, &local, &action, &target).await
}
#[server(input = Json)]
pub async fn mail_remove_rule(ctx: Ctx, zone: String, id: String) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::remove_rule(&g, &zone, &id).await
}
#[server(input = Json)]
pub async fn mail_activate_routing(ctx: Ctx, zone: String) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::activate_routing(&g, &zone).await
}
#[server(input = Json)]
pub async fn mail_deactivate_routing(
    ctx: Ctx,
    zone: String,
    confirmed: bool,
) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::deactivate_routing(&g, &zone, confirmed).await
}
#[server(input = Json)]
pub async fn mail_create_sending(
    ctx: Ctx,
    zone: String,
    name: String,
) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::create_sending(&g, &zone, &name).await
}
#[server(input = Json)]
pub async fn mail_remove_sending(ctx: Ctx, zone: String, tag: String) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::remove_sending(&g, &zone, &tag).await
}
#[server(input = Json)]
pub async fn mail_set_sending_preferences(
    ctx: Ctx,
    zone: String,
    tag: String,
    preview_enabled: bool,
    drop_suppressed_recipients: bool,
    confirmed: bool,
) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::set_sending_preferences(
        &g,
        &zone,
        &tag,
        preview_enabled,
        drop_suppressed_recipients,
        confirmed,
    )
    .await
}
#[server(input = Json)]
pub async fn mail_sending_dns(
    ctx: Ctx,
    zone: String,
    tag: String,
) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::sending_dns(&g, &zone, &tag).await
}

#[server(input = Json)]
pub async fn mail_set_rule_enabled(
    ctx: Ctx,
    zone: String,
    id: String,
    enabled: bool,
) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::set_rule_enabled(&g, &zone, &id, enabled).await
}
#[server(input = Json)]
pub async fn mail_update_rule_action(
    ctx: Ctx,
    zone: String,
    id: String,
    action: String,
    target: String,
) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::update_rule_action(&g, &zone, &id, &action, &target).await
}
#[server(input = Json)]
pub async fn mail_catch_all(ctx: Ctx, zone: String) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::catch_all(&g, &zone).await
}
#[server(input = Json)]
pub async fn mail_set_catch_all(
    ctx: Ctx,
    zone: String,
    enabled: bool,
    action: String,
    target: String,
) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::set_catch_all(&g, &zone, enabled, &action, &target).await
}
#[server(input = Json)]
pub async fn mail_set_plus_addressing(
    ctx: Ctx,
    zone: String,
    enabled: bool,
) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::set_plus_addressing(&g, &zone, enabled).await
}

#[server(input = Json, endpoint = "mail_send")]
pub async fn mail_send(ctx: Ctx, input: MailSendInput) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::send_mail(&g, input).await
}
#[server(input = Json)]
pub async fn mail_suppressions(ctx: Ctx) -> Result<Vec<serde_json::Value>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::suppressions(&g).await
}
#[server(input = Json)]
pub async fn mail_add_suppression(
    ctx: Ctx,
    zone: String,
    address: String,
    note: String,
    scope_type: String,
    scope_value: String,
    expires_at: String,
) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::add_suppression(
        &g,
        &zone,
        &address,
        &note,
        &scope_type,
        &scope_value,
        &expires_at,
    )
    .await
}
#[server(input = Json)]
pub async fn mail_remove_suppression(ctx: Ctx, id: String) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::remove_suppression(&g, &id).await
}
#[server(input = Json)]
pub async fn mail_update_suppression(
    ctx: Ctx,
    id: String,
    note: String,
    expires_at: String,
) -> Result<serde_json::Value, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::update_suppression(&g, &id, &note, &expires_at).await
}

#[server(input = Json)]
pub async fn mail_create_token(
    ctx: Ctx,
    name: String,
    days: u32,
    confirmed: bool,
) -> Result<MailTokenSecret, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::create_mail_token(&g, &name, days, confirmed).await
}
#[server(input = Json)]
pub async fn mail_tokens(ctx: Ctx) -> Result<Vec<serde_json::Value>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::mail_tokens(&g).await
}
#[server(input = Json)]
pub async fn mail_token_inventory(ctx: Ctx) -> Result<MailTokenInventoryState, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::token_inventory(&g).await
}
#[server(input = Json)]
pub async fn mail_revoke_token(ctx: Ctx, id: String) -> Result<(), AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::revoke_mail_token(&g, &id).await
}

#[server(input = Json)]
pub async fn mail_activity(
    ctx: Ctx,
    zone: String,
    kind: String,
    days: u8,
) -> Result<Vec<serde_json::Value>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::activity(&g, &zone, &kind, days).await
}

#[server(input = Json)]
pub async fn mail_metrics(
    ctx: Ctx,
    zone: String,
    kind: String,
    days: u8,
) -> Result<Vec<serde_json::Value>, AppError> {
    let g = guarded!(ctx);
    crate::server::ops::mail::metrics(&g, &zone, &kind, days).await
}

/// Explicit, read-only prerequisite inspection. Never creates resources or credentials.
#[server(input = Json)]
pub async fn workspace_requirement(
    ctx: Ctx,
    requirement: crate::readiness::Requirement,
) -> Result<crate::readiness::Observation, AppError> {
    let g = guarded!(ctx);
    Ok(crate::server::readiness::inspect(&g, requirement).await)
}
