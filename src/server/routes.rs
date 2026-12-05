//! Axum router: pages (SSR), server functions, OAuth routes, WebSocket, security headers.

use super::{auth, mcp, ssh, AppState};
use crate::app::{shell, App};
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, FromRef, Request, State};
use axum::http::{header, HeaderName, HeaderValue, Method, StatusCode};
use axum::middleware::{from_fn_with_state, Next};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::Router;
use leptos::prelude::*;
use leptos_axum::{
    file_and_error_handler_with_context, generate_route_list, handle_server_fns_with_context,
    LeptosRoutes,
};
use std::time::{Duration, Instant};
use tower_http::compression::CompressionLayer;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::TraceLayer;
use tower_sessions::cookie::SameSite;
use tower_sessions::{Expiry, MemoryStore, Session, SessionManagerLayer};

#[derive(Clone)]
pub struct RouterState {
    pub leptos: LeptosOptions,
    pub app: AppState,
}

impl FromRef<RouterState> for LeptosOptions {
    fn from_ref(s: &RouterState) -> Self {
        s.leptos.clone()
    }
}

impl FromRef<RouterState> for AppState {
    fn from_ref(s: &RouterState) -> Self {
        s.app.clone()
    }
}

const STATIC_PREFIXES: [&str; 7] = [
    "/pkg/", "/js/", "/fonts/", "/assets/", "/vendor/", "/img/", "/favicon",
];

fn is_static(path: &str) -> bool {
    STATIC_PREFIXES.iter().any(|p| path.starts_with(p))
        || matches!(path, "/robots.txt" | "/share.jpg" | "/app.css")
}

/// Every state-changing request must come from this app's own origin.
pub async fn origin_check(State(app): State<AppState>, req: Request, next: Next) -> Response {
    if !matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS) {
        let origin = req
            .headers()
            .get(header::ORIGIN)
            .and_then(|v| v.to_str().ok());
        let native_oauth = matches!(
            req.uri().path(),
            "/mcp" | "/mcp/oauth/token" | "/mcp/oauth/register" | "/mcp/oauth/revoke"
        );
        let ok = if native_oauth {
            origin.is_none_or(|o| o == app.cfg.app_origin)
        } else {
            origin.is_some_and(|o| o == app.cfg.app_origin)
        };
        if !ok {
            return (StatusCode::FORBIDDEN, "Cross-origin request refused.").into_response();
        }
    }
    next.run(req).await
}

/// Pages need a signed-in session; the login page sends signed-in users to the dashboard.
pub async fn page_guard(
    State(app): State<AppState>,
    session: Session,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();
    if is_static(&path)
        || path.starts_with("/auth/")
        || path.starts_with("/api/")
        || path.starts_with("/ws/")
        || path == "/mcp"
        || path.starts_with("/.well-known/")
        || path.starts_with("/mcp/oauth/")
        || path == "/healthz"
        || path.starts_with("/dev/")
        || path.starts_with("/__fixture")
    {
        return next.run(req).await;
    }
    let authed = session
        .id()
        .and_then(|i| app.vault.get(&i.to_string(), Instant::now()))
        .is_some_and(|e| e.authed.load(std::sync::atomic::Ordering::SeqCst));
    match (path.as_str(), authed) {
        ("/login", true) => Redirect::to("/").into_response(),
        ("/login", false) => next.run(req).await,
        (_, true) => next.run(req).await,
        (_, false) => Redirect::to("/login").into_response(),
    }
}

/// Dynamic responses are private and never cached; static files get a short public cache.
pub async fn cache_headers(req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    let stat = is_static(&path);
    // The WASM and JS must always match the HTML the server renders, so they are revalidated on
    // every load (cheap 304 when unchanged). Fonts and images may be cached.
    let code = path.starts_with("/pkg/")
        || path.starts_with("/js/")
        || path.starts_with("/vendor/")
        || path == "/app.css";
    let mut res = next.run(req).await;
    let v = if code {
        "no-cache"
    } else if stat {
        "public, max-age=3600"
    } else {
        "private, no-store"
    };
    res.headers_mut()
        .entry(header::CACHE_CONTROL)
        .or_insert(HeaderValue::from_static(v));
    res
}

async fn server_fn_handler(State(s): State<RouterState>, req: Request<Body>) -> impl IntoResponse {
    handle_server_fns_with_context(
        {
            let app = s.app.clone();
            move || provide_context(app.clone())
        },
        req,
    )
    .await
}

pub(super) fn content_security_policy(origin: &str, form_target: Option<&str>) -> String {
    let ws = origin.replacen("http", "ws", 1);
    let form_target = form_target
        .map(|target| format!(" {target}"))
        .unwrap_or_default();
    format!("frame-ancestors 'none'; base-uri 'self'; form-action 'self' {origin}{form_target}; object-src 'none'; connect-src 'self' {ws} https:")
}

fn security_headers(app: Router<RouterState>, origin: &str) -> Router<RouterState> {
    // Per-request script nonce is added by the page itself (see app::shell); these cover the rest.
    let csp = content_security_policy(origin, None);
    let set = |n: &'static str, v: String| {
        SetResponseHeaderLayer::overriding(
            HeaderName::from_static(n),
            HeaderValue::from_str(&v).expect("static header"),
        )
    };
    app.layer(SetResponseHeaderLayer::if_not_present(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_str(&csp).expect("static header"),
    ))
    .layer(set("x-content-type-options", "nosniff".into()))
    .layer(set("x-frame-options", "DENY".into()))
    .layer(set("referrer-policy", "same-origin".into()))
    .layer(set(
        "permissions-policy",
        "camera=(), microphone=(), geolocation=(), payment=()".into(),
    ))
    .layer(set("cross-origin-opener-policy", "same-origin".into()))
}

pub fn build(app: AppState, leptos: LeptosOptions) -> Router {
    let state = RouterState {
        leptos: leptos.clone(),
        app: app.clone(),
    };
    let routes = generate_route_list(App);
    let ctx = {
        let app = app.clone();
        move || provide_context(app.clone())
    };

    let store = MemoryStore::default();
    let idle = time::Duration::seconds(app.cfg.idle_ttl.as_secs() as i64);
    let sessions = SessionManagerLayer::new(store)
        .with_name(if app.cfg.cookie_secure {
            "__Host-flarearc"
        } else {
            "flarearc_sid"
        })
        .with_secure(app.cfg.cookie_secure)
        .with_http_only(true)
        .with_same_site(SameSite::Lax)
        .with_path("/")
        .with_expiry(Expiry::OnInactivity(idle));

    let mut router: Router<RouterState> = Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/auth/login", get(auth::login))
        .route("/auth/callback", get(auth::callback))
        .route("/auth/logout", post(auth::logout))
        .route(
            "/.well-known/oauth-authorization-server",
            get(mcp::metadata),
        )
        .route(
            "/.well-known/oauth-protected-resource",
            get(mcp::protected_metadata),
        )
        .route(
            "/.well-known/oauth-protected-resource/mcp",
            get(mcp::protected_metadata),
        )
        .route(
            "/mcp/oauth/register",
            post(mcp::register).layer(DefaultBodyLimit::max(64 * 1024)),
        )
        .route("/mcp/oauth/authorize", get(mcp::authorize))
        .route(
            "/mcp/oauth/consent",
            post(mcp::consent).layer(DefaultBodyLimit::max(32 * 1024)),
        )
        .route(
            "/mcp/oauth/token",
            post(mcp::token).layer(DefaultBodyLimit::max(32 * 1024)),
        )
        .route(
            "/mcp/oauth/revoke",
            post(mcp::revoke).layer(DefaultBodyLimit::max(16 * 1024)),
        )
        .route("/mcp", axum::routing::any(mcp::transport))
        .route("/ws/ssh", get(ssh::upgrade))
        .route(
            "/api/workers/studio",
            post(super::workers::handle).layer(DefaultBodyLimit::max(48 * 1024 * 1024)),
        )
        .route("/ws/workers", get(super::workers::tail_upgrade))
        // The composer accepts base64-encoded attachments. Apply the larger body limit to the
        // entire API catch-all so the mail_send server function (registered by Leptos) can
        // receive up to 26 MiB. Other server functions only send small JSON payloads.
        .route(
            "/api/{*fn_name}",
            post(server_fn_handler).layer(DefaultBodyLimit::max(26 * 1024 * 1024)),
        )
        .leptos_routes_with_context(&state, routes, ctx.clone(), {
            let o = leptos.clone();
            move || shell(o.clone())
        });

    #[cfg(feature = "dev-fixture")]
    if app.cfg.dev_fixture {
        router = super::fixture::mount(router);
    }

    let router = router.fallback(file_and_error_handler_with_context::<RouterState, _>(
        ctx, shell,
    ));
    let router = security_headers(router, &app.cfg.app_origin);
    router
        .layer(from_fn_with_state(app.clone(), page_guard))
        .layer(from_fn_with_state(app.clone(), origin_check))
        .layer(sessions)
        .layer(axum::middleware::from_fn(cache_headers))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http().make_span_with(
            |r: &Request| tracing::info_span!("http", method = %r.method(), path = %r.uri().path()),
        ))
        .with_state(state)
}

/// Background janitor: drops expired sessions and stops their terminals.
pub fn spawn_cleanup(app: AppState) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(60));
        loop {
            tick.tick().await;
            for e in app.vault.purge(Instant::now()) {
                e.kill().await;
            }
        }
    });
}
