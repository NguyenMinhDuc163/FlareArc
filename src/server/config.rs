//! Environment configuration. Secrets stay in `SecretString`, never in Debug or logs.

use secrecy::SecretString;
use std::time::Duration;

#[derive(Clone)]
pub struct Config {
    pub client_id: String,
    pub client_secret: SecretString,
    pub redirect_uri: String,
    pub scopes: Vec<String>,
    pub optional_scopes: Vec<String>,
    /// Explicit optional subset for Studio; never implicitly requests token-provisioning scopes.
    pub workers_scopes: Vec<String>,
    pub app_origin: String,
    pub cookie_secure: bool,
    pub idle_ttl: Duration,
    pub absolute_ttl: Duration,
    pub ssh_targets: Vec<SshTarget>,
    pub known_hosts: Option<String>,
    pub api_base: String,
    pub auth_url: String,
    pub token_url: String,
    pub revoke_url: String,
    pub dev_fixture: bool,
    /// Public MCP transport is an explicit operator opt-in.
    pub mcp_enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SshTarget {
    pub account: String,
    pub host: String,
    pub port: u16,
}

impl SshTarget {
    pub fn label(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("client_id", &self.client_id)
            .field("app_origin", &self.app_origin)
            .finish_non_exhaustive()
    }
}

pub const CF_API: &str = "https://api.cloudflare.com/client/v4";
pub const CF_AUTH: &str = "https://dash.cloudflare.com/oauth2/auth";
pub const CF_TOKEN: &str = "https://dash.cloudflare.com/oauth2/token";
pub const CF_REVOKE: &str = "https://dash.cloudflare.com/oauth2/revoke";

pub fn parse_targets(s: &str) -> Result<Vec<SshTarget>, String> {
    let mut out = Vec::new();
    for raw in s.split(';').map(str::trim).filter(|e| !e.is_empty()) {
        let (account, hp) = raw.split_once('@').ok_or_else(|| {
            format!("SSH target \"{raw}\" must look like <account_id>@<host>:<port>.")
        })?;
        let (host, port) = hp
            .rsplit_once(':')
            .ok_or_else(|| format!("SSH target \"{raw}\" is missing :<port>."))?;
        let port: u16 = port
            .parse()
            .map_err(|_| format!("SSH target \"{raw}\" has an invalid port."))?;
        if port == 0 || host.is_empty() || host.contains(['/', ' ']) {
            return Err(format!("SSH target \"{raw}\" is invalid."));
        }
        if account.len() != 32 || !account.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!(
                "SSH target \"{raw}\" needs a 32-character Cloudflare account id."
            ));
        }
        let host = host.trim_matches(['[', ']']).to_string();
        out.push(SshTarget {
            account: account.to_ascii_lowercase(),
            host,
            port,
        });
    }
    Ok(out)
}

fn is_loopback_origin(origin: &str) -> bool {
    let host = origin
        .trim_start_matches("http://")
        .split(['/', ':'])
        .next()
        .unwrap_or("");
    matches!(host, "localhost" | "127.0.0.1" | "[::1]")
}

/// Normalises `https://host[:port]`. Rejects paths, and plain http for non-loopback hosts.
pub fn parse_origin(origin: &str) -> Result<(String, bool), String> {
    let o = origin.trim().trim_end_matches('/').to_string();
    let secure = o.starts_with("https://");
    if !secure && !(o.starts_with("http://") && is_loopback_origin(&o)) {
        return Err("APP_ORIGIN must be https://... (plain http is only accepted for localhost development).".into());
    }
    if o.matches('/').count() != 2 {
        return Err(
            "APP_ORIGIN must be an origin without a path, such as https://manager.example.com."
                .into(),
        );
    }
    Ok((o, secure))
}

fn var(k: &str) -> Option<String> {
    std::env::var(k)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn hours(k: &str, default: u64) -> Result<Duration, String> {
    match var(k) {
        None => Ok(Duration::from_secs(default * 3600)),
        Some(v) => v
            .parse::<u64>()
            .ok()
            .filter(|h| *h > 0 && *h <= 24 * 30)
            .map(|h| Duration::from_secs(h * 3600))
            .ok_or_else(|| format!("{k} must be a number of hours between 1 and 720.")),
    }
}

impl Config {
    pub fn from_env() -> Result<Config, String> {
        let need = |k: &str| var(k).ok_or_else(|| format!("{k} is required. See .env.example."));
        let (app_origin, cookie_secure) = parse_origin(&need("APP_ORIGIN")?)?;
        let redirect_uri = need("CF_OAUTH_REDIRECT_URI")?;
        if !redirect_uri.starts_with(&app_origin) || !redirect_uri.ends_with("/auth/callback") {
            return Err(
                "CF_OAUTH_REDIRECT_URI must be APP_ORIGIN followed by /auth/callback.".into(),
            );
        }
        let mut scopes: Vec<String> = need("CF_OAUTH_SCOPES")?
            .split_whitespace()
            .map(str::to_string)
            .collect();
        // Default to account-api-tokens.write; set CF_OAUTH_OPTIONAL_SCOPES= (empty) to disable.
        let optional_scopes: Vec<String> = std::env::var("CF_OAUTH_OPTIONAL_SCOPES")
            .unwrap_or_else(|_| "account-api-tokens.write".to_string())
            .split_whitespace()
            .map(str::to_string)
            .collect();
        let workers_scopes: Vec<String> = var("CF_OAUTH_WORKERS_SCOPES")
            .unwrap_or_default()
            .split_whitespace()
            .map(str::to_string)
            .collect();
        if workers_scopes
            .iter()
            .any(|scope| !optional_scopes.contains(scope) && !scopes.contains(scope))
        {
            return Err("CF_OAUTH_WORKERS_SCOPES must be a registered subset of CF_OAUTH_SCOPES/CF_OAUTH_OPTIONAL_SCOPES.".into());
        }
        scopes.retain(|scope| !optional_scopes.contains(scope));
        if !scopes.iter().any(|s| s == "offline_access") {
            scopes.push("offline_access".into());
        }
        let dev_fixture =
            cfg!(feature = "dev-fixture") && var("FLAREARC_DEV_FIXTURE").as_deref() == Some("1");
        if dev_fixture && !is_loopback_origin(&app_origin) {
            return Err("The development fixture only runs on a loopback APP_ORIGIN.".into());
        }
        let known_hosts = var("SSH_KNOWN_HOSTS");
        Ok(Config {
            client_id: need("CF_OAUTH_CLIENT_ID")?,
            client_secret: SecretString::from(need("CF_OAUTH_CLIENT_SECRET")?),
            redirect_uri,
            scopes,
            optional_scopes,
            workers_scopes,
            app_origin,
            cookie_secure,
            idle_ttl: hours("SESSION_IDLE_HOURS", 24)?,
            absolute_ttl: hours("SESSION_ABSOLUTE_HOURS", 168)?,
            ssh_targets: parse_targets(&var("SSH_ALLOWED_TARGETS").unwrap_or_default())?,
            known_hosts,
            api_base: if dev_fixture {
                var("FLAREARC_FIXTURE_API")
                    .unwrap_or_else(|| "http://127.0.0.1:3000/__fixture/client/v4".into())
            } else {
                CF_API.into()
            },
            auth_url: CF_AUTH.into(),
            token_url: CF_TOKEN.into(),
            revoke_url: CF_REVOKE.into(),
            dev_fixture,
            // MCP is enabled by default; set MCP_ENABLED=false (or 0/no) to disable.
            mcp_enabled: !matches!(
                std::env::var("MCP_ENABLED").unwrap_or_default().trim(),
                "0" | "false" | "no"
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ssh_targets() {
        let acc = "0123456789abcdef0123456789abcdef";
        let t = parse_targets(&format!("{acc}@192.168.1.20:22; {acc}@[fd00::1]:2222")).unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!(
            t[0],
            SshTarget {
                account: acc.into(),
                host: "192.168.1.20".into(),
                port: 22
            }
        );
        assert_eq!(t[1].host, "fd00::1");
        assert!(parse_targets("").unwrap().is_empty());
        assert!(parse_targets("nope").is_err());
        assert!(parse_targets(&format!("{acc}@host")).is_err());
        assert!(parse_targets(&format!("{acc}@host:0")).is_err());
        assert!(parse_targets("short@host:22").is_err());
    }

    #[test]
    fn origin_rules() {
        assert_eq!(
            parse_origin("https://m.example.com/").unwrap(),
            ("https://m.example.com".into(), true)
        );
        assert_eq!(
            parse_origin("http://127.0.0.1:3000").unwrap(),
            ("http://127.0.0.1:3000".into(), false)
        );
        assert!(parse_origin("http://m.example.com").is_err());
        assert!(parse_origin("https://m.example.com/app").is_err());
    }
}
