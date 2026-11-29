//! DNS record validation, payloads and tunnel CNAME planning.

use super::{ingress::cname_target, validate};
use crate::model::{DnsInput, DnsRecord};
use serde_json::{json, Map, Value};

pub const TYPES: [&str; 8] = ["A", "AAAA", "CNAME", "TXT", "MX", "SRV", "CAA", "NS"];

pub fn can_proxy(rtype: &str) -> bool {
    matches!(rtype, "A" | "AAAA" | "CNAME")
}

/// Expands `@` and relative names to the full name and checks it belongs to the zone.
pub fn full_name(name: &str, zone: &str) -> Result<String, String> {
    let n = name.trim().trim_end_matches('.').to_ascii_lowercase();
    let z = zone.to_ascii_lowercase();
    if n.is_empty() || n == "@" {
        return Ok(z);
    }
    let full = if n == z || n.ends_with(&format!(".{z}")) {
        n
    } else {
        format!("{n}.{z}")
    };
    // SRV names start with underscores and wildcards are fine, so only length and charset matter here.
    if full.len() > 253
        || !full
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b'*'))
    {
        return Err("Record name contains invalid characters.".into());
    }
    if !validate::in_zone(&full, &z) {
        return Err(format!("Name must be inside {z}."));
    }
    Ok(full)
}

pub fn validate_input(mut i: DnsInput, zone: &str) -> Result<DnsInput, String> {
    i.rtype = i.rtype.trim().to_ascii_uppercase();
    if !TYPES.contains(&i.rtype.as_str()) {
        return Err(format!("Record type must be one of {}.", TYPES.join(", ")));
    }
    i.name = full_name(&i.name, zone)?;
    i.content = i.content.trim().to_string();
    i.comment = i.comment.trim().to_string();
    validate::max_len("Comment", &i.comment, 100)?;
    if i.ttl != 1 && !(30..=86_400).contains(&i.ttl) {
        return Err("TTL must be Auto or between 30 and 86400 seconds.".into());
    }
    match i.rtype.as_str() {
        "A" => {
            validate::ipv4(&i.content)?;
        }
        "AAAA" => {
            validate::ipv6(&i.content)?;
        }
        "CNAME" | "NS" => {
            i.content =
                validate::hostname(&i.content, false).map_err(|e| format!("Target: {e}"))?;
            if i.rtype == "CNAME" && i.content == i.name {
                return Err("A CNAME cannot point to itself.".into());
            }
        }
        "MX" => {
            i.content =
                validate::hostname(&i.content, false).map_err(|e| format!("Mail server: {e}"))?;
            if i.priority.is_none() {
                return Err("MX records need a priority.".into());
            }
        }
        "TXT" => {
            validate::required("Content", &i.content)?;
            if i.content.len() > 2048 {
                return Err("TXT content is limited to 2048 characters.".into());
            }
        }
        "SRV" => {
            let d = i
                .data
                .as_ref()
                .and_then(Value::as_object)
                .ok_or("SRV records need priority, weight, port and target.")?;
            for k in ["priority", "weight", "port"] {
                d.get(k)
                    .and_then(Value::as_u64)
                    .filter(|n| *n <= 65535)
                    .ok_or_else(|| format!("SRV {k} must be a number up to 65535."))?;
            }
            let target = d.get("target").and_then(Value::as_str).unwrap_or("");
            validate::hostname(target, false).map_err(|e| format!("SRV target: {e}"))?;
            if !i.name.starts_with('_') {
                return Err("SRV names look like _service._proto.example.com.".into());
            }
        }
        "CAA" => {
            let d = i
                .data
                .as_ref()
                .and_then(Value::as_object)
                .ok_or("CAA records need flags, tag and value.")?;
            let tag = d.get("tag").and_then(Value::as_str).unwrap_or("");
            if !matches!(tag, "issue" | "issuewild" | "iodef") {
                return Err("CAA tag must be issue, issuewild or iodef.".into());
            }
            validate::required(
                "CAA value",
                d.get("value").and_then(Value::as_str).unwrap_or(""),
            )?;
            d.get("flags")
                .and_then(Value::as_u64)
                .filter(|n| *n <= 255)
                .ok_or("CAA flags must be 0-255.")?;
        }
        _ => {}
    }
    if i.proxied && !can_proxy(&i.rtype) {
        i.proxied = false;
    }
    if !matches!(i.rtype.as_str(), "MX") {
        i.priority = None;
    }
    if !matches!(i.rtype.as_str(), "SRV" | "CAA") {
        i.data = None;
    }
    Ok(i)
}

/// JSON body for POST/PATCH. SRV and CAA send `data` and no `content`.
pub fn payload(i: &DnsInput) -> Value {
    let mut m = Map::new();
    m.insert("type".into(), json!(i.rtype));
    m.insert("name".into(), json!(i.name));
    m.insert("ttl".into(), json!(i.ttl));
    m.insert("comment".into(), json!(i.comment));
    if can_proxy(&i.rtype) {
        m.insert("proxied".into(), json!(i.proxied));
    }
    match i.rtype.as_str() {
        "SRV" | "CAA" => {
            m.insert("data".into(), i.data.clone().unwrap_or(Value::Null));
        }
        _ => {
            m.insert("content".into(), json!(i.content));
        }
    }
    if let (Some(p), "MX") = (i.priority, i.rtype.as_str()) {
        m.insert("priority".into(), json!(p));
    }
    Value::Object(m)
}

pub fn from_api(v: &Value) -> Option<DnsRecord> {
    let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    let rtype = s("type")?;
    let content = s("content").unwrap_or_default();
    let tunnel_id = (rtype == "CNAME")
        .then(|| tunnel_from_target(&content))
        .flatten();
    Some(DnsRecord {
        id: s("id")?,
        name: s("name")?,
        content,
        ttl: v.get("ttl").and_then(Value::as_u64).unwrap_or(1) as u32,
        proxied: v.get("proxied").and_then(Value::as_bool),
        proxiable: v.get("proxiable").and_then(Value::as_bool).unwrap_or(false),
        priority: v.get("priority").and_then(Value::as_u64).map(|p| p as u16),
        comment: s("comment").filter(|c| !c.is_empty()),
        data: v.get("data").filter(|d| d.is_object()).cloned(),
        tunnel_id,
        rtype,
    })
}

pub fn tunnel_from_target(content: &str) -> Option<String> {
    let c = content.trim_end_matches('.').to_ascii_lowercase();
    c.strip_suffix(".cfargotunnel.com")
        .filter(|id| !id.is_empty() && !id.contains('.'))
        .map(str::to_string)
}

#[derive(Debug, PartialEq, Eq)]
pub enum DnsPlan {
    Create,
    /// Record already points at this tunnel.
    AlreadyOk {
        id: String,
        proxied_ok: bool,
    },
    /// A CNAME to somewhere else.
    Conflict {
        id: String,
        content: String,
    },
    /// An A/AAAA/TXT... record occupies the name; a CNAME cannot coexist.
    Blocked {
        id: String,
        rtype: String,
    },
}

/// `existing` must be the records with exactly this name.
pub fn plan_tunnel_cname(existing: &[DnsRecord], hostname: &str, tunnel_id: &str) -> DnsPlan {
    let want = cname_target(tunnel_id);
    let same_name: Vec<&DnsRecord> = existing
        .iter()
        .filter(|r| r.name.eq_ignore_ascii_case(hostname))
        .collect();
    if let Some(r) = same_name.iter().find(|r| r.rtype == "CNAME") {
        return if r.content.trim_end_matches('.').eq_ignore_ascii_case(&want) {
            DnsPlan::AlreadyOk {
                id: r.id.clone(),
                proxied_ok: r.proxied == Some(true),
            }
        } else {
            DnsPlan::Conflict {
                id: r.id.clone(),
                content: r.content.clone(),
            }
        };
    }
    if let Some(r) = same_name
        .iter()
        .find(|r| !matches!(r.rtype.as_str(), "TXT" | "CAA"))
    {
        return DnsPlan::Blocked {
            id: r.id.clone(),
            rtype: r.rtype.clone(),
        };
    }
    DnsPlan::Create
}

pub fn tunnel_cname_input(hostname: &str, tunnel_id: &str, comment: &str) -> DnsInput {
    DnsInput {
        rtype: "CNAME".into(),
        name: hostname.into(),
        content: cname_target(tunnel_id),
        ttl: 1,
        proxied: true,
        priority: None,
        comment: comment.into(),
        data: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(t: &str, name: &str, content: &str) -> DnsInput {
        DnsInput {
            rtype: t.into(),
            name: name.into(),
            content: content.into(),
            ttl: 1,
            ..Default::default()
        }
    }

    fn rec(id: &str, t: &str, name: &str, content: &str) -> DnsRecord {
        DnsRecord {
            id: id.into(),
            rtype: t.into(),
            name: name.into(),
            content: content.into(),
            ttl: 1,
            proxied: Some(true),
            proxiable: true,
            priority: None,
            comment: None,
            data: None,
            tunnel_id: None,
        }
    }

    #[test]
    fn names_expand_inside_the_zone() {
        assert_eq!(full_name("@", "example.com").unwrap(), "example.com");
        assert_eq!(full_name("www", "Example.com").unwrap(), "www.example.com");
        assert_eq!(
            full_name("a.example.com", "example.com").unwrap(),
            "a.example.com"
        );
        assert_eq!(
            full_name("_sip._tcp", "example.com").unwrap(),
            "_sip._tcp.example.com"
        );
        assert!(full_name("bad name", "example.com").is_err());
    }

    #[test]
    fn a_and_aaaa_validate_ip_family() {
        assert!(validate_input(input("A", "a", "1.2.3.4"), "example.com").is_ok());
        assert!(validate_input(input("A", "a", "::1"), "example.com").is_err());
        assert!(validate_input(input("AAAA", "a", "2001:db8::1"), "example.com").is_ok());
        assert!(validate_input(input("AAAA", "a", "1.2.3.4"), "example.com").is_err());
    }

    #[test]
    fn cname_rules() {
        assert!(validate_input(input("CNAME", "a", "target.example.net"), "example.com").is_ok());
        assert!(validate_input(input("CNAME", "a", "a.example.com"), "example.com").is_err());
        assert!(validate_input(input("CNAME", "a", ""), "example.com").is_err());
    }

    #[test]
    fn mx_needs_priority_and_is_not_proxied() {
        let mut m = input("MX", "@", "mail.example.net");
        m.proxied = true;
        assert!(validate_input(m.clone(), "example.com").is_err());
        m.priority = Some(10);
        let ok = validate_input(m, "example.com").unwrap();
        assert!(!ok.proxied);
        let p = payload(&ok);
        assert_eq!(p["priority"], json!(10));
        assert!(p.get("proxied").is_none());
    }

    #[test]
    fn ttl_bounds() {
        let mut i = input("A", "a", "1.2.3.4");
        i.ttl = 10;
        assert!(validate_input(i.clone(), "example.com").is_err());
        i.ttl = 300;
        assert!(validate_input(i, "example.com").is_ok());
    }

    #[test]
    fn srv_and_caa_use_data() {
        let mut s = input("SRV", "_sip._tcp", "");
        s.data =
            Some(json!({"priority": 1, "weight": 5, "port": 5060, "target": "sip.example.net"}));
        let ok = validate_input(s, "example.com").unwrap();
        let p = payload(&ok);
        assert!(p.get("content").is_none());
        assert_eq!(p["data"]["port"], json!(5060));
        let mut c = input("CAA", "@", "");
        c.data = Some(json!({"flags": 0, "tag": "issue", "value": "letsencrypt.org"}));
        assert!(validate_input(c.clone(), "example.com").is_ok());
        c.data = Some(json!({"flags": 0, "tag": "bogus", "value": "x"}));
        assert!(validate_input(c, "example.com").is_err());
    }

    #[test]
    fn proxy_flag_only_for_proxiable_types() {
        let mut t = input("TXT", "@", "v=spf1 -all");
        t.proxied = true;
        assert!(!validate_input(t, "example.com").unwrap().proxied);
        let mut a = input("A", "a", "1.2.3.4");
        a.proxied = true;
        assert!(payload(&validate_input(a, "example.com").unwrap())["proxied"] == json!(true));
    }

    #[test]
    fn from_api_detects_tunnel_cname() {
        let v = json!({"id":"r1","type":"CNAME","name":"app.example.com","content":"abc-123.cfargotunnel.com","ttl":1,"proxied":true,"proxiable":true,"comment":null});
        let r = from_api(&v).unwrap();
        assert_eq!(r.tunnel_id.as_deref(), Some("abc-123"));
        assert_eq!(r.comment, None);
        assert!(from_api(&json!({"type":"A"})).is_none());
    }

    #[test]
    fn tunnel_cname_planning() {
        let t = "11111111-2222-3333-4444-555555555555";
        let h = "app.example.com";
        assert_eq!(plan_tunnel_cname(&[], h, t), DnsPlan::Create);
        assert_eq!(
            plan_tunnel_cname(&[rec("1", "TXT", h, "x")], h, t),
            DnsPlan::Create
        );
        assert_eq!(
            plan_tunnel_cname(
                &[rec("2", "CNAME", h, &format!("{t}.cfargotunnel.com"))],
                h,
                t
            ),
            DnsPlan::AlreadyOk {
                id: "2".into(),
                proxied_ok: true
            }
        );
        assert_eq!(
            plan_tunnel_cname(&[rec("3", "CNAME", h, "other.example.net")], h, t),
            DnsPlan::Conflict {
                id: "3".into(),
                content: "other.example.net".into()
            }
        );
        assert_eq!(
            plan_tunnel_cname(&[rec("4", "A", h, "1.2.3.4")], h, t),
            DnsPlan::Blocked {
                id: "4".into(),
                rtype: "A".into()
            }
        );
        assert_eq!(
            plan_tunnel_cname(&[rec("5", "A", "other.example.com", "1.2.3.4")], h, t),
            DnsPlan::Create
        );
    }
}
