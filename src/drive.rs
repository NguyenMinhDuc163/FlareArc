//! Shared Drive contracts and pure safety rules. Credentials and signed URLs are server-only.

use serde::{Deserialize, Serialize};

pub const RESERVED_PREFIX: &str = ".flarearc/";
pub const SINGLE_UPLOAD_LIMIT: u64 = 64 * 1024 * 1024;
pub const MIN_PART_SIZE: u64 = 5 * 1024 * 1024;
pub const DEFAULT_PART_SIZE: u64 = 16 * 1024 * 1024;
pub const MAX_PARTS: u64 = 10_000;
pub const MAX_KEY_BYTES: usize = 1_024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Jurisdiction {
    Default,
    Eu,
    Us,
    Fedramp,
}

impl Default for Jurisdiction {
    fn default() -> Self {
        Self::Default
    }
}

impl Jurisdiction {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Eu => "eu",
            Self::Us => "us",
            Self::Fedramp => "fedramp",
        }
    }
    pub fn endpoint(&self, account: &str) -> String {
        match self {
            Self::Default => format!("https://{account}.r2.cloudflarestorage.com"),
            other => format!(
                "https://{}.{}.r2.cloudflarestorage.com",
                account,
                other.code()
            ),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BucketRef {
    pub name: String,
    pub jurisdiction: Jurisdiction,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BucketInfo {
    pub bucket: BucketRef,
    pub created_at: Option<String>,
    pub location: Option<String>,
    pub storage_class: String,
    pub managed: bool,
    pub public: Option<bool>,
    pub cors_ready: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DriveCapabilities {
    #[serde(default)]
    pub cors_verified: Option<bool>,
    #[serde(default)]
    pub app_origin: String,
    #[serde(default)]
    pub token_grant: crate::readiness::Observation,
    pub can_read: bool,
    pub can_write: bool,
    pub can_provision_credentials: bool,
    pub direct_transfer: bool,
    pub managed: bool,
    pub public: Option<bool>,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObjectEntry {
    pub id: String,
    pub key: String,
    pub name: String,
    pub folder: bool,
    pub size: Option<u64>,
    pub modified: Option<String>,
    pub etag: Option<String>,
    pub storage_class: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObjectPage {
    pub items: Vec<ObjectEntry>,
    pub cursor: Option<String>,
    pub partial: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictPolicy {
    KeepBoth,
    Replace,
    Skip,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DriveOperation {
    CreateFolder,
    Copy,
    Move,
    Rename,
    Trash,
    Restore,
    Delete,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ObjectMutation {
    pub bucket: BucketRef,
    pub operation: DriveOperation,
    pub source: String,
    pub destination: Option<String>,
    pub etag: Option<String>,
    pub conflict: ConflictPolicy,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemResult {
    pub key: String,
    pub ok: bool,
    pub message: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BulkResult {
    pub items: Vec<ItemResult>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UploadRequest {
    pub bucket: BucketRef,
    pub key: String,
    pub size: u64,
    pub content_type: String,
    pub conflict: ConflictPolicy,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SignedRequest {
    pub url: String,
    pub method: String,
    pub headers: Vec<(String, String)>,
    pub expires_in: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartPlan {
    pub part_size: u64,
    pub part_count: u32,
    pub next_parts: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransferMode {
    Single,
    Multipart,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PreparedTransfer {
    pub id: String,
    pub mode: TransferMode,
    pub request: Option<SignedRequest>,
    pub plan: Option<PartPlan>,
    pub expires_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PartSignRequest {
    pub transfer_id: String,
    pub parts: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SignedPart {
    pub number: u32,
    pub request: SignedRequest,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompletedPart {
    pub number: u32,
    pub etag: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompleteTransferRequest {
    pub transfer_id: String,
    pub parts: Vec<CompletedPart>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObjectDetails {
    pub entry: ObjectEntry,
    pub content_type: Option<String>,
    pub metadata: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LinkResult {
    pub url: String,
    pub expires_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrashEntry {
    pub id: String,
    pub original_key: String,
    pub size: Option<u64>,
    pub deleted_at: Option<String>,
    pub state: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CredentialPermission {
    ReadOnly,
    ReadWrite,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CredentialRequest {
    pub bucket: BucketRef,
    pub name: String,
    pub permission: CredentialPermission,
    pub days: u16,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CredentialSummary {
    pub id: String,
    pub name: String,
    pub status: String,
    pub expires_at: Option<String>,
    pub bucket: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct CredentialCreated {
    pub id: String,
    pub name: String,
    pub endpoint: String,
    pub bucket: String,
    pub region: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub session_token: Option<String>,
    pub expires_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StorageMetrics {
    pub bytes: Option<u64>,
    pub objects: Option<u64>,
    pub as_of: Option<String>,
    pub estimated_standard_usd: Option<f64>,
    pub scope: String,
}

pub fn validate_bucket_name(name: &str) -> Result<(), String> {
    let b = name.as_bytes();
    if !(3..=63).contains(&b.len()) {
        return Err("Bucket names must contain 3 to 63 characters.".into());
    }
    if !b[0].is_ascii_alphanumeric() || !b[b.len() - 1].is_ascii_alphanumeric() {
        return Err("Bucket names must start and end with a letter or number.".into());
    }
    if !b
        .iter()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
        || name.contains("--")
    {
        return Err("Use lowercase letters, numbers and single hyphens only.".into());
    }
    Ok(())
}

pub fn validate_segment(name: &str) -> Result<(), String> {
    if name.is_empty()
        || matches!(name, "." | "..")
        || name.contains('/')
        || name.chars().any(|c| c.is_control())
    {
        return Err("The name is not valid.".into());
    }
    if name.as_bytes().len() > MAX_KEY_BYTES {
        return Err("The name is too long.".into());
    }
    Ok(())
}

pub fn validate_key(key: &str, allow_reserved: bool) -> Result<(), String> {
    if key.is_empty() || key.as_bytes().len() > MAX_KEY_BYTES || key.chars().any(|c| c.is_control())
    {
        return Err("The object key is not valid.".into());
    }
    if !allow_reserved && key.starts_with(RESERVED_PREFIX) {
        return Err("The .flarearc namespace is reserved for Drive metadata.".into());
    }
    Ok(())
}

pub fn is_descendant(source_prefix: &str, destination: &str) -> bool {
    let source = if source_prefix.ends_with('/') {
        source_prefix.to_string()
    } else {
        format!("{source_prefix}/")
    };
    destination == source_prefix.trim_end_matches('/') || destination.starts_with(&source)
}

pub fn multipart_plan(size: u64) -> Result<PartPlan, String> {
    if size == 0 {
        return Ok(PartPlan {
            part_size: 0,
            part_count: 0,
            next_parts: vec![],
        });
    }
    let mut part = DEFAULT_PART_SIZE.max(MIN_PART_SIZE);
    let needed = |p: u64| {
        size.checked_add(p - 1)
            .and_then(|v| v.checked_div(p))
            .ok_or_else(|| "File size is too large.".to_string())
    };
    let count = needed(part)?;
    if count > MAX_PARTS {
        part = size
            .checked_add(MAX_PARTS - 1)
            .ok_or("File size is too large.")?
            / MAX_PARTS;
        part = part.max(MIN_PART_SIZE).next_multiple_of(1024 * 1024);
    }
    let count = needed(part)?;
    if count > MAX_PARTS || count > u32::MAX as u64 {
        return Err("File requires too many upload parts.".into());
    }
    Ok(PartPlan {
        part_size: part,
        part_count: count as u32,
        next_parts: (1..=count as u32).take(8).collect(),
    })
}

pub fn endpoint(account: &str, jurisdiction: &Jurisdiction) -> Result<String, String> {
    if account.len() != 32 || !account.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Invalid Cloudflare account id.".into());
    }
    Ok(jurisdiction.endpoint(account))
}

pub fn resource_name(account: &str, bucket: &BucketRef) -> Result<String, String> {
    validate_bucket_name(&bucket.name)?;
    endpoint(account, &bucket.jurisdiction)?;
    Ok(format!(
        "com.cloudflare.edge.r2.bucket.{}_{}_{}",
        account,
        bucket.jurisdiction.code(),
        bucket.name
    ))
}

pub fn estimate_standard_storage(bytes: Option<u64>) -> Option<f64> {
    bytes.map(|b| ((b as f64 / 1_000_000_000.0) - 10.0).max(0.0) * 0.015)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_names_and_keys() {
        assert!(validate_bucket_name("my-drive-2").is_ok());
        assert!(validate_bucket_name("Bad_Name").is_err());
        assert!(validate_segment("Tệp 100% + #.txt").is_ok());
        assert!(validate_segment("../x").is_err());
        assert!(validate_key("folder/a%2Fb + #.txt", false).is_ok());
        assert!(validate_key(".flarearc/manifest.json", false).is_err());
    }
    #[test]
    fn prefix_boundary_is_exact() {
        assert!(is_descendant("foo", "foo/bar"));
        assert!(!is_descendant("foo", "foo-other/bar"));
        assert!(is_descendant("foo/", "foo/bar"));
    }
    #[test]
    fn plans_multipart_safely() {
        let p = multipart_plan(64 * 1024 * 1024 + 1).unwrap();
        assert_eq!(p.part_size, DEFAULT_PART_SIZE);
        assert_eq!(p.part_count, 5);
        let huge = multipart_plan(DEFAULT_PART_SIZE * MAX_PARTS + 1).unwrap();
        assert!(huge.part_count as u64 <= MAX_PARTS);
        assert!(huge.part_size >= MIN_PART_SIZE);
    }
    #[test]
    fn endpoints_and_resources_are_scoped() {
        let a = "0123456789abcdef0123456789abcdef";
        let b = BucketRef {
            name: "my-drive".into(),
            jurisdiction: Jurisdiction::Eu,
        };
        assert_eq!(
            endpoint(a, &b.jurisdiction).unwrap(),
            format!("https://{a}.eu.r2.cloudflarestorage.com")
        );
        assert!(resource_name(a, &b).unwrap().ends_with("_eu_my-drive"));
    }
    #[test]
    fn pricing_never_treats_free_tier_as_quota() {
        assert_eq!(estimate_standard_storage(Some(9_000_000_000)), Some(0.0));
        assert!((estimate_standard_storage(Some(20_000_000_000)).unwrap() - 0.15).abs() < 0.0001);
        assert_eq!(estimate_standard_storage(None), None);
    }
}
