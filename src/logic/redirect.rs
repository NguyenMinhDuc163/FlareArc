//! Single Redirect rules: expression building and parsing, preview and loop warnings.
//! The simple form always produces the same shapes, so rules made here can be read back
//! into the form. Anything else opens in advanced mode and is never rewritten implicitly.

use super::validate;
use crate::model::{PathMatch, RedirectForm};

pub const STATUS_CODES: [u16; 4] = [301, 302, 307, 308];

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            if let Some(n) = it.next() {
                out.push(n);
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn validate_form(mut f: RedirectForm) -> Result<RedirectForm, String> {
    f.description = f.description.trim().to_string();
    validate::max_len("Name", &f.description, 120)?;
    f.host = validate::hostname(&f.host, true).map_err(|e| format!("Source host: {e}"))?;
    f.path = f.path.trim().to_string();
    if f.path_match != PathMatch::Any {
        if !f.path.starts_with('/') {
            return Err("Source path must start with /.".into());
        }
        if f.path.contains(['"', '\\']) || f.path.contains(char::is_whitespace) {
            return Err("Source path must not contain quotes, backslashes or spaces.".into());
        }
    } else {
        f.path.clear();
    }
    f.target_url = validate::http_url(&f.target_url)?;
    if f.target_url.contains(['"', '\\']) {
        return Err("Destination must not contain quotes or backslashes.".into());
    }
    if !STATUS_CODES.contains(&f.status_code) {
        return Err("Status must be 301, 302, 307 or 308.".into());
    }
    if f.preserve_path && f.target_url.contains(['?', '#']) {
        return Err(
            "Keep the path: the destination cannot already contain a query or fragment.".into(),
        );
    }
    Ok(f)
}

pub fn build_expression(f: &RedirectForm) -> String {
    let host = if let Some(rest) = f.host.strip_prefix("*.") {
        // Wildcard source: any subdomain.
        format!("ends_with(http.host, \".{}\")", escape(rest))
    } else {
        format!("http.host eq \"{}\"", escape(&f.host))
    };
    match f.path_match {
        PathMatch::Any => format!("({host})"),
        PathMatch::Exact => format!(
            "({host} and http.request.uri.path eq \"{}\")",
            escape(&f.path)
        ),
        PathMatch::Prefix => format!(
            "({host} and starts_with(http.request.uri.path, \"{}\"))",
            escape(&f.path)
        ),
    }
}

/// `(static value, dynamic expression)`; exactly one is Some.
pub fn build_target(f: &RedirectForm) -> (Option<String>, Option<String>) {
    if !f.preserve_path {
        return (Some(f.target_url.clone()), None);
    }
    let base = f.target_url.trim_end_matches('/');
    let expr = match f.path_match {
        PathMatch::Prefix => format!(
            "concat(\"{}\", substring(http.request.uri.path, {}))",
            escape(base),
            f.path.trim_end_matches('/').len()
        ),
        _ => format!("concat(\"{}\", http.request.uri.path)", escape(base)),
    };
    (None, Some(expr))
}

/// Reads a rule back into the simple form when it has exactly the shape `build_*` writes.
pub fn parse_simple(
    expression: &str,
    value: Option<&str>,
    target_expr: Option<&str>,
    status: u16,
    preserve_query: bool,
    description: &str,
    enabled: bool,
) -> Option<RedirectForm> {
    let inner = expression.trim().strip_prefix('(')?.strip_suffix(')')?;
    let (host, path, path_match) = parse_match(inner)?;
    let (target_url, preserve_path) = match (value, target_expr) {
        (Some(v), None) => (v.to_string(), false),
        (None, Some(e)) => (parse_concat(e)?, true),
        _ => return None,
    };
    let form = RedirectForm {
        description: description.into(),
        host,
        path,
        path_match,
        target_url,
        preserve_path,
        preserve_query,
        status_code: status,
        enabled,
    };
    // Round trip guard: only claim "simple" when regenerating gives the same text.
    let (v2, e2) = build_target(&form);
    (build_expression(&form) == expression.trim()
        && v2.as_deref() == value
        && e2.as_deref() == target_expr)
        .then_some(form)
}

fn parse_match(inner: &str) -> Option<(String, String, PathMatch)> {
    let (host_part, rest) = match inner.find(" and ") {
        Some(i) => (&inner[..i], Some(&inner[i + 5..])),
        None => (inner, None),
    };
    let host = if let Some(h) = host_part
        .strip_prefix("http.host eq \"")
        .and_then(|s| s.strip_suffix('"'))
    {
        unescape(h)
    } else {
        let h = host_part
            .strip_prefix("ends_with(http.host, \".")?
            .strip_suffix("\")")?;
        format!("*.{}", unescape(h))
    };
    match rest {
        None => Some((host, String::new(), PathMatch::Any)),
        Some(r) => {
            if let Some(p) = r
                .strip_prefix("http.request.uri.path eq \"")
                .and_then(|s| s.strip_suffix('"'))
            {
                Some((host, unescape(p), PathMatch::Exact))
            } else {
                let p = r
                    .strip_prefix("starts_with(http.request.uri.path, \"")?
                    .strip_suffix("\")")?;
                Some((host, unescape(p), PathMatch::Prefix))
            }
        }
    }
}

fn parse_concat(e: &str) -> Option<String> {
    let body = e.strip_prefix("concat(\"")?;
    let end = body
        .find("\", http.request.uri.path)")
        .or_else(|| body.find("\", substring(http.request.uri.path,"))?;
    Some(unescape(&body[..end]))
}

/// Applies the rule to a sample URL. `None` when the rule does not match it.
pub fn preview(f: &RedirectForm, sample: &str) -> Option<String> {
    let rest = sample
        .trim()
        .strip_prefix("https://")
        .or_else(|| sample.trim().strip_prefix("http://"))?;
    let (hostport, tail) = rest.split_once('/').map_or((rest, ""), |(h, t)| (h, t));
    let host = hostport.split(':').next()?.to_ascii_lowercase();
    let tail = format!("/{tail}");
    let (path, query) = tail
        .split_once('?')
        .map_or((tail.as_str(), ""), |(p, q)| (p, q));
    let host_ok = match f.host.strip_prefix("*.") {
        Some(root) => host.ends_with(&format!(".{root}")),
        None => host == f.host,
    };
    let path_ok = match f.path_match {
        PathMatch::Any => true,
        PathMatch::Exact => path == f.path,
        PathMatch::Prefix => path.starts_with(&f.path),
    };
    if !(host_ok && path_ok) {
        return None;
    }
    let mut out = if f.preserve_path {
        let base = f.target_url.trim_end_matches('/');
        match f.path_match {
            PathMatch::Prefix => format!("{base}{}", &path[f.path.trim_end_matches('/').len()..]),
            _ => format!("{base}{path}"),
        }
    } else {
        f.target_url.clone()
    };
    if f.preserve_query && !query.is_empty() {
        out.push(if out.contains('?') { '&' } else { '?' });
        out.push_str(query);
    }
    Some(out)
}

pub fn host_of(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let h = rest.split(['/', '?', '#']).next()?.rsplit('@').next()?;
    Some(h.split(':').next()?.to_ascii_lowercase())
}

/// Plain-language warnings shown beside the form. They never block saving, except `loop`.
pub fn warnings(f: &RedirectForm) -> Vec<(bool, String)> {
    let mut w = Vec::new();
    if let Some(th) = host_of(&f.target_url) {
        let same_host = match f.host.strip_prefix("*.") {
            Some(root) => th.ends_with(&format!(".{root}")),
            None => th == f.host,
        };
        if same_host {
            let target_path = f
                .target_url
                .split_once("://")
                .and_then(|(_, r)| r.split_once('/'))
                .map_or("/".to_string(), |(_, p)| format!("/{p}"));
            let still_matches = match f.path_match {
                PathMatch::Any => true,
                PathMatch::Exact => target_path.split(['?', '#']).next() == Some(f.path.as_str()),
                PathMatch::Prefix => target_path.starts_with(&f.path) || f.preserve_path,
            };
            if still_matches {
                w.push((
                    true,
                    "The destination is matched by this same rule, so visitors would loop forever."
                        .into(),
                ));
            }
        }
    }
    if f.preserve_path && f.path_match == PathMatch::Exact {
        w.push((
            false,
            "Keep the path with an exact match only adds the same path to the destination.".into(),
        ));
    }
    w
}

pub fn has_loop(f: &RedirectForm) -> bool {
    warnings(f).iter().any(|(blocking, _)| *blocking)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form() -> RedirectForm {
        RedirectForm {
            description: "Old blog".into(),
            host: "old.example.com".into(),
            path: String::new(),
            path_match: PathMatch::Any,
            target_url: "https://new.example.com/".into(),
            preserve_path: false,
            preserve_query: true,
            status_code: 301,
            enabled: true,
        }
    }

    #[test]
    fn host_only_expression() {
        assert_eq!(
            build_expression(&form()),
            "(http.host eq \"old.example.com\")"
        );
    }

    #[test]
    fn path_expressions_and_escaping() {
        let mut f = form();
        f.path_match = PathMatch::Prefix;
        f.path = "/blog".into();
        assert_eq!(
            build_expression(&f),
            "(http.host eq \"old.example.com\" and starts_with(http.request.uri.path, \"/blog\"))"
        );
        f.path_match = PathMatch::Exact;
        assert!(build_expression(&f).contains("http.request.uri.path eq \"/blog\""));
        assert_eq!(escape("a\"b\\c"), "a\\\"b\\\\c");
    }

    #[test]
    fn wildcard_host() {
        let mut f = form();
        f.host = "*.example.com".into();
        assert_eq!(
            build_expression(&f),
            "(ends_with(http.host, \".example.com\"))"
        );
    }

    #[test]
    fn static_and_dynamic_targets() {
        let mut f = form();
        assert_eq!(
            build_target(&f),
            (Some("https://new.example.com/".into()), None)
        );
        f.preserve_path = true;
        assert_eq!(
            build_target(&f),
            (
                None,
                Some("concat(\"https://new.example.com\", http.request.uri.path)".into())
            )
        );
        f.path_match = PathMatch::Prefix;
        f.path = "/blog".into();
        assert_eq!(
            build_target(&f).1.unwrap(),
            "concat(\"https://new.example.com\", substring(http.request.uri.path, 5))"
        );
    }

    #[test]
    fn simple_rules_round_trip() {
        for (pm, path, keep) in [
            (PathMatch::Any, "", false),
            (PathMatch::Exact, "/a", false),
            (PathMatch::Prefix, "/blog", true),
            (PathMatch::Any, "", true),
        ] {
            let mut f = form();
            f.path_match = pm;
            f.path = path.into();
            f.preserve_path = keep;
            if keep {
                f.target_url = f.target_url.trim_end_matches('/').to_string();
            }
            let (v, e) = build_target(&f);
            let back = parse_simple(
                &build_expression(&f),
                v.as_deref(),
                e.as_deref(),
                301,
                true,
                "Old blog",
                true,
            )
            .expect("round trip");
            assert_eq!(back, f);
        }
    }

    #[test]
    fn foreign_rules_stay_advanced() {
        assert!(parse_simple(
            "(ip.src.country eq \"VN\")",
            Some("https://x.com"),
            None,
            302,
            false,
            "",
            true
        )
        .is_none());
        assert!(parse_simple(
            "(http.host eq \"a.com\" and http.cookie contains \"x\")",
            Some("https://x.com"),
            None,
            302,
            false,
            "",
            true
        )
        .is_none());
    }

    #[test]
    fn validation() {
        let mut f = form();
        f.target_url = "javascript:alert(1)".into();
        assert!(validate_form(f).is_err());
        let mut f = form();
        f.status_code = 303;
        assert!(validate_form(f).is_err());
        let mut f = form();
        f.path_match = PathMatch::Prefix;
        f.path = "blog".into();
        assert!(validate_form(f).is_err());
        let mut f = form();
        f.host = "old.example.com\") or true or (\"".into();
        assert!(validate_form(f).is_err());
        let mut f = form();
        f.preserve_path = true;
        f.target_url = "https://x.com/a?b=1".into();
        assert!(validate_form(f).is_err());
    }

    #[test]
    fn previews() {
        let mut f = form();
        assert_eq!(
            preview(&f, "https://old.example.com/anything?x=1").as_deref(),
            Some("https://new.example.com/?x=1")
        );
        assert_eq!(preview(&f, "https://other.example.com/").as_deref(), None);
        f.preserve_path = true;
        f.preserve_query = false;
        assert_eq!(
            preview(&f, "https://old.example.com/a/b?x=1").as_deref(),
            Some("https://new.example.com/a/b")
        );
        f.path_match = PathMatch::Prefix;
        f.path = "/blog".into();
        assert_eq!(
            preview(&f, "https://old.example.com/blog/post-1").as_deref(),
            Some("https://new.example.com/post-1")
        );
        assert_eq!(preview(&f, "https://old.example.com/shop").as_deref(), None);
    }

    #[test]
    fn loop_warning() {
        let mut f = form();
        f.target_url = "https://old.example.com/home".into();
        assert!(has_loop(&f));
        f.path_match = PathMatch::Exact;
        f.path = "/legacy".into();
        assert!(!has_loop(&f));
        f.target_url = "https://old.example.com/legacy".into();
        assert!(has_loop(&f));
        assert!(!has_loop(&form()));
    }
}
