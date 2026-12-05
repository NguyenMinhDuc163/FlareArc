//! Shared UI state, toasts and the few browser calls the app needs. Everything that touches
//! `window` is gated on `hydrate`, so server rendering never reaches the DOM.

use crate::model::*;
use leptos::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    pub id: u32,
    pub ok: bool,
    pub msg: String,
}

/// Provided once the session is known. Pages read the account and CSRF token from here.
#[derive(Clone)]
pub struct AppCtx {
    pub csrf: String,
    pub accounts: Vec<AccountInfo>,
    pub scopes: Vec<String>,
    pub scopes_known: bool,
    pub optional_scopes_granted: bool,
    pub expires_in: u64,
    pub has_refresh: bool,
    pub dev_fixture: bool,
    pub account: RwSignal<String>,
    pub toasts: RwSignal<Vec<Toast>>,
    pub next_toast: RwSignal<u32>,
}

impl AppCtx {
    pub fn new(info: SessionInfo) -> Self {
        let first = info
            .accounts
            .first()
            .map(|a| a.id.clone())
            .unwrap_or_default();
        AppCtx {
            csrf: info.csrf,
            accounts: info.accounts,
            scopes: info.scopes,
            scopes_known: info.scopes_known,
            optional_scopes_granted: info.optional_scopes_granted,
            expires_in: info.expires_in,
            has_refresh: info.has_refresh,
            dev_fixture: info.dev_fixture,
            account: RwSignal::new(first),
            toasts: RwSignal::new(vec![]),
            next_toast: RwSignal::new(1),
        }
    }

    /// The context every server call carries. Reading it inside a resource source makes the
    /// resource reload when the account changes.
    pub fn ctx(&self) -> Ctx {
        Ctx {
            account: self.account.get(),
            csrf: self.csrf.clone(),
        }
    }

    pub fn account_name(&self) -> String {
        let id = self.account.get();
        self.accounts
            .iter()
            .find(|a| a.id == id)
            .map(|a| a.name.clone())
            .unwrap_or_default()
    }

    pub fn toast(&self, ok: bool, msg: impl Into<String>) {
        let id = self.next_toast.get_untracked();
        self.next_toast.set(id + 1);
        self.toasts.update(|t| {
            t.push(Toast {
                id,
                ok,
                msg: msg.into(),
            });
            if t.len() > 4 {
                t.remove(0);
            }
        });
        let toasts = self.toasts;
        later(if ok { 4500 } else { 8000 }, move || {
            toasts.update(|t| t.retain(|x| x.id != id))
        });
    }

    pub fn ok(&self, msg: impl Into<String>) {
        self.toast(true, msg);
    }

    /// Shows a server error. An ended session sends the user back to the login page.
    pub fn fail(&self, e: &AppError) {
        if matches!(e, AppError::Unauthenticated) {
            navigate("/login?e=expired");
        } else {
            self.toast(false, e.text());
        }
    }
}

pub fn use_app() -> AppCtx {
    expect_context::<AppCtx>()
}

/// Copy handle to the session context, so closures can capture it freely.
pub type Ap = StoredValue<AppCtx>;

pub fn use_ap() -> Ap {
    StoredValue::new(use_app())
}

pub trait ApExt {
    fn ctx(&self) -> Ctx;
    fn ok(&self, msg: &str);
    fn toast(&self, ok: bool, msg: &str);
    fn fail(&self, e: &AppError);
    fn account(&self) -> RwSignal<String>;
}

impl ApExt for Ap {
    fn ctx(&self) -> Ctx {
        self.with_value(|a| a.ctx())
    }
    fn ok(&self, msg: &str) {
        self.with_value(|a| a.ok(msg));
    }
    fn toast(&self, ok: bool, msg: &str) {
        self.with_value(|a| a.toast(ok, msg));
    }
    fn fail(&self, e: &AppError) {
        self.with_value(|a| a.fail(e));
    }
    fn account(&self) -> RwSignal<String> {
        self.with_value(|a| a.account)
    }
}

/// Runs one server call with a busy flag: ignores a second click while the first is in flight,
/// reports errors through the toast (or the login redirect), and calls `on_ok` on success.
pub fn run<T, Fut>(app: Ap, busy: RwSignal<bool>, fut: Fut, on_ok: impl FnOnce(T) + 'static)
where
    T: 'static,
    Fut: std::future::Future<Output = Result<T, AppError>> + 'static,
{
    if busy.get_untracked() {
        return;
    }
    busy.set(true);
    leptos::task::spawn_local(async move {
        let result = fut.await;
        if busy.is_disposed() {
            return;
        }
        busy.set(false);
        match result {
            Ok(v) => on_ok(v),
            Err(e) => app.fail(&e),
        }
    });
}

// --------------------------------------------------------------- browser helpers

#[cfg(feature = "hydrate")]
pub fn later(ms: i32, f: impl FnOnce() + 'static) {
    use wasm_bindgen::prelude::*;
    if let Some(w) = web_sys::window() {
        let cb = Closure::once_into_js(f);
        let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), ms);
    }
}
#[cfg(not(feature = "hydrate"))]
pub fn later(_ms: i32, _f: impl FnOnce() + 'static) {}

#[cfg(feature = "hydrate")]
pub fn navigate(path: &str) {
    if let Some(w) = web_sys::window() {
        let _ = w.location().set_href(path);
    }
}
#[cfg(not(feature = "hydrate"))]
pub fn navigate(_path: &str) {}

#[cfg(feature = "hydrate")]
pub fn local_get(key: &str) -> Option<String> {
    web_sys::window()?
        .local_storage()
        .ok()??
        .get_item(key)
        .ok()?
}
#[cfg(not(feature = "hydrate"))]
pub fn local_get(_key: &str) -> Option<String> {
    None
}

#[cfg(feature = "hydrate")]
pub fn local_set(key: &str, value: &str) {
    if let Some(Some(s)) = web_sys::window().and_then(|w| w.local_storage().ok()) {
        let _ = s.set_item(key, value);
    }
}
#[cfg(not(feature = "hydrate"))]
pub fn local_set(_key: &str, _value: &str) {}

#[cfg(feature = "hydrate")]
pub fn set_theme(theme: &str) {
    if let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    {
        let _ = el.set_attribute("data-theme", theme);
    }
    local_set("flarearc.theme", theme);
}
#[cfg(not(feature = "hydrate"))]
pub fn set_theme(_theme: &str) {}

#[cfg(feature = "hydrate")]
pub fn current_theme() -> String {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
        .and_then(|e| e.get_attribute("data-theme"))
        .unwrap_or_else(|| {
            let light = web_sys::window()
                .and_then(|w| {
                    w.match_media("(prefers-color-scheme: light)")
                        .ok()
                        .flatten()
                })
                .map(|m| m.matches())
                .unwrap_or(false);
            if light {
                "light".into()
            } else {
                "dark".into()
            }
        })
}
#[cfg(not(feature = "hydrate"))]
pub fn current_theme() -> String {
    "dark".into()
}

/// Triggers a browser download of `content` as a JSON file named `filename`.
#[cfg(feature = "hydrate")]
pub fn download_json(filename: &str, content: &str) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let arr = js_sys::Array::new();
    arr.push(&JsValue::from_str(content));
    let mut opts = web_sys::BlobPropertyBag::new();
    opts.type_("application/json");
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&arr, &opts) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    let Ok(el) = document.create_element("a") else {
        return;
    };
    let a: web_sys::HtmlAnchorElement = el.unchecked_into();
    a.set_href(&url);
    a.set_download(filename);
    let Some(body) = document.body() else {
        return;
    };
    let _ = body.append_child(&a);
    a.click();
    let _ = body.remove_child(&a);
    let _ = web_sys::Url::revoke_object_url(&url);
}
#[cfg(not(feature = "hydrate"))]
pub fn download_json(_filename: &str, _content: &str) {}

/// Reads the first file from a file-input change event and calls `on_text` with its content.
/// No-op in SSR builds.
#[cfg(feature = "hydrate")]
pub fn spawn_read_file<F>(e: leptos::ev::Event, on_text: F)
where
    F: FnOnce(Result<String, String>) + 'static,
{
    use wasm_bindgen::JsCast;
    let Some(input) = e
        .target()
        .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
    else {
        return;
    };
    let Some(files) = input.files() else { return };
    let Some(file) = files.get(0) else { return };
    let promise = file.text();
    leptos::task::spawn_local(async move {
        match wasm_bindgen_futures::JsFuture::from(promise).await {
            Ok(val) => on_text(
                val.as_string()
                    .ok_or_else(|| "Could not read file as text.".to_string()),
            ),
            Err(_) => on_text(Err("Failed to read file.".to_string())),
        }
    });
}
#[cfg(not(feature = "hydrate"))]
pub fn spawn_read_file<F>(_e: leptos::ev::Event, _on_text: F)
where
    F: FnOnce(Result<String, String>) + 'static,
{
}

/// Copies to the clipboard. Returns immediately; the caller shows its own feedback.
#[cfg(feature = "hydrate")]
pub fn copy_text(text: String) {
    if let Some(w) = web_sys::window() {
        let p = w.navigator().clipboard().write_text(&text);
        wasm_bindgen_futures::spawn_local(async move {
            let _ = wasm_bindgen_futures::JsFuture::from(p).await;
        });
    }
}
#[cfg(not(feature = "hydrate"))]
pub fn copy_text(_text: String) {}

#[cfg(feature = "hydrate")]
pub fn is_online() -> bool {
    web_sys::window()
        .map(|w| w.navigator().on_line())
        .unwrap_or(true)
}

// --------------------------------------------------------------- formatting

/// `2026-11-29T08:12:44.1Z` -> `29 Nov 2026, 08:12 UTC` (English) or `08:12 29/11/2026 UTC`
/// (Vietnamese). Unknown shapes come back unchanged. Call it inside a view closure.
pub fn short_time(iso: &str) -> String {
    crate::i18n::fmt_datetime(iso)
}

pub fn status_tone(status: &str) -> &'static str {
    match status {
        "healthy" | "active" | "allow" => "ok",
        "degraded" | "pending" | "initializing" => "warn",
        "down" | "deny" => "bad",
        _ => "plain",
    }
}

pub fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_iso_times() {
        assert_eq!(
            short_time("2026-11-29T08:12:44.123Z"),
            "29 Nov 2026, 08:12 UTC"
        );
        assert_eq!(short_time("2026-01-05T00:00:00Z"), "5 Jan 2026, 00:00 UTC");
        assert_eq!(short_time("yesterday"), "yesterday");
        assert_eq!(short_time("2026-13-05T00:00:00Z"), "2026-13-05T00:00:00Z");
    }

    #[test]
    fn tones_and_plurals() {
        assert_eq!(status_tone("healthy"), "ok");
        assert_eq!(status_tone("down"), "bad");
        assert_eq!(status_tone("inactive"), "plain");
        assert_eq!(plural(1, "tunnel", "tunnels"), "1 tunnel");
        assert_eq!(plural(0, "tunnel", "tunnels"), "0 tunnels");
    }
}
