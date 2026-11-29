//! Access policy selectors <-> Cloudflare JSON, and policy validation.

use super::validate;
use crate::model::{AccessPolicyInput, Selector};
use serde_json::{json, Value};

pub const DECISIONS: [&str; 4] = ["allow", "deny", "non_identity", "bypass"];

pub fn decision_label(d: &str) -> &'static str {
    match d {
        "allow" => "Allow",
        "deny" => "Block",
        "non_identity" => "Service Auth",
        "bypass" => "Bypass",
        _ => "Other",
    }
}

impl Selector {
    pub fn to_json(&self) -> Value {
        match self {
            Selector::Email(e) => json!({"email": {"email": e}}),
            Selector::EmailDomain(d) => json!({"email_domain": {"domain": d}}),
            Selector::Group(id) => json!({"group": {"id": id}}),
            Selector::ServiceToken(id) => json!({"service_token": {"token_id": id}}),
            Selector::AnyServiceToken => json!({"any_valid_service_token": {}}),
            Selector::Everyone => json!({"everyone": {}}),
            Selector::Ip(ip) => json!({"ip": {"ip": ip}}),
            Selector::Country(c) => json!({"geo": {"country_code": c}}),
            Selector::Raw(v) => v.clone(),
        }
    }

    pub fn from_json(v: &Value) -> Selector {
        let Some(obj) = v.as_object().filter(|o| o.len() == 1) else {
            return Selector::Raw(v.clone());
        };
        let (k, inner) = obj.iter().next().expect("len checked");
        let s = |key: &str| inner.get(key).and_then(Value::as_str).map(str::to_string);
        let parsed = match k.as_str() {
            "email" => s("email").map(Selector::Email),
            "email_domain" => s("domain").map(Selector::EmailDomain),
            "group" => s("id").map(Selector::Group),
            "service_token" => s("token_id").map(Selector::ServiceToken),
            "any_valid_service_token" => Some(Selector::AnyServiceToken),
            "everyone" => Some(Selector::Everyone),
            "ip" => s("ip").map(Selector::Ip),
            "geo" => s("country_code").map(Selector::Country),
            _ => None,
        };
        parsed.unwrap_or_else(|| Selector::Raw(v.clone()))
    }

    pub fn is_service_auth(&self) -> bool {
        matches!(self, Selector::ServiceToken(_) | Selector::AnyServiceToken)
    }
}

pub fn list_to_json(list: &[Selector]) -> Value {
    Value::Array(list.iter().map(Selector::to_json).collect())
}

pub fn list_from_json(v: Option<&Value>) -> Vec<Selector> {
    v.and_then(Value::as_array)
        .map(|a| a.iter().map(Selector::from_json).collect())
        .unwrap_or_default()
}

fn clean_selector(s: &Selector) -> Result<Selector, String> {
    Ok(match s {
        Selector::Email(e) => Selector::Email(validate::email(e)?),
        Selector::EmailDomain(d) => {
            let d = d.trim().trim_start_matches('@').to_ascii_lowercase();
            validate::hostname(&d, false)
                .map_err(|_| format!("\"{d}\" is not a valid email domain."))?;
            Selector::EmailDomain(d)
        }
        Selector::Group(id) => Selector::Group(validate::required("Group", id)?),
        Selector::ServiceToken(id) => {
            Selector::ServiceToken(validate::required("Service token", id)?)
        }
        Selector::Ip(ip) => Selector::Ip(validate::cidr(ip)?),
        Selector::Country(c) => {
            let c = c.trim().to_ascii_uppercase();
            if c.len() != 2 || !c.bytes().all(|b| b.is_ascii_alphabetic()) {
                return Err("Country must be a two-letter code such as VN.".into());
            }
            Selector::Country(c)
        }
        other => other.clone(),
    })
}

/// Validates and normalises a policy. Never invents an "everyone" rule.
pub fn validate_policy(mut p: AccessPolicyInput) -> Result<AccessPolicyInput, String> {
    p.name = validate::required("Policy name", &p.name)?;
    validate::max_len("Policy name", &p.name, 100)?;
    if !DECISIONS.contains(&p.decision.as_str()) {
        return Err("Choose Allow, Block, Bypass or Service Auth.".into());
    }
    let mut norm = |list: &Vec<Selector>| {
        list.iter()
            .map(clean_selector)
            .collect::<Result<Vec<_>, _>>()
    };
    p.include = norm(&p.include)?;
    p.exclude = norm(&p.exclude)?;
    p.require = norm(&p.require)?;
    if p.include.is_empty() {
        return Err("Add at least one Include rule. A policy without one matches nobody.".into());
    }
    match p.decision.as_str() {
        "non_identity" => {
            if !p.include.iter().all(Selector::is_service_auth) {
                return Err("Service Auth policies can only include service tokens.".into());
            }
        }
        _ => {
            if p.include
                .iter()
                .chain(&p.require)
                .any(|s| matches!(s, Selector::AnyServiceToken | Selector::ServiceToken(_)))
                && p.decision != "bypass"
                && p.decision != "deny"
            {
                return Err("Service tokens belong in a Service Auth policy.".into());
            }
        }
    }
    let opens_to_all = p.decision == "bypass"
        || (p.decision == "allow" && p.include.iter().any(|s| matches!(s, Selector::Everyone)));
    if opens_to_all && !p.confirm_open {
        return Err(
            "This policy lets people in without identity checks. Confirm that you want it.".into(),
        );
    }
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(decision: &str, include: Vec<Selector>) -> AccessPolicyInput {
        AccessPolicyInput {
            name: "Team".into(),
            decision: decision.into(),
            include,
            ..Default::default()
        }
    }

    #[test]
    fn json_roundtrip_and_unknown_preserved() {
        for s in [
            Selector::Email("a@b.co".into()),
            Selector::EmailDomain("b.co".into()),
            Selector::Group("g1".into()),
            Selector::ServiceToken("t1".into()),
            Selector::AnyServiceToken,
            Selector::Everyone,
            Selector::Ip("10.0.0.0/8".into()),
            Selector::Country("VN".into()),
        ] {
            assert_eq!(Selector::from_json(&s.to_json()), s);
        }
        let weird = json!({"okta": {"name": "eng", "identity_provider_id": "x"}});
        let s = Selector::from_json(&weird);
        assert_eq!(s, Selector::Raw(weird.clone()));
        assert_eq!(s.to_json(), weird);
    }

    #[test]
    fn allow_needs_an_include_rule() {
        assert!(validate_policy(input("allow", vec![])).is_err());
        assert!(validate_policy(input("allow", vec![Selector::Email("A@B.co".into())])).is_ok());
    }

    #[test]
    fn email_is_normalised() {
        let p = validate_policy(input(
            "allow",
            vec![Selector::Email(" Me@Example.com ".into())],
        ))
        .unwrap();
        assert_eq!(p.include, vec![Selector::Email("me@example.com".into())]);
        assert!(validate_policy(input("allow", vec![Selector::Email("nope".into())])).is_err());
    }

    #[test]
    fn everyone_and_bypass_need_confirmation() {
        assert!(validate_policy(input("allow", vec![Selector::Everyone])).is_err());
        assert!(validate_policy(input("bypass", vec![Selector::Email("a@b.co".into())])).is_err());
        let mut ok = input("allow", vec![Selector::Everyone]);
        ok.confirm_open = true;
        assert!(validate_policy(ok).is_ok());
    }

    #[test]
    fn service_auth_only_takes_tokens() {
        assert!(validate_policy(input("non_identity", vec![Selector::AnyServiceToken])).is_ok());
        assert!(validate_policy(input(
            "non_identity",
            vec![Selector::Email("a@b.co".into())]
        ))
        .is_err());
        assert!(validate_policy(input("allow", vec![Selector::AnyServiceToken])).is_err());
    }

    #[test]
    fn bad_decision_rejected() {
        assert!(validate_policy(input("maybe", vec![Selector::Email("a@b.co".into())])).is_err());
    }

    #[test]
    fn country_and_ip_checks() {
        assert!(validate_policy(input("deny", vec![Selector::Country("vnn".into())])).is_err());
        assert!(validate_policy(input("deny", vec![Selector::Ip("10.0.0.0/99".into())])).is_err());
    }
}
