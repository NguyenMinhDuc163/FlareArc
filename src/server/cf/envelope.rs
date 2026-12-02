//! Cloudflare response envelope and error classification.

use crate::model::AppError;
use serde::de::DeserializeOwned;
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct Envelope {
    pub result: Value,
    pub result_info: Option<Value>,
}

impl Envelope {
    pub fn result_as<T: DeserializeOwned>(self) -> Result<T, AppError> {
        serde_json::from_value(self.result).map_err(|e| {
            AppError::Upstream(format!("Unexpected response shape from Cloudflare: {e}"))
        })
    }

    pub fn total_pages(&self) -> Option<u32> {
        let i = self.result_info.as_ref()?;
        if let Some(t) = i.get("total_pages").and_then(Value::as_u64) {
            return Some(t as u32);
        }
        let total = i.get("total_count").and_then(Value::as_u64)?;
        let per = i
            .get("per_page")
            .and_then(Value::as_u64)
            .filter(|p| *p > 0)?;
        Some(total.div_ceil(per) as u32)
    }

    pub fn total_count(&self) -> Option<u32> {
        self.result_info
            .as_ref()?
            .get("total_count")
            .and_then(Value::as_u64)
            .map(|n| n as u32)
    }
}

fn messages(v: &Value) -> Vec<String> {
    v.get("errors")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|e| {
                    let m = e.get("message").and_then(Value::as_str)?;
                    Some(match e.get("code").and_then(Value::as_i64) {
                        Some(c) => format!("{m} (code {c})"),
                        None => m.to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn has_error_code(value: &Value, code: i64) -> bool {
    value
        .get("errors")
        .and_then(Value::as_array)
        .is_some_and(|errors| {
            errors
                .iter()
                .any(|error| error.get("code").and_then(Value::as_i64) == Some(code))
        })
}

pub fn error_summary(body: &[u8]) -> Option<String> {
    serde_json::from_slice::<Value>(body)
        .ok()
        .map(|value| messages(&value))
        .filter(|values| !values.is_empty())
        .map(|values| values.join("; "))
}

/// Turns an HTTP status and body into an envelope or a classified error.
/// Never includes the request, headers or any token in the error text.
pub fn parse_envelope(
    status: u16,
    retry_after: Option<u64>,
    body: &[u8],
) -> Result<Envelope, AppError> {
    let parsed: Option<Value> = serde_json::from_slice(body).ok();
    let msg = error_summary(body);
    let code = |wanted| {
        parsed
            .as_ref()
            .is_some_and(|value| has_error_code(value, wanted))
    };
    if code(10105) {
        return Err(AppError::Forbidden(
            "This account is not entitled to use Email Sending. Review the Email Service plan in Cloudflare. (code 10105)".into(),
        ));
    }
    if code(10203) {
        return Err(AppError::Forbidden(
            "Email Sending is disabled for this account or zone. (code 10203)".into(),
        ));
    }
    if code(10204) {
        return Err(AppError::Conflict(
            "The exact sender domain is not configured for Email Sending. (code 10204)".into(),
        ));
    }
    if code(10205) {
        return Err(AppError::Conflict(
            "Cloudflare rejected a suppressed recipient or sender. Review Suppressions; do not remove an entry without recipient consent. (code 10205)".into(),
        ));
    }
    if code(10206) {
        return Err(AppError::Conflict(
            "Email Sending setup is not ready. Cloudflare confirms no email was sent; wait for DNS and retry manually. (code 10206)".into(),
        ));
    }
    if code(10207) {
        return Err(AppError::Forbidden(
            "Cloudflare has paused Email Sending for this account. (code 10207)".into(),
        ));
    }
    if code(10208) {
        return Err(AppError::Forbidden(
            "This plan can send only to verified destination addresses. Verify the recipient or review the plan. (code 10208)".into(),
        ));
    }
    match status {
        401 if parsed
            .as_ref()
            .is_some_and(|value| has_error_code(value, 10103)) =>
        {
            return Err(AppError::Forbidden(
                "Cloudflare requires an Email Sending API token for this endpoint. Connect an application with an Email Sending token instead. (code 10103)".into(),
            ))
        }
        401 if parsed
            .as_ref()
            .is_some_and(|value| has_error_code(value, 8_000_011)) =>
        {
            return Err(AppError::Upstream(msg.unwrap_or_else(|| {
                "Cloudflare Pages reported a Git installation failure.".into()
            })))
        }
        401 => return Err(AppError::Unauthenticated),
        403 => {
            return Err(AppError::Forbidden(msg.unwrap_or_else(|| {
                "Your authorization does not include this permission. Reconnect to grant it.".into()
            })))
        }
        404 => {
            return Err(AppError::NotFound(
                msg.unwrap_or_else(|| "Resource not found.".into()),
            ))
        }
        409 => {
            return Err(AppError::Conflict(msg.unwrap_or_else(|| {
                "Conflicts with existing configuration.".into()
            })))
        }
        429 => return Err(AppError::RateLimited(retry_after.unwrap_or(30))),
        s if s >= 500 => {
            return Err(AppError::Upstream(
                msg.unwrap_or_else(|| format!("Cloudflare returned HTTP {s}.")),
            ))
        }
        _ => {}
    }
    let Some(v) = parsed else {
        return Err(AppError::Upstream(format!(
            "Cloudflare returned an unreadable response (HTTP {status})."
        )));
    };
    let success = v.get("success").and_then(Value::as_bool).unwrap_or(false);
    if !success || !(200..300).contains(&status) {
        let text =
            msg.unwrap_or_else(|| format!("Cloudflare rejected the request (HTTP {status})."));
        return Err(if (400..500).contains(&status) {
            AppError::Invalid(text)
        } else {
            AppError::Upstream(text)
        });
    }
    Ok(Envelope {
        result: v.get("result").cloned().unwrap_or(Value::Null),
        result_info: v.get("result_info").cloned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(body: &str) -> Result<Envelope, AppError> {
        parse_envelope(200, None, body.as_bytes())
    }

    #[test]
    fn success_with_result() {
        let e = ok(r#"{"success":true,"errors":[],"messages":[],"result":{"id":"1"}}"#).unwrap();
        assert_eq!(e.result["id"], "1");
    }

    #[test]
    fn null_result_is_allowed() {
        assert_eq!(
            ok(r#"{"success":true,"errors":[],"result":null}"#)
                .unwrap()
                .result,
            Value::Null
        );
        assert_eq!(ok(r#"{"success":true}"#).unwrap().result, Value::Null);
    }

    #[test]
    fn success_false_with_200_is_an_error() {
        let err = ok(
            r#"{"success":false,"errors":[{"code":1003,"message":"Invalid or missing zone id."}],"result":null}"#,
        );
        assert!(
            matches!(err, Err(AppError::Upstream(m)) if m.contains("1003") && m.contains("Invalid or missing zone id."))
        );
    }

    #[test]
    fn http_statuses_are_classified() {
        let body =
            br#"{"success":false,"errors":[{"code":10000,"message":"Authentication error"}]}"#;
        assert_eq!(
            parse_envelope(401, None, body).unwrap_err(),
            AppError::Unauthenticated
        );
        assert!(
            matches!(parse_envelope(403, None, body), Err(AppError::Forbidden(m)) if m.contains("Authentication error"))
        );
        assert!(matches!(
            parse_envelope(404, None, b"{}"),
            Err(AppError::NotFound(_))
        ));
        assert!(matches!(
            parse_envelope(409, None, b"{}"),
            Err(AppError::Conflict(_))
        ));
        assert_eq!(
            parse_envelope(429, Some(12), b"{}").unwrap_err(),
            AppError::RateLimited(12)
        );
        assert_eq!(
            parse_envelope(429, None, b"").unwrap_err(),
            AppError::RateLimited(30)
        );
        assert!(matches!(
            parse_envelope(502, None, b"<html>bad gateway</html>"),
            Err(AppError::Upstream(_))
        ));
        assert!(matches!(
            parse_envelope(400, None, body),
            Err(AppError::Invalid(_))
        ));
    }

    #[test]
    fn garbage_body_does_not_leak() {
        let err = parse_envelope(200, None, b"<html>secret-ish</html>").unwrap_err();
        assert!(matches!(&err, AppError::Upstream(m) if !m.contains("secret-ish")));
    }

    #[test]
    fn pagination_info() {
        let e = ok(r#"{"success":true,"result":[],"result_info":{"page":1,"per_page":50,"total_pages":3,"total_count":120}}"#).unwrap();
        assert_eq!(e.total_pages(), Some(3));
        assert_eq!(e.total_count(), Some(120));
        let e = ok(r#"{"success":true,"result":[],"result_info":{"page":1,"per_page":50,"total_count":101}}"#).unwrap();
        assert_eq!(e.total_pages(), Some(3));
        assert_eq!(
            ok(r#"{"success":true,"result":[]}"#).unwrap().total_pages(),
            None
        );
    }

    #[test]
    fn typed_result_errors_are_readable() {
        let e = ok(r#"{"success":true,"result":"text"}"#).unwrap();
        assert!(e.result_as::<Vec<String>>().is_err());
    }
}
