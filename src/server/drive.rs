//! Cloudflare R2 control plane and S3 data-plane signing for Drive.

use crate::drive::*;
use crate::model::AppError;
use crate::server::guard::Guard;
use aws_config::BehaviorVersion;
use aws_credential_types::Credentials;
use aws_sdk_s3::config::Region;
use aws_sdk_s3::error::ProvideErrorMetadata;
use aws_sdk_s3::presigning::PresigningConfig;
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::types::{CompletedMultipartUpload, CompletedPart as AwsPart, MetadataDirective};
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use secrecy::{ExposeSecret, SecretString};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

const SIGN_TTL: Duration = Duration::from_secs(15 * 60);
const TOKEN_TTL: Duration = Duration::from_secs(60 * 60);
const TOKEN_ACTIVATION_DELAY: Duration = Duration::from_secs(2);
const TOKEN_ACTIVATION_TIMEOUT: Duration = Duration::from_secs(20);
const TRANSFER_TTL: Duration = Duration::from_secs(24 * 60 * 60);

struct InternalCredential {
    token_id: String,
    access_key: String,
    secret: SecretString,
    expires: Instant,
    ready_at: Instant,
    activated: bool,
    bucket: BucketRef,
    write: bool,
}

struct Transfer {
    account: String,
    bucket: BucketRef,
    key: String,
    size: u64,
    content_type: String,
    write_id: String,
    upload_id: Option<String>,
    plan: Option<PartPlan>,
    replace: bool,
    created: Instant,
}

#[derive(Default)]
pub struct DriveSession {
    credentials: Mutex<HashMap<String, InternalCredential>>,
    transfers: Mutex<HashMap<String, Transfer>>,
    created_integrations: Mutex<HashMap<String, CredentialSummary>>,
    managed_buckets: Mutex<HashSet<String>>,
}

impl DriveSession {
    pub fn clear(&self) {
        if let Ok(mut x) = self.credentials.lock() {
            x.clear();
        }
        if let Ok(mut x) = self.transfers.lock() {
            x.clear();
        }
        if let Ok(mut x) = self.created_integrations.lock() {
            x.clear();
        }
        if let Ok(mut x) = self.managed_buckets.lock() {
            x.clear();
        }
    }
}

fn now_rfc3339(after: Duration) -> Result<String, AppError> {
    (OffsetDateTime::now_utc() + time::Duration::seconds(after.as_secs() as i64))
        .replace_nanosecond(0)
        .map_err(|_| AppError::Internal("Could not normalize credential expiry.".into()))?
        .format(&Rfc3339)
        .map_err(|_| AppError::Internal("Could not format credential expiry.".into()))
}

fn bucket_path(account: &str, bucket: &BucketRef) -> String {
    let name = utf8_percent_encode(&bucket.name, NON_ALPHANUMERIC);
    format!("/accounts/{account}/r2/buckets/{name}")
}

fn parse_jurisdiction(v: Option<&str>) -> Jurisdiction {
    match v.unwrap_or_default().to_ascii_lowercase().as_str() {
        "eu" => Jurisdiction::Eu,
        "us" => Jurisdiction::Us,
        "fedramp" => Jurisdiction::Fedramp,
        _ => Jurisdiction::Default,
    }
}

fn classify_provider_error(message: &str) -> AppError {
    let normalized = message.to_ascii_lowercase();
    if normalized.contains("signaturedoesnotmatch") || normalized.contains("10035") {
        AppError::Forbidden(
            "R2 rejected the request signature. Reconnect Cloudflare and try again.".into(),
        )
    } else if normalized.contains("invalidaccesskeyid")
        || normalized.contains("unauthorized")
        || normalized.contains("10002")
    {
        AppError::Forbidden(
            "R2 rejected the temporary credential. Reconnect Cloudflare and try again.".into(),
        )
    } else if normalized.contains("expiredrequest") || normalized.contains("10018") {
        AppError::Forbidden(
            "The R2 credential expired. Refresh Drive to create a new session credential.".into(),
        )
    } else if normalized.contains("accessdenied")
        || normalized.contains("10003")
        || normalized.contains("status code: 403")
        || normalized.contains("status: 403")
    {
        AppError::Forbidden("R2 denied this operation. Reconnect with R2 and Account API Token permissions, or ask an account administrator.".into())
    } else if normalized.contains("notentitled") || normalized.contains("10042") {
        AppError::Forbidden(
            "R2 is not enabled for this Cloudflare account. Open the R2 dashboard to finish setup."
                .into(),
        )
    } else if normalized.contains("nosuchkey")
        || normalized.contains("notfound")
        || normalized.contains("404")
    {
        AppError::NotFound("The R2 object no longer exists.".into())
    } else if normalized.contains("preconditionfailed") || normalized.contains("412") {
        AppError::Conflict(
            "The destination changed. Refresh and choose Keep both, Replace, or Skip again.".into(),
        )
    } else if normalized.contains("slowdown")
        || normalized.contains("toomanyrequests")
        || normalized.contains("429")
        || normalized.contains("10058")
    {
        AppError::RateLimited(5)
    } else if normalized.contains("timeout")
        || normalized.contains("dispatch failure")
        || normalized.contains("connector error")
        || normalized.contains("dns error")
    {
        AppError::Upstream(
            "FlareArc could not reach the Cloudflare R2 endpoint. Retry shortly.".into(),
        )
    } else if normalized.contains("serviceunavailable")
        || normalized.contains("internalerror")
        || normalized.contains("10001")
        || normalized.contains("10043")
        || normalized.contains("status code: 500")
        || normalized.contains("status code: 503")
    {
        AppError::Upstream("Cloudflare R2 is temporarily unavailable. Retry shortly.".into())
    } else {
        AppError::Upstream("R2 could not complete the request. Retry from Drive.".into())
    }
}

fn provider_error<E>(error: E) -> AppError
where
    E: std::error::Error + 'static,
{
    let mut details = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        let value = cause.to_string();
        if !value.is_empty() && !details.contains(&value) {
            details.push_str(": ");
            details.push_str(&value);
        }
        source = cause.source();
    }
    let safe_details: String = details
        .replace(['\r', '\n'], " ")
        .chars()
        .take(1_000)
        .collect();
    tracing::error!(r2_error = %safe_details, "Cloudflare R2 S3 request failed");
    classify_provider_error(&details)
}

async fn permission_group(g: &Guard, write: bool) -> Result<String, AppError> {
    let name = if write {
        "Workers R2 Storage Bucket Item Write"
    } else {
        "Workers R2 Storage Bucket Item Read"
    };
    let path = format!("/accounts/{}/tokens/permission_groups", g.account);
    let v = g
        .app
        .cf
        .get_value(
            g.az(),
            &path,
            &[
                ("name", name.into()),
                ("scope", "com.cloudflare.edge.r2.bucket".into()),
            ],
        )
        .await
        .map_err(|e| g.map(e))?;
    v.as_array()
        .and_then(|a| {
            a.iter().find(|x| {
                x.get("name").and_then(Value::as_str) == Some(name)
                    && x.get("is_selectable")
                        .and_then(Value::as_bool)
                        .unwrap_or(true)
            })
        })
        .and_then(|x| x.get("id"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| {
            AppError::Forbidden(format!(
                "Cloudflare did not offer the {name} permission for this account membership."
            ))
        })
}

async fn mint(
    g: &Guard,
    bucket: &BucketRef,
    write: bool,
    ttl: Duration,
    prefix: &str,
    label: &str,
) -> Result<(String, SecretString, String, String), AppError> {
    validate_bucket_name(&bucket.name).map_err(AppError::Invalid)?;
    let group = permission_group(g, write).await?;
    let resource = resource_name(&g.account, bucket).map_err(AppError::Invalid)?;
    let expires = now_rfc3339(ttl)?;
    let suffix = crate::server::vault::random_token(6);
    let safe_label: String = label
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .take(40)
        .collect();
    let body = json!({
        "name": format!("{prefix}{}-{suffix}", if safe_label.is_empty() { "drive" } else { &safe_label }),
        "expires_on": expires,
        "policies": [{ "effect": "allow", "resources": { resource: "*" }, "permission_groups": [{ "id": group }] }]
    });
    let v = g
        .app
        .cf
        .post(g.az(), &format!("/accounts/{}/tokens", g.account), &body)
        .await
        .map_err(|e| g.map(e))?;
    let id = v
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            AppError::Upstream("Cloudflare created a token but did not return its id.".into())
        })?
        .to_string();
    let raw = v.get("value").and_then(Value::as_str).ok_or_else(|| AppError::Upstream("Cloudflare did not return the one-time token value. Revoke the token in Cloudflare and try again.".into()))?;
    let secret = format!("{:x}", Sha256::digest(raw.as_bytes()));
    Ok((
        id.clone(),
        SecretString::from(secret),
        expires,
        v.get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
    ))
}

fn credential_key(account: &str, bucket: &BucketRef, write: bool) -> String {
    format!(
        "{account}:{}:{}:{write}",
        bucket.jurisdiction.code(),
        bucket.name
    )
}

async fn internal_credential(
    g: &Guard,
    bucket: &BucketRef,
    write: bool,
) -> Result<(String, String, Option<Instant>), AppError> {
    let key = credential_key(&g.account, bucket, write);
    let cached = g
        .authed
        .entry
        .drive
        .credentials
        .lock()
        .ok()
        .and_then(|map| {
            map.get(&key)
                .filter(|c| {
                    c.expires > Instant::now() + Duration::from_secs(90)
                        && c.bucket == *bucket
                        && (!write || c.write)
                })
                .map(|c| {
                    (
                        c.access_key.clone(),
                        c.secret.expose_secret().to_string(),
                        c.ready_at,
                        c.activated,
                    )
                })
        });
    if let Some((access_key, secret, ready_at, activated)) = cached {
        let wait = ready_at.saturating_duration_since(Instant::now());
        if !wait.is_zero() {
            tokio::time::sleep(wait).await;
        }
        return Ok((
            access_key,
            secret,
            (!activated).then_some(ready_at + TOKEN_ACTIVATION_TIMEOUT),
        ));
    }
    let (token_id, secret, _, _) = mint(
        g,
        bucket,
        write,
        TOKEN_TTL,
        "flarearc-drive-session-",
        "drive",
    )
    .await?;
    let ready_at = Instant::now() + TOKEN_ACTIVATION_DELAY;
    let c = InternalCredential {
        token_id: token_id.clone(),
        access_key: token_id,
        secret,
        expires: Instant::now() + TOKEN_TTL,
        ready_at,
        activated: false,
        bucket: bucket.clone(),
        write,
    };
    let out = (
        c.access_key.clone(),
        c.secret.expose_secret().to_string(),
        Some(ready_at + TOKEN_ACTIVATION_TIMEOUT),
    );
    g.authed
        .entry
        .drive
        .credentials
        .lock()
        .map_err(|_| AppError::Internal("Drive credential store is unavailable.".into()))?
        .insert(key, c);
    tokio::time::sleep(ready_at.saturating_duration_since(Instant::now())).await;
    Ok(out)
}

async fn s3(g: &Guard, bucket: &BucketRef, write: bool) -> Result<aws_sdk_s3::Client, AppError> {
    let (id, secret, activation_deadline) = internal_credential(g, bucket, write).await?;
    let ep = endpoint(&g.account, &bucket.jurisdiction).map_err(AppError::Invalid)?;
    let cfg = aws_config::defaults(BehaviorVersion::latest())
        .endpoint_url(ep)
        .region(Region::new("auto"))
        .credentials_provider(Credentials::new(
            id.clone(),
            secret,
            None,
            None,
            "FlareArc R2 session",
        ))
        .load()
        .await;
    let client = aws_sdk_s3::Client::new(&cfg);
    if let Some(deadline) = activation_deadline {
        loop {
            if g.authed.entry.is_dead() {
                return Err(AppError::Unauthenticated);
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            let timeout = if remaining.is_zero() {
                Duration::from_secs(5)
            } else {
                remaining
            };
            let result = tokio::time::timeout(
                timeout,
                client
                    .list_objects_v2()
                    .bucket(&bucket.name)
                    .prefix(RESERVED_PREFIX)
                    .max_keys(1)
                    .send(),
            )
            .await;
            match result {
                Ok(Ok(_)) => break,
                Ok(Err(error)) => {
                    let pending = error
                        .as_service_error()
                        .and_then(|error| error.code())
                        .is_some_and(|code| {
                            matches!(code, "InvalidAccessKeyId" | "Unauthorized" | "10002")
                        });
                    if !pending {
                        return Err(provider_error(error));
                    }
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        return Err(AppError::Upstream("R2 has not accepted the new temporary credential yet. Wait briefly and refresh Drive.".into()));
                    }
                    tokio::time::sleep(remaining.min(TOKEN_ACTIVATION_DELAY)).await;
                }
                Err(_) => {
                    return Err(AppError::Upstream(
                        "R2 credential activation timed out. Refresh Drive to check it again."
                            .into(),
                    ))
                }
            }
        }
        let key = credential_key(&g.account, bucket, write);
        if let Ok(mut credentials) = g.authed.entry.drive.credentials.lock() {
            if let Some(credential) = credentials
                .get_mut(&key)
                .filter(|credential| credential.access_key == id)
            {
                credential.activated = true;
            }
        }
    }
    if g.authed.entry.is_dead() {
        return Err(AppError::Unauthenticated);
    }
    Ok(client)
}

pub async fn list_buckets(g: &Guard) -> Result<Vec<BucketInfo>, AppError> {
    let path = format!("/accounts/{}/r2/buckets", g.account);
    let mut values = Vec::new();
    let mut cursor = String::new();
    let mut start_after = String::new();
    for page in 0..20 {
        let mut query = vec![("per_page", "1000".to_string())];
        if !cursor.is_empty() {
            query.push(("cursor", cursor.clone()));
        } else if !start_after.is_empty() {
            query.push(("start_after", start_after.clone()));
        }
        let response = g
            .app
            .cf
            .send(g.az(), reqwest::Method::GET, &path, &query, None)
            .await
            .map_err(|e| g.map(e))?;
        let rows = response
            .result
            .get("buckets")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                AppError::Upstream("Cloudflare returned an invalid R2 bucket list.".into())
            })?;
        let next = response
            .result_info
            .as_ref()
            .and_then(|i| i.get("cursor"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let count = rows.len();
        if count == 0 {
            break;
        }
        let last = rows
            .iter()
            .filter_map(|r| r.get("name").and_then(Value::as_str))
            .max()
            .unwrap_or("")
            .to_string();
        values.extend(rows.iter().cloned());
        if next.is_empty() && count < 1000 {
            break;
        }
        if next == cursor && !next.is_empty() || next.is_empty() && last <= start_after {
            return Err(AppError::Upstream(
                "R2 pagination did not advance. Refresh or review buckets in Dashboard.".into(),
            ));
        }
        cursor = next;
        start_after = last;
        if page == 19 {
            return Err(AppError::Invalid("The account bucket list exceeds the bounded 20,000-bucket picker limit. Review it in Dashboard.".into()));
        }
    }
    let mut out = Vec::new();
    for v in &values {
        let name = v.get("name").and_then(Value::as_str).unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        let jurisdiction = parse_jurisdiction(v.get("jurisdiction").and_then(Value::as_str));
        let bucket = BucketRef {
            name: name.into(),
            jurisdiction,
        };
        out.push(BucketInfo {
            bucket,
            created_at: v
                .get("creation_date")
                .or_else(|| v.get("created_at"))
                .and_then(Value::as_str)
                .map(str::to_string),
            location: v
                .get("location")
                .and_then(Value::as_str)
                .map(str::to_string),
            storage_class: v
                .get("storage_class")
                .and_then(Value::as_str)
                .unwrap_or("Standard")
                .into(),
            managed: false,
            public: None,
            cors_ready: false,
        });
    }
    out.sort_by(|a, b| a.bucket.name.cmp(&b.bucket.name));
    Ok(out)
}

pub async fn create_bucket(
    g: &Guard,
    bucket: BucketRef,
    managed: bool,
) -> Result<BucketInfo, AppError> {
    validate_bucket_name(&bucket.name).map_err(AppError::Invalid)?;
    let mut body = json!({"name":bucket.name,"storage_class":"Standard"});
    if bucket.jurisdiction != Jurisdiction::Default {
        body["jurisdiction"] = json!(bucket.jurisdiction.code());
    }
    let v = g
        .app
        .cf
        .post(
            g.az(),
            &format!("/accounts/{}/r2/buckets", g.account),
            &body,
        )
        .await
        .map_err(|e| g.map(e))?;
    if managed {
        let client = s3(g, &bucket, true).await?;
        let manifest=json!({"schema":1,"product":"FlareArc Drive","created_at":now_rfc3339(Duration::ZERO)?}).to_string();
        client
            .put_object()
            .bucket(&bucket.name)
            .key(".flarearc/manifest.json")
            .content_type("application/json")
            .if_none_match("*")
            .body(ByteStream::from(manifest.into_bytes()))
            .send()
            .await
            .map_err(provider_error)?;
        if let Ok(mut known) = g.authed.entry.drive.managed_buckets.lock() {
            known.insert(format!(
                "{}:{}:{}",
                g.account,
                bucket.jurisdiction.code(),
                bucket.name
            ));
        }
    }
    Ok(BucketInfo {
        bucket,
        created_at: v
            .get("creation_date")
            .and_then(Value::as_str)
            .map(str::to_string),
        location: v
            .get("location")
            .and_then(Value::as_str)
            .map(str::to_string),
        storage_class: "Standard".into(),
        managed,
        public: Some(false),
        cors_ready: false,
    })
}

fn direct_cors_ready(rule: &Value, origin: &str) -> bool {
    let contains = |path: &str, value: &str| {
        rule.pointer(path)
            .and_then(Value::as_array)
            .is_some_and(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|item| item == "*" || item.eq_ignore_ascii_case(value))
            })
    };
    contains("/allowed/origins", origin)
        && ["GET", "HEAD", "PUT"]
            .iter()
            .all(|method| contains("/allowed/methods", method))
        && [
            "content-type",
            "if-match",
            "if-none-match",
            "x-amz-meta-write-id",
            "x-amz-checksum-crc32",
        ]
        .iter()
        .all(|header| contains("/allowed/headers", header))
        && contains("/exposeHeaders", "ETag")
}

pub async fn capabilities(g: &Guard, bucket: &BucketRef) -> Result<DriveCapabilities, AppError> {
    validate_bucket_name(&bucket.name).map_err(AppError::Invalid)?;
    let path = bucket_path(&g.account, bucket);
    g.app
        .cf
        .r2_bucket_request(
            g.az(),
            reqwest::Method::GET,
            &path,
            None,
            &bucket.jurisdiction,
        )
        .await
        .map_err(|e| g.map(e))?;
    let token_grant = super::readiness::token_grant(g);
    // Unknown grants can attempt the existing guarded flow; never claim they are confirmed.
    let can_provision =
        !g.authed.scopes_known || token_grant.reason == crate::readiness::Reason::GrantPresent;
    let cors = g
        .app
        .cf
        .r2_bucket_request(
            g.az(),
            reqwest::Method::GET,
            &format!("{path}/cors"),
            None,
            &bucket.jurisdiction,
        )
        .await;
    let cors_verified = cors.ok().and_then(|v| {
        v.get("rules").and_then(Value::as_array).map(|rules| {
            rules
                .iter()
                .any(|rule| direct_cors_ready(rule, &g.app.cfg.app_origin))
        })
    });
    let cors_ready = cors_verified == Some(true);
    let public = g
        .app
        .cf
        .r2_bucket_request(
            g.az(),
            reqwest::Method::GET,
            &format!("{path}/domains/managed"),
            None,
            &bucket.jurisdiction,
        )
        .await
        .ok()
        .and_then(|v| v.get("enabled").and_then(Value::as_bool));
    // Dashboard reads must never create an R2 API token merely to discover the
    // optional FlareArc marker. Remember buckets initialized in this session;
    // the marker is verified naturally when the first data-plane action runs.
    let managed = public != Some(true)
        && g.authed
            .entry
            .drive
            .managed_buckets
            .lock()
            .is_ok_and(|known| {
                known.contains(&format!(
                    "{}:{}:{}",
                    g.account,
                    bucket.jurisdiction.code(),
                    bucket.name
                ))
            });
    Ok(DriveCapabilities {
        cors_verified,
        app_origin: g.app.cfg.app_origin.clone(),
        token_grant,
        can_read: true,
        can_write: can_provision,
        can_provision_credentials: can_provision,
        direct_transfer: token_grant.reason == crate::readiness::Reason::GrantPresent && cors_ready,
        managed,
        public,
        reason: (!can_provision)
            .then(|| "Reconnect with Account API Tokens Write to enable direct transfers.".into()),
    })
}

pub async fn enable_cors(g: &Guard, bucket: &BucketRef) -> Result<(), AppError> {
    validate_bucket_name(&bucket.name).map_err(AppError::Invalid)?;
    let path = format!("{}/cors", bucket_path(&g.account, bucket));
    let existing = match g
        .app
        .cf
        .r2_bucket_request(
            g.az(),
            reqwest::Method::GET,
            &path,
            None,
            &bucket.jurisdiction,
        )
        .await
    {
        Ok(value) => value,
        Err(AppError::NotFound(_)) => json!({"rules": []}),
        Err(error) => return Err(g.map(error)),
    };
    let mut rules = existing
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .ok_or_else(|| AppError::Upstream("Cloudflare returned an unfamiliar CORS configuration. Existing rules were not changed.".into()))?;
    let ready = rules
        .iter()
        .any(|rule| direct_cors_ready(rule, &g.app.cfg.app_origin));
    if !ready {
        rules.insert(0, json!({"allowed":{"origins":[g.app.cfg.app_origin],"methods":["GET","HEAD","PUT","DELETE"],"headers":["*"]},"exposeHeaders":["ETag","Content-Length","Content-Range","Accept-Ranges"],"maxAgeSeconds":3600}));
        g.app
            .cf
            .r2_bucket_request(
                g.az(),
                reqwest::Method::PUT,
                &path,
                Some(&json!({"rules":rules})),
                &bucket.jurisdiction,
            )
            .await
            .map_err(|e| g.map(e))?;
    }
    // A successful PUT is not enough: verify the exact bucket policy and application origin.
    let verified = g
        .app
        .cf
        .r2_bucket_request(
            g.az(),
            reqwest::Method::GET,
            &path,
            None,
            &bucket.jurisdiction,
        )
        .await
        .map_err(|e| g.map(e))?;
    if !verified
        .get("rules")
        .and_then(Value::as_array)
        .is_some_and(|rules| {
            rules
                .iter()
                .any(|rule| direct_cors_ready(rule, &g.app.cfg.app_origin))
        })
    {
        return Err(AppError::Upstream("The CORS change was submitted but could not be confirmed. Refresh this bucket before retrying.".into()));
    }
    Ok(())
}

pub async fn list_objects(
    g: &Guard,
    bucket: &BucketRef,
    prefix: &str,
    cursor: Option<String>,
) -> Result<ObjectPage, AppError> {
    validate_key(if prefix.is_empty() { "root" } else { prefix }, true)
        .map_err(AppError::Invalid)?;
    let c = s3(g, bucket, false).await?;
    let mut req = c
        .list_objects_v2()
        .bucket(&bucket.name)
        .delimiter("/")
        .prefix(prefix)
        .max_keys(250);
    if let Some(x) = cursor {
        req = req.continuation_token(x)
    }
    let v = req.send().await.map_err(provider_error)?;
    let mut items = Vec::new();
    for p in v.common_prefixes() {
        if let Some(key) = p.prefix() {
            if key.starts_with(RESERVED_PREFIX) {
                continue;
            }
            let name = key
                .trim_end_matches('/')
                .rsplit('/')
                .next()
                .unwrap_or(key)
                .to_string();
            items.push(ObjectEntry {
                id: key.into(),
                key: key.into(),
                name,
                folder: true,
                size: None,
                modified: None,
                etag: None,
                storage_class: None,
            })
        }
    }
    for o in v.contents() {
        let Some(key) = o.key() else { continue };
        if key.starts_with(RESERVED_PREFIX) || key == prefix {
            continue;
        }
        let folder = key.ends_with('/') && o.size() == Some(0);
        let name = key
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or(key)
            .to_string();
        items.push(ObjectEntry {
            id: key.into(),
            key: key.into(),
            name,
            folder,
            size: (!folder).then(|| o.size().unwrap_or(0).max(0) as u64),
            modified: o.last_modified().map(ToString::to_string),
            etag: o.e_tag().map(str::to_string),
            storage_class: o.storage_class().map(|x| x.as_str().to_string()),
        })
    }
    items.sort_by(|a, b| {
        b.folder
            .cmp(&a.folder)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(ObjectPage {
        items,
        cursor: v.next_continuation_token().map(str::to_string),
        partial: v.is_truncated().unwrap_or(false),
    })
}

pub async fn details(g: &Guard, bucket: &BucketRef, key: &str) -> Result<ObjectDetails, AppError> {
    validate_key(key, false).map_err(AppError::Invalid)?;
    let c = s3(g, bucket, false).await?;
    let h = c
        .head_object()
        .bucket(&bucket.name)
        .key(key)
        .send()
        .await
        .map_err(provider_error)?;
    let entry = ObjectEntry {
        id: key.into(),
        key: key.into(),
        name: key
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or(key)
            .into(),
        folder: key.ends_with('/') && h.content_length() == Some(0),
        size: h.content_length().map(|x| x.max(0) as u64),
        modified: h.last_modified().map(ToString::to_string),
        etag: h.e_tag().map(str::to_string),
        storage_class: h.storage_class().map(|x| x.as_str().to_string()),
    };
    Ok(ObjectDetails {
        entry,
        content_type: h.content_type().map(str::to_string),
        metadata: h
            .metadata()
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default(),
    })
}

fn encode_copy_source(bucket: &str, key: &str) -> String {
    format!(
        "{}/{}",
        utf8_percent_encode(bucket, NON_ALPHANUMERIC),
        key.split('/')
            .map(|s| utf8_percent_encode(s, NON_ALPHANUMERIC).to_string())
            .collect::<Vec<_>>()
            .join("/")
    )
}

fn numbered_key(key: &str, number: u16) -> String {
    let (parent, name) = key.rsplit_once('/').map_or(("", key), |(p, n)| (p, n));
    let (stem, extension) = name
        .rsplit_once('.')
        .filter(|(stem, _)| !stem.is_empty())
        .map_or((name, ""), |(stem, extension)| (stem, extension));
    let numbered = if extension.is_empty() {
        format!("{stem} ({number})")
    } else {
        format!("{stem} ({number}).{extension}")
    };
    if parent.is_empty() {
        numbered
    } else {
        format!("{parent}/{numbered}")
    }
}

async fn available_key(
    c: &aws_sdk_s3::Client,
    bucket: &str,
    key: &str,
) -> Result<String, AppError> {
    if c.head_object()
        .bucket(bucket)
        .key(key)
        .send()
        .await
        .is_err()
    {
        return Ok(key.to_string());
    }
    for number in 1..=999 {
        let candidate = numbered_key(key, number);
        if c.head_object()
            .bucket(bucket)
            .key(&candidate)
            .send()
            .await
            .is_err()
        {
            return Ok(candidate);
        }
    }
    Err(AppError::Conflict(
        "No available Keep both name was found.".into(),
    ))
}

/// Copies a provider-issued, already validated HTTPS response into private R2 storage.
/// The response body stays streaming and is never persisted to local disk.
pub async fn put_provider_stream(
    g: &Guard,
    bucket: &BucketRef,
    key: &str,
    response: reqwest::Response,
    metadata: HashMap<String, String>,
) -> Result<ObjectDetails, AppError> {
    validate_bucket_name(&bucket.name).map_err(AppError::Invalid)?;
    validate_key(key, false).map_err(AppError::Invalid)?;
    let size = response.content_length().ok_or_else(|| {
        AppError::Upstream("Cloudflare's export download did not include a content length; download it manually to avoid an unbounded server transfer.".into())
    })?;
    if size == 0 || size > SINGLE_UPLOAD_LIMIT {
        return Err(AppError::Invalid(format!(
            "Direct backup supports exports up to {} MiB. Download this export and upload it through Drive for multipart handling.",
            SINGLE_UPLOAD_LIMIT / 1024 / 1024
        )));
    }
    let client = s3(g, bucket, true).await?;
    let key = available_key(&client, &bucket.name, key).await?;
    let body = reqwest::Body::wrap_stream(response.bytes_stream());
    client
        .put_object()
        .bucket(&bucket.name)
        .key(&key)
        .content_type("application/sql")
        .content_length(size as i64)
        .set_metadata(Some(metadata))
        .body(ByteStream::from_body_1_x(body))
        .send()
        .await
        .map_err(provider_error)?;
    let details = details(g, bucket, &key).await?;
    if details.entry.size != Some(size) {
        return Err(AppError::Conflict(
            "R2 stored the backup but its reported size did not match the D1 export. Inspect the object before restoring.".into(),
        ));
    }
    Ok(details)
}

pub async fn mutate(g: &Guard, m: ObjectMutation) -> Result<BulkResult, AppError> {
    validate_bucket_name(&m.bucket.name).map_err(AppError::Invalid)?;
    validate_key(&m.source, m.operation == DriveOperation::Restore).map_err(AppError::Invalid)?;
    let c = s3(g, &m.bucket, true).await?;
    let operation = if m.operation == DriveOperation::Delete
        && c.head_object()
            .bucket(&m.bucket.name)
            .key(".flarearc/manifest.json")
            .send()
            .await
            .is_ok()
    {
        DriveOperation::Trash
    } else {
        m.operation.clone()
    };
    let result = match operation.clone() {
        DriveOperation::CreateFolder => {
            let key = if m.source.ends_with('/') {
                m.source.clone()
            } else {
                format!("{}/", m.source)
            };
            c.put_object()
                .bucket(&m.bucket.name)
                .key(&key)
                .if_none_match("*")
                .body(ByteStream::from_static(b""))
                .send()
                .await
                .map_err(provider_error)?;
            key
        }
        DriveOperation::Delete => {
            c.delete_object()
                .bucket(&m.bucket.name)
                .key(&m.source)
                .send()
                .await
                .map_err(provider_error)?;
            m.source.clone()
        }
        DriveOperation::Copy | DriveOperation::Move | DriveOperation::Rename => {
            let mut dst = m
                .destination
                .ok_or_else(|| AppError::Invalid("Choose a destination name.".into()))?;
            validate_key(&dst, false).map_err(AppError::Invalid)?;
            if m.source.ends_with('/') || dst.ends_with('/') {
                return Err(AppError::Invalid(
                    "Folder copy and move run per object; select files or open the folder first."
                        .into(),
                ));
            }
            if matches!(m.conflict, ConflictPolicy::KeepBoth) {
                dst = available_key(&c, &m.bucket.name, &dst).await?;
            }
            let src = c
                .head_object()
                .bucket(&m.bucket.name)
                .key(&m.source)
                .send()
                .await
                .map_err(provider_error)?;
            if matches!(m.conflict, ConflictPolicy::Skip)
                && c.head_object()
                    .bucket(&m.bucket.name)
                    .key(&dst)
                    .send()
                    .await
                    .is_ok()
            {
                return Ok(BulkResult {
                    items: vec![ItemResult {
                        key: dst,
                        ok: true,
                        message: Some("Skipped because the destination exists.".into()),
                    }],
                });
            }
            let copy = c
                .copy_object()
                .bucket(&m.bucket.name)
                .key(&dst)
                .copy_source(encode_copy_source(&m.bucket.name, &m.source))
                .metadata_directive(MetadataDirective::Copy);
            if !matches!(m.conflict, ConflictPolicy::Replace) {
                copy.customize()
                    .mutate_request(|r| {
                        r.headers_mut().insert(
                            "cf-copy-destination-if-none-match",
                            http::HeaderValue::from_static("*"),
                        );
                    })
                    .send()
                    .await
                    .map_err(provider_error)?;
            } else {
                copy.send().await.map_err(provider_error)?;
            }
            let check = c
                .head_object()
                .bucket(&m.bucket.name)
                .key(&dst)
                .send()
                .await
                .map_err(provider_error)?;
            if check.content_length() != src.content_length() {
                return Err(AppError::Conflict(
                    "The copy could not be verified; the original was retained.".into(),
                ));
            }
            if matches!(operation, DriveOperation::Move | DriveOperation::Rename) {
                let latest = c
                    .head_object()
                    .bucket(&m.bucket.name)
                    .key(&m.source)
                    .send()
                    .await
                    .map_err(provider_error)?;
                if latest.e_tag() != src.e_tag() {
                    return Err(AppError::Conflict("The original changed while copying. The copy was kept and the original was not deleted.".into()));
                }
                c.delete_object()
                    .bucket(&m.bucket.name)
                    .key(&m.source)
                    .send()
                    .await
                    .map_err(provider_error)?;
            }
            dst
        }
        DriveOperation::Trash => {
            let id = crate::server::vault::random_token(18);
            let data = format!(".flarearc/trash/{id}/data");
            let manifest = format!(".flarearc/trash/{id}/manifest.json");
            let src = c
                .head_object()
                .bucket(&m.bucket.name)
                .key(&m.source)
                .send()
                .await
                .map_err(provider_error)?;
            let record=json!({"schema":1,"state":"pending","original_key":m.source,"size":src.content_length(),"etag":src.e_tag(),"deleted_at":now_rfc3339(Duration::ZERO)?}).to_string();
            c.put_object()
                .bucket(&m.bucket.name)
                .key(&manifest)
                .if_none_match("*")
                .content_type("application/json")
                .body(ByteStream::from(record.into_bytes()))
                .send()
                .await
                .map_err(provider_error)?;
            c.copy_object()
                .bucket(&m.bucket.name)
                .key(&data)
                .copy_source(encode_copy_source(&m.bucket.name, &m.source))
                .send()
                .await
                .map_err(provider_error)?;
            let check = c
                .head_object()
                .bucket(&m.bucket.name)
                .key(&data)
                .send()
                .await
                .map_err(provider_error)?;
            if check.content_length() != src.content_length() {
                return Err(AppError::Conflict(
                    "The trash copy could not be verified; the original was retained.".into(),
                ));
            }
            c.delete_object()
                .bucket(&m.bucket.name)
                .key(&m.source)
                .send()
                .await
                .map_err(provider_error)?;
            id
        }
        DriveOperation::Restore => {
            return Err(AppError::Invalid(
                "Open Trash and choose a recorded trash entry to restore.".into(),
            ))
        }
    };
    Ok(BulkResult {
        items: vec![ItemResult {
            key: result,
            ok: true,
            message: None,
        }],
    })
}

pub async fn prepare_upload(g: &Guard, r: UploadRequest) -> Result<PreparedTransfer, AppError> {
    validate_bucket_name(&r.bucket.name).map_err(AppError::Invalid)?;
    validate_key(&r.key, false).map_err(AppError::Invalid)?;
    let c = s3(g, &r.bucket, true).await?;
    let key = if matches!(r.conflict, ConflictPolicy::KeepBoth) {
        available_key(&c, &r.bucket.name, &r.key).await?
    } else {
        r.key.clone()
    };
    let id = crate::server::vault::random_token(24);
    let write_id = crate::server::vault::random_token(18);
    let replace = matches!(r.conflict, ConflictPolicy::Replace);
    if matches!(r.conflict, ConflictPolicy::Skip)
        && c.head_object()
            .bucket(&r.bucket.name)
            .key(&r.key)
            .send()
            .await
            .is_ok()
    {
        return Err(AppError::Conflict(
            "An object with this name already exists.".into(),
        ));
    }
    let expires = now_rfc3339(SIGN_TTL)?;
    if r.size <= SINGLE_UPLOAD_LIMIT {
        let mut b = c
            .put_object()
            .bucket(&r.bucket.name)
            .key(&key)
            .content_type(&r.content_type)
            .metadata("write-id", &write_id);
        if !replace {
            b = b.if_none_match("*")
        }
        let p = b
            .presigned(
                PresigningConfig::expires_in(SIGN_TTL)
                    .map_err(|_| AppError::Internal("Invalid signing expiry.".into()))?,
            )
            .await
            .map_err(provider_error)?;
        let headers = p
            .headers()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        g.authed
            .entry
            .drive
            .transfers
            .lock()
            .map_err(|_| AppError::Internal("Transfer store is unavailable.".into()))?
            .insert(
                id.clone(),
                Transfer {
                    account: g.account.clone(),
                    bucket: r.bucket,
                    key,
                    size: r.size,
                    content_type: r.content_type,
                    write_id,
                    upload_id: None,
                    plan: None,
                    replace,
                    created: Instant::now(),
                },
            );
        Ok(PreparedTransfer {
            id,
            mode: TransferMode::Single,
            request: Some(SignedRequest {
                url: p.uri().to_string(),
                method: "PUT".into(),
                headers,
                expires_in: SIGN_TTL.as_secs(),
            }),
            plan: None,
            expires_at: expires,
        })
    } else {
        let plan = multipart_plan(r.size).map_err(AppError::Invalid)?;
        let upload = c
            .create_multipart_upload()
            .bucket(&r.bucket.name)
            .key(&key)
            .content_type(&r.content_type)
            .metadata("write-id", &write_id)
            .send()
            .await
            .map_err(provider_error)?;
        let upload_id = upload
            .upload_id()
            .ok_or_else(|| AppError::Upstream("R2 did not return a multipart upload id.".into()))?
            .to_string();
        g.authed
            .entry
            .drive
            .transfers
            .lock()
            .map_err(|_| AppError::Internal("Transfer store is unavailable.".into()))?
            .insert(
                id.clone(),
                Transfer {
                    account: g.account.clone(),
                    bucket: r.bucket,
                    key,
                    size: r.size,
                    content_type: r.content_type,
                    write_id,
                    upload_id: Some(upload_id),
                    plan: Some(plan.clone()),
                    replace,
                    created: Instant::now(),
                },
            );
        Ok(PreparedTransfer {
            id,
            mode: TransferMode::Multipart,
            request: None,
            plan: Some(plan),
            expires_at: expires,
        })
    }
}

fn transfer<'a>(
    map: &'a HashMap<String, Transfer>,
    g: &Guard,
    id: &str,
) -> Result<&'a Transfer, AppError> {
    let t = map.get(id).ok_or_else(|| {
        AppError::NotFound("The transfer expired or belongs to another session.".into())
    })?;
    if t.account != g.account || t.created.elapsed() > TRANSFER_TTL {
        return Err(AppError::Forbidden(
            "The transfer is not valid for this account.".into(),
        ));
    }
    Ok(t)
}

pub async fn sign_parts(g: &Guard, r: PartSignRequest) -> Result<Vec<SignedPart>, AppError> {
    if r.parts.is_empty() || r.parts.len() > 8 {
        return Err(AppError::Invalid(
            "Request between 1 and 8 upload parts.".into(),
        ));
    }
    let (bucket, key, upload_id, max) = {
        let map = g
            .authed
            .entry
            .drive
            .transfers
            .lock()
            .map_err(|_| AppError::Internal("Transfer store is unavailable.".into()))?;
        let t = transfer(&map, g, &r.transfer_id)?;
        (
            t.bucket.clone(),
            t.key.clone(),
            t.upload_id
                .clone()
                .ok_or_else(|| AppError::Invalid("This is not a multipart transfer.".into()))?,
            t.plan.as_ref().map(|p| p.part_count).unwrap_or(0),
        )
    };
    let c = s3(g, &bucket, true).await?;
    let cfg = PresigningConfig::expires_in(SIGN_TTL)
        .map_err(|_| AppError::Internal("Invalid signing expiry.".into()))?;
    let mut out = Vec::new();
    for n in r.parts {
        if n == 0 || n > max {
            return Err(AppError::Invalid(
                "Upload part number is outside the transfer plan.".into(),
            ));
        }
        let p = c
            .upload_part()
            .bucket(&bucket.name)
            .key(&key)
            .upload_id(&upload_id)
            .part_number(n as i32)
            .presigned(cfg.clone())
            .await
            .map_err(provider_error)?;
        out.push(SignedPart {
            number: n,
            request: SignedRequest {
                url: p.uri().to_string(),
                method: "PUT".into(),
                headers: p
                    .headers()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
                expires_in: SIGN_TTL.as_secs(),
            },
        })
    }
    Ok(out)
}

pub async fn complete(g: &Guard, r: CompleteTransferRequest) -> Result<ObjectDetails, AppError> {
    let (bucket, key, upload, size, write_id, replace, part_count) = {
        let map = g
            .authed
            .entry
            .drive
            .transfers
            .lock()
            .map_err(|_| AppError::Internal("Transfer store is unavailable.".into()))?;
        let t = transfer(&map, g, &r.transfer_id)?;
        (
            t.bucket.clone(),
            t.key.clone(),
            t.upload_id.clone(),
            t.size,
            t.write_id.clone(),
            t.replace,
            t.plan.as_ref().map(|p| p.part_count),
        )
    };
    let c = s3(g, &bucket, true).await?;
    if let Some(upload_id) = upload {
        let expected = part_count.unwrap_or(0);
        if r.parts.len() != expected as usize {
            return Err(AppError::Invalid(
                "The multipart upload is missing completed parts.".into(),
            ));
        }
        let mut parts = r.parts.clone();
        parts.sort_by_key(|p| p.number);
        if parts
            .iter()
            .enumerate()
            .any(|(i, p)| p.number != (i + 1) as u32 || p.etag.trim().is_empty())
        {
            return Err(AppError::Invalid(
                "Multipart ETags or part ordering are invalid.".into(),
            ));
        }
        let completed = CompletedMultipartUpload::builder()
            .set_parts(Some(
                parts
                    .into_iter()
                    .map(|p| {
                        AwsPart::builder()
                            .part_number(p.number as i32)
                            .e_tag(p.etag)
                            .build()
                    })
                    .collect(),
            ))
            .build();
        let mut req = c
            .complete_multipart_upload()
            .bucket(&bucket.name)
            .key(&key)
            .upload_id(upload_id)
            .multipart_upload(completed);
        if !replace {
            req = req.if_none_match("*")
        }
        req.send().await.map_err(provider_error)?;
    }
    let h = c
        .head_object()
        .bucket(&bucket.name)
        .key(&key)
        .send()
        .await
        .map_err(provider_error)?;
    if h.content_length() != Some(size as i64)
        || h.metadata()
            .and_then(|m| m.get("write-id"))
            .map(String::as_str)
            != Some(write_id.as_str())
    {
        return Err(AppError::Conflict(
            "Upload outcome could not be verified. Refresh before retrying.".into(),
        ));
    }
    g.authed
        .entry
        .drive
        .transfers
        .lock()
        .ok()
        .and_then(|mut m| m.remove(&r.transfer_id));
    details(g, &bucket, &key).await
}

pub async fn abort(g: &Guard, id: &str) -> Result<(), AppError> {
    let data = {
        let mut map = g
            .authed
            .entry
            .drive
            .transfers
            .lock()
            .map_err(|_| AppError::Internal("Transfer store is unavailable.".into()))?;
        let t = transfer(&map, g, id)?;
        let data = (t.bucket.clone(), t.key.clone(), t.upload_id.clone());
        map.remove(id);
        data
    };
    if let Some(upload) = data.2 {
        let c = s3(g, &data.0, true).await?;
        c.abort_multipart_upload()
            .bucket(&data.0.name)
            .key(data.1)
            .upload_id(upload)
            .send()
            .await
            .map_err(provider_error)?;
    }
    Ok(())
}

pub async fn link(
    g: &Guard,
    bucket: &BucketRef,
    key: &str,
    seconds: u64,
    download: bool,
) -> Result<LinkResult, AppError> {
    validate_key(key, false).map_err(AppError::Invalid)?;
    let ttl = Duration::from_secs(seconds.clamp(60, 604800));
    let c = s3(g, bucket, false).await?;
    let mut b = c.get_object().bucket(&bucket.name).key(key);
    if download {
        b = b.response_content_disposition(format!(
            "attachment; filename*=UTF-8''{}",
            utf8_percent_encode(
                key.rsplit('/').next().unwrap_or("download"),
                NON_ALPHANUMERIC
            )
        ))
    }
    let p = b
        .presigned(
            PresigningConfig::expires_in(ttl)
                .map_err(|_| AppError::Invalid("Invalid link expiry.".into()))?,
        )
        .await
        .map_err(provider_error)?;
    Ok(LinkResult {
        url: p.uri().to_string(),
        expires_at: now_rfc3339(ttl)?,
    })
}

pub async fn trash(g: &Guard, bucket: &BucketRef) -> Result<Vec<TrashEntry>, AppError> {
    let c = s3(g, bucket, false).await?;
    let v = c
        .list_objects_v2()
        .bucket(&bucket.name)
        .prefix(".flarearc/trash/")
        .send()
        .await
        .map_err(provider_error)?;
    let mut out = Vec::new();
    for o in v.contents() {
        let Some(key) = o.key() else { continue };
        if !key.ends_with("/manifest.json") {
            continue;
        }
        let id = key
            .trim_start_matches(".flarearc/trash/")
            .trim_end_matches("/manifest.json");
        let body = c
            .get_object()
            .bucket(&bucket.name)
            .key(key)
            .range("bytes=0-65535")
            .send()
            .await
            .map_err(provider_error)?
            .body
            .collect()
            .await
            .map_err(provider_error)?
            .into_bytes();
        if let Ok(v) = serde_json::from_slice::<Value>(&body) {
            if let Some(original) = v.get("original_key").and_then(Value::as_str) {
                out.push(TrashEntry {
                    id: id.into(),
                    original_key: original.into(),
                    size: v.get("size").and_then(Value::as_u64),
                    deleted_at: v
                        .get("deleted_at")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                    state: v
                        .get("state")
                        .and_then(Value::as_str)
                        .unwrap_or("pending")
                        .into(),
                })
            }
        }
    }
    out.sort_by(|a, b| b.deleted_at.cmp(&a.deleted_at));
    Ok(out)
}

pub async fn restore(
    g: &Guard,
    bucket: &BucketRef,
    id: &str,
    destination: Option<String>,
) -> Result<(), AppError> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|x| x.is_ascii_alphanumeric() || matches!(x, b'-' | b'_'))
    {
        return Err(AppError::Invalid("Invalid trash entry.".into()));
    }
    let c = s3(g, bucket, true).await?;
    let manifest = format!(".flarearc/trash/{id}/manifest.json");
    let data = format!(".flarearc/trash/{id}/data");
    let body = c
        .get_object()
        .bucket(&bucket.name)
        .key(&manifest)
        .range("bytes=0-65535")
        .send()
        .await
        .map_err(provider_error)?
        .body
        .collect()
        .await
        .map_err(provider_error)?
        .into_bytes();
    let v: Value = serde_json::from_slice(&body).map_err(|_| {
        AppError::Conflict("Trash metadata is damaged; the recovery copy was retained.".into())
    })?;
    let dst = destination
        .or_else(|| {
            v.get("original_key")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .ok_or_else(|| AppError::Conflict("Trash metadata has no original path.".into()))?;
    validate_key(&dst, false).map_err(AppError::Invalid)?;
    c.copy_object()
        .bucket(&bucket.name)
        .key(&dst)
        .copy_source(encode_copy_source(&bucket.name, &data))
        .customize()
        .mutate_request(|r| {
            r.headers_mut().insert(
                "cf-copy-destination-if-none-match",
                http::HeaderValue::from_static("*"),
            );
        })
        .send()
        .await
        .map_err(provider_error)?;
    let src = c
        .head_object()
        .bucket(&bucket.name)
        .key(&data)
        .send()
        .await
        .map_err(provider_error)?;
    let restored = c
        .head_object()
        .bucket(&bucket.name)
        .key(&dst)
        .send()
        .await
        .map_err(provider_error)?;
    if src.content_length() != restored.content_length() {
        return Err(AppError::Conflict(
            "The restored object could not be verified; the trash copy was retained.".into(),
        ));
    }
    c.delete_object()
        .bucket(&bucket.name)
        .key(&data)
        .send()
        .await
        .map_err(provider_error)?;
    c.delete_object()
        .bucket(&bucket.name)
        .key(&manifest)
        .send()
        .await
        .map_err(provider_error)?;
    Ok(())
}

pub async fn purge_trash(g: &Guard, bucket: &BucketRef, id: &str) -> Result<(), AppError> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|x| x.is_ascii_alphanumeric() || matches!(x, b'-' | b'_'))
    {
        return Err(AppError::Invalid("Invalid trash entry.".into()));
    }
    let c = s3(g, bucket, true).await?;
    for suffix in ["data", "manifest.json"] {
        c.delete_object()
            .bucket(&bucket.name)
            .key(format!(".flarearc/trash/{id}/{suffix}"))
            .send()
            .await
            .map_err(provider_error)?;
    }
    Ok(())
}

pub async fn create_credential(
    g: &Guard,
    r: CredentialRequest,
) -> Result<CredentialCreated, AppError> {
    validate_bucket_name(&r.bucket.name).map_err(AppError::Invalid)?;
    if r.name.trim().is_empty() || r.name.len() > 60 {
        return Err(AppError::Invalid(
            "Credential name must contain 1 to 60 characters.".into(),
        ));
    }
    if !matches!(r.days, 7 | 30 | 90) {
        return Err(AppError::Invalid(
            "Choose a 7, 30, or 90 day expiry.".into(),
        ));
    }
    let write = r.permission == CredentialPermission::ReadWrite;
    let ttl = Duration::from_secs(r.days as u64 * 86400);
    let (id, secret, expires, name) = mint(
        g,
        &r.bucket,
        write,
        ttl,
        "flarearc-drive-integration-",
        &r.name,
    )
    .await?;
    let summary = CredentialSummary {
        id: id.clone(),
        name: name.clone(),
        status: "active".into(),
        expires_at: Some(expires.clone()),
        bucket: Some(r.bucket.name.clone()),
    };
    g.authed
        .entry
        .drive
        .created_integrations
        .lock()
        .map_err(|_| AppError::Internal("Credential store is unavailable.".into()))?
        .insert(id.clone(), summary);
    Ok(CredentialCreated {
        id: id.clone(),
        name,
        endpoint: endpoint(&g.account, &r.bucket.jurisdiction).map_err(AppError::Invalid)?,
        bucket: r.bucket.name,
        region: "auto".into(),
        access_key_id: id,
        secret_access_key: secret.expose_secret().to_string(),
        session_token: None,
        expires_at: Some(expires),
    })
}

pub fn credentials(g: &Guard) -> Vec<CredentialSummary> {
    g.authed
        .entry
        .drive
        .created_integrations
        .lock()
        .map(|m| m.values().cloned().collect())
        .unwrap_or_default()
}

pub async fn revoke_credential(g: &Guard, id: &str) -> Result<(), AppError> {
    let owned = g
        .authed
        .entry
        .drive
        .created_integrations
        .lock()
        .map_err(|_| AppError::Internal("Credential store is unavailable.".into()))?
        .contains_key(id);
    if !owned {
        return Err(AppError::Forbidden(
            "Only credentials created in this session can be revoked here.".into(),
        ));
    }
    g.app
        .cf
        .delete(
            g.az(),
            &format!(
                "/accounts/{}/tokens/{}",
                g.account,
                utf8_percent_encode(id, NON_ALPHANUMERIC)
            ),
        )
        .await
        .map_err(|e| g.map(e))?;
    g.authed
        .entry
        .drive
        .created_integrations
        .lock()
        .ok()
        .and_then(|mut m| m.remove(id));
    Ok(())
}

pub async fn metrics(g: &Guard, bucket: &BucketRef) -> Result<StorageMetrics, AppError> {
    validate_bucket_name(&bucket.name).map_err(AppError::Invalid)?;
    let v = g
        .app
        .cf
        .get_value(
            g.az(),
            &format!("/accounts/{}/r2/metrics", g.account),
            &[("bucket_name", bucket.name.clone())],
        )
        .await
        .map_err(|e| g.map(e))?;
    let bytes = v
        .get("payload_size")
        .or_else(|| v.get("storage_bytes"))
        .and_then(Value::as_u64);
    let objects = v.get("object_count").and_then(Value::as_u64);
    Ok(StorageMetrics {
        bytes,
        objects,
        as_of: v
            .get("timestamp")
            .and_then(Value::as_str)
            .map(str::to_string),
        estimated_standard_usd: estimate_standard_storage(bytes),
        scope: if bytes.is_some() {
            "bucket".into()
        } else {
            "unknown".into()
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copy_source_encodes_once() {
        assert_eq!(
            encode_copy_source("my-bucket", "a b/100%+#.txt"),
            "my%2Dbucket/a%20b/100%25%2B%23%2Etxt"
        );
    }
    #[test]
    fn keep_both_names_preserve_paths_and_extensions() {
        assert_eq!(numbered_key("report.pdf", 2), "report (2).pdf");
        assert_eq!(numbered_key("folder/archive", 1), "folder/archive (1)");
        assert_eq!(numbered_key(".env", 3), ".env (3)");
    }
    #[test]
    fn cloudflare_expiry_uses_whole_utc_seconds() {
        let value = now_rfc3339(Duration::from_secs(3600)).unwrap();
        assert_eq!(value.len(), 20);
        assert!(value.ends_with('Z'));
        assert!(!value.contains('.'));
    }
    #[test]
    fn r2_provider_errors_remain_actionable() {
        assert!(matches!(
            classify_provider_error("service error: SignatureDoesNotMatch (10035)"),
            AppError::Forbidden(_)
        ));
        assert!(matches!(
            classify_provider_error("dispatch failure: connector error"),
            AppError::Upstream(message) if message.contains("reach")
        ));
        assert!(matches!(
            classify_provider_error("TooManyRequests (10058)"),
            AppError::RateLimited(5)
        ));
    }
    #[test]
    fn token_cache_key_isolated() {
        let b = BucketRef {
            name: "drive".into(),
            jurisdiction: Jurisdiction::Default,
        };
        assert_ne!(credential_key("a", &b, true), credential_key("b", &b, true));
        assert_ne!(
            credential_key("a", &b, true),
            credential_key("a", &b, false)
        );
    }
}
