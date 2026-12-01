//! DNS blocklists (DNSBL/RBL): addresses listed in a zone cannot log in,
//! over IRC, in the panel or with an API token. Off by default.
//!
//! An address is looked up as `<reversed address>.<zone>`; an answer in
//! 127.0.0.0/8 means listed (optionally only some codes, e.g. 127.0.0.3).
//! Local and private addresses and the exceptions are never looked up.
//! Answers are cached, and a zone that does not answer in time does not
//! block anyone (fail open: a broken blocklist must not lock users out).

use crate::server::Ctx;
use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DnsblSettings {
    pub enabled: bool,
    /// One zone per entry; "zone=127.0.0.3,127.0.0.5" accepts only those
    /// answers as listed.
    pub zones: Vec<String>,
    /// Addresses or networks never checked ("203.0.113.7", "198.51.100.0/24").
    pub exceptions: Vec<String>,
    /// How long an answer is remembered, in minutes.
    pub cache_minutes: u32,
}

impl Default for DnsblSettings {
    fn default() -> Self {
        DnsblSettings {
            enabled: false,
            zones: vec!["dnsbl.dronebl.org".into()],
            exceptions: Vec::new(),
            cache_minutes: 60,
        }
    }
}

/// A zone and the answers that count as listed (empty: any 127.x.y.z).
#[derive(Debug, Clone, PartialEq)]
pub struct Zone {
    pub name: String,
    pub codes: Vec<std::net::Ipv4Addr>,
}

impl DnsblSettings {
    pub fn validate(&self) -> Result<()> {
        if self.zones.len() > 20 || self.exceptions.len() > 500 {
            bail!("dnsbl: at most 20 zones and 500 exceptions");
        }
        for z in &self.zones {
            parse_zone(z)?;
        }
        for e in &self.exceptions {
            parse_net(e).ok_or_else(|| anyhow::anyhow!("dnsbl: invalid exception {e}"))?;
        }
        if !(1..=1440).contains(&self.cache_minutes) {
            bail!("dnsbl.cache_minutes must be between 1 and 1440");
        }
        if self.enabled && self.zones.is_empty() {
            bail!("dnsbl: add at least one zone");
        }
        Ok(())
    }

    fn excepted(&self, ip: IpAddr) -> bool {
        self.exceptions
            .iter()
            .filter_map(|e| parse_net(e))
            .any(|(net, bits)| in_net(ip, net, bits))
    }
}

pub fn parse_zone(s: &str) -> Result<Zone> {
    let (name, codes) = match s.trim().split_once('=') {
        Some((n, c)) => (n.trim(), c),
        None => (s.trim(), ""),
    };
    let ok_name = name.len() <= 200
        && name.contains('.')
        && name.split('.').all(|l| {
            !l.is_empty()
                && l.len() <= 63
                && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        });
    if !ok_name {
        bail!("dnsbl: invalid zone {name}");
    }
    let mut out = Vec::new();
    for c in codes.split(',').map(str::trim).filter(|c| !c.is_empty()) {
        let ip: std::net::Ipv4Addr = c
            .parse()
            .map_err(|_| anyhow::anyhow!("dnsbl: invalid answer code {c} for {name}"))?;
        if ip.octets()[0] != 127 {
            bail!("dnsbl: answer codes are 127.x.y.z ({c})");
        }
        out.push(ip);
    }
    Ok(Zone {
        name: name.to_ascii_lowercase(),
        codes: out,
    })
}

fn parse_net(s: &str) -> Option<(IpAddr, u8)> {
    let (a, bits) = match s.trim().split_once('/') {
        Some((a, b)) => (a, Some(b.parse::<u8>().ok()?)),
        None => (s.trim(), None),
    };
    let ip: IpAddr = a.parse().ok()?;
    let max = if ip.is_ipv4() { 32 } else { 128 };
    let bits = bits.unwrap_or(max);
    (bits <= max).then_some((ip, bits))
}

fn in_net(ip: IpAddr, net: IpAddr, bits: u8) -> bool {
    match (ip, net) {
        (IpAddr::V4(a), IpAddr::V4(n)) => {
            let m = if bits == 0 {
                0
            } else {
                u32::MAX << (32 - bits)
            };
            u32::from(a) & m == u32::from(n) & m
        }
        (IpAddr::V6(a), IpAddr::V6(n)) => {
            let m = if bits == 0 {
                0
            } else {
                u128::MAX << (128 - bits)
            };
            u128::from(a) & m == u128::from(n) & m
        }
        _ => false,
    }
}

/// The name to look up: reversed octets (IPv4) or nibbles (IPv6).
pub fn query_name(ip: IpAddr, zone: &str) -> String {
    match ip {
        IpAddr::V4(v) => {
            let o = v.octets();
            format!("{}.{}.{}.{}.{zone}", o[3], o[2], o[1], o[0])
        }
        IpAddr::V6(v) => {
            let mut s = String::new();
            for b in v.octets().iter().rev() {
                s.push_str(&format!("{:x}.{:x}.", b & 0xf, b >> 4));
            }
            format!("{s}{zone}")
        }
    }
}

/// Whether a set of answers means "listed" for a zone.
pub fn is_listed_answer(zone: &Zone, answers: &[IpAddr]) -> bool {
    answers.iter().any(|a| match a {
        IpAddr::V4(v) if v.octets()[0] == 127 => zone.codes.is_empty() || zone.codes.contains(v),
        _ => false,
    })
}

#[derive(Default)]
pub struct Dnsbl {
    cache: Mutex<HashMap<IpAddr, (Instant, Option<String>)>>,
}

impl Dnsbl {
    /// Forgets every answer (after the settings change).
    pub fn clear(&self) {
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

/// A fake resolver for the integration tests (they connect from 127.0.0.1
/// and have no blocklist to ask). Never set by xBNC itself.
type Resolver = fn(IpAddr, &str) -> Vec<IpAddr>;
static TEST_RESOLVER: std::sync::OnceLock<Resolver> = std::sync::OnceLock::new();

#[doc(hidden)]
pub fn set_test_resolver(f: Resolver) {
    let _ = TEST_RESOLVER.set(f);
}

/// The zone an address is listed in, if blocking is on and it is listed.
pub async fn listed(ctx: &Arc<Ctx>, ip: IpAddr) -> Option<String> {
    let s = ctx.settings.get().dnsbl.clone();
    let local = crate::dcc::is_internal(ip) || ip.is_loopback();
    if !s.enabled || (local && TEST_RESOLVER.get().is_none()) || s.excepted(ip) {
        return None;
    }
    let ttl = Duration::from_secs(s.cache_minutes as u64 * 60);
    if let Some((t, v)) = ctx
        .dnsbl
        .cache
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&ip)
        .cloned()
    {
        if t.elapsed() < ttl {
            return v;
        }
    }
    let found = check(&s, ip).await;
    let mut c = ctx.dnsbl.cache.lock().unwrap_or_else(|e| e.into_inner());
    if c.len() > 20_000 {
        c.retain(|_, (t, _)| t.elapsed() < ttl);
        if c.len() > 20_000 {
            c.clear();
        }
    }
    c.insert(ip, (Instant::now(), found.clone()));
    found
}

/// Looks the address up in every zone (in parallel, 3 s each).
pub async fn check(s: &DnsblSettings, ip: IpAddr) -> Option<String> {
    let zones: Vec<Zone> = s.zones.iter().filter_map(|z| parse_zone(z).ok()).collect();
    let mut tasks = Vec::new();
    if let Some(f) = TEST_RESOLVER.get() {
        return zones
            .into_iter()
            .find(|z| is_listed_answer(z, &f(ip, &z.name)))
            .map(|z| z.name);
    }
    for z in zones {
        tasks.push(tokio::spawn(async move {
            let q = format!("{}:0", query_name(ip, &z.name));
            let r = tokio::time::timeout(Duration::from_secs(3), tokio::net::lookup_host(q)).await;
            let answers: Vec<IpAddr> = match r {
                Ok(Ok(a)) => a.map(|s| s.ip()).collect(),
                _ => Vec::new(), // not listed, or the zone did not answer
            };
            is_listed_answer(&z, &answers).then_some(z.name)
        }));
    }
    for t in tasks {
        if let Ok(Some(z)) = t.await {
            return Some(z);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_answers_and_exceptions() {
        let ip: IpAddr = "203.0.113.7".parse().unwrap();
        assert_eq!(
            query_name(ip, "dnsbl.dronebl.org"),
            "7.113.0.203.dnsbl.dronebl.org"
        );
        let v6: IpAddr = "2001:db8::1".parse().unwrap();
        let q = query_name(v6, "z.example");
        assert!(
            q.starts_with("1.0.0.0.0.0.0.0") && q.ends_with(".8.b.d.0.1.0.0.2.z.example"),
            "{q}"
        );
        let any = parse_zone("rbl.example.org").unwrap();
        let some = parse_zone("rbl.example.org=127.0.0.3, 127.0.0.5").unwrap();
        let a = |s: &str| -> Vec<IpAddr> { vec![s.parse().unwrap()] };
        assert!(is_listed_answer(&any, &a("127.0.0.2")));
        assert!(
            !is_listed_answer(&any, &a("192.0.2.1")),
            "only 127/8 means listed"
        );
        assert!(!is_listed_answer(&any, &[]));
        assert!(is_listed_answer(&some, &a("127.0.0.5")));
        assert!(!is_listed_answer(&some, &a("127.0.0.2")));
        for bad in [
            "nodot",
            "a..b",
            "x.org=10.0.0.1",
            "x.org=nope",
            "bad zone.org",
        ] {
            assert!(parse_zone(bad).is_err(), "{bad}");
        }
        let s = DnsblSettings {
            enabled: true,
            exceptions: vec![
                "198.51.100.0/24".into(),
                "203.0.113.9".into(),
                "2001:db8::/32".into(),
            ],
            ..Default::default()
        };
        s.validate().unwrap();
        assert!(s.excepted("198.51.100.200".parse().unwrap()));
        assert!(s.excepted("203.0.113.9".parse().unwrap()));
        assert!(!s.excepted("203.0.113.10".parse().unwrap()));
        assert!(s.excepted("2001:db8:1::5".parse().unwrap()));
        let bad = DnsblSettings {
            exceptions: vec!["300.1.1.1".into()],
            ..Default::default()
        };
        assert!(bad.validate().is_err());
        let empty = DnsblSettings {
            enabled: true,
            zones: vec![],
            ..Default::default()
        };
        assert!(empty.validate().is_err());
    }

    /// A zone that does not exist answers "not listed" (fail open).
    #[tokio::test]
    async fn unknown_zone_does_not_block() {
        let s = DnsblSettings {
            enabled: true,
            zones: vec!["zone.invalid".into()],
            ..Default::default()
        };
        assert_eq!(check(&s, "203.0.113.7".parse().unwrap()).await, None);
    }
}
