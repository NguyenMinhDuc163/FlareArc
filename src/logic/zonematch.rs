//! Automatic zone detection: normalise a hostname, then match it against the zones the
//! session may see. Matching is on label boundaries and picks the zone with the most labels,
//! so delegated sub-zones win over their parents. No Public Suffix List guessing.

use super::validate;
use crate::model::{DetectState, ZoneDetection, ZoneInfo};
use std::net::IpAddr;

/// Lowercase ASCII (punycode) hostname, without trailing dot, scheme, path or port.
/// A leading `*.` is kept. URLs are only accepted when `allow_url` is set.
pub fn normalize_host(input: &str, allow_url: bool) -> Result<String, String> {
    let t = input.trim();
    if t.is_empty() {
        return Err("Enter a hostname.".into());
    }
    let mut host = t.to_string();
    if let Some((scheme, rest)) = t.split_once("://") {
        if !allow_url {
            return Err("Enter a hostname, not a URL.".into());
        }
        if !matches!(scheme.to_ascii_lowercase().as_str(), "http" | "https") {
            return Err("Only http and https URLs are accepted.".into());
        }
        let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
        if authority.contains('@') {
            return Err("URLs with a user name or password are not accepted.".into());
        }
        host = authority.to_string();
        if !host.starts_with('[') {
            host = host.split(':').next().unwrap_or("").to_string();
        }
    } else if t.contains(['/', '?', '#', '@', ' ', ':']) && !t.starts_with('[') {
        return Err("Enter a hostname such as app.example.com.".into());
    }
    if host.starts_with('[') || host.parse::<IpAddr>().is_ok() {
        return Err("IP addresses cannot be matched to a zone. Use a hostname.".into());
    }
    let host = host.trim_end_matches('.').to_string();
    let (wild, body) = match host.strip_prefix("*.") {
        Some(rest) => (true, rest.to_string()),
        None => (false, host),
    };
    if body.contains('*') {
        return Err("A wildcard is only valid as the first label, such as *.example.com.".into());
    }
    let ascii = idna::domain_to_ascii(&body)
        .map_err(|_| "That hostname contains characters that cannot be used.".to_string())?;
    let ascii = validate::hostname(&ascii, false)?;
    if ascii
        .rsplit('.')
        .next()
        .is_some_and(|l| l.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err("IP addresses cannot be matched to a zone. Use a hostname.".into());
    }
    Ok(if wild { format!("*.{ascii}") } else { ascii })
}

fn labels(s: &str) -> usize {
    s.split('.').filter(|l| !l.is_empty()).count()
}

fn zone_ascii(name: &str) -> String {
    let n = name.trim().trim_end_matches('.').to_ascii_lowercase();
    idna::domain_to_ascii(&n).unwrap_or(n)
}

/// Zones covering `host` on a label boundary, most specific first.
pub fn match_zones(host: &str, zones: &[ZoneInfo]) -> Vec<ZoneInfo> {
    let h = host.strip_prefix("*.").unwrap_or(host);
    let mut hits: Vec<(usize, ZoneInfo)> = zones
        .iter()
        .filter(|z| {
            let zn = zone_ascii(&z.name);
            !zn.is_empty() && (h == zn || h.ends_with(&format!(".{zn}")))
        })
        .map(|z| (labels(&zone_ascii(&z.name)), z.clone()))
        .collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
    hits.into_iter().map(|(_, z)| z).collect()
}

pub fn detect(input: &str, allow_url: bool, zones: &[ZoneInfo]) -> ZoneDetection {
    let host = match normalize_host(input, allow_url) {
        Ok(h) => h,
        Err(message) => {
            return ZoneDetection {
                state: DetectState::Invalid,
                host: input.trim().to_string(),
                best: None,
                candidates: vec![],
                message,
            }
        }
    };
    let candidates = match_zones(&host, zones);
    match candidates.first().cloned() {
        Some(best) => ZoneDetection { state: DetectState::Found, message: format!("{host} belongs to {}.", best.name), host, best: Some(best), candidates },
        None => ZoneDetection {
            state: DetectState::NotFound,
            message: format!("No zone in this account covers {host}. Switch account or check that your authorization includes the zone."),
            host,
            best: None,
            candidates,
        },
    }
}

/// `ssh.home.example.com` in zone `example.com` becomes `ssh.home`; the apex becomes `@`.
pub fn relative_name(host: &str, zone: &str) -> String {
    let h = host.trim_end_matches('.').to_ascii_lowercase();
    let z = zone.trim_end_matches('.').to_ascii_lowercase();
    if h == z {
        "@".into()
    } else {
        h.strip_suffix(&format!(".{z}"))
            .map(str::to_string)
            .unwrap_or(h)
    }
}

/// Keeps only the newest answer when requests finish out of order.
#[derive(Debug, Default, Clone, Copy)]
pub struct Latest(u32);

impl Latest {
    pub fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(1);
        self.0
    }
    pub fn is_current(&self, id: u32) -> bool {
        self.0 == id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn z(id: &str, name: &str) -> ZoneInfo {
        ZoneInfo {
            id: id.into(),
            name: name.into(),
            status: "active".into(),
        }
    }

    fn zones() -> Vec<ZoneInfo> {
        vec![
            z("1", "example.com"),
            z("2", "home.example.com"),
            z("3", "bücher.de"),
            z("4", "other.net"),
        ]
    }

    #[test]
    fn nested_zone_wins() {
        let d = detect("ssh.home.example.com", false, &zones());
        assert_eq!(d.state, DetectState::Found);
        assert_eq!(d.best.unwrap().name, "home.example.com");
        assert_eq!(
            d.candidates
                .iter()
                .map(|z| z.id.as_str())
                .collect::<Vec<_>>(),
            vec!["2", "1"]
        );
    }

    #[test]
    fn parent_zone_when_no_subzone_matches() {
        assert_eq!(
            detect("www.example.com", false, &zones())
                .best
                .unwrap()
                .name,
            "example.com"
        );
        assert_eq!(
            detect("a.b.c.d.example.com", false, &zones())
                .best
                .unwrap()
                .name,
            "example.com"
        );
    }

    #[test]
    fn apex_matches_its_own_zone() {
        assert_eq!(
            detect("example.com", false, &zones()).best.unwrap().name,
            "example.com"
        );
        assert_eq!(
            detect("home.example.com", false, &zones())
                .best
                .unwrap()
                .name,
            "home.example.com"
        );
    }

    #[test]
    fn suffix_lookalikes_do_not_match() {
        let d = detect("badexample.com", false, &zones());
        assert_eq!(d.state, DetectState::NotFound);
        assert!(d.best.is_none() && d.candidates.is_empty());
        assert_eq!(
            detect("notexample.com.evil.io", false, &zones()).state,
            DetectState::NotFound
        );
    }

    #[test]
    fn case_and_trailing_dot_are_normalised() {
        assert_eq!(
            normalize_host("  SSH.Home.Example.COM. ", false).unwrap(),
            "ssh.home.example.com"
        );
        assert_eq!(
            detect("WWW.EXAMPLE.COM.", false, &zones()).best.unwrap().id,
            "1"
        );
    }

    #[test]
    fn idn_hostnames_match_punycode_and_unicode_zones() {
        let d = detect("shop.bücher.de", false, &zones());
        assert_eq!(d.host, "shop.xn--bcher-kva.de");
        assert_eq!(d.best.unwrap().id, "3");
        assert_eq!(
            detect("shop.xn--bcher-kva.de", false, &zones())
                .best
                .unwrap()
                .id,
            "3"
        );
    }

    #[test]
    fn wildcard_uses_the_hostname_part() {
        let d = detect("*.home.example.com", false, &zones());
        assert_eq!(d.host, "*.home.example.com");
        assert_eq!(d.best.unwrap().name, "home.example.com");
        assert!(normalize_host("a.*.example.com", false).is_err());
        assert!(normalize_host("*example.com", false).is_err());
    }

    #[test]
    fn urls_only_when_allowed() {
        assert!(normalize_host("https://app.example.com/path?x=1", false).is_err());
        assert_eq!(
            normalize_host("https://App.Example.com:8443/path?x=1#f", true).unwrap(),
            "app.example.com"
        );
        assert!(normalize_host("https://user:pw@app.example.com", true).is_err());
        assert!(normalize_host("ftp://app.example.com", true).is_err());
    }

    #[test]
    fn invalid_input_is_rejected_without_a_zone() {
        for bad in [
            "",
            "   ",
            "localhost",
            "1.2.3.4",
            "[::1]",
            "::1",
            "a b.example.com",
            "-bad.example.com",
            "exa mple.com",
            "example.com/path",
            "user@example.com",
            "256.1.1.1",
        ] {
            let d = detect(bad, false, &zones());
            assert_eq!(d.state, DetectState::Invalid, "{bad:?} must be invalid");
            assert!(d.best.is_none());
        }
    }

    #[test]
    fn no_zones_means_not_found() {
        assert_eq!(
            detect("app.example.com", false, &[]).state,
            DetectState::NotFound
        );
    }

    #[test]
    fn relative_names() {
        assert_eq!(
            relative_name("ssh.home.example.com", "example.com"),
            "ssh.home"
        );
        assert_eq!(relative_name("example.com", "example.com"), "@");
        assert_eq!(relative_name("other.net", "example.com"), "other.net");
    }

    #[test]
    fn only_the_newest_answer_counts() {
        let mut l = Latest::default();
        let first = l.next();
        let second = l.next();
        assert!(
            !l.is_current(first),
            "an older response that arrives late is dropped"
        );
        assert!(l.is_current(second));
    }
}
