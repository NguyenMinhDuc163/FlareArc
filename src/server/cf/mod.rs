//! Cloudflare API client. One pooled `reqwest::Client`; the bearer token is attached per request
//! from the caller's session and never stored here.

use crate::model::AppError;
use reqwest::Method;
use secrecy::{ExposeSecret, SecretString};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::time::{Duration, Instant};

pub mod envelope;
pub use envelope::{parse_envelope, Envelope};

/// Credentials for one request, cloned out of the session.
#[derive(Clone)]
pub struct Authz {
    pub token: SecretString,
}

#[derive(Clone)]
pub struct Cf {
    http: reqwest::Client,
    base: String,
}

pub const PER_PAGE: u32 = 50;
const MAX_PAGES: u32 = 200;

impl Cf {
    pub fn new(http: reqwest::Client, base: String) -> Self {
        Cf {
            http,
            base: base.trim_end_matches('/').to_string(),
        }
    }

    /// `path` must start with `/` and is built by this crate from validated ids only.
    pub async fn send(
        &self,
        az: &Authz,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<&Value>,
    ) -> Result<Envelope, AppError> {
        self.send_request(az, method, path, query, body, None, None)
            .await
    }

    /// Selected bucket control-plane requests preserve its jurisdiction.
    pub async fn r2_bucket_request(
        &self,
        az: &Authz,
        method: Method,
        path: &str,
        body: Option<&Value>,
        jurisdiction: &crate::drive::Jurisdiction,
    ) -> Result<Value, AppError> {
        Ok(self
            .send_request(az, method, path, &[], body, None, Some(jurisdiction))
            .await?
            .result)
    }

    pub async fn post_form(
        &self,
        az: &Authz,
        path: &str,
        form: reqwest::multipart::Form,
    ) -> Result<Value, AppError> {
        Ok(self
            .send_request(az, Method::POST, path, &[], None, Some(form), None)
            .await?
            .result)
    }

    /// Studio uploads use the same credential, envelope and error handling as Deploy.
    pub async fn multipart(
        &self,
        az: &Authz,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        form: reqwest::multipart::Form,
    ) -> Result<Value, AppError> {
        Ok(self
            .send_request(az, method, path, query, None, Some(form), None)
            .await?
            .result)
    }

    /// Content and GraphQL are not REST envelopes. Never buffer an unbounded response.
    pub async fn raw(
        &self,
        az: &Authz,
        method: Method,
        path: &str,
        body: Option<&Value>,
        limit: usize,
    ) -> Result<(String, Vec<u8>, Option<String>), AppError> {
        let mut request = self
            .http
            .request(method, format!("{}{}", self.base, path))
            .bearer_auth(az.token.expose_secret());
        if let Some(body) = body {
            request = request.json(body);
        }
        let mut response = request.send().await.map_err(|_| {
            AppError::Upstream(
                "Cloudflare request failed; refresh state before retrying a mutation.".into(),
            )
        })?;
        let status = response.status().as_u16();
        let mime = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let entrypoint = response
            .headers()
            .get("cf-entrypoint")
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        let ray = response
            .headers()
            .get("cf-ray")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("unavailable")
            .to_string();
        let mut bytes = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| AppError::Upstream("Cloudflare response interrupted.".into()))?
        {
            if bytes.len().saturating_add(chunk.len()) > limit {
                return Err(AppError::Invalid(
                    "Response exceeds Studio size limit.".into(),
                ));
            }
            bytes.extend_from_slice(&chunk);
        }
        if status >= 400 {
            let error = parse_envelope(status, None, &bytes)
                .err()
                .unwrap_or_else(|| {
                    AppError::Upstream(format!("Cloudflare HTTP {status}; Ray {ray}"))
                });
            return Err(self.resource_error(az, path, error).await);
        }
        Ok((mime, bytes, entrypoint))
    }

    async fn send_request(
        &self,
        az: &Authz,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<&Value>,
        form: Option<reqwest::multipart::Form>,
        jurisdiction: Option<&crate::drive::Jurisdiction>,
    ) -> Result<Envelope, AppError> {
        debug_assert!(path.starts_with('/'));
        let started = Instant::now();
        let method_name = method.as_str().to_owned();
        let url = format!("{}{}", self.base, path);
        tracing::info!(
            provider = "cloudflare",
            method = %method_name,
            path,
            query_fields = query.len(),
            has_body = body.is_some() || form.is_some(),
            "outbound API request started"
        );
        let mut rb = self
            .http
            .request(method, &url)
            .bearer_auth(az.token.expose_secret());
        if let Some(jurisdiction) = jurisdiction {
            rb = rb.header("cf-r2-jurisdiction", jurisdiction.code());
        }
        if !query.is_empty() {
            rb = rb.query(query);
        }
        if let Some(b) = body {
            rb = rb.json(b);
        }
        if let Some(form) = form {
            rb = rb.multipart(form);
        }
        let resp = rb.send().await.map_err(|error| {
            tracing::error!(
                provider = "cloudflare",
                method = %method_name,
                path,
                latency_ms = started.elapsed().as_millis(),
                timeout = error.is_timeout(),
                "outbound API request transport failure"
            );
            if error.is_timeout() {
                AppError::Upstream("Cloudflare did not answer in time.".into())
            } else {
                AppError::Upstream("Could not reach Cloudflare.".into())
            }
        })?;
        let status = resp.status().as_u16();
        let request_id = resp
            .headers()
            .get("cf-ray")
            .or_else(|| resp.headers().get("x-request-id"))
            .and_then(|value| value.to_str().ok())
            .unwrap_or("unavailable")
            .to_owned();
        let retry_after = resp
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok());
        let mut resp = resp;
        let mut bounded = Vec::new();
        while let Some(chunk) = resp
            .chunk()
            .await
            .map_err(|_| AppError::Upstream("Cloudflare response interrupted.".into()))?
        {
            if bounded.len().saturating_add(chunk.len()) > 8 * 1024 * 1024 {
                return Err(AppError::Upstream(
                    "Cloudflare JSON response exceeds 8 MiB.".into(),
                ));
            }
            bounded.extend_from_slice(&chunk);
        }
        let bytes = bounded;
        let latency_ms = started.elapsed().as_millis();
        let result = match parse_envelope(status, retry_after, &bytes) {
            Err(error) => Err(self.resource_error(az, path, error).await),
            result => result,
        };
        if let Err(error) = &result {
            let cloudflare_error = if path.contains("/email/") || path.contains("/workers/") {
                "Provider request failed (body withheld)".to_owned()
            } else {
                envelope::error_summary(&bytes).unwrap_or_else(|| {
                    match error {
                        AppError::Unauthenticated => "Unauthenticated",
                        AppError::Forbidden(_) => "Forbidden",
                        AppError::NotFound(_) => "Not found",
                        AppError::Invalid(_) => "Invalid request",
                        AppError::Conflict(_) => "Conflict",
                        AppError::RateLimited(_) => "Rate limited",
                        AppError::Upstream(_) => "Upstream failure",
                        AppError::Internal(_) => "Internal failure",
                    }
                    .to_owned()
                })
            };
            tracing::error!(
                provider = "cloudflare",
                method = %method_name,
                path,
                status,
                request_id,
                latency_ms,
                response_bytes = bytes.len(),
                cloudflare_error,
                "outbound API request failed"
            );
        } else {
            tracing::info!(
                provider = "cloudflare",
                method = %method_name,
                path,
                status,
                request_id,
                latency_ms,
                response_bytes = bytes.len(),
                "outbound API request completed"
            );
        }
        result
    }

    async fn resource_error(&self, az: &Authz, path: &str, error: AppError) -> AppError {
        if error != AppError::Unauthenticated || path == "/accounts" {
            return error;
        }
        let verification = self
            .http
            .get(format!("{}/accounts", self.base))
            .query(&[("per_page", "1")])
            .bearer_auth(az.token.expose_secret())
            .timeout(Duration::from_secs(10))
            .send()
            .await;
        let Ok(mut response) = verification else {
            return AppError::Upstream(
                "Cloudflare rejected this operation and authorization could not be verified. Refresh before retrying; the operation was not replayed.".into(),
            );
        };
        let status = response.status().as_u16();
        tracing::info!(
            provider = "cloudflare",
            path,
            verification_status = status,
            "account authorization checked after resource rejection"
        );
        if status == 401 {
            return AppError::Unauthenticated;
        }
        let mut bytes = Vec::new();
        loop {
            match response.chunk().await {
                Ok(Some(chunk)) if bytes.len().saturating_add(chunk.len()) <= 64 * 1024 => {
                    bytes.extend_from_slice(&chunk);
                }
                Ok(None) => break,
                _ => {
                    return AppError::Upstream(
                        "Cloudflare authorization verification was interrupted. The operation was not replayed.".into(),
                    );
                }
            }
        }
        match parse_envelope(status, None, &bytes) {
            Ok(envelope) if envelope.result.is_array() => AppError::Forbidden(
                "Your Cloudflare session is still valid, but this resource rejected the operation. Check its OAuth permissions, account access and product setup, then grant permissions or reconnect if needed.".into(),
            ),
            Err(AppError::Unauthenticated) => AppError::Unauthenticated,
            _ => AppError::Upstream(
                "Cloudflare rejected this operation and authorization could not be confirmed. The operation was not replayed.".into(),
            ),
        }
    }

    pub async fn get<T: DeserializeOwned>(
        &self,
        az: &Authz,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<T, AppError> {
        self.send(az, Method::GET, path, query, None)
            .await?
            .result_as()
    }

    pub async fn get_value(
        &self,
        az: &Authz,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<Value, AppError> {
        Ok(self.send(az, Method::GET, path, query, None).await?.result)
    }

    pub async fn post(&self, az: &Authz, path: &str, body: &Value) -> Result<Value, AppError> {
        Ok(self
            .send(az, Method::POST, path, &[], Some(body))
            .await?
            .result)
    }

    pub async fn put(&self, az: &Authz, path: &str, body: &Value) -> Result<Value, AppError> {
        Ok(self
            .send(az, Method::PUT, path, &[], Some(body))
            .await?
            .result)
    }

    pub async fn patch(&self, az: &Authz, path: &str, body: &Value) -> Result<Value, AppError> {
        Ok(self
            .send(az, Method::PATCH, path, &[], Some(body))
            .await?
            .result)
    }

    pub async fn delete(&self, az: &Authz, path: &str) -> Result<Value, AppError> {
        Ok(self.send(az, Method::DELETE, path, &[], None).await?.result)
    }

    /// Walks `page`/`per_page` until `total_pages` is reached.
    pub async fn get_all(
        &self,
        az: &Authz,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<Vec<Value>, AppError> {
        let mut out = Vec::new();
        let mut page = 1u32;
        loop {
            let mut q: Vec<(&str, String)> = query.to_vec();
            q.retain(|(key, _)| *key != "page");
            q.push(("page", page.to_string()));
            if !q.iter().any(|(key, _)| *key == "per_page") {
                q.push(("per_page", PER_PAGE.to_string()));
            }
            let env = self.send(az, Method::GET, path, &q, None).await?;
            let total_pages = env.total_pages();
            match env.result {
                Value::Array(a) => {
                    let empty = a.is_empty();
                    out.extend(a);
                    if empty {
                        break;
                    }
                }
                Value::Null => break,
                other => {
                    out.push(other);
                    break;
                }
            }
            if page >= total_pages.unwrap_or(1) || page >= MAX_PAGES {
                break;
            }
            page += 1;
        }
        Ok(out)
    }
}
