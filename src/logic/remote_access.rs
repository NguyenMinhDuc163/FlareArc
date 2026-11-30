//! Pure validation, naming and client instructions for Remote Access.

use crate::logic::validate;
use crate::model::*;
use std::collections::HashSet;
use std::net::IpAddr;

pub const MARKER: &str = "flarearc-remote";

pub fn method_code(protocol: RemoteProtocol, mode: RemoteMode) -> &'static str {
    match (protocol, mode) {
        (RemoteProtocol::Rdp, RemoteMode::Browser) => "rdp-browser",
        (RemoteProtocol::Rdp, RemoteMode::Native) => "rdp-native",
        (RemoteProtocol::Ssh, RemoteMode::Browser) => "ssh-browser",
        (RemoteProtocol::Ssh, RemoteMode::Native) => "ssh-native",
        (RemoteProtocol::Vnc, RemoteMode::Browser) => "vnc-browser",
        (RemoteProtocol::Vnc, RemoteMode::Native) => "vnc-native",
    }
}

pub fn slug(input: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in input.trim().to_ascii_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
            dash = false;
        } else if !out.is_empty() && !dash {
            out.push('-');
            dash = true;
        }
    }
    out.trim_matches('-').chars().take(42).collect()
}

pub fn default_hostname(method: &RemoteMethodInput, name: &str, zone: &str) -> String {
    let prefix = match (method.protocol, method.mode) {
        (RemoteProtocol::Rdp, RemoteMode::Browser) => "rdp",
        (RemoteProtocol::Rdp, RemoteMode::Native) => "rdp-client",
        (RemoteProtocol::Ssh, RemoteMode::Browser) => "ssh",
        (RemoteProtocol::Ssh, RemoteMode::Native) => "ssh-client",
        (RemoteProtocol::Vnc, RemoteMode::Browser) => "vnc",
        (RemoteProtocol::Vnc, RemoteMode::Native) => "vnc-client",
    };
    format!(
        "{prefix}-{}.{}",
        slug(name),
        zone.trim_end_matches('.').to_ascii_lowercase()
    )
}

pub fn app_marker(group: &str, os: RemoteOs, method: &RemoteMethodInput, name: &str) -> String {
    format!(
        "[{MARKER}:{group}:{}:{}] {name}",
        os_code(os),
        method_code(method.protocol, method.mode)
    )
}

pub fn policy_marker(group: &str, method: &RemoteMethodInput) -> String {
    format!(
        "[{MARKER}:{group}:{}] allow",
        method_code(method.protocol, method.mode)
    )
}

pub fn parse_marker(name: &str) -> Option<(String, RemoteOs, String, String)> {
    let end = name.find("] ")?;
    let bits: Vec<&str> = name.get(1..end)?.split(':').collect();
    if bits.len() != 4 || bits[0] != MARKER {
        return None;
    }
    let os = match bits[2] {
        "windows" => RemoteOs::Windows,
        "linux" => RemoteOs::Linux,
        "macos" => RemoteOs::Macos,
        _ => RemoteOs::Unknown,
    };
    Some((
        bits[1].to_string(),
        os,
        bits[3].to_string(),
        name[end + 2..].to_string(),
    ))
}

pub fn os_code(os: RemoteOs) -> &'static str {
    match os {
        RemoteOs::Windows => "windows",
        RemoteOs::Linux => "linux",
        RemoteOs::Macos => "macos",
        RemoteOs::Unknown => "unknown",
    }
}

pub fn stable_group(account: &str, zone: &str, name: &str) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    for b in format!("{account}\0{zone}\0{}", slug(name)).bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn valid_group(v: &str) -> bool {
    (8..=32).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_hexdigit())
}

fn origin_host(v: &str) -> Result<String, String> {
    let v = v.trim().to_ascii_lowercase();
    if v == "localhost" {
        return Ok(v);
    }
    if v.parse::<IpAddr>().is_ok() {
        return Ok(v);
    }
    if v.is_empty()
        || v.len() > 253
        || v.split('.').any(|p| {
            p.is_empty()
                || p.len() > 63
                || p.starts_with('-')
                || p.ends_with('-')
                || !p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
    {
        return Err("Origin must be an IP address or internal hostname.".into());
    }
    Ok(v)
}

pub fn normalize(
    mut i: RemoteAccessInput,
    zone: &ZoneInfo,
    account: &str,
) -> Result<RemoteAccessInput, String> {
    i.name = validate::required("Device name", &i.name)?;
    validate::max_len("Device name", &i.name, 64)?;
    if slug(&i.name).is_empty() {
        return Err("Device name must contain a letter or number.".into());
    }
    i.session_duration = validate::session_duration(if i.session_duration.trim().is_empty() {
        "24h"
    } else {
        &i.session_duration
    })?;
    i.origin_host = if i.same_machine {
        "localhost".into()
    } else {
        origin_host(&i.origin_host)?
    };
    i.emails = i
        .emails
        .into_iter()
        .filter(|e| !e.trim().is_empty())
        .map(|e| validate::email(&e))
        .collect::<Result<Vec<_>, _>>()?;
    i.emails.sort();
    i.emails.dedup();
    if i.emails.is_empty() {
        return Err("Add at least one allowed email address.".into());
    }
    if i.methods.is_empty() {
        return Err("Choose at least one connection method.".into());
    }
    let mut keys = HashSet::new();
    let mut hosts = HashSet::new();
    for m in &mut i.methods {
        let code = method_code(m.protocol, m.mode);
        if !keys.insert(code) {
            return Err(format!(
                "Connection method {code} is selected more than once."
            ));
        }
        if m.protocol == RemoteProtocol::Rdp && m.mode == RemoteMode::Browser {
            if i.os != RemoteOs::Windows {
                return Err("Browser RDP is supported for Windows targets only.".into());
            }
            let ip: std::net::Ipv4Addr = i
                .origin_host
                .parse()
                .map_err(|_| "Browser RDP needs the target's IPv4 address.".to_string())?;
            if ip.is_loopback() || ip.is_unspecified() || ip.is_multicast() || ip.is_link_local() {
                return Err(
                    "Browser RDP target must be a reachable, non-loopback IPv4 address.".into(),
                );
            }
        }
        m.origin_port = validate::port(m.origin_port as u32)?;
        m.local_port = validate::port(m.local_port as u32)?;
        if m.hostname.trim().is_empty() {
            m.hostname = default_hostname(m, &i.name, &zone.name);
        }
        m.hostname = validate::hostname(&m.hostname, false)?;
        if !validate::in_zone(&m.hostname, &zone.name) {
            return Err(format!("{} is not inside {}.", m.hostname, zone.name));
        }
        if !hosts.insert(m.hostname.clone()) {
            return Err("Each connection method needs a distinct hostname.".into());
        }
        m.username = m.username.trim().chars().take(64).collect();
    }
    i.group_id = Some(match i.group_id.as_deref() {
        Some(v) if valid_group(v) => v.to_ascii_lowercase(),
        Some(_) => return Err("Remote device id is invalid.".into()),
        None => stable_group(account, &zone.name, &i.name),
    });
    i.new_tunnel_name = if i.new_tunnel_name.trim().is_empty() {
        format!("remote-{}", slug(&i.name))
    } else {
        i.new_tunnel_name.trim().to_string()
    };
    Ok(i)
}

pub fn service(method: &RemoteMethodInput, origin: &str) -> String {
    let proto = match method.protocol {
        RemoteProtocol::Rdp => "rdp",
        RemoteProtocol::Ssh => "ssh",
        RemoteProtocol::Vnc => "vnc",
    };
    format!("{proto}://{origin}:{}", method.origin_port)
}

pub fn connect(
    method: &RemoteMethodInput,
    vnet: Option<&str>,
    ip: &str,
) -> (Option<String>, Option<String>) {
    match (method.protocol, method.mode) {
        (RemoteProtocol::Rdp, RemoteMode::Browser) => (
            vnet.map(|v| {
                format!(
                    "https://{}/rdp/{v}/{ip}/{}",
                    method.hostname, method.origin_port
                )
            }),
            None,
        ),
        (RemoteProtocol::Rdp, RemoteMode::Native) => (
            None,
            Some(format!(
                "cloudflared access rdp --hostname {} --url rdp://localhost:{}",
                method.hostname, method.local_port
            )),
        ),
        (RemoteProtocol::Ssh, RemoteMode::Browser) | (RemoteProtocol::Vnc, RemoteMode::Browser) => {
            (Some(format!("https://{}", method.hostname)), None)
        }
        (RemoteProtocol::Ssh, RemoteMode::Native) => {
            let user = if method.username.is_empty() {
                "<username>"
            } else {
                &method.username
            };
            (
                None,
                Some(format!(
                    "Host {}\n  ProxyCommand cloudflared access ssh --hostname %h\n\nssh {user}@{}",
                    method.hostname, method.hostname
                )),
            )
        }
        (RemoteProtocol::Vnc, RemoteMode::Native) => (
            None,
            Some(format!(
                "cloudflared access tcp --hostname {} --url localhost:{}",
                method.hostname, method.local_port
            )),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn zone() -> ZoneInfo {
        ZoneInfo {
            id: "a".repeat(32),
            name: "example.com".into(),
            status: "active".into(),
        }
    }
    fn method(p: RemoteProtocol, m: RemoteMode) -> RemoteMethodInput {
        RemoteMethodInput {
            protocol: p,
            mode: m,
            hostname: String::new(),
            origin_port: if p == RemoteProtocol::Ssh { 22 } else { 3389 },
            local_port: 3390,
            username: String::new(),
        }
    }
    #[test]
    fn names_are_distinct() {
        assert_eq!(
            default_hostname(
                &method(RemoteProtocol::Rdp, RemoteMode::Browser),
                "Home PC",
                "example.com"
            ),
            "rdp-home-pc.example.com"
        );
        assert_eq!(
            default_hostname(
                &method(RemoteProtocol::Rdp, RemoteMode::Native),
                "Home PC",
                "example.com"
            ),
            "rdp-client-home-pc.example.com"
        );
    }
    #[test]
    fn marker_round_trip() {
        let n = app_marker(
            "abcdef12",
            RemoteOs::Windows,
            &method(RemoteProtocol::Rdp, RemoteMode::Browser),
            "Home PC",
        );
        assert_eq!(parse_marker(&n).unwrap().0, "abcdef12");
    }
    #[test]
    fn browser_rdp_rejects_loopback() {
        let i = RemoteAccessInput {
            name: "PC".into(),
            os: RemoteOs::Windows,
            origin_host: "127.0.0.1".into(),
            emails: vec!["a@example.com".into()],
            zone_id: "a".repeat(32),
            methods: vec![method(RemoteProtocol::Rdp, RemoteMode::Browser)],
            ..Default::default()
        };
        assert!(normalize(i, &zone(), &"b".repeat(32)).is_err());
    }
}
