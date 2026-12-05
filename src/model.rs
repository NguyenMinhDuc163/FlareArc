//! DTOs shared by the server and the browser. No credentials ever appear here.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fmt;

/// Context sent with every server call. The server never trusts `account`: it is
/// checked against the accounts granted to the session, and `csrf` against the session token.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ctx {
    pub account: String,
    pub csrf: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AccountInfo {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SessionInfo {
    pub csrf: String,
    pub accounts: Vec<AccountInfo>,
    /// Scopes the grant actually carries (as returned by the token endpoint).
    pub scopes: Vec<String>,
    #[serde(default)]
    pub scopes_known: bool,
    pub optional_scopes_granted: bool,
    /// Seconds until the access token expires (0 if unknown).
    pub expires_in: u64,
    pub has_refresh: bool,
    pub dev_fixture: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ZoneInfo {
    pub id: String,
    pub name: String,
    pub status: String,
}

/// Error type returned by every server function.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AppError {
    /// No valid session: the UI sends the user to the login page.
    Unauthenticated,
    /// Cloudflare answered 403, or a scope is missing.
    Forbidden(String),
    /// 404 from Cloudflare.
    NotFound(String),
    /// Input rejected before any request was made.
    Invalid(String),
    /// State on Cloudflare conflicts with the request (existing DNS record, version drift).
    Conflict(String),
    RateLimited(u64),
    /// Cloudflare or network error, already safe to show.
    Upstream(String),
    Internal(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Unauthenticated => {
                write!(f, "Your session has ended. Connect with Cloudflare again.")
            }
            AppError::Forbidden(m) => write!(f, "Permission denied: {m}"),
            AppError::NotFound(m) => write!(f, "Not found: {m}"),
            AppError::Invalid(m) => write!(f, "{m}"),
            AppError::Conflict(m) => write!(f, "{m}"),
            AppError::RateLimited(s) => {
                write!(f, "Cloudflare is rate limiting requests. Retry in {s}s.")
            }
            AppError::Upstream(m) => write!(f, "{m}"),
            AppError::Internal(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for AppError {}

impl AppError {
    /// Text for the UI in the active language. `Display` stays English for logs.
    pub fn text(&self) -> String {
        crate::i18n::error_text(self)
    }
}

impl leptos::server_fn::error::FromServerFnError for AppError {
    type Encoder = leptos::server_fn::codec::JsonEncoding;
    fn from_server_fn_error(value: leptos::server_fn::error::ServerFnErrorErr) -> Self {
        use leptos::server_fn::error::ServerFnErrorErr as E;
        match value {
            E::Request(m) | E::Response(m) => AppError::Upstream(format!("Network error: {m}")),
            other => AppError::Internal(other.to_string()),
        }
    }
}

// ---------------------------------------------------------------- Tunnels

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tunnel {
    pub id: String,
    pub name: String,
    pub status: String,
    /// "cloudflare" (remotely managed) or "local".
    pub config_src: String,
    pub created_at: Option<String>,
    pub conns_active_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TunnelDeps {
    pub hostnames: Vec<String>,
    pub private_routes: Vec<String>,
    pub connectors: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Connector {
    pub id: String,
    pub version: Option<String>,
    pub arch: Option<String>,
    pub run_at: Option<String>,
    pub conns: Vec<ConnectorConn>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConnectorConn {
    pub colo: Option<String>,
    pub origin_ip: Option<String>,
    pub opened_at: Option<String>,
}

/// One ingress rule. Fields the UI does not edit are kept in `extra` and sent back unchanged.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct IngressRule {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub service: String,
    #[serde(
        default,
        rename = "originRequest",
        skip_serializing_if = "Option::is_none"
    )]
    pub origin_request: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl IngressRule {
    pub fn is_catch_all(&self) -> bool {
        self.hostname.as_deref().map_or(true, str::is_empty)
            && self.path.as_deref().map_or(true, str::is_empty)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TunnelConfig {
    pub version: Option<i64>,
    pub ingress: Vec<IngressRule>,
    /// Config keys outside `ingress` (warp-routing, originRequest defaults), preserved verbatim.
    pub other: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum IngressOp {
    /// Add (`replace` = None) or replace the rule identified by the key.
    Upsert {
        replace: Option<RuleKey>,
        rule: IngressRule,
    },
    Delete(RuleKey),
    Move {
        key: RuleKey,
        to: usize,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleKey {
    pub hostname: String,
    pub path: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PublishOpts {
    pub zone_id: Option<String>,
    /// When a CNAME with another target exists, overwrite it. Always asked first by the UI.
    pub replace_conflicting_dns: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DnsOutcome {
    pub action: String, // created | updated | unchanged | skipped
    pub record_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SaveIngressResult {
    pub config: TunnelConfig,
    pub dns: Option<DnsOutcome>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PrivateRoute {
    pub id: String,
    pub network: String,
    pub tunnel_id: Option<String>,
    pub tunnel_name: Option<String>,
    pub comment: Option<String>,
    pub virtual_network_id: Option<String>,
    pub virtual_network_name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VirtualNetwork {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct PrivateRouteInput {
    pub network: String,
    pub tunnel_id: String,
    pub comment: String,
    pub virtual_network_id: Option<String>,
}

// ---------------------------------------------------------------- Access

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PolicyRef {
    pub id: String,
    pub name: String,
    pub decision: String,
    pub precedence: Option<i64>,
    pub reusable: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AccessApp {
    pub id: String,
    pub name: String,
    pub app_type: String,
    pub domain: Option<String>,
    pub destinations: Vec<String>,
    pub session_duration: Option<String>,
    pub allowed_idps: Vec<String>,
    pub app_launcher_visible: Option<bool>,
    pub auto_redirect_to_identity: Option<bool>,
    pub policies: Vec<PolicyRef>,
    pub supported: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AccessAppInput {
    pub name: String,
    /// self_hosted | ssh | vnc
    pub app_type: String,
    /// host[/path] entries, first is the primary domain.
    pub destinations: Vec<String>,
    pub session_duration: String,
    pub allowed_idps: Vec<String>,
    pub app_launcher_visible: bool,
    pub auto_redirect_to_identity: bool,
    /// Ordered reusable policy ids.
    pub policy_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(schemars::JsonSchema))]
pub enum Selector {
    Email(String),
    EmailDomain(String),
    Group(String),
    ServiceToken(String),
    AnyServiceToken,
    Everyone,
    Ip(String),
    Country(String),
    /// Anything the UI cannot edit. Kept as is.
    Raw(Value),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AccessPolicy {
    pub id: String,
    pub name: String,
    pub decision: String,
    pub include: Vec<Selector>,
    pub exclude: Vec<Selector>,
    pub require: Vec<Selector>,
    pub reusable: bool,
    pub app_count: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AccessPolicyInput {
    pub name: String,
    pub decision: String,
    pub include: Vec<Selector>,
    pub exclude: Vec<Selector>,
    pub require: Vec<Selector>,
    /// Required to save `allow` + `everyone` or any `bypass` policy.
    pub confirm_open: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NamedId {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AccessLookups {
    pub idps: Vec<NamedId>,
    pub groups: Vec<NamedId>,
    pub service_tokens: Vec<NamedId>,
    pub policies: Vec<NamedId>,
}

// ---------------------------------------------------------------- DNS

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DnsRecord {
    pub id: String,
    pub rtype: String,
    pub name: String,
    pub content: String,
    pub ttl: u32,
    pub proxied: Option<bool>,
    pub proxiable: bool,
    pub priority: Option<u16>,
    pub comment: Option<String>,
    pub data: Option<Value>,
    /// Tunnel id when this is a CNAME to `<id>.cfargotunnel.com`.
    pub tunnel_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct DnsInput {
    pub rtype: String,
    pub name: String,
    pub content: String,
    /// 1 = automatic.
    pub ttl: u32,
    pub proxied: bool,
    pub priority: Option<u16>,
    pub comment: String,
    /// SRV / CAA structured data.
    pub data: Option<Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DnsPage {
    pub records: Vec<DnsRecord>,
    pub page: u32,
    pub total_pages: u32,
    pub total_count: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DnsQuery {
    pub page: u32,
    pub search: String,
    pub rtype: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DnsImportResult {
    pub created: u32,
    pub failed: u32,
    /// One message per failed record (capped to keep response size small).
    pub errors: Vec<String>,
}

// ---------------------------------------------------------------- Redirects

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RedirectRule {
    pub id: String,
    pub description: String,
    pub expression: String,
    pub enabled: bool,
    pub status_code: u16,
    pub target_value: Option<String>,
    pub target_expression: Option<String>,
    pub preserve_query: bool,
    /// Present when the rule matches the shape produced by the simple form.
    pub simple: Option<RedirectForm>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(schemars::JsonSchema))]
pub enum PathMatch {
    #[default]
    Any,
    Exact,
    Prefix,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct RedirectForm {
    pub description: String,
    pub host: String,
    pub path: String,
    pub path_match: PathMatch,
    pub target_url: String,
    pub preserve_path: bool,
    pub preserve_query: bool,
    pub status_code: u16,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(schemars::JsonSchema))]
pub enum RedirectInput {
    Simple(RedirectForm),
    Advanced {
        description: String,
        expression: String,
        status_code: u16,
        target_value: Option<String>,
        target_expression: Option<String>,
        preserve_query: bool,
        enabled: bool,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RedirectList {
    pub ruleset_id: Option<String>,
    pub rules: Vec<RedirectRule>,
}

// ---------------------------------------------------------------- Quick Deploy

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct DeployInput {
    pub tunnel_id: Option<String>,
    pub new_tunnel_name: String,
    pub service_name: String,
    pub zone_id: String,
    pub hostname: String,
    pub protocol: String, // http | https | ssh | rdp | tcp | vnc
    pub origin_host: String,
    pub origin_port: u16,
    pub no_tls_verify: bool,
    pub protect: bool,
    pub emails: Vec<String>,
    pub email_domains: Vec<String>,
    pub existing_policy_ids: Vec<String>,
    pub session_duration: String,
    pub browser_access: bool,
    pub replace_conflicting_dns: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepStatus {
    Pending,
    Done,
    Skipped,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeployStep {
    pub key: String,
    pub label: String,
    pub status: StepStatus,
    pub detail: String,
    pub resource_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeployReport {
    pub steps: Vec<DeployStep>,
    pub hostname: String,
    pub tunnel_id: Option<String>,
    pub tunnel_name: Option<String>,
    pub tunnel_created: bool,
    pub app_id: Option<String>,
    pub ok: bool,
}

// ---------------------------------------------------------------- SSH

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SshTargetInfo {
    pub id: String,
    pub label: String,
}

// ---------------------------------------------------------------- Zone detection

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DetectState {
    /// A zone was found.
    Found,
    /// No zone of this account covers the hostname.
    NotFound,
    /// The input is not a usable hostname.
    Invalid,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ZoneDetection {
    pub state: DetectState,
    /// Hostname after normalisation (lowercase, no trailing dot, punycode).
    pub host: String,
    /// Best match: the zone with the most matching labels.
    pub best: Option<ZoneInfo>,
    /// Every zone of the account that covers the host, best first.
    pub candidates: Vec<ZoneInfo>,
    pub message: String,
}

// ---------------------------------------------------------------- Preflight

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckStatus {
    Ready,
    ReadOnly,
    UnverifiedWrite,
    MissingPermission,
    Conflict,
    NotFound,
    ExpiredSession,
    RateLimited,
    Unavailable,
    NotRequired,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PreflightCheck {
    pub key: String,
    pub label: String,
    pub status: CheckStatus,
    pub detail: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Preflight {
    pub checks: Vec<PreflightCheck>,
    /// False when at least one check makes the operation certain to fail.
    pub can_continue: bool,
}

// ---------------------------------------------------------------- Diagnostics

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiagStatus {
    Ok,
    Warning,
    Failed,
    Skipped,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiagStep {
    pub key: String,
    pub label: String,
    pub status: DiagStatus,
    pub detail: String,
    pub hint: String,
    pub ms: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Diagnosis {
    pub tunnel_id: String,
    pub hostname: Option<String>,
    pub steps: Vec<DiagStep>,
}

// ---------------------------------------------------------------- Remote Access

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum RemoteOs {
    Windows,
    Linux,
    Macos,
    #[default]
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum RemoteProtocol {
    Rdp,
    Ssh,
    Vnc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum RemoteMode {
    Browser,
    Native,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct RemoteMethodInput {
    pub protocol: RemoteProtocol,
    pub mode: RemoteMode,
    pub hostname: String,
    pub origin_port: u16,
    pub local_port: u16,
    pub username: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct RemoteAccessInput {
    /// Present for edit/resume. New deployments derive a stable id from account, zone and name.
    pub group_id: Option<String>,
    pub name: String,
    pub os: RemoteOs,
    pub origin_host: String,
    pub same_machine: bool,
    pub emails: Vec<String>,
    pub zone_id: String,
    pub tunnel_id: Option<String>,
    pub new_tunnel_name: String,
    pub virtual_network_id: Option<String>,
    pub session_duration: String,
    pub methods: Vec<RemoteMethodInput>,
    /// Creating the account-wide Gateway allow rule always needs this explicit confirmation.
    pub confirm_gateway: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemoteAction {
    Create,
    Reuse,
    Update,
    Conflict,
    Skip,
    Manual,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlannedResource {
    pub key: String,
    pub kind: String,
    pub label: String,
    pub action: RemoteAction,
    pub detail: String,
    pub resource_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RemoteAccessPlan {
    pub group_id: String,
    pub input: RemoteAccessInput,
    pub zone: ZoneInfo,
    pub tunnel_id: Option<String>,
    pub tunnel_name: String,
    pub resources: Vec<PlannedResource>,
    pub risks: Vec<String>,
    pub can_deploy: bool,
    pub fingerprint: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemoteStepState {
    Created,
    Reused,
    Updated,
    Failed,
    Skipped,
    Unknown,
    NeedsAction,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RemoteReportStep {
    pub key: String,
    pub label: String,
    pub state: RemoteStepState,
    pub detail: String,
    pub resource_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RemoteAccessReport {
    pub group_id: String,
    pub ok: bool,
    pub steps: Vec<RemoteReportStep>,
    pub device: Option<RemoteDevice>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemoteConfigState {
    Ready,
    WaitingConnector,
    Partial,
    Conflict,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RemoteMethodStatus {
    pub method: RemoteMethodInput,
    pub state: RemoteConfigState,
    pub app_id: Option<String>,
    pub policy_ids: Vec<String>,
    pub dns_id: Option<String>,
    pub route_id: Option<String>,
    pub target_id: Option<String>,
    pub virtual_network_id: Option<String>,
    pub connect_url: Option<String>,
    pub command: Option<String>,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RemoteDevice {
    pub group_id: String,
    pub name: String,
    pub os: RemoteOs,
    pub managed: bool,
    pub tunnel_id: Option<String>,
    pub tunnel_name: Option<String>,
    pub tunnel_status: Option<String>,
    pub methods: Vec<RemoteMethodStatus>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RemoteRemovePlan {
    pub group_id: String,
    pub resources: Vec<PlannedResource>,
    pub safe: bool,
    pub detail: String,
}

// ---------------------------------------------------------------- MCP dashboard

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct McpGrantInfo {
    pub id: String,
    pub client_name: String,
    pub account_id: String,
    pub zones: Vec<String>,
    pub mode: String,
    pub tools: Vec<String>,
    pub created_at: u64,
    pub last_used_at: Option<u64>,
    pub expires_at: u64,
    pub revoked: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct McpPlanInfo {
    pub id: String,
    pub summary: String,
    pub client_name: String,
    pub account_id: String,
    pub details: Value,
    pub destructive: bool,
    pub expires_at: u64,
    pub approved: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct McpToolInfo {
    pub name: String,
    pub group: String,
    pub mutating: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct McpAuditInfo {
    pub grant_id: String,
    pub action: String,
    pub status: String,
    pub at: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct McpDashboardInfo {
    pub enabled: bool,
    pub endpoint: String,
    pub grants: Vec<McpGrantInfo>,
    pub plans: Vec<McpPlanInfo>,
    pub tools: Vec<McpToolInfo>,
    pub activity: Vec<McpAuditInfo>,
}

/// A single, explicitly submitted transactional email. No content is persisted by FlareArc.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MailAttachmentInput {
    pub filename: String,
    pub content_type: String,
    /// RFC 4648 base64, decoded and size-checked again by the server.
    pub content: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MailSendInput {
    pub zone: String,
    pub from: String,
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub reply_to: Option<String>,
    pub subject: String,
    pub text: String,
    pub html: Option<String>,
    pub attachments: Vec<MailAttachmentInput>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MailTokenInventoryState {
    pub available: bool,
    pub reason: Option<String>,
    pub items: Vec<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MailTokenSecret {
    pub id: String,
    pub name: String,
    pub value: String,
    pub expires_on: String,
}
