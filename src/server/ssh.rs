//! Web SSH: xterm.js <-> Axum WebSocket <-> russh <-> an operator-approved SSH target.
//!
//! The browser never names a host. It sends a target id, and the server resolves it from
//! `SSH_ALLOWED_TARGETS`, checks the session's account, vets the resolved address, and pins the
//! connection to that address. Host keys come from `SSH_KNOWN_HOSTS` or an explicit fingerprint
//! confirmation; there is no accept-all path.

use super::auth::authorize;
use super::config::SshTarget;
use super::vault::MAX_SSH_PER_SESSION;
use super::AppState;
use crate::model::{AccountInfo, SshTargetInfo};
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use russh::client::{self, Handler};
use russh::keys::PublicKeyOrCertificate;
use russh::keys::{decode_secret_key, ssh_key, HashAlg, PrivateKeyWithHashAlg};
use russh::ChannelMsg;
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::Semaphore;
use tower_sessions::Session;
use zeroize::Zeroizing;

pub const MAX_GLOBAL_SESSIONS: usize = 8;
const MAX_CONTROL_BYTES: usize = 64 * 1024;
const MAX_DATA_FRAME: usize = 64 * 1024;
const IDLE_LIMIT: Duration = Duration::from_secs(30 * 60);
const SESSION_LIMIT: Duration = Duration::from_secs(8 * 3600);

pub struct SshHub {
    pub slots: Arc<Semaphore>,
}

impl Default for SshHub {
    fn default() -> Self {
        SshHub {
            slots: Arc::new(Semaphore::new(MAX_GLOBAL_SESSIONS)),
        }
    }
}

// ---------------------------------------------------------------- protocol

#[derive(Debug, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ClientMsg {
    Connect(ConnectReq),
    Resize { cols: u32, rows: u32 },
    Disconnect,
}

#[derive(Deserialize)]
pub struct ConnectReq {
    pub account: String,
    pub target: String,
    pub username: String,
    pub auth: AuthReq,
    pub cols: u32,
    pub rows: u32,
    /// Fingerprint the user confirmed after a "hostkey" prompt.
    pub accept_fingerprint: Option<String>,
}

impl std::fmt::Debug for ConnectReq {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConnectReq")
            .field("target", &self.target)
            .field("username", &self.username)
            .finish_non_exhaustive()
    }
}

#[derive(Deserialize)]
#[serde(tag = "method", rename_all = "snake_case")]
pub enum AuthReq {
    Password {
        password: String,
    },
    Key {
        private_key: String,
        passphrase: Option<String>,
    },
}

#[derive(Serialize)]
#[serde(tag = "t", rename_all = "snake_case")]
enum ServerMsg<'a> {
    Status {
        state: &'a str,
    },
    Ready,
    Hostkey {
        fingerprint: &'a str,
        host: &'a str,
        port: u16,
    },
    Error {
        code: &'a str,
        message: &'a str,
    },
    Closed {
        reason: &'a str,
    },
}

pub fn parse_client_msg(text: &str) -> Result<ClientMsg, String> {
    if text.len() > MAX_CONTROL_BYTES {
        return Err("Message too large.".into());
    }
    serde_json::from_str(text).map_err(|_| "Malformed message.".into())
}

pub fn check_size(cols: u32, rows: u32) -> Result<(u32, u32), String> {
    if (1..=500).contains(&cols) && (1..=300).contains(&rows) {
        Ok((cols, rows))
    } else {
        Err("Terminal size is out of range.".into())
    }
}

pub fn check_username(u: &str) -> Result<(), String> {
    let ok = !u.is_empty()
        && u.len() <= 64
        && u.bytes().all(|b| {
            b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'@' | b'\\' | b'$')
        });
    if ok {
        Ok(())
    } else {
        Err("Username may contain letters, digits and _ - . @ only.".into())
    }
}

pub fn target_id(i: usize) -> String {
    format!("t{i}")
}

/// Targets the operator configured for accounts this session really holds.
pub fn visible_targets<'a>(
    targets: &'a [SshTarget],
    accounts: &[AccountInfo],
    account: &str,
) -> Vec<(usize, &'a SshTarget)> {
    targets
        .iter()
        .enumerate()
        .filter(|(_, t)| t.account == account && accounts.iter().any(|a| a.id == t.account))
        .collect()
}

pub fn list_for(
    targets: &[SshTarget],
    accounts: &[AccountInfo],
    account: &str,
) -> Vec<SshTargetInfo> {
    visible_targets(targets, accounts, account)
        .into_iter()
        .map(|(i, t)| SshTargetInfo {
            id: target_id(i),
            label: t.label(),
        })
        .collect()
}

pub fn find_target<'a>(
    targets: &'a [SshTarget],
    accounts: &[AccountInfo],
    account: &str,
    id: &str,
) -> Option<&'a SshTarget> {
    visible_targets(targets, accounts, account)
        .into_iter()
        .find(|(i, _)| target_id(*i) == id)
        .map(|(_, t)| t)
}

// ---------------------------------------------------------------- address policy

/// Rejects destinations that are never legitimate SSH targets for this tool, even when the
/// operator lists a hostname that resolves there: loopback, link-local (cloud metadata),
/// unspecified, multicast, broadcast. Private LAN ranges stay allowed because the operator named the target.
pub fn check_ip(ip: IpAddr) -> Result<(), &'static str> {
    match ip {
        IpAddr::V4(v) => check_v4(v),
        IpAddr::V6(v) => check_v6(v),
    }
}

fn check_v4(v: Ipv4Addr) -> Result<(), &'static str> {
    let o = v.octets();
    if v.is_loopback() {
        Err("loopback addresses are not allowed")
    } else if v.is_link_local() {
        Err("link-local and metadata addresses are not allowed")
    } else if v.is_unspecified() || o[0] == 0 {
        Err("unspecified addresses are not allowed")
    } else if v.is_multicast() || v.is_broadcast() {
        Err("multicast and broadcast addresses are not allowed")
    } else if o == [100, 100, 100, 200] {
        Err("cloud metadata addresses are not allowed")
    } else {
        Ok(())
    }
}

fn check_v6(v: Ipv6Addr) -> Result<(), &'static str> {
    if let Some(m) = v.to_ipv4_mapped() {
        return check_v4(m);
    }
    let seg = v.segments();
    if v.is_loopback() {
        Err("loopback addresses are not allowed")
    } else if v.is_unspecified() || v.is_multicast() {
        Err("unspecified and multicast addresses are not allowed")
    } else if seg[0] & 0xffc0 == 0xfe80 {
        Err("link-local addresses are not allowed")
    } else if seg[0] == 0xfd00 && seg[1] == 0x0ec2 {
        Err("cloud metadata addresses are not allowed")
    } else {
        Ok(())
    }
}

/// Resolves once and returns the single address that passed the check; the connection is made to
/// exactly that address, so a second DNS answer cannot redirect it.
pub async fn resolve_checked(host: &str, port: u16) -> Result<SocketAddr, String> {
    let addrs: Vec<SocketAddr> = tokio::net::lookup_host((host, port))
        .await
        .map_err(|_| format!("Could not resolve {host}."))?
        .collect();
    if addrs.is_empty() {
        return Err(format!("Could not resolve {host}."));
    }
    let mut last = "no usable address";
    for a in &addrs {
        match check_ip(a.ip()) {
            Ok(()) => return Ok(*a),
            Err(e) => last = e,
        }
    }
    Err(format!(
        "{host} resolves to an address that is blocked: {last}."
    ))
}

// ---------------------------------------------------------------- host keys

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyOutcome {
    Trusted,
    Pinned,
    Unknown { fingerprint: String },
    Mismatch,
    Unsupported,
}

pub fn fingerprint(key: &ssh_key::PublicKey) -> String {
    key.fingerprint(HashAlg::Sha256).to_string()
}

pub fn judge_key(
    known_hosts: Option<&str>,
    host: &str,
    port: u16,
    key: &ssh_key::PublicKey,
    accepted_fp: Option<&str>,
) -> KeyOutcome {
    if let Some(path) = known_hosts {
        match russh::keys::check_known_hosts_path(host, port, key, path) {
            Ok(true) => return KeyOutcome::Trusted,
            Ok(false) => {}
            Err(_) => return KeyOutcome::Mismatch,
        }
    }
    let fp = fingerprint(key);
    match accepted_fp {
        Some(a) if a == fp => KeyOutcome::Pinned,
        _ => KeyOutcome::Unknown { fingerprint: fp },
    }
}

struct Hnd {
    host: String,
    port: u16,
    known_hosts: Option<String>,
    accepted_fp: Option<String>,
    outcome: Arc<Mutex<Option<KeyOutcome>>>,
}

impl Handler for Hnd {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let outcome = match key {
            PublicKeyOrCertificate::PublicKey { key, .. } => judge_key(
                self.known_hosts.as_deref(),
                &self.host,
                self.port,
                key,
                self.accepted_fp.as_deref(),
            ),
            PublicKeyOrCertificate::Certificate(_) => KeyOutcome::Unsupported,
        };
        let ok = matches!(outcome, KeyOutcome::Trusted | KeyOutcome::Pinned);
        if let Ok(mut o) = self.outcome.lock() {
            *o = Some(outcome);
        }
        Ok(ok)
    }
}

// ---------------------------------------------------------------- HTTP upgrade

fn origin_ok(app: &AppState, headers: &HeaderMap) -> bool {
    headers
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|o| o == app.cfg.app_origin)
}

/// `GET /ws/ssh`: Origin, session and per-session/global limits are enforced before the upgrade.
pub async fn upgrade(
    State(app): State<AppState>,
    session: Session,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    if !origin_ok(&app, &headers) {
        return (StatusCode::FORBIDDEN, "Bad origin.").into_response();
    }
    let authed = match authorize(&app, &session).await {
        Ok(a) => a,
        Err(_) => return (StatusCode::UNAUTHORIZED, "Not signed in.").into_response(),
    };
    if app.cfg.ssh_targets.is_empty() {
        return (StatusCode::NOT_FOUND, "Web SSH is not enabled.").into_response();
    }
    if authed.entry.ssh_active.fetch_add(1, Ordering::SeqCst) >= MAX_SSH_PER_SESSION {
        authed.entry.ssh_active.fetch_sub(1, Ordering::SeqCst);
        return (StatusCode::TOO_MANY_REQUESTS, "Too many terminals open.").into_response();
    }
    let Ok(permit) = app.ssh.slots.clone().try_acquire_owned() else {
        authed.entry.ssh_active.fetch_sub(1, Ordering::SeqCst);
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            "The server is at its terminal limit.",
        )
            .into_response();
    };
    let entry = authed.entry.clone();
    let accounts = authed.accounts.clone();
    ws.max_message_size(MAX_CONTROL_BYTES.max(MAX_DATA_FRAME) + 1024)
        .on_upgrade(move |socket| async move {
            let mut closed = entry.close.subscribe();
            tokio::select! {
                _ = run(app, accounts, socket) => {}
                _ = closed.wait_for(|c| *c) => {}
            }
            entry.ssh_active.fetch_sub(1, Ordering::SeqCst);
            drop(permit);
        })
}

async fn send(ws: &mut WebSocket, m: ServerMsg<'_>) -> bool {
    match serde_json::to_string(&m) {
        Ok(s) => ws.send(Message::Text(s.into())).await.is_ok(),
        Err(_) => false,
    }
}

async fn fail(ws: &mut WebSocket, code: &str, message: &str) {
    let _ = send(ws, ServerMsg::Error { code, message }).await;
    let _ = ws
        .send(Message::Close(Some(CloseFrame {
            code: 1000,
            reason: "".into(),
        })))
        .await;
}

async fn run(app: AppState, accounts: Vec<AccountInfo>, mut ws: WebSocket) {
    // 1. The first frame must be Connect, within 30 seconds.
    let first = tokio::time::timeout(Duration::from_secs(30), ws.recv()).await;
    let req = match first {
        Ok(Some(Ok(Message::Text(t)))) => match parse_client_msg(&t) {
            Ok(ClientMsg::Connect(r)) => r,
            _ => return fail(&mut ws, "protocol", "Expected a connect request.").await,
        },
        _ => return,
    };
    let (cols, rows) = match check_size(req.cols, req.rows) {
        Ok(v) => v,
        Err(e) => return fail(&mut ws, "invalid", &e).await,
    };
    if let Err(e) = check_username(&req.username) {
        return fail(&mut ws, "invalid", &e).await;
    }
    let Some(target) =
        find_target(&app.cfg.ssh_targets, &accounts, &req.account, &req.target).cloned()
    else {
        return fail(
            &mut ws,
            "forbidden",
            "That target is not available for this account.",
        )
        .await;
    };
    let _ = send(
        &mut ws,
        ServerMsg::Status {
            state: "connecting",
        },
    )
    .await;

    // 2. Resolve, vet and pin the address.
    let addr = match resolve_checked(&target.host, target.port).await {
        Ok(a) => a,
        Err(e) => return fail(&mut ws, "blocked", &e).await,
    };

    // 3. Connect with host-key verification.
    let outcome = Arc::new(Mutex::new(None));
    let hnd = Hnd {
        host: target.host.clone(),
        port: target.port,
        known_hosts: app.cfg.known_hosts.clone(),
        accepted_fp: req.accept_fingerprint.clone(),
        outcome: outcome.clone(),
    };
    let config = Arc::new(client::Config {
        inactivity_timeout: Some(IDLE_LIMIT),
        keepalive_interval: Some(Duration::from_secs(30)),
        keepalive_max: 3,
        ..Default::default()
    });
    let connected =
        tokio::time::timeout(Duration::from_secs(15), client::connect(config, addr, hnd)).await;
    let mut handle = match connected {
        Ok(Ok(h)) => h,
        other => {
            let seen = outcome.lock().ok().and_then(|o| o.clone());
            return match seen {
                Some(KeyOutcome::Unknown { fingerprint }) => {
                    let _ = send(
                        &mut ws,
                        ServerMsg::Hostkey {
                            fingerprint: &fingerprint,
                            host: &target.host,
                            port: target.port,
                        },
                    )
                    .await;
                    let _ = ws.send(Message::Close(None)).await;
                }
                Some(KeyOutcome::Mismatch) => {
                    fail(
                        &mut ws,
                        "hostkey_mismatch",
                        "The host key does not match known_hosts. Connection refused.",
                    )
                    .await
                }
                Some(KeyOutcome::Unsupported) => {
                    fail(
                        &mut ws,
                        "hostkey_unsupported",
                        "Host certificates are not supported.",
                    )
                    .await
                }
                _ => {
                    fail(
                        &mut ws,
                        "connect",
                        if other.is_err() {
                            "Connection timed out."
                        } else {
                            "Could not connect to the SSH server."
                        },
                    )
                    .await
                }
            };
        }
    };

    // 4. Authenticate. Secrets live in `Zeroizing` and are dropped right after use.
    let authed = match req.auth {
        AuthReq::Password { password } => {
            let pw = Zeroizing::new(password);
            if pw.is_empty() || pw.len() > 1024 {
                return fail(&mut ws, "invalid", "Enter a password.").await;
            }
            handle
                .authenticate_password(req.username.clone(), pw.as_str())
                .await
                .map(|r| r.success())
        }
        AuthReq::Key {
            private_key,
            passphrase,
        } => {
            let pem = Zeroizing::new(private_key);
            let pass = passphrase.filter(|p| !p.is_empty()).map(Zeroizing::new);
            let key = match decode_secret_key(&pem, pass.as_deref().map(|s| s.as_str())) {
                Ok(k) => k,
                Err(_) => {
                    return fail(
                        &mut ws,
                        "key",
                        "That private key could not be read. Check the passphrase and format.",
                    )
                    .await
                }
            };
            let hash = handle
                .best_supported_rsa_hash()
                .await
                .ok()
                .flatten()
                .flatten();
            handle
                .authenticate_publickey(
                    req.username.clone(),
                    PrivateKeyWithHashAlg::new(Arc::new(key), hash),
                )
                .await
                .map(|r| r.success())
        }
    };
    match authed {
        Ok(true) => {}
        Ok(false) => return fail(&mut ws, "auth", "The server rejected those credentials.").await,
        Err(_) => return fail(&mut ws, "auth", "Authentication failed.").await,
    }

    // 5. Shell.
    let mut ch = match handle.channel_open_session().await {
        Ok(c) => c,
        Err(_) => return fail(&mut ws, "channel", "Could not open a session.").await,
    };
    if ch
        .request_pty(true, "xterm-256color", cols, rows, 0, 0, &[])
        .await
        .is_err()
        || ch.request_shell(true).await.is_err()
    {
        return fail(&mut ws, "channel", "The server refused a shell.").await;
    }
    let _ = send(&mut ws, ServerMsg::Ready).await;

    // 6. Pump until either side ends. Output is never logged.
    let started = tokio::time::Instant::now();
    let mut last = tokio::time::Instant::now();
    let reason = loop {
        let idle_left = IDLE_LIMIT.saturating_sub(last.elapsed());
        let life_left = SESSION_LIMIT.saturating_sub(started.elapsed());
        tokio::select! {
            _ = tokio::time::sleep(idle_left.min(life_left)) => {
                break if life_left.is_zero() { "session time limit reached" } else { "idle timeout" };
            }
            msg = ws.recv() => match msg {
                Some(Ok(Message::Binary(b))) => {
                    if b.len() > MAX_DATA_FRAME { break "frame too large"; }
                    last = tokio::time::Instant::now();
                    if ch.data_bytes(b).await.is_err() { break "connection lost"; }
                }
                Some(Ok(Message::Text(t))) => match parse_client_msg(&t) {
                    Ok(ClientMsg::Resize { cols, rows }) => {
                        if let Ok((c, r)) = check_size(cols, rows) { let _ = ch.window_change(c, r, 0, 0).await; }
                    }
                    Ok(ClientMsg::Disconnect) => break "disconnected",
                    _ => break "protocol error",
                },
                Some(Ok(Message::Ping(_))) | Some(Ok(Message::Pong(_))) => {}
                _ => break "browser closed",
            },
            m = ch.wait() => match m {
                Some(ChannelMsg::Data { data }) | Some(ChannelMsg::ExtendedData { data, .. }) => {
                    last = tokio::time::Instant::now();
                    if ws.send(Message::Binary(data)).await.is_err() { break "browser closed"; }
                }
                Some(ChannelMsg::Eof) | Some(ChannelMsg::Close) | None => break "remote closed",
                _ => {}
            },
        }
    };
    let _ = send(&mut ws, ServerMsg::Closed { reason }).await;
    let _ = ch.close().await;
    let _ = handle
        .disconnect(russh::Disconnect::ByApplication, "", "en")
        .await;
    let _ = ws.send(Message::Close(None)).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn acc(id: &str) -> AccountInfo {
        AccountInfo {
            id: id.into(),
            name: "n".into(),
        }
    }
    fn target(account: &str, host: &str) -> SshTarget {
        SshTarget {
            account: account.into(),
            host: host.into(),
            port: 22,
        }
    }

    #[test]
    fn blocks_loopback_metadata_and_special_ranges() {
        for ip in [
            "127.0.0.1",
            "127.9.9.9",
            "169.254.169.254",
            "169.254.1.1",
            "0.0.0.0",
            "0.1.2.3",
            "224.0.0.1",
            "255.255.255.255",
            "100.100.100.200",
            "::1",
            "::",
            "fe80::1",
            "ff02::1",
            "fd00:ec2::254",
            "::ffff:127.0.0.1",
            "::ffff:169.254.169.254",
        ] {
            assert!(
                check_ip(ip.parse().unwrap()).is_err(),
                "{ip} must be blocked"
            );
        }
    }

    #[test]
    fn allows_operator_listed_lan_and_public_targets() {
        for ip in [
            "192.168.1.20",
            "10.0.0.5",
            "172.16.4.4",
            "8.8.8.8",
            "fd12:3456::1",
            "2001:db8::1",
        ] {
            assert!(
                check_ip(ip.parse().unwrap()).is_ok(),
                "{ip} should be allowed"
            );
        }
    }

    #[tokio::test]
    async fn resolution_returns_only_a_vetted_address() {
        assert!(resolve_checked("127.0.0.1", 22).await.is_err());
        assert!(resolve_checked("localhost", 22).await.is_err());
        assert_eq!(
            resolve_checked("192.168.1.20", 2222).await.unwrap(),
            "192.168.1.20:2222".parse().unwrap()
        );
    }

    #[test]
    fn targets_are_scoped_to_the_sessions_account() {
        let a = "a".repeat(32);
        let b = "b".repeat(32);
        let targets = vec![
            target(&a, "10.0.0.1"),
            target(&b, "10.0.0.2"),
            target(&a, "10.0.0.3"),
        ];
        let accounts = vec![acc(&a)];
        assert_eq!(
            list_for(&targets, &accounts, &a)
                .iter()
                .map(|t| t.id.as_str())
                .collect::<Vec<_>>(),
            vec!["t0", "t2"]
        );
        assert!(
            list_for(&targets, &accounts, &b).is_empty(),
            "account the session does not hold"
        );
        assert!(
            find_target(&targets, &accounts, &a, "t1").is_none(),
            "target of another account"
        );
        assert_eq!(
            find_target(&targets, &accounts, &a, "t2").unwrap().host,
            "10.0.0.3"
        );
        assert!(
            find_target(&targets, &accounts, &a, "10.0.0.1").is_none(),
            "hosts are never accepted from the browser"
        );
    }

    #[test]
    fn control_messages_parse_and_reject_garbage() {
        let m = parse_client_msg(r#"{"t":"connect","account":"a","target":"t0","username":"root","auth":{"method":"password","password":"x"},"cols":80,"rows":24}"#).unwrap();
        assert!(
            matches!(m, ClientMsg::Connect(r) if r.target == "t0" && r.accept_fingerprint.is_none())
        );
        assert!(matches!(
            parse_client_msg(r#"{"t":"resize","cols":100,"rows":30}"#),
            Ok(ClientMsg::Resize {
                cols: 100,
                rows: 30
            })
        ));
        assert!(matches!(
            parse_client_msg(r#"{"t":"disconnect"}"#),
            Ok(ClientMsg::Disconnect)
        ));
        assert!(parse_client_msg(r#"{"t":"exec","cmd":"id"}"#).is_err());
        assert!(parse_client_msg("not json").is_err());
        assert!(parse_client_msg(&"x".repeat(MAX_CONTROL_BYTES + 1)).is_err());
    }

    #[test]
    fn debug_never_prints_credentials() {
        let m = parse_client_msg(r#"{"t":"connect","account":"a","target":"t0","username":"root","auth":{"method":"password","password":"hunter2"},"cols":80,"rows":24}"#).unwrap();
        assert!(!format!("{m:?}").contains("hunter2"));
    }

    #[test]
    fn size_and_username_limits() {
        assert!(check_size(80, 24).is_ok());
        assert!(check_size(0, 24).is_err());
        assert!(check_size(80, 100_000).is_err());
        assert!(check_username("deploy-1").is_ok());
        assert!(check_username("a b").is_err());
        assert!(check_username("a;rm").is_err());
        assert!(check_username("").is_err());
    }

    fn sample_key(seed: u8) -> ssh_key::PublicKey {
        let mut bytes = [seed; 32];
        bytes[0] = seed;
        let kp = ssh_key::public::Ed25519PublicKey(bytes);
        ssh_key::PublicKey::from(kp)
    }

    #[test]
    fn unknown_key_needs_matching_confirmed_fingerprint() {
        let k = sample_key(7);
        let fp = fingerprint(&k);
        assert!(fp.starts_with("SHA256:"));
        assert_eq!(
            judge_key(None, "h", 22, &k, None),
            KeyOutcome::Unknown {
                fingerprint: fp.clone()
            }
        );
        assert_eq!(
            judge_key(None, "h", 22, &k, Some("SHA256:other")),
            KeyOutcome::Unknown {
                fingerprint: fp.clone()
            }
        );
        assert_eq!(judge_key(None, "h", 22, &k, Some(&fp)), KeyOutcome::Pinned);
    }

    #[test]
    fn known_hosts_match_and_mismatch() {
        let dir = std::env::temp_dir().join(format!("flarearc-kh-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("known_hosts");
        let good = sample_key(1);
        let other = sample_key(2);
        std::fs::write(&path, format!("10.0.0.5 {}\n", good.to_openssh().unwrap())).unwrap();
        let p = path.to_str().unwrap();
        assert_eq!(
            judge_key(Some(p), "10.0.0.5", 22, &good, None),
            KeyOutcome::Trusted
        );
        assert_eq!(
            judge_key(Some(p), "10.0.0.5", 22, &other, None),
            KeyOutcome::Mismatch,
            "a changed key is refused even if the user typed its fingerprint"
        );
        assert!(matches!(
            judge_key(Some(p), "10.0.0.9", 22, &good, None),
            KeyOutcome::Unknown { .. }
        ));
        let _ = std::fs::remove_dir_all(dir);
    }
}
