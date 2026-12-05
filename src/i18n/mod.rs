//! Internationalisation (i18n), native Rust and Leptos. No runtime translation service.
//!
//! # How it works
//! * Every visible string lives in `locales/<lang>/<area>.rs` as a `(key, text)` pair. The English
//!   catalogue is the source of truth: a missing key in another language falls back to English,
//!   and a key missing everywhere renders as the key itself (so gaps are visible, never blank).
//! * The lazily loaded Workers Studio uses an explicit authored-UI catalogue in
//!   `js/workers-locales.js`, following the same `<html lang>` without remounting the editor.
//! * The active language is a signal in an [`I18n`] context. Call [`t`], [`tf`], [`tn`] (or the
//!   `tx!` / `tp!` macros) inside a view closure or as a view child and the text updates the
//!   moment the language changes. No reload.
//! * SSR and hydration agree because the server picks the language once per request
//!   (cookie, then `Accept-Language`, then English), writes it to `<html lang>`, and the browser
//!   reads the same attribute before hydrating. See [`initial_lang`].
//! * The choice is stored in a plain cookie (`flarearc_lang`, no sensitive data). It has nothing to
//!   do with the OAuth session or the token vault.
//! * Texts produced by the server in English (validation messages, deploy steps, preflight and
//!   diagnostic details) stay language neutral on the wire. The UI maps them to the active
//!   language with [`srv`]: each English message is registered under a `srv.*` key (its English
//!   text is also the pattern, `{name}` marks a variable part). Anything that does not match,
//!   such as an error text returned by Cloudflare, is shown unchanged.
//!
//! # Adding a language
//! 1. Add a variant to [`Lang`] and fill in `code`, `short`, `native_name`, `plural`, number and
//!    date helpers (the compiler lists every `match` that needs the new arm).
//! 2. Copy `locales/en` to `locales/<code>`, translate the values (keep keys and `{placeholders}`)
//!    and register it in `locales/mod.rs`.
//! 3. If the language needs glyphs the bundled fonts lack, add a font subset in
//!    `style/main.css` and `scripts/copy-assets.mjs`.
//!
//! No component changes are needed. The switcher lists `Lang::ALL`.

pub mod locales;

use crate::model::AppError;
use leptos::prelude::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

/// Name of the cookie that remembers the language. Holds `en` or `vi`, nothing else.
pub const COOKIE_NAME: &str = "flarearc_lang";

// ------------------------------------------------------------------ languages

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Lang {
    #[default]
    En,
    Vi,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Vi];

    /// BCP 47 primary tag, used for `<html lang>` and the cookie.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Vi => "vi",
        }
    }

    /// Two letter label for compact switchers.
    pub fn short(self) -> &'static str {
        match self {
            Lang::En => "EN",
            Lang::Vi => "VI",
        }
    }

    /// The language's own name, shown in the switcher whatever the current language is.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Vi => "Tiếng Việt",
        }
    }

    fn index(self) -> usize {
        self as usize
    }

    /// `vi`, `vi-VN`, `VI_vn` all give `Vi`. Unsupported tags give `None`.
    pub fn parse(tag: &str) -> Option<Lang> {
        let primary = tag
            .trim()
            .split(|c| c == '-' || c == '_')
            .next()?
            .to_ascii_lowercase();
        Lang::ALL.into_iter().find(|l| l.code() == primary)
    }

    /// CLDR plural category used as the key suffix (`.one`, `.other`).
    pub fn plural(self, n: u64) -> &'static str {
        match self {
            Lang::En => {
                if n == 1 {
                    "one"
                } else {
                    "other"
                }
            }
            Lang::Vi => "other",
        }
    }

    fn thousands_sep(self) -> &'static str {
        match self {
            Lang::En => ",",
            Lang::Vi => ".",
        }
    }

    fn months_short(self) -> [&'static str; 12] {
        match self {
            Lang::En => [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ],
            Lang::Vi => [
                "thg 1", "thg 2", "thg 3", "thg 4", "thg 5", "thg 6", "thg 7", "thg 8", "thg 9",
                "thg 10", "thg 11", "thg 12",
            ],
        }
    }
}

/// Value of the language cookie inside a `Cookie` request header.
pub fn from_cookie_header(header: &str) -> Option<Lang> {
    header
        .split(';')
        .filter_map(|p| p.trim().split_once('='))
        .find(|(k, _)| *k == COOKIE_NAME)
        .and_then(|(_, v)| Lang::parse(v))
}

/// Best supported language of an `Accept-Language` header (highest `q`, then first listed).
pub fn from_accept_language(header: &str) -> Option<Lang> {
    let mut found: Vec<(f32, usize, Lang)> = Vec::new();
    for (i, part) in header.split(',').enumerate() {
        let mut bits = part.trim().split(';');
        let tag = bits.next().unwrap_or("").trim();
        if tag.is_empty() || tag == "*" {
            continue;
        }
        let q = bits
            .find_map(|p| {
                p.trim()
                    .strip_prefix("q=")
                    .and_then(|v| v.trim().parse::<f32>().ok())
            })
            .unwrap_or(1.0);
        if q <= 0.0 {
            continue;
        }
        if let Some(l) = Lang::parse(tag) {
            found.push((q, i, l));
        }
    }
    found.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.1.cmp(&b.1))
    });
    found.first().map(|f| f.2)
}

/// The language order of the product: saved choice, then browser, then English.
pub fn choose(cookie: Option<&str>, accept_language: Option<&str>) -> Lang {
    cookie
        .and_then(from_cookie_header)
        .or_else(|| accept_language.and_then(from_accept_language))
        .unwrap_or_default()
}

/// Language for the first render. Server: from the request. Browser: from `<html lang>`, which the
/// server wrote, so hydration sees exactly what was rendered.
#[cfg(feature = "ssr")]
pub fn initial_lang() -> Lang {
    use_context::<http::request::Parts>()
        .map(|p| {
            let header = |name: http::header::HeaderName| {
                p.headers
                    .get(name)
                    .and_then(|v| v.to_str().ok())
                    .map(str::to_owned)
            };
            choose(
                header(http::header::COOKIE).as_deref(),
                header(http::header::ACCEPT_LANGUAGE).as_deref(),
            )
        })
        .unwrap_or_default()
}

#[cfg(all(feature = "hydrate", not(feature = "ssr")))]
pub fn initial_lang() -> Lang {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
        .and_then(|e| e.get_attribute("lang"))
        .and_then(|l| Lang::parse(&l))
        .unwrap_or_default()
}

#[cfg(not(any(feature = "ssr", feature = "hydrate")))]
pub fn initial_lang() -> Lang {
    Lang::default()
}

// ------------------------------------------------------------------ context

/// Language mirror for code that runs outside a reactive owner (event handlers in the browser).
static CLIENT_LANG: AtomicU8 = AtomicU8::new(0);

#[derive(Clone, Copy)]
pub struct I18n {
    pub lang: RwSignal<Lang>,
}

impl I18n {
    /// Switches the whole interface now and remembers the choice in the cookie.
    pub fn set(&self, lang: Lang) {
        self.lang.set(lang);
        persist(lang);
    }
}

/// Provides the language context. Call once, at the top of `App`.
pub fn provide_i18n() {
    let lang = initial_lang();
    #[cfg(feature = "hydrate")]
    CLIENT_LANG.store(lang as u8, Ordering::Relaxed);
    provide_context(I18n {
        lang: RwSignal::new(lang),
    });
}

pub fn use_i18n() -> I18n {
    expect_context::<I18n>()
}

/// Current language. Inside a view closure or effect this subscribes to language changes.
pub fn current() -> Lang {
    match use_context::<I18n>() {
        Some(i) => i.lang.get(),
        None => {
            let idx = CLIENT_LANG.load(Ordering::Relaxed) as usize;
            Lang::ALL.get(idx).copied().unwrap_or_default()
        }
    }
}

#[cfg(feature = "hydrate")]
fn persist(lang: Lang) {
    use wasm_bindgen::JsValue;
    CLIENT_LANG.store(lang as u8, Ordering::Relaxed);
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(doc) = window.document() else {
        return;
    };
    if let Some(el) = doc.document_element() {
        let _ = el.set_attribute("lang", lang.code());
    }
    let secure = window
        .location()
        .protocol()
        .map(|p| p == "https:")
        .unwrap_or(false);
    let cookie = format!(
        "{COOKIE_NAME}={}; Path=/; Max-Age=31536000; SameSite=Lax{}",
        lang.code(),
        if secure { "; Secure" } else { "" }
    );
    let _ = js_sys::Reflect::set(
        doc.as_ref(),
        &JsValue::from_str("cookie"),
        &JsValue::from_str(&cookie),
    );
}
#[cfg(not(feature = "hydrate"))]
fn persist(_lang: Lang) {}

// ------------------------------------------------------------------ catalogue

type Dict = HashMap<&'static str, &'static str>;

fn dicts() -> &'static Vec<Dict> {
    static DICTS: OnceLock<Vec<Dict>> = OnceLock::new();
    DICTS.get_or_init(|| {
        Lang::ALL
            .iter()
            .map(|l| {
                locales::entries(*l)
                    .iter()
                    .flat_map(|area| area.iter().copied())
                    .collect()
            })
            .collect()
    })
}

fn find(lang: Lang, key: &str) -> Option<&'static str> {
    let d = dicts();
    d[lang.index()]
        .get(key)
        .or_else(|| d[Lang::default().index()].get(key))
        .copied()
}

/// Text for `key` in `lang`: that language, else English, else the key itself.
pub fn lookup(lang: Lang, key: &'static str) -> &'static str {
    find(lang, key).unwrap_or(key)
}

/// Replaces `{name}` with the matching argument. Unknown names are left as written.
pub fn interpolate(tpl: &str, args: &[(&str, String)]) -> String {
    if args.is_empty() || !tpl.contains('{') {
        return tpl.to_string();
    }
    let mut out = String::with_capacity(tpl.len() + 16);
    let mut rest = tpl;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('}') {
            Some(end) => {
                let name = &after[..end];
                match args.iter().find(|(k, _)| *k == name) {
                    Some((_, v)) => out.push_str(v),
                    None => {
                        out.push('{');
                        out.push_str(name);
                        out.push('}');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push_str(&rest[start..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// Text in the current language, as a `String`. Use inside a closure so it stays reactive.
pub fn ts(key: &'static str) -> String {
    lookup(current(), key).to_string()
}

/// Reactive text. `{t("key")}` as a view child, or `title=t("key")` / `aria-label=t("key")` as an
/// attribute or a `Signal<String>` prop, follows the language with no extra code.
pub fn t(key: &'static str) -> impl Fn() -> String + Clone + Send + Sync + 'static {
    move || ts(key)
}

/// Label for a raw value that the logic keeps in English (`"healthy"`, `"allow"`). Looks up
/// `"{prefix}.{value}"` and returns `value` unchanged when no label exists. Never use the result
/// as the value sent to Cloudflare.
pub fn td(prefix: &str, value: &str) -> String {
    find(current(), &format!("{prefix}.{value}"))
        .map(str::to_string)
        .unwrap_or_else(|| value.to_string())
}

/// Text with `{name}` variables. Prefer the `tx!` macro.
pub fn tf(key: &'static str, args: &[(&str, String)]) -> String {
    interpolate(lookup(current(), key), args)
}

/// Text with a count. Picks `key.one` or `key.other` by the language's plural rule and adds `{n}`
/// (formatted for the language). Prefer the `tp!` macro.
pub fn tn(key: &'static str, n: u64, args: &[(&str, String)]) -> String {
    let lang = current();
    let cat = lang.plural(n);
    let tpl = find(lang, &format!("{key}.{cat}"))
        .or_else(|| find(lang, &format!("{key}.other")))
        .or_else(|| find(lang, key))
        .unwrap_or(key);
    let mut all: Vec<(&str, String)> = Vec::with_capacity(args.len() + 1);
    all.push(("n", fmt_num(n)));
    all.extend(args.iter().map(|(k, v)| (*k, v.clone())));
    interpolate(tpl, &all)
}

/// `tx!("key", name = value, other = value)`: interpolated text in the current language.
#[macro_export]
macro_rules! tx {
    ($key:expr $(, $k:ident = $v:expr)* $(,)?) => {
        $crate::i18n::tf($key, &[$((stringify!($k), ($v).to_string())),*])
    };
}

/// `tp!("key", count, name = value)`: text with a count. `{n}` is filled in for you.
#[macro_export]
macro_rules! tp {
    ($key:expr, $n:expr $(, $k:ident = $v:expr)* $(,)?) => {
        $crate::i18n::tn($key, ($n) as u64, &[$((stringify!($k), ($v).to_string())),*])
    };
}

// ------------------------------------------------------------------ numbers and dates

/// `1234567` -> `1,234,567` (English) or `1.234.567` (Vietnamese).
pub fn fmt_num(n: u64) -> String {
    let sep = current().thousands_sep();
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push_str(sep);
        }
        out.push(c);
    }
    out
}

/// `2026-11-29T08:12:44.1Z` -> `29 Nov 2026, 08:12 UTC` (English) or `08:12 29/11/2026 UTC`.
/// Unknown shapes come back unchanged.
pub fn fmt_datetime(iso: &str) -> String {
    let b = iso.as_bytes();
    if b.len() < 16 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' {
        return iso.to_string();
    }
    let (Some(year), Some(mm), Some(dd), Some(hm)) = (
        iso.get(0..4),
        iso.get(5..7),
        iso.get(8..10),
        iso.get(11..16),
    ) else {
        return iso.to_string();
    };
    let month = match mm.parse::<usize>() {
        Ok(m) if (1..=12).contains(&m) => m,
        _ => return iso.to_string(),
    };
    let lang = current();
    match lang {
        Lang::En => {
            let day = dd.trim_start_matches('0');
            format!("{day} {} {year}, {hm} UTC", lang.months_short()[month - 1])
        }
        Lang::Vi => format!("{hm} {dd}/{mm}/{year} UTC"),
    }
}

// ------------------------------------------------------------------ server texts

struct Tpl {
    key: &'static str,
    /// Literal pieces around the variables: `parts.len() == names.len() + 1`.
    parts: Vec<&'static str>,
    names: Vec<&'static str>,
    literal_len: usize,
}

struct SrvIndex {
    exact: HashMap<&'static str, &'static str>,
    patterns: Vec<Tpl>,
}

fn parse_tpl(key: &'static str, text: &'static str) -> Tpl {
    let mut parts = Vec::new();
    let mut names = Vec::new();
    let mut rest = text;
    loop {
        match rest
            .find('{')
            .and_then(|s| rest[s + 1..].find('}').map(|e| (s, s + 1 + e)))
        {
            Some((s, e)) => {
                parts.push(&rest[..s]);
                names.push(&rest[s + 1..e]);
                rest = &rest[e + 1..];
            }
            None => {
                parts.push(rest);
                break;
            }
        }
    }
    let literal_len = parts.iter().map(|p| p.len()).sum();
    Tpl {
        key,
        parts,
        names,
        literal_len,
    }
}

fn srv_index() -> &'static SrvIndex {
    static INDEX: OnceLock<SrvIndex> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut exact = HashMap::new();
        let mut patterns = Vec::new();
        for area in locales::entries(Lang::En) {
            for (key, text) in area.iter() {
                if !key.starts_with("srv.") {
                    continue;
                }
                let (key, text): (&'static str, &'static str) = (*key, *text);
                let tpl = parse_tpl(key, text);
                if tpl.names.is_empty() {
                    exact.insert(text, key);
                } else {
                    patterns.push(tpl);
                }
            }
        }
        // Most specific first: the template with the most fixed text wins.
        patterns.sort_by(|a, b| b.literal_len.cmp(&a.literal_len));
        SrvIndex { exact, patterns }
    })
}

fn match_tpl(t: &Tpl, s: &str) -> Option<Vec<(&'static str, String)>> {
    let first = t.parts[0];
    if !s.starts_with(first) {
        return None;
    }
    let mut rest = &s[first.len()..];
    let mut caps = Vec::with_capacity(t.names.len());
    let count = t.names.len();
    for (i, name) in t.names.iter().enumerate() {
        let lit = t.parts[i + 1];
        if i + 1 == count {
            if !rest.ends_with(lit) {
                return None;
            }
            caps.push((*name, rest[..rest.len() - lit.len()].to_string()));
            rest = "";
        } else {
            if lit.is_empty() {
                return None;
            }
            let pos = rest.find(lit)?;
            caps.push((*name, rest[..pos].to_string()));
            rest = &rest[pos + lit.len()..];
        }
    }
    rest.is_empty().then_some(caps)
}

/// Translates a message the server wrote in English. English is returned as is. Messages with no
/// catalogue entry (for example text returned by Cloudflare) are returned unchanged.
pub fn srv(msg: &str) -> String {
    srv_in(current(), msg)
}

pub fn srv_in(lang: Lang, msg: &str) -> String {
    if lang == Lang::En {
        return msg.to_string();
    }
    let idx = srv_index();
    if let Some(key) = idx.exact.get(msg) {
        return lookup(lang, *key).to_string();
    }
    for tpl in &idx.patterns {
        if let Some(caps) = match_tpl(tpl, msg) {
            return interpolate(lookup(lang, tpl.key), &caps);
        }
    }
    msg.to_string()
}

/// User-facing text of a server function error, in the current language. The `Display` impl stays
/// English for logs. Variable parts that come from Cloudflare are never translated.
pub fn error_text(e: &AppError) -> String {
    match e {
        AppError::Unauthenticated => ts("err.unauthenticated"),
        AppError::Forbidden(m) => tx!("err.forbidden", detail = srv(m)),
        AppError::NotFound(m) => tx!("err.not_found", detail = srv(m)),
        AppError::RateLimited(s) => tx!("err.rate_limited", s = s),
        AppError::Invalid(m)
        | AppError::Conflict(m)
        | AppError::Upstream(m)
        | AppError::Internal(m) => srv(m),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_language_tags() {
        assert_eq!(Lang::parse("vi"), Some(Lang::Vi));
        assert_eq!(Lang::parse("vi-VN"), Some(Lang::Vi));
        assert_eq!(Lang::parse("EN_us"), Some(Lang::En));
        assert_eq!(Lang::parse("fr"), None);
        assert_eq!(Lang::parse(""), None);
    }

    #[test]
    fn picks_language_in_order() {
        assert_eq!(choose(Some("a=b; flarearc_lang=vi"), Some("en")), Lang::Vi);
        assert_eq!(choose(None, Some("fr;q=0.9, vi;q=0.8")), Lang::Vi);
        assert_eq!(choose(None, Some("vi;q=0.5, en;q=0.9")), Lang::En);
        assert_eq!(choose(Some("flarearc_lang=xx"), Some("vi")), Lang::Vi);
        assert_eq!(choose(None, None), Lang::En);
        assert_eq!(choose(None, Some("*")), Lang::En);
    }

    #[test]
    fn interpolates_variables() {
        let a = [("n", "3".to_string()), ("name", "web".to_string())];
        assert_eq!(
            interpolate("{n} tunnels for {name}", &a),
            "3 tunnels for web"
        );
        assert_eq!(interpolate("keep {unknown}", &a), "keep {unknown}");
        assert_eq!(interpolate("open { brace", &a), "open { brace");
    }

    #[test]
    fn formats_numbers_and_dates_for_default_language() {
        assert_eq!(fmt_num(1234567), "1,234,567");
        assert_eq!(fmt_num(12), "12");
        assert_eq!(
            fmt_datetime("2026-11-29T08:12:44Z"),
            "29 Nov 2026, 08:12 UTC"
        );
        assert_eq!(fmt_datetime("soon"), "soon");
    }

    #[test]
    fn matches_server_templates() {
        let t = parse_tpl("k", "Port {port} is not allowed for {host}.");
        let caps = match_tpl(&t, "Port 22 is not allowed for a.b.").unwrap();
        assert_eq!(caps[0], ("port", "22".to_string()));
        assert_eq!(caps[1], ("host", "a.b".to_string()));
        assert!(match_tpl(&t, "Port 22 is fine.").is_none());
    }

    #[test]
    fn every_key_exists_in_every_language_with_the_same_variables() {
        fn vars(s: &str) -> Vec<String> {
            let t = parse_tpl("", Box::leak(s.to_string().into_boxed_str()));
            let mut v: Vec<String> = t.names.iter().map(|n| n.to_string()).collect();
            v.sort();
            v
        }
        let en = &dicts()[Lang::En.index()];
        for lang in Lang::ALL {
            let d = &dicts()[lang.index()];
            for (key, text) in en.iter() {
                let other = d
                    .get(key)
                    .unwrap_or_else(|| panic!("{} missing key {key}", lang.code()));
                assert_eq!(
                    vars(text),
                    vars(other),
                    "variables differ for {key} in {}",
                    lang.code()
                );
            }
            for key in d.keys() {
                assert!(
                    en.contains_key(key),
                    "{} has unknown key {key}",
                    lang.code()
                );
            }
        }
    }
}
