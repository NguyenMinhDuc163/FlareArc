//! Input validation shared by the browser (fast feedback) and the server (authority).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

pub type VResult<T = ()> = Result<T, String>;

pub fn trim(s: &str) -> String {
    s.trim().to_string()
}

/// DNS-style hostname. Allows a leading `*.` wildcard when `allow_wildcard`.
pub fn hostname(input: &str, allow_wildcard: bool) -> VResult<String> {
    let h = input.trim().trim_end_matches('.').to_ascii_lowercase();
    if h.is_empty() {
        return Err("Hostname is required.".into());
    }
    if h.len() > 253 {
        return Err("Hostname is longer than 253 characters.".into());
    }
    let body = if allow_wildcard {
        h.strip_prefix("*.").unwrap_or(&h)
    } else {
        &h
    };
    if !body.contains('.') {
        return Err("Use a full hostname such as app.example.com.".into());
    }
    for label in body.split('.') {
        let ok = !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        if !ok {
            return Err(format!("\"{label}\" is not a valid hostname label."));
        }
    }
    Ok(h)
}

/// True when `host` equals the zone or is a subdomain of it.
pub fn in_zone(host: &str, zone: &str) -> bool {
    let h = host.trim_end_matches('.').to_ascii_lowercase();
    let z = zone.trim_end_matches('.').to_ascii_lowercase();
    let h = h.strip_prefix("*.").unwrap_or(&h);
    h == z || h.ends_with(&format!(".{z}"))
}

pub fn port(p: u32) -> VResult<u16> {
    if (1..=65535).contains(&p) {
        Ok(p as u16)
    } else {
        Err("Port must be between 1 and 65535.".into())
    }
}

pub fn ipv4(s: &str) -> VResult<Ipv4Addr> {
    s.trim()
        .parse()
        .map_err(|_| format!("\"{}\" is not a valid IPv4 address.", s.trim()))
}

pub fn ipv6(s: &str) -> VResult<Ipv6Addr> {
    s.trim()
        .parse()
        .map_err(|_| format!("\"{}\" is not a valid IPv6 address.", s.trim()))
}

pub fn ip(s: &str) -> VResult<IpAddr> {
    s.trim()
        .parse()
        .map_err(|_| format!("\"{}\" is not a valid IP address.", s.trim()))
}

/// CIDR such as `10.0.0.0/24` or `fd00::/64`. A bare IP is accepted as /32 or /128.
pub fn cidr(s: &str) -> VResult<String> {
    let s = s.trim();
    let (addr, len) = match s.split_once('/') {
        Some((a, l)) => (a, Some(l)),
        None => (s, None),
    };
    let ip = ip(addr)?;
    let max = if ip.is_ipv4() { 32 } else { 128 };
    let len = match len {
        Some(l) => l
            .parse::<u32>()
            .map_err(|_| "Prefix length must be a number.".to_string())?,
        None => max,
    };
    if len > max {
        return Err(format!("Prefix length must be at most {max}."));
    }
    Ok(format!("{ip}/{len}"))
}

/// Destination URLs for redirects must be absolute http(s).
pub fn http_url(s: &str) -> VResult<String> {
    let s = s.trim();
    let rest = s
        .strip_prefix("https://")
        .or_else(|| s.strip_prefix("http://"))
        .ok_or_else(|| "Destination must start with http:// or https://.".to_string())?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or(host);
    let host_only = if host.starts_with('[') {
        host
    } else {
        host.split(':').next().unwrap_or(host)
    };
    if host_only.is_empty() || host_only.contains(' ') {
        return Err("Destination URL has no host.".into());
    }
    if s.chars().any(|c| c.is_control() || c == ' ') {
        return Err("Destination URL must not contain spaces or control characters.".into());
    }
    Ok(s.to_string())
}

pub fn required(label: &str, v: &str) -> VResult<String> {
    let t = v.trim();
    if t.is_empty() {
        Err(format!("{label} is required."))
    } else {
        Ok(t.to_string())
    }
}

pub fn max_len(label: &str, v: &str, n: usize) -> VResult {
    if v.chars().count() > n {
        Err(format!("{label} must be at most {n} characters."))
    } else {
        Ok(())
    }
}

/// Cloudflare ids: 32 lowercase hex (accounts, zones, rulesets) or UUID.
pub fn cf_id(label: &str, v: &str) -> VResult<String> {
    let ok = (v.len() == 32 && v.bytes().all(|b| b.is_ascii_hexdigit()))
        || (v.len() == 36 && v.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-'));
    if ok {
        Ok(v.to_ascii_lowercase())
    } else {
        Err(format!("{label} is not a valid Cloudflare id."))
    }
}

/// Access session durations: `30m`, `6h`, `24h`, `168h`, `15m30s` style (Go duration subset).
pub fn session_duration(v: &str) -> VResult<String> {
    let t = v.trim();
    if t.is_empty() {
        return Err("Session duration is required (for example 24h).".into());
    }
    let mut num = 0u32;
    let mut seen = false;
    for c in t.chars() {
        if c.is_ascii_digit() {
            num = num.saturating_mul(10).saturating_add(c as u32 - '0' as u32);
            seen = true;
        } else if matches!(c, 'h' | 'm' | 's') && seen && num > 0 {
            num = 0;
            seen = false;
        } else {
            return Err("Use a duration such as 30m, 6h or 24h.".into());
        }
    }
    if seen {
        return Err("Use a duration such as 30m, 6h or 24h.".into());
    }
    Ok(t.to_string())
}

pub fn email(v: &str) -> VResult<String> {
    let t = v.trim().to_ascii_lowercase();
    let ok = t.len() <= 254
        && t.split_once('@').is_some_and(|(l, d)| {
            !l.is_empty()
                && d.contains('.')
                && !d.starts_with('.')
                && !d.ends_with('.')
                && !t.contains(' ')
        });
    if ok {
        Ok(t)
    } else {
        Err(format!("\"{}\" is not a valid email address.", v.trim()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hostnames() {
        assert_eq!(
            hostname(" App.Example.com. ", false).unwrap(),
            "app.example.com"
        );
        assert!(hostname("localhost", false).is_err());
        assert!(hostname("-a.example.com", false).is_err());
        assert!(hostname("a b.example.com", false).is_err());
        assert!(hostname("*.example.com", false).is_err());
        assert_eq!(hostname("*.example.com", true).unwrap(), "*.example.com");
    }

    #[test]
    fn zone_membership() {
        assert!(in_zone("a.b.example.com", "example.com"));
        assert!(in_zone("example.com", "example.com"));
        assert!(!in_zone("badexample.com", "example.com"));
        assert!(in_zone("*.example.com", "example.com"));
    }

    #[test]
    fn ports_and_cidr() {
        assert!(port(0).is_err());
        assert_eq!(port(65535).unwrap(), 65535);
        assert!(port(65536).is_err());
        assert_eq!(cidr("10.0.0.0/24").unwrap(), "10.0.0.0/24");
        assert_eq!(cidr("10.0.0.5").unwrap(), "10.0.0.5/32");
        assert_eq!(cidr("fd00::/64").unwrap(), "fd00::/64");
        assert!(cidr("10.0.0.0/33").is_err());
        assert!(cidr("nope/8").is_err());
    }

    #[test]
    fn urls() {
        assert!(http_url("https://example.com/a?b=1").is_ok());
        assert!(http_url("ftp://example.com").is_err());
        assert!(http_url("javascript:alert(1)").is_err());
        assert!(http_url("https://").is_err());
        assert!(http_url("https://exa mple.com").is_err());
    }

    #[test]
    fn durations_and_ids() {
        assert!(session_duration("24h").is_ok());
        assert!(session_duration("15m30s").is_ok());
        assert!(session_duration("24").is_err());
        assert!(session_duration("h").is_err());
        assert!(session_duration("0h").is_err());
        assert!(cf_id("zone", &"a".repeat(32)).is_ok());
        assert!(cf_id("zone", "../../etc").is_err());
        assert!(email("A@Example.com").is_ok());
        assert!(email("a@b").is_err());
    }
}
