//! Client authentication: login string parsing, password verification and
//! brute-force protection.

use crate::crypto;
use crate::db::{self, Db, User};
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// What a client asked for in its login string.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LoginSpec {
    pub username: String,
    pub network: Option<String>,
    pub client: Option<String>,
}

/// Parses `user`, `user/network`, `user@client`, `user/network@client` or
/// `user@client/network` (the order some other bouncers use).
pub fn parse_login(s: &str) -> LoginSpec {
    let mut spec = LoginSpec::default();
    let end = s.find(['/', '@']).unwrap_or(s.len());
    spec.username = s[..end].to_string();
    let mut rest = &s[end..];
    while let Some(sep) = rest.chars().next() {
        let body = &rest[1..];
        let next = body.find(['/', '@']).unwrap_or(body.len());
        let value = &body[..next];
        if !value.is_empty() {
            match sep {
                '/' => spec.network = Some(value.to_string()),
                _ => spec.client = Some(value.to_string()),
            }
        }
        rest = &body[next..];
    }
    spec
}

/// Splits a PASS argument of the form `login:password`. A PASS without `:` is
/// treated as a bare password.
pub fn split_pass(pass: &str) -> (Option<&str>, &str) {
    match pass.split_once(':') {
        Some((login, pw)) if !login.is_empty() => (Some(login), pw),
        _ => (None, pass),
    }
}

/// Whether a password is one of the placeholders shown in examples
/// ("YOUR_PASSWORD", "<password>"…), in any installed language: someone
/// copied the example without writing their password.
pub fn is_password_placeholder(pw: &str) -> bool {
    let p = pw
        .trim()
        .trim_matches(|c| c == '<' || c == '>' || c == '"' || c == '\'');
    if p.is_empty() {
        return false;
    }
    let lower = p.to_lowercase();
    const KNOWN: &[&str] = &[
        "your_password",
        "yourpassword",
        "password",
        "contraseña",
        "tu_contraseña",
    ];
    KNOWN.contains(&lower.as_str())
        || crate::i18n::panel_text_everywhere("YOUR_PASSWORD")
            .iter()
            .any(|t| t.to_lowercase() == lower)
}

/// Normalises a client name (used to keep a per-device history cursor).
pub fn normalise_client_name(name: Option<&str>) -> String {
    match name {
        Some(n) if !n.is_empty() => n
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .take(32)
            .collect::<String>()
            .to_ascii_lowercase(),
        _ => "default".to_string(),
    }
}

/// Tracker of failed logins with temporary blocking, per address and per
/// account. IPv6 addresses count by their /64 network: one connection
/// usually has a whole /64, so counting single addresses would let it try
/// passwords without limit. Each account also has its own limit, ten times
/// the per-address one, against attempts spread over many addresses.
///
/// A blocked account only stops addresses that have not signed in to it
/// recently: its owner's devices keep working, so nobody can lock someone
/// else out by failing on purpose. And while the account is blocked, the
/// attempts it refuses do not count against the address either, so the
/// owner's clients reconnecting from a new address do not get it blocked.
pub struct LoginLimiter {
    params: Mutex<(u32, Duration, Duration)>,
    state: Mutex<HashMap<IpAddr, Entry>>,
    accounts: Mutex<HashMap<String, Entry>>,
    /// Addresses (by [`limiter_key`]) that signed in to each account, and
    /// when they last did.
    known: Mutex<HashMap<String, HashMap<IpAddr, Instant>>>,
    /// Wrong 2FA codes per account. Unlike the account block, known
    /// addresses do not skip it: whoever reaches the code step already has
    /// the password, so the code is the only thing left to guess.
    totp: Mutex<HashMap<String, Entry>>,
}

/// How long an address that signed in stays known for its account.
const KNOWN_FOR: Duration = Duration::from_secs(30 * 24 * 3600);
/// Most known addresses kept per account (the oldest are forgotten).
const KNOWN_MAX: usize = 64;

/// Failures an account may have in the window, as a multiple of the
/// per-address limit.
const ACCOUNT_FACTOR: u32 = 10;

/// Wrong 2FA codes an account may have in the window before the code step
/// is blocked, as a multiple of the per-address limit (10 by default:
/// at most about 10 guesses every 25 minutes, out of a million codes).
const TOTP_FACTOR: u32 = 2;

/// The key an address is counted under: IPv4 as is (also when written as
/// an IPv4-mapped IPv6 address), IPv6 by its /64.
pub fn limiter_key(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V4(_) => ip,
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => IpAddr::V4(v4),
            None => {
                let s = v6.segments();
                IpAddr::V6(std::net::Ipv6Addr::new(s[0], s[1], s[2], s[3], 0, 0, 0, 0))
            }
        },
    }
}

/// How a key is shown: an IPv6 network with its /64.
fn key_text(k: IpAddr) -> String {
    match k {
        IpAddr::V6(_) => format!("{k}/64"),
        IpAddr::V4(_) => k.to_string(),
    }
}

fn account_key(username: &str) -> String {
    username.trim().to_lowercase()
}

/// Counts one failure in a map; true when the key becomes blocked.
fn count_failure<K: std::hash::Hash + Eq>(
    map: &mut HashMap<K, Entry>,
    key: K,
    max_failures: u32,
    window: Duration,
    block: Duration,
) -> bool {
    let now = Instant::now();
    if map.len() > 10_000 {
        map.retain(|_, e| {
            e.blocked_until.map(|t| t > now).unwrap_or(false)
                || now.duration_since(e.window_start) < window
        });
    }
    let e = map.entry(key).or_insert(Entry {
        failures: 0,
        window_start: now,
        blocked_until: None,
    });
    if now.duration_since(e.window_start) > window {
        e.failures = 0;
        e.window_start = now;
    }
    e.failures += 1;
    if e.failures >= max_failures {
        e.blocked_until = Some(now + block);
        e.failures = 0;
        e.window_start = now;
        return true;
    }
    false
}

#[derive(Debug, Clone, Copy)]
struct Entry {
    failures: u32,
    window_start: Instant,
    blocked_until: Option<Instant>,
}

/// A currently blocked address, for the security page.
#[derive(Debug, Clone, serde::Serialize)]
pub struct BlockedIp {
    pub ip: String,
    pub remaining_seconds: u64,
}

impl LoginLimiter {
    pub fn new(max_failures: u32, window: Duration, block: Duration) -> Self {
        LoginLimiter {
            params: Mutex::new((max_failures.max(1), window, block)),
            state: Mutex::new(HashMap::new()),
            accounts: Mutex::new(HashMap::new()),
            known: Mutex::new(HashMap::new()),
            totp: Mutex::new(HashMap::new()),
        }
    }

    /// Applies new thresholds (from the settings page) immediately.
    pub fn configure(&self, max_failures: u32, window: Duration, block: Duration) {
        *self.params.lock().expect("limiter lock") = (max_failures.max(1), window, block);
    }

    /// True if the address is currently blocked.
    pub fn is_blocked(&self, ip: IpAddr) -> bool {
        let now = Instant::now();
        let map = self.state.lock().expect("limiter lock");
        map.get(&limiter_key(ip))
            .and_then(|e| e.blocked_until)
            .map(|t| t > now)
            .unwrap_or(false)
    }

    /// How long the address stays blocked, if it is blocked.
    pub fn blocked_for(&self, ip: IpAddr) -> Option<Duration> {
        let now = Instant::now();
        let map = self.state.lock().expect("limiter lock");
        map.get(&limiter_key(ip))
            .and_then(|e| e.blocked_until)
            .filter(|t| *t > now)
            .map(|t| t - now)
    }

    /// The English message for a blocked address (the panel translates it).
    pub fn blocked_message(&self, ip: IpAddr) -> String {
        let mins = self
            .blocked_for(ip)
            .map_or(1, |d| d.as_secs().div_ceil(60).max(1));
        format!(
            "Too many failed login attempts from your address ({}); blocked for {mins} more minutes",
            key_text(limiter_key(ip))
        )
    }

    /// Minutes an address is blocked for after too many failures.
    pub fn block_minutes(&self) -> u64 {
        let (_, _, block) = *self.params.lock().expect("limiter lock");
        block.as_secs().div_ceil(60).max(1)
    }

    /// Records a failure. Returns true if the address is now blocked.
    pub fn record_failure(&self, ip: IpAddr) -> bool {
        let (max_failures, window, block) = *self.params.lock().expect("limiter lock");
        let mut map = self.state.lock().expect("limiter lock");
        count_failure(&mut map, limiter_key(ip), max_failures, window, block)
    }

    /// Clears the failure counter after a successful login.
    pub fn record_success(&self, ip: IpAddr) {
        self.state
            .lock()
            .expect("limiter lock")
            .remove(&limiter_key(ip));
    }

    /// How long an account stays blocked for sign-ins from this address, if
    /// it is. Addresses that signed in to the account recently are never
    /// blocked by it (only by their own per-address limit).
    pub fn account_blocked_for(&self, username: &str, ip: IpAddr) -> Option<Duration> {
        if self.is_known(username, ip) {
            return None;
        }
        let now = Instant::now();
        self.accounts
            .lock()
            .expect("limiter lock")
            .get(&account_key(username))
            .and_then(|e| e.blocked_until)
            .filter(|t| *t > now)
            .map(|t| t - now)
    }

    /// How long the 2FA step of an account stays blocked, if it is. Applies
    /// to every address, known or not.
    pub fn totp_blocked_for(&self, username: &str) -> Option<Duration> {
        let now = Instant::now();
        self.totp
            .lock()
            .expect("limiter lock")
            .get(&account_key(username))
            .and_then(|e| e.blocked_until)
            .filter(|t| *t > now)
            .map(|t| t - now)
    }

    /// Records a wrong 2FA code. Returns true if the account's 2FA step is
    /// now blocked.
    pub fn record_totp_failure(&self, username: &str) -> bool {
        let (max_failures, window, block) = *self.params.lock().expect("limiter lock");
        let mut map = self.totp.lock().expect("limiter lock");
        count_failure(
            &mut map,
            account_key(username),
            max_failures.saturating_mul(TOTP_FACTOR),
            window,
            block,
        )
    }

    /// Clears the wrong-code count after a correct code.
    pub fn record_totp_success(&self, username: &str) {
        self.totp
            .lock()
            .expect("limiter lock")
            .remove(&account_key(username));
    }

    /// Records a failed password or code for an account. Returns true if
    /// the account is now blocked.
    pub fn record_account_failure(&self, username: &str) -> bool {
        let (max_failures, window, block) = *self.params.lock().expect("limiter lock");
        let mut map = self.accounts.lock().expect("limiter lock");
        count_failure(
            &mut map,
            account_key(username),
            max_failures.saturating_mul(ACCOUNT_FACTOR),
            window,
            block,
        )
    }

    /// After a successful login: remembers the address for the account and
    /// clears its counter. A block already in place stays until it ends, so
    /// the owner signing in does not hand a guesser a fresh set of tries.
    pub fn record_account_success(&self, username: &str, ip: IpAddr) {
        self.remember(username, ip);
        let now = Instant::now();
        let mut map = self.accounts.lock().expect("limiter lock");
        let key = account_key(username);
        if !map
            .get(&key)
            .and_then(|e| e.blocked_until)
            .is_some_and(|t| t > now)
        {
            map.remove(&key);
        }
    }

    /// Remembers that this address signed in to the account.
    pub fn remember(&self, username: &str, ip: IpAddr) {
        let now = Instant::now();
        let mut known = self.known.lock().expect("limiter lock");
        if known.len() > 10_000 {
            known.retain(|_, ips| {
                ips.retain(|_, t| now.duration_since(*t) < KNOWN_FOR);
                !ips.is_empty()
            });
        }
        let ips = known.entry(account_key(username)).or_default();
        ips.insert(limiter_key(ip), now);
        if ips.len() > KNOWN_MAX {
            ips.retain(|_, t| now.duration_since(*t) < KNOWN_FOR);
            while ips.len() > KNOWN_MAX {
                let oldest = *ips.iter().min_by_key(|(_, t)| **t).expect("not empty").0;
                ips.remove(&oldest);
            }
        }
    }

    fn is_known(&self, username: &str, ip: IpAddr) -> bool {
        self.known
            .lock()
            .expect("limiter lock")
            .get(&account_key(username))
            .and_then(|ips| ips.get(&limiter_key(ip)))
            .is_some_and(|t| t.elapsed() < KNOWN_FOR)
    }

    /// Addresses blocked right now.
    pub fn blocked(&self) -> Vec<BlockedIp> {
        let now = Instant::now();
        let map = self.state.lock().expect("limiter lock");
        let mut v: Vec<BlockedIp> = map
            .iter()
            .filter_map(|(ip, e)| {
                e.blocked_until.filter(|t| *t > now).map(|t| BlockedIp {
                    ip: key_text(*ip),
                    remaining_seconds: t.duration_since(now).as_secs(),
                })
            })
            .collect();
        v.sort_by(|a, b| a.ip.cmp(&b.ip));
        v
    }

    /// Lifts a block. Returns false if the address was not blocked.
    pub fn unblock(&self, ip: IpAddr) -> bool {
        self.state
            .lock()
            .expect("limiter lock")
            .remove(&limiter_key(ip))
            .is_some()
    }
}

/// Outcome of a password check.
#[derive(Debug)]
pub enum AuthResult {
    Ok(Box<User>),
    BadCredentials,
    Disabled,
    /// The account is blocked after too many failures and this address has
    /// not signed in to it recently: the password was not checked, and the
    /// attempt does not count against the address.
    Locked(Duration),
}

/// Verifies a username/password pair. Unknown users still pay the cost of a
/// hash verification so that timing does not reveal which accounts exist.
pub async fn authenticate(
    db: &Db,
    username: String,
    password: crypto::Secret,
) -> anyhow::Result<AuthResult> {
    let user = {
        let name = username.clone();
        db.call(move |c| db::get_user(c, &name)).await?
    };
    let dbc = db.clone();
    let result = tokio::task::spawn_blocking(move || match user {
        Some(u) => {
            if crypto::verify_password(&u.password_hash, password.expose()) {
                if crypto::needs_rehash(&u.password_hash) {
                    // Imported hash: replace it with Argon2id now that the
                    // password is known.
                    if let Ok(h) = crypto::hash_password(password.expose()) {
                        let name = u.username.clone();
                        let _ = dbc.with(|c| db::set_user_password(c, &name, &h));
                    }
                }
                if u.enabled {
                    AuthResult::Ok(Box::new(u))
                } else {
                    AuthResult::Disabled
                }
            } else {
                AuthResult::BadCredentials
            }
        }
        None => {
            let _ = crypto::verify_password(crypto::dummy_hash(), password.expose());
            AuthResult::BadCredentials
        }
    })
    .await?;
    Ok(result)
}

/// Like [`authenticate`], then (if configured) the LDAP directory: a user
/// whose local password does not match may still sign in with the
/// directory password of a linked (or automatically created) account.
pub async fn authenticate_ctx(
    ctx: &crate::server::Ctx,
    username: String,
    password: crypto::Secret,
    ip: IpAddr,
) -> anyhow::Result<AuthResult> {
    // An account blocked after too many failures is not checked from new
    // addresses, so guessing goes nowhere until the block ends; addresses
    // that already signed in to it go on as usual.
    if let Some(left) = ctx.limiter.account_blocked_for(&username, ip) {
        tracing::warn!(user = %username, %ip, "login refused: account blocked after too many failures");
        return Ok(AuthResult::Locked(left));
    }
    let r = authenticate_ctx_inner(ctx, username.clone(), password).await?;
    match &r {
        AuthResult::BadCredentials => {
            if ctx.limiter.record_account_failure(&username) {
                tracing::warn!(user = %username, "account blocked after too many failed logins");
            }
        }
        // With 2FA the count is cleared only after the code (by the caller),
        // so the password cannot be used to reset failed codes.
        AuthResult::Ok(u) if !u.totp_enabled => ctx.limiter.record_account_success(&username, ip),
        // With 2FA the address becomes known only when the sign-in is
        // complete: after the code in the panel, or once logged in over IRC
        // (where the password is all there is).
        AuthResult::Ok(_) => {}
        AuthResult::Disabled | AuthResult::Locked(_) => {}
    }
    Ok(r)
}

async fn authenticate_ctx_inner(
    ctx: &crate::server::Ctx,
    username: String,
    password: crypto::Secret,
) -> anyhow::Result<AuthResult> {
    let pw = password.expose().to_string();
    let local = authenticate(&ctx.db, username.clone(), password).await?;
    let Some(ldap) = ctx.config.ldap.as_ref() else {
        return Ok(local);
    };
    if !matches!(local, AuthResult::BadCredentials) {
        return Ok(local);
    }
    match crate::sso::ldap_bind(ldap, ctx.tls_client.clone(), &username, &pw).await {
        Ok(true) => {}
        Ok(false) => return Ok(AuthResult::BadCredentials),
        Err(e) => {
            tracing::warn!(error = %e, "LDAP sign-in failed");
            return Ok(AuthResult::BadCredentials);
        }
    }
    let dn = ldap.dn_for(&username).to_ascii_lowercase();
    match crate::sso::provision(
        &ctx.db,
        "ldap",
        &dn,
        Some(username.clone()),
        ldap.auto_create,
        ldap.link_existing,
        &ldap.default_role,
    )
    .await?
    {
        crate::sso::Provision::User(u) if u.enabled => Ok(AuthResult::Ok(u)),
        crate::sso::Provision::User(_) => Ok(AuthResult::Disabled),
        _ => {
            tracing::warn!(user = %username, "LDAP password is right but no xBNC user is linked");
            Ok(AuthResult::BadCredentials)
        }
    }
}

/// Returns a copy of a raw IRC line safe to write to logs: credentials in
/// PASS, AUTHENTICATE, OPER and NickServ/IDENTIFY-style messages are masked.
pub fn redact_line(line: &str) -> String {
    let parsed = match xbnc_proto::Message::parse(line) {
        Ok(m) => m,
        Err(_) => return "<unparseable line>".to_string(),
    };
    let mut m = parsed;
    match m.command.as_str() {
        // Passwords in the parameters: PASS, SASL, OPER, the account
        // commands some networks accept directly (IDENTIFY, LOGIN, AUTH) and
        // IRCv3 account registration (REGISTER account e-mail password).
        "PASS" | "AUTHENTICATE" | "OPER" | "IDENTIFY" | "LOGIN" | "AUTH" | "REGISTER"
        | "VERIFY" => {
            for p in m.params.iter_mut() {
                *p = "***".into();
            }
        }
        // Service aliases: NS IDENTIFY pass, NICKSERV GHOST nick pass… The
        // service command stays; the rest is hidden.
        "NS" | "NICKSERV" | "CS" | "CHANSERV" | "MS" | "MEMOSERV" | "HS" | "HOSTSERV" | "OS"
        | "OPERSERV" | "BS" | "BOTSERV" => {
            let first = m.params.first().map(|p| {
                let w = p.split_whitespace().next().unwrap_or("").to_string();
                (w.clone(), p.len() > w.len())
            });
            if let Some((word, more)) = first {
                let n = m.params.len();
                if more || n > 1 {
                    m.params = vec![format!("{word} ***")];
                }
            }
        }
        "PRIVMSG" | "NOTICE" => {
            let to_service = m
                .param(0)
                .map(|t| {
                    let t = t.to_ascii_lowercase();
                    t.ends_with("serv") || t.starts_with("nickserv@") || t == "*crypt"
                })
                .unwrap_or(false);
            let text_lower = m.param(1).unwrap_or("").to_ascii_lowercase();
            let sensitive = [
                "identify", "register", "ghost", "recover", "regain", "password", "login", "auth",
                "setkey",
            ];
            if (to_service || sensitive.iter().any(|k| text_lower.starts_with(k)))
                && m.params.len() > 1
            {
                m.params[1] = "***".into();
            }
        }
        _ => {}
    }
    m.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv6_counts_by_64_and_accounts_have_their_own_limit() {
        let l = LoginLimiter::new(3, Duration::from_secs(60), Duration::from_secs(60));
        // Three addresses of one /64 are one key: blocked together.
        let a: IpAddr = "2001:db8:1:2::10".parse().unwrap();
        let b: IpAddr = "2001:db8:1:2:ffff::1".parse().unwrap();
        let c: IpAddr = "2001:db8:1:2:abcd:1:2:3".parse().unwrap();
        let other_net: IpAddr = "2001:db8:1:3::10".parse().unwrap();
        assert!(!l.record_failure(a));
        assert!(!l.record_failure(b));
        assert!(l.record_failure(c));
        assert!(l.is_blocked("2001:db8:1:2::99".parse().unwrap()));
        assert!(!l.is_blocked(other_net));
        assert_eq!(l.blocked()[0].ip, "2001:db8:1:2::/64");
        assert!(l.blocked_message(a).contains("2001:db8:1:2::/64"));
        assert!(l.unblock("2001:db8:1:2::".parse().unwrap()));
        assert!(!l.is_blocked(a));
        // An IPv4-mapped address is the IPv4 address.
        let v4: IpAddr = "198.51.100.7".parse().unwrap();
        let mapped: IpAddr = "::ffff:198.51.100.7".parse().unwrap();
        assert_eq!(limiter_key(mapped), v4);
        // An account: ten times the per-address limit, from any addresses,
        // case-insensitive; success clears it.
        for i in 0..29 {
            assert!(!l.record_account_failure(if i % 2 == 0 { "Alice" } else { "alice" }));
        }
        assert!(l.account_blocked_for("alice", v4).is_none());
        assert!(l.record_account_failure("ALICE "));
        assert!(l.account_blocked_for("alice", v4).is_some());
        assert!(l.account_blocked_for("bob", v4).is_none());
        let l2 = LoginLimiter::new(3, Duration::from_secs(60), Duration::from_secs(60));
        for _ in 0..5 {
            l2.record_account_failure("carol");
        }
        l2.record_account_success("carol", v4);
        for _ in 0..29 {
            assert!(!l2.record_account_failure("carol"));
        }
    }

    /// Failing on purpose against someone else's account does not lock its
    /// owner out: addresses that signed in to it go on, and the owner
    /// signing in does not lift the block for everyone else.
    #[test]
    fn a_blocked_account_lets_its_known_addresses_in() {
        let l = LoginLimiter::new(1, Duration::from_secs(60), Duration::from_secs(60));
        let home: IpAddr = "2001:db8:5:6::1".parse().unwrap();
        let home_other: IpAddr = "2001:db8:5:6::77".parse().unwrap();
        let attacker: IpAddr = "203.0.113.9".parse().unwrap();
        l.remember("dave", home);
        for _ in 0..9 {
            assert!(!l.record_account_failure("dave"));
        }
        assert!(l.record_account_failure("dave"));
        assert!(l.account_blocked_for("dave", attacker).is_some());
        // The owner's /64 is known.
        assert!(l.account_blocked_for("Dave", home).is_none());
        assert!(l.account_blocked_for("dave", home_other).is_none());
        // The owner signs in: the block stays for unknown addresses.
        l.record_account_success("dave", home);
        assert!(l.account_blocked_for("dave", attacker).is_some());
        // Known addresses belong to one account only.
        l.record_account_failure("erin");
        for _ in 0..9 {
            l.record_account_failure("erin");
        }
        assert!(l.account_blocked_for("erin", home).is_some());
    }

    /// A password alone over IRC (2FA account) no longer resets anything,
    /// and wrong codes have their own limit that known addresses do not
    /// skip: the code cannot be guessed by alternating IRC logins and
    /// panel attempts from one address.
    #[test]
    fn totp_codes_have_their_own_limit() {
        let l = LoginLimiter::new(5, Duration::from_secs(600), Duration::from_secs(900));
        let ip: IpAddr = "203.0.113.50".parse().unwrap();
        // Even if the address were known to the account...
        l.remember("victim", ip);
        let mut tries = 0;
        while l.totp_blocked_for("victim").is_none() {
            l.record_totp_failure("Victim");
            tries += 1;
            assert!(tries <= 10, "the 2FA step must block after 10 wrong codes");
        }
        assert_eq!(tries, 10);
        // ...and the per-address counter reset, the code step stays closed.
        l.record_success(ip);
        assert!(l.totp_blocked_for("victim").is_some());
        assert!(l.totp_blocked_for("other").is_none());
        // A correct code clears the count (outside a block).
        let l2 = LoginLimiter::new(5, Duration::from_secs(600), Duration::from_secs(900));
        for _ in 0..9 {
            assert!(!l2.record_totp_failure("carol"));
        }
        l2.record_totp_success("carol");
        for _ in 0..9 {
            assert!(!l2.record_totp_failure("carol"));
        }
    }

    #[test]
    fn login_forms() {
        assert_eq!(
            parse_login("alice"),
            LoginSpec {
                username: "alice".into(),
                network: None,
                client: None
            }
        );
        assert_eq!(
            parse_login("alice/libera@laptop"),
            LoginSpec {
                username: "alice".into(),
                network: Some("libera".into()),
                client: Some("laptop".into())
            }
        );
        assert_eq!(
            parse_login("alice@phone/oftc"),
            LoginSpec {
                username: "alice".into(),
                network: Some("oftc".into()),
                client: Some("phone".into())
            }
        );
        assert_eq!(parse_login("alice/").network, None);
    }

    #[test]
    fn pass_split() {
        assert_eq!(
            split_pass("alice/libera:p:w"),
            (Some("alice/libera"), "p:w")
        );
        assert_eq!(split_pass("justpassword"), (None, "justpassword"));
        assert_eq!(split_pass(":pw"), (None, ":pw"));
    }

    #[test]
    fn client_names() {
        assert_eq!(normalise_client_name(None), "default");
        assert_eq!(normalise_client_name(Some("My Phone!")), "myphone");
    }

    #[test]
    fn limiter_blocks_after_failures() {
        let l = LoginLimiter::new(3, Duration::from_secs(60), Duration::from_secs(60));
        let ip: IpAddr = "192.0.2.1".parse().unwrap();
        let other: IpAddr = "192.0.2.2".parse().unwrap();
        assert!(!l.record_failure(ip));
        assert!(!l.record_failure(ip));
        assert!(l.record_failure(ip));
        assert!(l.is_blocked(ip));
        assert!(!l.is_blocked(other));
        l.record_success(ip);
        assert!(!l.is_blocked(ip));
        l.configure(1, Duration::from_secs(60), Duration::from_secs(60));
        assert!(l.record_failure(other));
        assert_eq!(l.blocked().len(), 1);
        assert!(l.unblock(other));
        assert!(!l.is_blocked(other));
    }

    #[test]
    fn redaction() {
        assert_eq!(redact_line("PASS alice/x:secret"), "PASS ***");
        assert_eq!(
            redact_line("AUTHENTICATE Zm9vAGZvbwBiYXI="),
            "AUTHENTICATE ***"
        );
        assert_eq!(
            redact_line("PRIVMSG NickServ :IDENTIFY hunter2"),
            "PRIVMSG NickServ ***"
        );
        assert_eq!(
            redact_line("PRIVMSG #xbnc-dev :hello"),
            "PRIVMSG #xbnc-dev hello"
        );
        assert!(!redact_line("PRIVMSG Q@CServe.quakenet.org :AUTH me pw").contains("pw"));
        // Direct account commands and service aliases.
        for line in [
            "NS IDENTIFY hunter2",
            "NICKSERV IDENTIFY account hunter2",
            "ns :identify hunter2",
            "NickServ GHOST bob hunter2",
            "CS IDENTIFY #xbnc hunter2",
            "IDENTIFY hunter2",
            "LOGIN account hunter2",
            "AUTH account hunter2",
            "REGISTER bob bob@example.org hunter2",
            "REGISTER * * hunter2",
            "VERIFY bob 123456hunter2",
        ] {
            let r = redact_line(line);
            assert!(!r.contains("hunter2"), "{line} -> {r}");
        }
        assert_eq!(redact_line("NS IDENTIFY hunter2"), "NS :IDENTIFY ***");
    }

    #[tokio::test]
    async fn authenticate_paths() {
        let db = Db::open_in_memory().unwrap();
        let h = crypto::hash_password("a-good-password").unwrap();
        db.with(|c| db::create_user(c, "alice", &h, false)).unwrap();
        let ok = authenticate(&db, "alice".into(), crypto::Secret::new("a-good-password"))
            .await
            .unwrap();
        assert!(matches!(ok, AuthResult::Ok(_)));
        let bad = authenticate(&db, "alice".into(), crypto::Secret::new("nope"))
            .await
            .unwrap();
        assert!(matches!(bad, AuthResult::BadCredentials));
        let unknown = authenticate(&db, "bob".into(), crypto::Secret::new("x"))
            .await
            .unwrap();
        assert!(matches!(unknown, AuthResult::BadCredentials));
        db.with(|c| db::set_user_enabled(c, "alice", false))
            .unwrap();
        let dis = authenticate(&db, "alice".into(), crypto::Secret::new("a-good-password"))
            .await
            .unwrap();
        assert!(matches!(dis, AuthResult::Disabled));
    }
}
