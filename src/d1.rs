//! Shared Cloudflare D1 contracts. Credentials and Worker verifiers never cross this boundary.

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const DEFAULT_PAGE_SIZE: u32 = 50;
pub const MAX_PAGE_SIZE: u32 = 200;
pub const MAX_RESULT_ROWS: usize = 1_000;
pub const MAX_RESULT_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_SQL_IMPORT_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_SQL_BYTES: usize = 100 * 1024;
pub const MAX_PARAMS: usize = 100;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Database {
    pub uuid: String,
    pub name: String,
    pub created_at: Option<String>,
    pub version: Option<String>,
    pub file_size: Option<u64>,
    pub num_tables: Option<u64>,
    pub running_in_region: Option<String>,
    pub primary_location_hint: Option<String>,
    pub jurisdiction: Option<String>,
    pub read_replication: Option<Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateDatabase {
    pub name: String,
    pub primary_location_hint: Option<String>,
    pub jurisdiction: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DatabaseSettingsRequest {
    pub database_id: String,
    pub read_replication_mode: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityState {
    Available,
    Denied,
    RequiresConsent,
    Unsupported,
    QuotaExceeded,
    #[default]
    Unknown,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Capabilities {
    pub list_db: CapabilityState,
    pub query_read: CapabilityState,
    pub query_write: CapabilityState,
    pub manage_db: CapabilityState,
    pub export: CapabilityState,
    pub import: CapabilityState,
    pub restore: CapabilityState,
    pub worker_read: CapabilityState,
    pub worker_deploy: CapabilityState,
    pub token_create: CapabilityState,
    pub analytics: CapabilityState,
    pub r2_backup: CapabilityState,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DatabaseOverview {
    pub databases: Vec<Database>,
    pub capabilities: Capabilities,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Schema {
    pub tables: Vec<Table>,
    pub indexes: Vec<Index>,
    pub triggers: Vec<Trigger>,
    pub relationships: Vec<ForeignKey>,
    pub fingerprint: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Table {
    pub name: String,
    pub object_type: String,
    pub sql: Option<String>,
    pub strict: bool,
    pub without_rowid: bool,
    pub writable: bool,
    pub stable_identity: Vec<String>,
    pub columns: Vec<Column>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Column {
    pub cid: i64,
    pub name: String,
    pub declared_type: String,
    pub affinity: String,
    pub not_null: bool,
    pub default_sql: Option<String>,
    pub pk_order: i64,
    pub hidden: i64,
    pub generated: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Index {
    pub name: String,
    pub table: String,
    pub unique: bool,
    pub origin: Option<String>,
    pub partial: bool,
    pub columns: Vec<String>,
    pub sql: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Trigger {
    pub name: String,
    pub table: String,
    pub sql: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForeignKey {
    pub id: i64,
    pub sequence: i64,
    pub table: String,
    pub from: String,
    pub to: String,
    pub referenced_table: String,
    pub on_update: String,
    pub on_delete: String,
    pub match_rule: String,
    pub orphaned: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterOperator {
    Eq,
    Ne,
    Lt,
    Lte,
    Gt,
    Gte,
    Contains,
    StartsWith,
    IsNull,
    IsNotNull,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Filter {
    pub column: String,
    pub operator: FilterOperator,
    pub value: Option<CellInput>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection {
    Asc,
    Desc,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sort {
    pub column: String,
    pub direction: SortDirection,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageRows {
    pub database_id: String,
    pub table: String,
    pub columns: Vec<String>,
    pub filters: Vec<Filter>,
    pub sorts: Vec<Sort>,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum CellInput {
    Null,
    Default,
    Text(String),
    Integer(String),
    Real(String),
    Boolean(bool),
    BlobBase64(String),
}

impl Default for CellInput {
    fn default() -> Self {
        Self::Null
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ResultGrid {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
    pub meta: QueryMeta,
    pub has_more: bool,
    pub warning: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct QueryMeta {
    pub duration_ms: Option<f64>,
    pub wall_time_ms: u64,
    pub rows_read: Option<u64>,
    pub rows_written: Option<u64>,
    pub changes: Option<u64>,
    pub last_row_id: Option<Value>,
    pub size_after: Option<u64>,
    pub served_by_region: Option<String>,
    pub served_by_colo: Option<String>,
    pub changed_db: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RowMutation {
    pub database_id: String,
    pub table: String,
    pub identity: Vec<(String, CellInput)>,
    pub values: Vec<(String, CellInput)>,
    pub original: Vec<(String, CellInput)>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MutationResult {
    pub affected: u64,
    pub row: Option<Vec<Value>>,
    pub columns: Vec<String>,
    pub warning: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BulkDeleteRequest {
    pub database_id: String,
    pub table: String,
    pub identities: Vec<Vec<(String, CellInput)>>,
    pub confirmation: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SqlRequest {
    pub database_id: String,
    pub sql: String,
    pub params: Vec<CellInput>,
    pub raw: bool,
    pub explain: bool,
    pub confirmed_write: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SqlResult {
    pub statements: Vec<ResultGrid>,
    pub statement_kinds: Vec<String>,
    pub destructive: bool,
    pub schema_changed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SchemaChange {
    pub database_id: String,
    pub statements: Vec<String>,
    pub confirmed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SchemaPreview {
    pub sql: String,
    pub destructive: bool,
    pub unsupported: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportRequest {
    pub database_id: String,
    pub tables: Vec<String>,
    pub schema_only: bool,
    pub data_only: bool,
    pub current_bookmark: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TransferJob {
    pub id: String,
    pub kind: String,
    pub stage: String,
    pub status: String,
    pub messages: Vec<String>,
    pub filename: Option<String>,
    pub download_url: Option<String>,
    pub bookmark: Option<String>,
    pub final_bookmark: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SqlImportRequest {
    pub database_id: String,
    pub filename: String,
    pub content_base64: String,
    pub confirmed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CsvImportPreviewRequest {
    pub database_id: String,
    pub table: String,
    pub filename: String,
    pub content_base64: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CsvTargetColumn {
    pub name: String,
    pub affinity: String,
    pub required: bool,
    pub has_default: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CsvImportPreview {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub target_columns: Vec<CsvTargetColumn>,
    pub total_rows: usize,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CsvColumnMapping {
    pub source: String,
    pub target: String,
    pub use_default_when_empty: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CsvImportRequest {
    pub database_id: String,
    pub table: String,
    pub filename: String,
    pub content_base64: String,
    pub mappings: Vec<CsvColumnMapping>,
    pub null_marker: Option<String>,
    pub confirmed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CsvRowError {
    pub row: usize,
    pub message: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CsvImportResult {
    pub total: usize,
    pub inserted: usize,
    pub failed: usize,
    pub skipped: usize,
    pub errors: Vec<CsvRowError>,
    pub outcome_unknown: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportPollRequest {
    pub database_id: String,
    pub current_bookmark: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ExportedData {
    pub filename: String,
    pub content_base64: String,
    pub mime: String,
    pub rows: usize,
    pub truncated: bool,
    pub scope: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DriveBackupRequest {
    pub database_id: String,
    pub signed_url: String,
    pub bucket: crate::drive::BucketRef,
    pub confirmed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DriveBackupResult {
    pub bucket: crate::drive::BucketRef,
    pub key: String,
    pub size: u64,
    pub bookmark: Option<String>,
    pub message: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bookmark {
    pub bookmark: String,
    pub timestamp: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RestoreResult {
    pub bookmark: Option<String>,
    pub previous_bookmark: Option<String>,
    pub message: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Analytics {
    pub window: String,
    pub timezone: String,
    pub source: String,
    pub read_queries: Option<u64>,
    pub write_queries: Option<u64>,
    pub rows_read: Option<u64>,
    pub rows_written: Option<u64>,
    pub response_bytes: Option<u64>,
    pub avg_latency_ms: Option<f64>,
    pub storage_bytes: Option<u64>,
    pub sampled: Option<bool>,
    pub note: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ConnectGuide {
    pub account_id: String,
    pub database_id: String,
    pub database_name: String,
    pub rest_endpoint: String,
    pub rest_env: String,
    pub rest_curl: String,
    pub worker_toml: String,
    pub worker_jsonc: String,
    pub worker_typescript: String,
    pub drizzle_runtime: String,
    pub drizzle_kit: String,
    pub prisma: String,
    pub tableplus: Vec<(String, String)>,
    pub wrangler: String,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct D1TokenRequest {
    pub database_id: String,
    pub access: String,
    pub expires_days: u32,
    pub confirmed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct D1TokenSecret {
    pub id: String,
    pub name: String,
    pub value: String,
    pub expires_on: String,
    pub account_scoped: bool,
    pub env: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct D1TokenSummary {
    pub id: String,
    pub name: String,
    pub access: String,
    pub expires_on: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GatewayManifest {
    pub format_version: u32,
    pub template_version: String,
    pub gateway_id: String,
    pub account_id: String,
    pub database_id: String,
    pub display_name: String,
    pub tables: Vec<GatewayTable>,
    pub queries: Vec<PublishedQuery>,
    pub limits: GatewayLimits,
    pub revision: u64,
    pub disabled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GatewayTable {
    pub alias: String,
    pub actual_table: String,
    pub identity_columns: Vec<String>,
    pub read_columns: Vec<String>,
    pub insert_columns: Vec<String>,
    pub update_columns: Vec<String>,
    pub operations: Vec<String>,
    pub filters: Vec<String>,
    pub sorts: Vec<String>,
    pub schema_fingerprint: String,
    pub side_effects_reviewed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PublishedQuery {
    pub alias: String,
    pub statement: String,
    pub parameters: Vec<QueryParameter>,
    pub output_columns: Vec<String>,
    pub dependencies: Vec<String>,
    pub limit: u32,
    pub enabled: bool,
    #[serde(default)]
    pub allow_get: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct QueryParameter {
    pub name: String,
    pub position: u32,
    pub value_type: String,
    pub required: bool,
    pub default_value: Option<Value>,
    pub max_length: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GatewayLimits {
    pub default_page_size: u32,
    pub max_page_size: u32,
    pub max_body_bytes: u32,
    pub max_result_bytes: u32,
    pub max_filters: u32,
}

impl Default for GatewayLimits {
    fn default() -> Self {
        Self {
            default_page_size: 20,
            max_page_size: 100,
            max_body_bytes: 256 * 1024,
            max_result_bytes: 2 * 1024 * 1024,
            max_filters: 8,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Gateway {
    pub manifest: GatewayManifest,
    pub script_name: String,
    pub endpoint: Option<String>,
    pub state: String,
    pub deployment_id: Option<String>,
    pub modified_on: Option<String>,
    pub managed: bool,
    pub detail: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GatewayDeploy {
    pub database_id: String,
    pub script_name: String,
    pub manifest: GatewayManifest,
    pub confirm: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GatewayDeployment {
    pub gateway: Gateway,
    /// Present only in the response to create/rotate. FlareArc does not persist this value.
    pub one_time_key: Option<String>,
    pub env: Option<String>,
    pub openapi_json: String,
    pub examples: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GatewayTestRequest {
    pub script_name: String,
    pub key: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GatewayTestResult {
    pub ready: bool,
    pub status: u16,
    pub request_id: Option<String>,
    pub message: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublishQueryRequest {
    pub script_name: String,
    pub query: PublishedQuery,
    pub confirmed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GatewayProject {
    pub filename: String,
    pub content_base64: String,
    pub deployed_snapshot: bool,
    pub warning: Option<String>,
}
