//! In-memory session vault. OAuth tokens live here, behind `SecretString`, keyed by the opaque
//! session id from the cookie. Nothing is written to disk and nothing is sent to the browser.

use crate::model::{AccountInfo, ZoneInfo};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rand::RngCore;
use secrecy::SecretString;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::watch;

pub const MAX_SESSIONS: usize = 2000;
pub const PENDING_TTL: Duration = Duration::from_secs(600);
pub const MAX_SSH_PER_SESSION: usize = 3;
pub const ZONE_CACHE_TTL: Duration = Duration::from_secs(60);

pub fn random_token(bytes: usize) -> String {
    let mut b = vec![0u8; bytes];
    rand::rng().fill_bytes(&mut b);
    URL_SAFE_NO_PAD.encode(b)
}

pub fn ct_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub struct Pending {
    pub state: String,
    pub verifier: SecretString,
    pub created: Instant,
    pub requested_scopes: Vec<String>,
    pub return_to: Option<String>,
}

pub struct Auth {
    pub access: SecretString,
    pub refresh: Option<SecretString>,
    pub expires_at: Option<Instant>,
    pub accounts: Vec<AccountInfo>,
    pub scopes: Vec<String>,
    /// True only when Cloudflare's token response listed the granted scopes.
    pub scopes_known: bool,
    /// (account, zone) pairs already proven to belong together for this grant.
    pub verified_zones: HashSet<(String, String)>,
}

pub struct Entry {
    pub created: Instant,
    last_seen: Mutex<Instant>,
    pub csrf: String,
    pub pending: Mutex<Option<Pending>>,
    /// Held across refresh network calls so only one refresh runs per session.
    pub auth: tokio::sync::Mutex<Option<Auth>>,
    dead: AtomicBool,
    pub authed: AtomicBool,
    pub ssh_active: AtomicUsize,
    /// One diagnostic run at a time per session.
    pub diag_running: AtomicBool,
    /// Zone lists per account for a short time, never shared across sessions.
    zone_cache: Mutex<HashMap<String, (Instant, Vec<ZoneInfo>)>>,
    pub close: watch::Sender<bool>,
    req_window: Mutex<(Instant, u32)>,
    pub drive: crate::server::drive::DriveSession,
    pub d1: crate::server::d1::D1Session,
    pub workers: crate::server::workers::StudioSession,
}

impl Entry {
    fn new(now: Instant) -> Self {
        Entry {
            created: now,
            last_seen: Mutex::new(now),
            csrf: random_token(32),
            pending: Mutex::new(None),
            auth: tokio::sync::Mutex::new(None),
            dead: AtomicBool::new(false),
            authed: AtomicBool::new(false),
            ssh_active: AtomicUsize::new(0),
            diag_running: AtomicBool::new(false),
            zone_cache: Mutex::new(HashMap::new()),
            close: watch::channel(false).0,
            req_window: Mutex::new((now, 0)),
            drive: crate::server::drive::DriveSession::default(),
            d1: crate::server::d1::D1Session::default(),
            workers: crate::server::workers::StudioSession::default(),
        }
    }

    pub fn cached_zones(&self, account: &str, now: Instant) -> Option<Vec<ZoneInfo>> {
        let c = self.zone_cache.lock().ok()?;
        let (at, zones) = c.get(account)?;
        (now.duration_since(*at) < ZONE_CACHE_TTL).then(|| zones.clone())
    }

    pub fn store_zones(&self, account: &str, zones: Vec<ZoneInfo>, now: Instant) {
        if let Ok(mut c) = self.zone_cache.lock() {
            c.insert(account.to_string(), (now, zones));
        }
    }

    pub fn clear_zone_cache(&self) {
        if let Ok(mut c) = self.zone_cache.lock() {
            c.clear();
        }
    }

    pub fn is_dead(&self) -> bool {
        self.dead.load(Ordering::SeqCst)
    }

    pub fn touch(&self, now: Instant) {
        if let Ok(mut l) = self.last_seen.lock() {
            *l = now;
        }
    }

    pub fn expired(&self, now: Instant, idle: Duration, absolute: Duration) -> bool {
        let last = self.last_seen.lock().map(|l| *l).unwrap_or(self.created);
        now.duration_since(self.created) >= absolute || now.duration_since(last) >= idle
    }

    /// At most `limit` calls per minute per session.
    pub fn allow_request(&self, now: Instant, limit: u32) -> bool {
        let Ok(mut w) = self.req_window.lock() else {
            return false;
        };
        if now.duration_since(w.0) >= Duration::from_secs(60) {
            *w = (now, 0);
        }
        w.1 += 1;
        w.1 <= limit
    }

    /// Ends the session: tokens are dropped (and zeroized by `SecretString`), SSH tasks are told to stop.
    pub async fn kill(&self) {
        self.dead.store(true, Ordering::SeqCst);
        self.authed.store(false, Ordering::SeqCst);
        let _ = self.close.send(true);
        if let Ok(mut p) = self.pending.lock() {
            *p = None;
        }
        self.clear_zone_cache();
        self.drive.clear();
        self.workers.clear();
        *self.auth.lock().await = None;
    }
}

pub struct Vault {
    map: Mutex<HashMap<String, Arc<Entry>>>,
    pub idle: Duration,
    pub absolute: Duration,
}

impl Vault {
    pub fn new(idle: Duration, absolute: Duration) -> Self {
        Vault {
            map: Mutex::new(HashMap::new()),
            idle,
            absolute,
        }
    }

    /// Entry for a session id, created on first use. Refuses when the vault is full.
    pub fn get_or_create(&self, sid: &str, now: Instant) -> Result<Arc<Entry>, &'static str> {
        let mut m = self.map.lock().map_err(|_| "vault poisoned")?;
        if let Some(e) = m.get(sid) {
            if !e.is_dead() && !e.expired(now, self.idle, self.absolute) {
                return Ok(e.clone());
            }
        }
        if m.len() >= MAX_SESSIONS {
            return Err("The server is at its session limit. Try again later.");
        }
        let e = Arc::new(Entry::new(now));
        m.insert(sid.to_string(), e.clone());
        Ok(e)
    }

    /// A live, unexpired entry. Does not create.
    pub fn get(&self, sid: &str, now: Instant) -> Option<Arc<Entry>> {
        let m = self.map.lock().ok()?;
        let e = m.get(sid)?;
        (!e.is_dead() && !e.expired(now, self.idle, self.absolute)).then(|| e.clone())
    }

    pub fn take(&self, sid: &str) -> Option<Arc<Entry>> {
        self.map.lock().ok()?.remove(sid)
    }

    /// Re-keys an entry after the session id was cycled at login.
    pub fn rekey(&self, old: &str, new: &str) -> bool {
        let Ok(mut m) = self.map.lock() else {
            return false;
        };
        match m.remove(old) {
            Some(e) => {
                m.insert(new.to_string(), e);
                true
            }
            None => false,
        }
    }

    pub fn len(&self) -> usize {
        self.map.lock().map(|m| m.len()).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Removes expired sessions and stale pending logins. Returns the removed entries so the caller can `kill` them.
    pub fn purge(&self, now: Instant) -> Vec<Arc<Entry>> {
        let Ok(mut m) = self.map.lock() else {
            return vec![];
        };
        let mut gone = Vec::new();
        m.retain(|_, e| {
            let stale_pending =
                !e.authed.load(Ordering::SeqCst) && now.duration_since(e.created) >= PENDING_TTL;
            let drop = e.is_dead() || e.expired(now, self.idle, self.absolute) || stale_pending;
            if drop {
                gone.push(e.clone());
            }
            !drop
        });
        gone
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: Duration = Duration::from_secs(3600);

    #[test]
    fn tokens_are_random_and_url_safe() {
        let a = random_token(32);
        let b = random_token(32);
        assert_ne!(a, b);
        assert!(
            a.len() >= 43
                && a.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
        );
    }

    #[test]
    fn constant_time_compare() {
        assert!(ct_eq("abc", "abc"));
        assert!(!ct_eq("abc", "abd"));
        assert!(!ct_eq("abc", "abcd"));
    }

    #[test]
    fn sessions_are_isolated() {
        let v = Vault::new(H, 7 * H);
        let t = Instant::now();
        let a = v.get_or_create("a", t).unwrap();
        let b = v.get_or_create("b", t).unwrap();
        assert!(!Arc::ptr_eq(&a, &b));
        assert_ne!(a.csrf, b.csrf);
        assert!(Arc::ptr_eq(&a, &v.get("a", t).unwrap()));
        assert!(v.get("c", t).is_none());
    }

    #[test]
    fn idle_and_absolute_expiry() {
        let v = Vault::new(H, 3 * H);
        let t = Instant::now();
        let e = v.get_or_create("a", t).unwrap();
        assert!(v.get("a", t + H - Duration::from_secs(1)).is_some());
        assert!(v.get("a", t + H).is_none());
        e.touch(t + 2 * H);
        assert!(v.get("a", t + 2 * H + Duration::from_secs(1)).is_some());
        assert!(
            v.get("a", t + 3 * H).is_none(),
            "absolute cap wins over activity"
        );
    }

    #[tokio::test]
    async fn kill_clears_tokens_and_signals_ssh() {
        let v = Vault::new(H, 7 * H);
        let t = Instant::now();
        let e = v.get_or_create("a", t).unwrap();
        *e.auth.lock().await = Some(Auth {
            access: SecretString::from("x".to_string()),
            refresh: None,
            expires_at: None,
            accounts: vec![],
            scopes: vec![],
            scopes_known: false,
            verified_zones: HashSet::new(),
        });
        let rx = e.close.subscribe();
        e.kill().await;
        assert!(e.is_dead());
        assert!(e.auth.lock().await.is_none());
        assert!(*rx.borrow());
        assert!(v.get("a", t).is_none());
    }

    #[test]
    fn purge_drops_expired_and_stale_pending() {
        let v = Vault::new(H, 7 * H);
        let t = Instant::now();
        v.get_or_create("pending", t).unwrap();
        let ok = v.get_or_create("authed", t).unwrap();
        ok.authed.store(true, Ordering::SeqCst);
        let gone = v.purge(t + PENDING_TTL + Duration::from_secs(1));
        assert_eq!(gone.len(), 1);
        assert_eq!(v.len(), 1);
        assert_eq!(v.purge(t + 8 * H).len(), 1);
        assert!(v.is_empty());
    }

    #[test]
    fn per_session_rate_limit() {
        let v = Vault::new(H, H);
        let t = Instant::now();
        let e = v.get_or_create("a", t).unwrap();
        for _ in 0..3 {
            assert!(e.allow_request(t, 3));
        }
        assert!(!e.allow_request(t, 3));
        assert!(e.allow_request(t + Duration::from_secs(61), 3));
    }

    #[test]
    fn zone_cache_is_per_session_per_account_and_expires() {
        let v = Vault::new(H, H);
        let t = Instant::now();
        let a = v.get_or_create("a", t).unwrap();
        let b = v.get_or_create("b", t).unwrap();
        let z = vec![ZoneInfo {
            id: "1".into(),
            name: "example.com".into(),
            status: "active".into(),
        }];
        a.store_zones("acc1", z.clone(), t);
        assert_eq!(a.cached_zones("acc1", t + Duration::from_secs(59)), Some(z));
        assert_eq!(
            a.cached_zones("acc1", t + ZONE_CACHE_TTL),
            None,
            "expired after 60s"
        );
        assert_eq!(a.cached_zones("acc2", t), None, "other account");
        assert_eq!(b.cached_zones("acc1", t), None, "other session");
        a.store_zones("acc1", vec![], t);
        a.clear_zone_cache();
        assert_eq!(a.cached_zones("acc1", t), None);
    }

    #[test]
    fn rekey_moves_entry() {
        let v = Vault::new(H, H);
        let t = Instant::now();
        v.get_or_create("old", t).unwrap();
        assert!(v.rekey("old", "new"));
        assert!(v.get("old", t).is_none() && v.get("new", t).is_some());
        assert!(!v.rekey("missing", "x"));
    }
}
