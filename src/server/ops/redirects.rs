use super::{id_arg, s};
use crate::logic::{redirect as logic, validate};
use crate::model::*;
use crate::server::guard::Guard;
use serde_json::{json, Value};

pub const PHASE: &str = "http_request_dynamic_redirect";

fn root(zone: &str) -> String {
    format!("/zones/{zone}/rulesets")
}

#[derive(Debug, PartialEq)]
pub struct Normalized {
    pub description: String,
    pub expression: String,
    pub status: u16,
    pub value: Option<String>,
    pub target_expr: Option<String>,
    pub preserve_query: bool,
    pub enabled: bool,
}

pub fn normalize(input: RedirectInput) -> Result<Normalized, AppError> {
    match input {
        RedirectInput::Simple(f) => {
            let f = logic::validate_form(f).map_err(AppError::Invalid)?;
            let (value, target_expr) = logic::build_target(&f);
            if logic::has_loop(&f) {
                return Err(AppError::Invalid(
                    "The destination matches this same rule, which would create a redirect loop."
                        .into(),
                ));
            }
            Ok(Normalized {
                description: f.description.clone(),
                expression: logic::build_expression(&f),
                status: f.status_code,
                value,
                target_expr,
                preserve_query: f.preserve_query,
                enabled: f.enabled,
            })
        }
        RedirectInput::Advanced {
            description,
            expression,
            status_code,
            target_value,
            target_expression,
            preserve_query,
            enabled,
        } => {
            let expression =
                validate::required("Expression", &expression).map_err(AppError::Invalid)?;
            validate::max_len("Expression", &expression, 4096).map_err(AppError::Invalid)?;
            validate::max_len("Name", &description, 120).map_err(AppError::Invalid)?;
            if !logic::STATUS_CODES.contains(&status_code) {
                return Err(AppError::Invalid(
                    "Status must be 301, 302, 307 or 308.".into(),
                ));
            }
            let (value, target_expr) =
                match (
                    target_value.filter(|v| !v.trim().is_empty()),
                    target_expression.filter(|v| !v.trim().is_empty()),
                ) {
                    (Some(v), None) => (
                        Some(validate::http_url(&v).map_err(AppError::Invalid)?),
                        None,
                    ),
                    (None, Some(e)) => (None, Some(e.trim().to_string())),
                    _ => return Err(AppError::Invalid(
                        "Give either a static destination URL or a dynamic expression, not both."
                            .into(),
                    )),
                };
            Ok(Normalized {
                description: description.trim().to_string(),
                expression,
                status: status_code,
                value,
                target_expr,
                preserve_query,
                enabled,
            })
        }
    }
}

pub fn rule_body(n: &Normalized, existing: Option<&Value>) -> Value {
    let mut obj = existing
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    for ro in ["id", "version", "last_updated", "ref", "categories"] {
        obj.remove(ro);
    }
    let target = match (&n.value, &n.target_expr) {
        (Some(v), _) => json!({"value": v}),
        (None, Some(e)) => json!({"expression": e}),
        _ => json!({}),
    };
    obj.insert("action".into(), json!("redirect"));
    obj.insert("description".into(), json!(n.description));
    obj.insert("expression".into(), json!(n.expression));
    obj.insert("enabled".into(), json!(n.enabled));
    obj.insert("action_parameters".into(), json!({"from_value": {"status_code": n.status, "target_url": target, "preserve_query_string": n.preserve_query}}));
    Value::Object(obj)
}

pub fn rule_from(v: &Value) -> Option<RedirectRule> {
    if s(v, "action").as_deref() != Some("redirect") {
        return None;
    }
    let fv = v.pointer("/action_parameters/from_value");
    let status = fv
        .and_then(|f| f.get("status_code"))
        .and_then(Value::as_u64)
        .unwrap_or(0) as u16;
    let tv = fv
        .and_then(|f| f.pointer("/target_url/value"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let te = fv
        .and_then(|f| f.pointer("/target_url/expression"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let pq = fv
        .and_then(|f| f.get("preserve_query_string"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let expression = s(v, "expression").unwrap_or_default();
    let description = s(v, "description").unwrap_or_default();
    let enabled = v.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    let simple = logic::parse_simple(
        &expression,
        tv.as_deref(),
        te.as_deref(),
        status,
        pq,
        &description,
        enabled,
    );
    Some(RedirectRule {
        id: s(v, "id")?,
        description,
        expression,
        enabled,
        status_code: status,
        target_value: tv,
        target_expression: te,
        preserve_query: pq,
        simple,
    })
}

/// `(ruleset id, raw rules)`; both empty when the phase has no entrypoint yet.
async fn entrypoint(g: &Guard, zone: &str) -> Result<(Option<String>, Vec<Value>), AppError> {
    match g
        .app
        .cf
        .get_value(
            g.az(),
            &format!("{}/phases/{PHASE}/entrypoint", root(zone)),
            &[],
        )
        .await
    {
        Ok(v) => Ok((
            s(&v, "id"),
            v.get("rules")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default(),
        )),
        Err(AppError::NotFound(_)) => Ok((None, vec![])),
        Err(e) => Err(g.map(e)),
    }
}

pub async fn list(g: &Guard, zone_id: &str) -> Result<RedirectList, AppError> {
    let z = g.zone(zone_id).await?;
    let (id, rules) = entrypoint(g, &z.id).await?;
    Ok(RedirectList {
        ruleset_id: id,
        rules: rules.iter().filter_map(rule_from).collect(),
    })
}

pub async fn create(
    g: &Guard,
    zone_id: &str,
    input: RedirectInput,
) -> Result<RedirectList, AppError> {
    let z = g.zone(zone_id).await?;
    let n = normalize(input)?;
    let body = rule_body(&n, None);
    match entrypoint(g, &z.id).await? {
        (Some(rs), _) => {
            g.app
                .cf
                .post(g.az(), &format!("{}/{rs}/rules", root(&z.id)), &body)
                .await
                .map_err(|e| g.map(e))?;
        }
        (None, _) => {
            // No entrypoint ruleset yet: create it with this single rule.
            g.app
                .cf
                .put(
                    g.az(),
                    &format!("{}/phases/{PHASE}/entrypoint", root(&z.id)),
                    &json!({"rules": [body]}),
                )
                .await
                .map_err(|e| g.map(e))?;
        }
    }
    list(g, &z.id).await
}

async fn find(g: &Guard, zone: &str, rule_id: &str) -> Result<(String, Value), AppError> {
    let (rs, rules) = entrypoint(g, zone).await?;
    let rs =
        rs.ok_or_else(|| AppError::NotFound("No redirect rules exist for this zone.".into()))?;
    let raw = rules
        .into_iter()
        .find(|r| s(r, "id").as_deref() == Some(rule_id))
        .ok_or_else(|| AppError::NotFound("That rule no longer exists. Reload the list.".into()))?;
    Ok((rs, raw))
}

pub async fn update(
    g: &Guard,
    zone_id: &str,
    rule_id: &str,
    input: RedirectInput,
) -> Result<RedirectList, AppError> {
    let z = g.zone(zone_id).await?;
    let rid = id_arg("Rule", rule_id)?;
    let n = normalize(input)?;
    let (rs, raw) = find(g, &z.id, &rid).await?;
    g.app
        .cf
        .patch(
            g.az(),
            &format!("{}/{rs}/rules/{rid}", root(&z.id)),
            &rule_body(&n, Some(&raw)),
        )
        .await
        .map_err(|e| g.map(e))?;
    list(g, &z.id).await
}

pub async fn set_enabled(
    g: &Guard,
    zone_id: &str,
    rule_id: &str,
    enabled: bool,
) -> Result<RedirectList, AppError> {
    let z = g.zone(zone_id).await?;
    let rid = id_arg("Rule", rule_id)?;
    let (rs, mut raw) = find(g, &z.id, &rid).await?;
    if let Some(o) = raw.as_object_mut() {
        for ro in ["id", "version", "last_updated", "ref", "categories"] {
            o.remove(ro);
        }
        o.insert("enabled".into(), json!(enabled));
    }
    g.app
        .cf
        .patch(g.az(), &format!("{}/{rs}/rules/{rid}", root(&z.id)), &raw)
        .await
        .map_err(|e| g.map(e))?;
    list(g, &z.id).await
}

/// `to` is the new 1-based position.
pub async fn move_rule(
    g: &Guard,
    zone_id: &str,
    rule_id: &str,
    to: u32,
) -> Result<RedirectList, AppError> {
    let z = g.zone(zone_id).await?;
    let rid = id_arg("Rule", rule_id)?;
    let (rs, mut raw) = find(g, &z.id, &rid).await?;
    if let Some(o) = raw.as_object_mut() {
        for ro in ["id", "version", "last_updated", "ref", "categories"] {
            o.remove(ro);
        }
        o.insert("position".into(), json!({"index": to.max(1)}));
    }
    g.app
        .cf
        .patch(g.az(), &format!("{}/{rs}/rules/{rid}", root(&z.id)), &raw)
        .await
        .map_err(|e| g.map(e))?;
    list(g, &z.id).await
}

pub async fn delete(g: &Guard, zone_id: &str, rule_id: &str) -> Result<RedirectList, AppError> {
    let z = g.zone(zone_id).await?;
    let rid = id_arg("Rule", rule_id)?;
    let (rs, _) = find(g, &z.id, &rid).await?;
    g.app
        .cf
        .delete(g.az(), &format!("{}/{rs}/rules/{rid}", root(&z.id)))
        .await
        .map_err(|e| g.map(e))?;
    list(g, &z.id).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form() -> RedirectForm {
        RedirectForm {
            description: "Old".into(),
            host: "old.example.com".into(),
            path: String::new(),
            path_match: PathMatch::Any,
            target_url: "https://new.example.com".into(),
            preserve_path: false,
            preserve_query: true,
            status_code: 301,
            enabled: true,
        }
    }

    #[test]
    fn simple_form_builds_a_redirect_rule() {
        let n = normalize(RedirectInput::Simple(form())).unwrap();
        let b = rule_body(&n, None);
        assert_eq!(b["action"], "redirect");
        assert_eq!(b["expression"], "(http.host eq \"old.example.com\")");
        assert_eq!(b["action_parameters"]["from_value"]["status_code"], 301);
        assert_eq!(
            b["action_parameters"]["from_value"]["target_url"]["value"],
            "https://new.example.com"
        );
        assert_eq!(
            b["action_parameters"]["from_value"]["preserve_query_string"],
            true
        );
    }

    #[test]
    fn dynamic_target_uses_expression() {
        let mut f = form();
        f.preserve_path = true;
        let b = rule_body(&normalize(RedirectInput::Simple(f)).unwrap(), None);
        assert!(b["action_parameters"]["from_value"]["target_url"]
            .get("value")
            .is_none());
        assert_eq!(
            b["action_parameters"]["from_value"]["target_url"]["expression"],
            "concat(\"https://new.example.com\", http.request.uri.path)"
        );
    }

    #[test]
    fn looping_rule_is_refused() {
        let mut f = form();
        f.target_url = "https://old.example.com/x".into();
        assert!(
            matches!(normalize(RedirectInput::Simple(f)), Err(AppError::Invalid(m)) if m.contains("loop"))
        );
    }

    #[test]
    fn advanced_requires_exactly_one_target() {
        let base = |v: Option<&str>, e: Option<&str>| RedirectInput::Advanced {
            description: "x".into(),
            expression: "(true)".into(),
            status_code: 302,
            target_value: v.map(Into::into),
            target_expression: e.map(Into::into),
            preserve_query: false,
            enabled: true,
        };
        assert!(normalize(base(Some("https://a.com"), None)).is_ok());
        assert!(normalize(base(
            None,
            Some("concat(\"https://a.com\", http.request.uri.path)")
        ))
        .is_ok());
        assert!(normalize(base(Some("https://a.com"), Some("x"))).is_err());
        assert!(normalize(base(None, None)).is_err());
        assert!(normalize(base(Some("ftp://a.com"), None)).is_err());
    }

    #[test]
    fn update_keeps_unknown_rule_fields() {
        let raw = json!({"id": "r", "version": "3", "last_updated": "t", "ref": "x", "logging": {"enabled": true}, "action": "redirect"});
        let b = rule_body(
            &normalize(RedirectInput::Simple(form())).unwrap(),
            Some(&raw),
        );
        assert_eq!(b["logging"]["enabled"], true);
        assert!(b.get("id").is_none() && b.get("version").is_none() && b.get("ref").is_none());
    }

    #[test]
    fn rules_read_back_into_the_form() {
        let n = normalize(RedirectInput::Simple(form())).unwrap();
        let mut raw = rule_body(&n, None);
        raw["id"] = json!("r1");
        let r = rule_from(&raw).unwrap();
        assert_eq!(r.simple.as_ref().unwrap().host, "old.example.com");
        assert_eq!(r.status_code, 301);
        let foreign = json!({"id": "r2", "action": "redirect", "expression": "(ip.src.country eq \"VN\")", "action_parameters": {"from_value": {"status_code": 302, "target_url": {"value": "https://x.com"}}}});
        assert!(rule_from(&foreign).unwrap().simple.is_none());
        assert!(rule_from(&json!({"id": "r3", "action": "block"})).is_none());
    }
}
