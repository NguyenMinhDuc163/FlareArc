use super::{id_arg, s};
use crate::logic::{selectors, validate};
use crate::model::*;
use crate::server::guard::Guard;
use serde_json::{json, Value};

fn base(g: &Guard) -> String {
    format!("/accounts/{}/access", g.account)
}

pub const EDITABLE_TYPES: [&str; 3] = ["self_hosted", "ssh", "vnc"];

fn destinations(v: &Value) -> Vec<String> {
    let mut out: Vec<String> = v
        .get("destinations")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter(|d| {
                    d.get("type")
                        .and_then(Value::as_str)
                        .is_none_or(|t| t == "public")
                })
                .filter_map(|d| s(d, "uri"))
                .collect()
        })
        .unwrap_or_default();
    if out.is_empty() {
        if let Some(d) = s(v, "domain") {
            out.push(d);
        }
    }
    out
}

fn policy_ref(v: &Value) -> Option<PolicyRef> {
    Some(PolicyRef {
        id: s(v, "id")?,
        name: s(v, "name").unwrap_or_default(),
        decision: s(v, "decision").unwrap_or_default(),
        precedence: v.get("precedence").and_then(Value::as_i64),
        reusable: v.get("reusable").and_then(Value::as_bool).unwrap_or(false),
    })
}

pub fn app_from(v: &Value) -> Option<AccessApp> {
    let t = s(v, "type").unwrap_or_else(|| "self_hosted".into());
    Some(AccessApp {
        id: s(v, "id")?,
        name: s(v, "name").unwrap_or_default(),
        domain: s(v, "domain"),
        destinations: destinations(v),
        session_duration: s(v, "session_duration"),
        allowed_idps: v
            .get("allowed_idps")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default(),
        app_launcher_visible: v.get("app_launcher_visible").and_then(Value::as_bool),
        auto_redirect_to_identity: v.get("auto_redirect_to_identity").and_then(Value::as_bool),
        policies: v
            .get("policies")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(policy_ref).collect())
            .unwrap_or_default(),
        supported: EDITABLE_TYPES.contains(&t.as_str()),
        app_type: t,
    })
}

pub fn policy_from(v: &Value) -> Option<AccessPolicy> {
    Some(AccessPolicy {
        id: s(v, "id")?,
        name: s(v, "name").unwrap_or_default(),
        decision: s(v, "decision").unwrap_or_default(),
        include: selectors::list_from_json(v.get("include")),
        exclude: selectors::list_from_json(v.get("exclude")),
        require: selectors::list_from_json(v.get("require")),
        reusable: v.get("reusable").and_then(Value::as_bool).unwrap_or(true),
        app_count: None,
    })
}

pub async fn lookups(g: &Guard) -> Result<AccessLookups, AppError> {
    let b = base(g);
    let named = |rows: Vec<Value>, name_key: &str| -> Vec<NamedId> {
        rows.iter()
            .filter_map(|r| {
                Some(NamedId {
                    id: s(r, "id")?,
                    name: s(r, name_key).unwrap_or_default(),
                })
            })
            .collect()
    };
    let (p_idp, p_grp, p_tok, p_pol) = (
        format!("{b}/identity_providers"),
        format!("{b}/groups"),
        format!("{b}/service_tokens"),
        format!("{b}/policies"),
    );
    let (idps, groups, tokens, pols) = tokio::join!(
        g.app.cf.get_all(g.az(), &p_idp, &[]),
        g.app.cf.get_all(g.az(), &p_grp, &[]),
        g.app.cf.get_all(g.az(), &p_tok, &[]),
        g.app.cf.get_all(g.az(), &p_pol, &[])
    );
    // Missing optional scopes should not hide the lists that did load.
    let unauth = [&idps, &groups, &tokens, &pols]
        .iter()
        .any(|r| matches!(r, Err(AppError::Unauthenticated)));
    if unauth {
        return Err(g.map(AppError::Unauthenticated));
    }
    Ok(AccessLookups {
        idps: named(idps.unwrap_or_default(), "name"),
        groups: named(groups.unwrap_or_default(), "name"),
        service_tokens: named(tokens.unwrap_or_default(), "name"),
        policies: named(pols.unwrap_or_default(), "name"),
    })
}

pub async fn list_apps(g: &Guard) -> Result<Vec<AccessApp>, AppError> {
    let rows = g
        .app
        .cf
        .get_all(g.az(), &format!("{}/apps", base(g)), &[])
        .await
        .map_err(|e| g.map(e))?;
    let mut v: Vec<AccessApp> = rows.iter().filter_map(app_from).collect();
    v.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(v)
}

fn clean_destination(d: &str) -> Result<String, AppError> {
    let d = d
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    let (host, path) = d.split_once('/').map_or((d, ""), |(h, p)| (h, p));
    let host = validate::hostname(host, true).map_err(AppError::Invalid)?;
    if path.contains(char::is_whitespace) {
        return Err(AppError::Invalid("Path must not contain spaces.".into()));
    }
    Ok(if path.is_empty() {
        host
    } else {
        format!("{host}/{path}")
    })
}

fn validate_app(mut i: AccessAppInput) -> Result<AccessAppInput, AppError> {
    let inv = AppError::Invalid;
    i.name = validate::required("Application name", &i.name).map_err(inv)?;
    validate::max_len("Application name", &i.name, 100).map_err(AppError::Invalid)?;
    if !EDITABLE_TYPES.contains(&i.app_type.as_str()) {
        return Err(AppError::Invalid("Choose Self-hosted, SSH or VNC.".into()));
    }
    i.destinations = i
        .destinations
        .iter()
        .filter(|d| !d.trim().is_empty())
        .map(|d| clean_destination(d))
        .collect::<Result<_, _>>()?;
    if i.destinations.is_empty() {
        return Err(AppError::Invalid("Add at least one hostname.".into()));
    }
    i.session_duration = validate::session_duration(if i.session_duration.is_empty() {
        "24h"
    } else {
        &i.session_duration
    })
    .map_err(AppError::Invalid)?;
    i.policy_ids = i
        .policy_ids
        .iter()
        .map(|p| id_arg("Policy", p))
        .collect::<Result<_, _>>()?;
    Ok(i)
}

fn policy_list(ids: &[String], keep: &[Value]) -> Value {
    let mut out: Vec<Value> = Vec::new();
    for (n, id) in ids.iter().enumerate() {
        out.push(json!({"id": id, "precedence": n + 1}));
    }
    for (n, k) in keep.iter().enumerate() {
        out.push(json!({"id": k, "precedence": ids.len() + n + 1}));
    }
    Value::Array(out)
}

pub fn build_app_body(
    i: &AccessAppInput,
    existing: Option<&Value>,
    keep_specific: &[Value],
) -> Value {
    let mut obj = existing
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    for ro in [
        "id",
        "uid",
        "aud",
        "created_at",
        "updated_at",
        "policies",
        "self_hosted_domains",
    ] {
        obj.remove(ro);
    }
    obj.insert("type".into(), json!(i.app_type));
    obj.insert("name".into(), json!(i.name));
    obj.insert("domain".into(), json!(i.destinations[0]));
    obj.insert(
        "destinations".into(),
        Value::Array(
            i.destinations
                .iter()
                .map(|d| json!({"type": "public", "uri": d}))
                .collect(),
        ),
    );
    obj.insert("session_duration".into(), json!(i.session_duration));
    obj.insert("allowed_idps".into(), json!(i.allowed_idps));
    obj.insert("app_launcher_visible".into(), json!(i.app_launcher_visible));
    obj.insert(
        "auto_redirect_to_identity".into(),
        json!(i.auto_redirect_to_identity && i.allowed_idps.len() == 1),
    );
    obj.insert("policies".into(), policy_list(&i.policy_ids, keep_specific));
    Value::Object(obj)
}

pub async fn create_app(g: &Guard, i: AccessAppInput) -> Result<AccessApp, AppError> {
    let i = validate_app(i)?;
    let v = g
        .app
        .cf
        .post(
            g.az(),
            &format!("{}/apps", base(g)),
            &build_app_body(&i, None, &[]),
        )
        .await
        .map_err(|e| g.map(e))?;
    app_from(&v).ok_or_else(|| {
        AppError::Upstream(
            "Application created, but the response was unexpected. Reload the list.".into(),
        )
    })
}

pub async fn update_app(g: &Guard, app_id: &str, i: AccessAppInput) -> Result<AccessApp, AppError> {
    let id = id_arg("Application", app_id)?;
    let i = validate_app(i)?;
    let path = format!("{}/apps/{id}", base(g));
    let cur = g
        .app
        .cf
        .get_value(g.az(), &path, &[])
        .await
        .map_err(|e| g.map(e))?;
    let t = s(&cur, "type").unwrap_or_default();
    if !EDITABLE_TYPES.contains(&t.as_str()) {
        return Err(AppError::Invalid(format!("Applications of type \"{t}\" are read-only here. Edit them in the Cloudflare dashboard.")));
    }
    // Policies that belong only to this app are kept; reusable ones follow the form.
    let keep: Vec<Value> = cur
        .get("policies")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter(|p| p.get("reusable").and_then(Value::as_bool) != Some(true))
                .filter_map(|p| p.get("id").cloned())
                .collect()
        })
        .unwrap_or_default();
    let v = g
        .app
        .cf
        .put(g.az(), &path, &build_app_body(&i, Some(&cur), &keep))
        .await
        .map_err(|e| g.map(e))?;
    app_from(&v).ok_or_else(|| {
        AppError::Upstream(
            "Application saved, but the response was unexpected. Reload the list.".into(),
        )
    })
}

pub async fn delete_app(g: &Guard, app_id: &str) -> Result<(), AppError> {
    let id = id_arg("Application", app_id)?;
    g.app
        .cf
        .delete(g.az(), &format!("{}/apps/{id}", base(g)))
        .await
        .map_err(|e| g.map(e))?;
    Ok(())
}

// ---------------------------------------------------------------- policies

fn policy_body(p: &AccessPolicyInput, existing: Option<&Value>) -> Value {
    let mut obj = existing
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    for ro in [
        "id",
        "uid",
        "created_at",
        "updated_at",
        "reusable",
        "app_count",
        "version",
    ] {
        obj.remove(ro);
    }
    obj.insert("name".into(), json!(p.name));
    obj.insert("decision".into(), json!(p.decision));
    obj.insert("include".into(), selectors::list_to_json(&p.include));
    obj.insert("exclude".into(), selectors::list_to_json(&p.exclude));
    obj.insert("require".into(), selectors::list_to_json(&p.require));
    Value::Object(obj)
}

pub async fn list_policies(g: &Guard) -> Result<Vec<AccessPolicy>, AppError> {
    let (p_pol, p_app) = (format!("{}/policies", base(g)), format!("{}/apps", base(g)));
    let (pols, apps) = tokio::join!(
        g.app.cf.get_all(g.az(), &p_pol, &[]),
        g.app.cf.get_all(g.az(), &p_app, &[])
    );
    let pols = pols.map_err(|e| g.map(e))?;
    let apps = apps.unwrap_or_default();
    let mut out: Vec<AccessPolicy> = pols.iter().filter_map(policy_from).collect();
    for p in &mut out {
        p.reusable = true;
        let n = apps
            .iter()
            .filter(|a| {
                a.get("policies")
                    .and_then(Value::as_array)
                    .is_some_and(|ps| {
                        ps.iter()
                            .any(|x| s(x, "id").as_deref() == Some(p.id.as_str()))
                    })
            })
            .count();
        p.app_count = Some(n);
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(out)
}

pub async fn apps_using_policy(g: &Guard, policy_id: &str) -> Result<Vec<String>, AppError> {
    let pid = id_arg("Policy", policy_id)?;
    let apps = list_apps(g).await?;
    Ok(apps
        .into_iter()
        .filter(|a| a.policies.iter().any(|p| p.id == pid))
        .map(|a| a.name)
        .collect())
}

pub async fn create_policy(g: &Guard, p: AccessPolicyInput) -> Result<AccessPolicy, AppError> {
    let p = selectors::validate_policy(p).map_err(AppError::Invalid)?;
    let v = g
        .app
        .cf
        .post(
            g.az(),
            &format!("{}/policies", base(g)),
            &policy_body(&p, None),
        )
        .await
        .map_err(|e| g.map(e))?;
    policy_from(&v).ok_or_else(|| {
        AppError::Upstream("Policy created, but the response was unexpected.".into())
    })
}

pub async fn update_policy(
    g: &Guard,
    policy_id: &str,
    p: AccessPolicyInput,
) -> Result<AccessPolicy, AppError> {
    let id = id_arg("Policy", policy_id)?;
    let p = selectors::validate_policy(p).map_err(AppError::Invalid)?;
    let path = format!("{}/policies/{id}", base(g));
    let cur = g
        .app
        .cf
        .get_value(g.az(), &path, &[])
        .await
        .map_err(|e| g.map(e))?;
    let v = g
        .app
        .cf
        .put(g.az(), &path, &policy_body(&p, Some(&cur)))
        .await
        .map_err(|e| g.map(e))?;
    policy_from(&v)
        .ok_or_else(|| AppError::Upstream("Policy saved, but the response was unexpected.".into()))
}

pub async fn delete_policy(g: &Guard, policy_id: &str) -> Result<(), AppError> {
    let id = id_arg("Policy", policy_id)?;
    let users = apps_using_policy(g, &id).await.unwrap_or_default();
    if !users.is_empty() {
        return Err(AppError::Conflict(format!(
            "This policy is used by {}. Detach it first.",
            users.join(", ")
        )));
    }
    g.app
        .cf
        .delete(g.az(), &format!("{}/policies/{id}", base(g)))
        .await
        .map_err(|e| g.map(e))?;
    Ok(())
}

// ------------------------------------------------- app-specific policies

pub async fn app_policies(g: &Guard, app_id: &str) -> Result<Vec<AccessPolicy>, AppError> {
    let id = id_arg("Application", app_id)?;
    let rows = g
        .app
        .cf
        .get_all(g.az(), &format!("{}/apps/{id}/policies", base(g)), &[])
        .await
        .map_err(|e| g.map(e))?;
    Ok(rows.iter().filter_map(policy_from).collect())
}

pub async fn save_app_policy(
    g: &Guard,
    app_id: &str,
    policy_id: Option<&str>,
    p: AccessPolicyInput,
) -> Result<AccessPolicy, AppError> {
    let app = id_arg("Application", app_id)?;
    let p = selectors::validate_policy(p).map_err(AppError::Invalid)?;
    let root = format!("{}/apps/{app}/policies", base(g));
    let v = match policy_id {
        None => g.app.cf.post(g.az(), &root, &policy_body(&p, None)).await,
        Some(pid) => {
            let pid = id_arg("Policy", pid)?;
            let path = format!("{root}/{pid}");
            let cur = g
                .app
                .cf
                .get_value(g.az(), &path, &[])
                .await
                .map_err(|e| g.map(e))?;
            g.app
                .cf
                .put(g.az(), &path, &policy_body(&p, Some(&cur)))
                .await
        }
    }
    .map_err(|e| g.map(e))?;
    policy_from(&v)
        .ok_or_else(|| AppError::Upstream("Policy saved, but the response was unexpected.".into()))
}

pub async fn delete_app_policy(g: &Guard, app_id: &str, policy_id: &str) -> Result<(), AppError> {
    let app = id_arg("Application", app_id)?;
    let pid = id_arg("Policy", policy_id)?;
    g.app
        .cf
        .delete(g.az(), &format!("{}/apps/{app}/policies/{pid}", base(g)))
        .await
        .map_err(|e| g.map(e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> AccessAppInput {
        AccessAppInput {
            name: "Grafana".into(),
            app_type: "self_hosted".into(),
            destinations: vec!["https://Grafana.Example.com/admin".into()],
            session_duration: "24h".into(),
            allowed_idps: vec![],
            app_launcher_visible: true,
            auto_redirect_to_identity: false,
            policy_ids: vec!["a".repeat(32)],
        }
    }

    #[test]
    fn app_input_is_normalised() {
        let v = validate_app(input()).unwrap();
        assert_eq!(
            v.destinations,
            vec!["grafana.example.com/admin".to_string()]
        );
        let mut bad = input();
        bad.destinations = vec![];
        assert!(validate_app(bad).is_err());
        let mut bad = input();
        bad.app_type = "saas".into();
        assert!(validate_app(bad).is_err());
        let mut bad = input();
        bad.policy_ids = vec!["nope".into()];
        assert!(validate_app(bad).is_err());
    }

    #[test]
    fn body_has_no_default_allow_policy_and_orders_policies() {
        let mut i = input();
        i.policy_ids = vec![];
        let b = build_app_body(&validate_app(i).unwrap(), None, &[]);
        assert_eq!(b["policies"], json!([]));
        let mut i = input();
        i.policy_ids = vec!["a".repeat(32), "b".repeat(32)];
        let i = validate_app(i).unwrap();
        let b = build_app_body(&i, None, &[json!("c".repeat(32))]);
        assert_eq!(b["policies"][1]["precedence"], json!(2));
        assert_eq!(b["policies"][2]["id"], json!("c".repeat(32)));
        assert_eq!(
            b["destinations"][0],
            json!({"type": "public", "uri": "grafana.example.com/admin"})
        );
        assert_eq!(b["domain"], json!("grafana.example.com/admin"));
    }

    #[test]
    fn update_keeps_unknown_fields_and_drops_read_only() {
        let cur = json!({"id": "x", "aud": "tag", "created_at": "t", "type": "self_hosted", "cors_headers": {"allow_all_origins": true}, "custom_deny_message": "no", "policies": [{"id": "p"}]});
        let b = build_app_body(&validate_app(input()).unwrap(), Some(&cur), &[]);
        assert_eq!(b["cors_headers"]["allow_all_origins"], json!(true));
        assert_eq!(b["custom_deny_message"], json!("no"));
        assert!(b.get("aud").is_none() && b.get("id").is_none() && b.get("created_at").is_none());
    }

    #[test]
    fn auto_redirect_requires_exactly_one_idp() {
        let mut i = validate_app(input()).unwrap();
        i.auto_redirect_to_identity = true;
        assert_eq!(
            build_app_body(&i, None, &[])["auto_redirect_to_identity"],
            json!(false)
        );
        i.allowed_idps = vec!["idp".into()];
        assert_eq!(
            build_app_body(&i, None, &[])["auto_redirect_to_identity"],
            json!(true)
        );
    }

    #[test]
    fn app_parsing_marks_unsupported_types() {
        let a = app_from(&json!({"id": "1", "name": "n", "type": "saas"})).unwrap();
        assert!(!a.supported);
        let a = app_from(&json!({"id": "1", "name": "n", "type": "ssh", "domain": "ssh.example.com", "policies": [{"id": "p", "name": "Team", "decision": "allow", "precedence": 1, "reusable": true}]})).unwrap();
        assert!(a.supported);
        assert_eq!(a.destinations, vec!["ssh.example.com".to_string()]);
        assert_eq!(a.policies[0].name, "Team");
    }

    #[test]
    fn policy_body_preserves_unknown_policy_fields() {
        let cur = json!({"id": "p", "reusable": true, "app_count": 2, "approval_required": true, "session_duration": "1h", "name": "old"});
        let p = AccessPolicyInput {
            name: "New".into(),
            decision: "allow".into(),
            include: vec![Selector::Email("a@b.co".into())],
            ..Default::default()
        };
        let b = policy_body(&p, Some(&cur));
        assert_eq!(b["approval_required"], json!(true));
        assert_eq!(b["session_duration"], json!("1h"));
        assert_eq!(b["name"], json!("New"));
        assert!(
            b.get("id").is_none() && b.get("reusable").is_none() && b.get("app_count").is_none()
        );
        assert_eq!(b["include"], json!([{"email": {"email": "a@b.co"}}]));
    }
}
