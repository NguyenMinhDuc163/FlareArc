//! Server-only code. Nothing in here is compiled into the WASM bundle.

pub mod auth;
pub mod cf;
pub mod config;
pub mod d1;
pub mod drive;
pub mod guard;
pub mod mcp;
pub mod ops;
pub mod readiness;
pub mod routes;
pub mod ssh;
pub mod vault;
pub mod workers;

#[cfg(feature = "dev-fixture")]
pub mod fixture;

use std::sync::Arc;

pub use config::Config;
pub use vault::Vault;

/// Shared application state. Holds pools and per-session maps, never a global credential.
#[derive(Clone)]
pub struct AppState(pub Arc<Inner>);

pub struct Inner {
    pub cfg: Config,
    pub http: reqwest::Client,
    pub cf: cf::Cf,
    pub vault: Vault,
    pub ssh: ssh::SshHub,
    /// In-process mutation keys for Remote Access. The Cloudflare read-back checks remain the
    /// authority across restarts or multiple FlareArc instances.
    pub remote_mutations: std::sync::Mutex<std::collections::HashSet<String>>,
    /// In-flight Mail mutations keyed by session/account/action. No message content is stored.
    pub mail_mutations: std::sync::Mutex<std::collections::HashSet<String>>,
    pub mcp: mcp::McpState,
    pub workers: workers::StudioState,
}

impl std::ops::Deref for AppState {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.0
    }
}

impl AppState {
    pub fn new(cfg: Config) -> Result<Self, String> {
        let http = reqwest::Client::builder()
            .user_agent(format!("FlareArc/{}", crate::version::current()))
            .timeout(std::time::Duration::from_secs(30))
            .connect_timeout(std::time::Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .pool_idle_timeout(std::time::Duration::from_secs(60))
            .build()
            .map_err(|e| format!("http client: {e}"))?;
        let cf = cf::Cf::new(http.clone(), cfg.api_base.clone());
        let vault = Vault::new(cfg.idle_ttl, cfg.absolute_ttl);
        Ok(AppState(Arc::new(Inner {
            cfg,
            http,
            cf,
            vault,
            ssh: ssh::SshHub::default(),
            remote_mutations: std::sync::Mutex::new(std::collections::HashSet::new()),
            mail_mutations: std::sync::Mutex::new(std::collections::HashSet::new()),
            mcp: mcp::McpState::new(),
            workers: workers::StudioState::default(),
        })))
    }
}
