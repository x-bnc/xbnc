//! Opening the TCP connection to an IRC server.
//!
//! A server name usually has several addresses, IPv4 and IPv6. Each one is
//! tried in turn, with its own time limit, so an address that does not
//! answer or refuses does not stop the others from being tried (`nc` does
//! the same; a single limit for the whole connection used to be spent on
//! the first address). When nothing works, the error says what happened
//! with each address.
//!
//! With a bind host (`*status setbindhost`), only the addresses of its
//! families are tried from it. If all of them fail and the network allows
//! it (the default; `bindfallback off` turns it off), the addresses of the
//! other family are tried from this server's normal address.

use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use tokio::net::TcpStream;

/// How long one address may take to accept the connection.
pub(crate) const ATTEMPT_TIMEOUT: Duration = Duration::from_secs(10);
/// How long all the attempts together may take.
pub(crate) const TOTAL_TIMEOUT: Duration = Duration::from_secs(45);
/// How long resolving the server name may take.
const RESOLVE_TIMEOUT: Duration = Duration::from_secs(10);
/// Most addresses of one name that are tried.
const MAX_ADDRESSES: usize = 8;

/// What to try for one connection.
pub(crate) struct Plan<'a> {
    /// Local addresses to connect from (the bind host); empty: automatic.
    pub bind: &'a [IpAddr],
    /// Whether internal addresses may be used (administrators, or
    /// `[limits] private_networks`).
    pub internal_ok: bool,
    /// With a bind host: try the other family when all of its own fail.
    pub other_family: bool,
    pub attempt_timeout: Duration,
    pub total_timeout: Duration,
}

/// One address to try, and from where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Attempt {
    pub addr: SocketAddr,
    /// The local address to connect from; `None`: the system chooses.
    pub from: Option<IpAddr>,
    /// Tried only because the bind host's own family failed.
    pub fallback: bool,
}

/// The order of the attempts for some resolved addresses, and the notes on
/// the ones that are left out.
pub(crate) fn plan(addrs: &[SocketAddr], p: &Plan<'_>) -> (Vec<Attempt>, Vec<String>) {
    let mut seen: Vec<SocketAddr> = Vec::new();
    for a in addrs {
        if !seen.contains(a) {
            seen.push(*a);
        }
    }
    seen.truncate(MAX_ADDRESSES);
    let mut notes = Vec::new();
    let mut usable = Vec::new();
    for a in seen {
        if !p.internal_ok && crate::dcc::is_internal(a.ip()) {
            notes.push(format!("{} {}", show(a), super::INTERNAL_REFUSED));
        } else {
            usable.push(a);
        }
    }
    if p.bind.is_empty() {
        let attempts = usable
            .into_iter()
            .map(|addr| Attempt {
                addr,
                from: None,
                fallback: false,
            })
            .collect();
        return (attempts, notes);
    }
    let mut own = Vec::new();
    let mut other = Vec::new();
    for addr in usable {
        match p.bind.iter().find(|b| b.is_ipv4() == addr.is_ipv4()) {
            Some(b) => own.push(Attempt {
                addr,
                from: Some(*b),
                fallback: false,
            }),
            None => other.push(addr),
        }
    }
    if !other.is_empty() {
        if p.other_family {
            own.extend(other.into_iter().map(|addr| Attempt {
                addr,
                from: None,
                fallback: true,
            }));
        } else {
            let fam = |v4: bool| if v4 { "IPv4" } else { "IPv6" };
            let local: Vec<String> = p.bind.iter().map(|b| b.to_string()).collect();
            notes.push(format!(
                "{} not tried: the local address {} is not {} and the other family is turned off (bindfallback)",
                other.iter().map(|a| show(*a)).collect::<Vec<_>>().join(", "),
                local.join(", "),
                fam(other[0].is_ipv4()),
            ));
        }
    }
    (own, notes)
}

/// "192.0.2.1:6667" or "[2001:db8::1]:6697".
fn show(a: SocketAddr) -> String {
    a.to_string()
}

/// A connection, with where it came from.
pub(crate) struct Connected {
    pub stream: TcpStream,
    pub ident: crate::ident::IdentGuard,
    pub local: Option<IpAddr>,
    pub remote: SocketAddr,
    /// Connected through the other family of a bind host.
    pub fallback: bool,
}

/// Resolves `host` and connects to the first address that answers.
pub(crate) async fn connect(
    ident: &crate::ident::IdentFile,
    username: &str,
    host: &str,
    port: u16,
    p: &Plan<'_>,
) -> anyhow::Result<Connected> {
    let addrs: Vec<SocketAddr> =
        match tokio::time::timeout(RESOLVE_TIMEOUT, tokio::net::lookup_host((host, port))).await {
            Ok(Ok(a)) => a.collect(),
            Ok(Err(e)) => anyhow::bail!("cannot resolve {host}: {e}"),
            Err(_) => anyhow::bail!("cannot resolve {host}: no answer from the DNS"),
        };
    if addrs.is_empty() {
        anyhow::bail!("{host} has no address");
    }
    connect_addrs(ident, username, host, &addrs, p).await
}

/// Connects to the first of `addrs` that answers, following [`plan`].
pub(crate) async fn connect_addrs(
    ident: &crate::ident::IdentFile,
    username: &str,
    host: &str,
    addrs: &[SocketAddr],
    p: &Plan<'_>,
) -> anyhow::Result<Connected> {
    let (attempts, mut notes) = plan(addrs, p);
    if attempts.is_empty() {
        if addrs.iter().all(|a| crate::dcc::is_internal(a.ip())) && !p.internal_ok {
            anyhow::bail!("{host}: {}", super::INTERNAL_REFUSED);
        }
        anyhow::bail!("{host}: {}", notes.join("; "));
    }
    let deadline = tokio::time::Instant::now() + p.total_timeout;
    let mut results: Vec<String> = Vec::new();
    for (i, a) in attempts.iter().enumerate() {
        let left = deadline.saturating_duration_since(tokio::time::Instant::now());
        if left.is_zero() {
            let rest: Vec<String> = attempts[i..].iter().map(|a| show(a.addr)).collect();
            notes.push(format!("{} not tried: no time left", rest.join(", ")));
            break;
        }
        let limit = p.attempt_timeout.min(left);
        match attempt(ident, username, a, limit).await {
            Ok((stream, guard)) => {
                let local = stream.local_addr().ok().map(|l| l.ip());
                return Ok(Connected {
                    stream,
                    ident: guard,
                    local,
                    remote: a.addr,
                    fallback: a.fallback,
                });
            }
            Err(why) => {
                let from = a.from.map(|f| format!(" from {f}")).unwrap_or_default();
                results.push(format!("{}{from}: {why}", show(a.addr)));
            }
        }
    }
    results.extend(notes);
    anyhow::bail!("{host}: {}", results.join("; "))
}

/// One address: bind, register the ident rule, connect within `limit`.
async fn attempt(
    ident: &crate::ident::IdentFile,
    username: &str,
    a: &Attempt,
    limit: Duration,
) -> Result<(TcpStream, crate::ident::IdentGuard), String> {
    let sock = if a.addr.is_ipv4() {
        tokio::net::TcpSocket::new_v4()
    } else {
        tokio::net::TcpSocket::new_v6()
    }
    .map_err(|e| describe(&e))?;
    let from = a.from.unwrap_or(if a.addr.is_ipv4() {
        std::net::Ipv4Addr::UNSPECIFIED.into()
    } else {
        std::net::Ipv6Addr::UNSPECIFIED.into()
    });
    sock.bind(SocketAddr::new(from, 0))
        .map_err(|e| match a.from {
            Some(f) => format!("cannot use the local address {f}: {}", describe(&e)),
            None => describe(&e),
        })?;
    let port = sock.local_addr().map_err(|e| describe(&e))?.port();
    // The oidentd rule is in place before the server asks.
    let guard = ident.register(port, username);
    match tokio::time::timeout(limit, sock.connect(a.addr)).await {
        Ok(Ok(s)) => Ok((s, guard)),
        Ok(Err(e)) => Err(describe(&e)),
        Err(_) => Err(format!("no answer in {} s", limit.as_secs().max(1))),
    }
}

/// A short reason for a failed attempt.
fn describe(e: &std::io::Error) -> String {
    use std::io::ErrorKind::*;
    match e.kind() {
        ConnectionRefused => "connection refused".into(),
        TimedOut => "no answer".into(),
        NetworkUnreachable => "network unreachable".into(),
        HostUnreachable => "host unreachable".into(),
        AddrNotAvailable => "address not available".into(),
        _ => e.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sa(s: &str) -> SocketAddr {
        s.parse().unwrap()
    }

    fn p<'a>(bind: &'a [IpAddr], internal_ok: bool, other: bool) -> Plan<'a> {
        Plan {
            bind,
            internal_ok,
            other_family: other,
            attempt_timeout: ATTEMPT_TIMEOUT,
            total_timeout: TOTAL_TIMEOUT,
        }
    }

    #[test]
    fn plans_follow_the_bind_host_and_its_family() {
        let addrs = [
            sa("[2001:db8::1]:6697"),
            sa("198.51.100.1:6697"),
            sa("[2001:db8::2]:6697"),
            sa("198.51.100.1:6697"),
        ];
        // No bind host: every address, in order, once.
        let (a, n) = plan(&addrs, &p(&[], false, true));
        assert_eq!(a.iter().map(|x| x.addr).collect::<Vec<_>>(), addrs[..3]);
        assert!(a.iter().all(|x| x.from.is_none() && !x.fallback) && n.is_empty());
        // An IPv6 bind host: its family first, then IPv4 from the normal address.
        let v6: IpAddr = "2001:db8:5::6".parse().unwrap();
        let (a, _) = plan(&addrs, &p(&[v6], false, true));
        assert_eq!(
            a,
            vec![
                Attempt {
                    addr: addrs[0],
                    from: Some(v6),
                    fallback: false
                },
                Attempt {
                    addr: addrs[2],
                    from: Some(v6),
                    fallback: false
                },
                Attempt {
                    addr: addrs[1],
                    from: None,
                    fallback: true
                },
            ]
        );
        // The other family turned off: left out, and said why.
        let (a, n) = plan(&addrs, &p(&[v6], false, false));
        assert_eq!(a.len(), 2);
        assert_eq!(n, vec!["198.51.100.1:6697 not tried: the local address 2001:db8:5::6 is not IPv4 and the other family is turned off (bindfallback)"]);
        // A bind host with both families: each address from its own.
        let v4: IpAddr = "198.51.100.9".parse().unwrap();
        let (a, _) = plan(&addrs, &p(&[v4, v6], false, false));
        assert_eq!(
            a[1],
            Attempt {
                addr: addrs[1],
                from: Some(v4),
                fallback: false
            }
        );
        // Internal addresses only when allowed.
        let mixed = [sa("127.0.0.1:6667"), sa("198.51.100.1:6667")];
        let (a, n) = plan(&mixed, &p(&[], false, true));
        assert_eq!(a.len(), 1);
        assert!(n[0].starts_with("127.0.0.1:6667 internal address"), "{n:?}");
        assert_eq!(plan(&mixed, &p(&[], true, true)).0.len(), 2);
    }

    /// A listener that never accepts, with its queue full: new connections
    /// get no answer, like a server that drops them.
    async fn silent() -> (
        tokio::net::TcpListener,
        Vec<std::net::TcpStream>,
        SocketAddr,
    ) {
        let s = tokio::net::TcpSocket::new_v4().unwrap();
        s.bind(sa("127.0.0.1:0")).unwrap();
        let l = s.listen(0).unwrap();
        let addr = l.local_addr().unwrap();
        let mut fill = Vec::new();
        for _ in 0..2 {
            if let Ok(c) = std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(300)) {
                fill.push(c);
            }
        }
        (l, fill, addr)
    }

    #[tokio::test]
    async fn every_address_gets_its_turn_and_the_error_tells_each_one() {
        let ident = crate::ident::IdentFile::new(None);
        let (_quiet, _fill, quiet) = silent().await;
        // A port nobody listens on: refused at once.
        let closed = {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            l.local_addr().unwrap()
        };
        let good_l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let good = good_l.local_addr().unwrap();
        let plan = Plan {
            bind: &[],
            internal_ok: true,
            other_family: true,
            attempt_timeout: Duration::from_millis(400),
            total_timeout: Duration::from_secs(5),
        };
        // No answer, refused, then the one that works.
        let start = std::time::Instant::now();
        let c = connect_addrs(
            &ident,
            "x",
            "irc.example.org",
            &[quiet, closed, good],
            &plan,
        )
        .await
        .unwrap();
        assert_eq!(c.remote, good);
        assert!(
            start.elapsed() < Duration::from_secs(3),
            "{:?}",
            start.elapsed()
        );
        // None works: each address with what happened.
        let e = connect_addrs(&ident, "x", "irc.example.org", &[quiet, closed], &plan)
            .await
            .err()
            .unwrap()
            .to_string();
        assert_eq!(
            e,
            format!("irc.example.org: {quiet}: no answer in 1 s; {closed}: connection refused")
        );
        // The total limit stops the attempts and says which were not tried.
        let (_quiet2, _fill2, quiet2) = silent().await;
        let short = Plan {
            total_timeout: Duration::from_millis(500),
            ..plan
        };
        let e = connect_addrs(
            &ident,
            "x",
            "irc.example.org",
            &[quiet, quiet2, closed],
            &short,
        )
        .await
        .err()
        .unwrap()
        .to_string();
        assert!(
            e.ends_with(&format!("{closed} not tried: no time left")),
            "{e}"
        );
    }

    #[tokio::test]
    async fn a_bind_host_falls_back_to_the_other_family() {
        let ident = crate::ident::IdentFile::new(None);
        let good_l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let good = good_l.local_addr().unwrap();
        // The bind host is IPv6 only and the server only has IPv4 here.
        let v6: [IpAddr; 1] = ["2001:db8:5::6".parse().unwrap()];
        let on = Plan {
            bind: &v6,
            internal_ok: true,
            other_family: true,
            attempt_timeout: Duration::from_millis(400),
            total_timeout: Duration::from_secs(5),
        };
        let c = connect_addrs(&ident, "x", "irc.example.org", &[good], &on)
            .await
            .unwrap();
        assert!(c.fallback);
        let off = Plan {
            other_family: false,
            ..on
        };
        let e = connect_addrs(&ident, "x", "irc.example.org", &[good], &off)
            .await
            .err()
            .unwrap()
            .to_string();
        assert!(
            e.contains("not tried: the local address 2001:db8:5::6 is not IPv4"),
            "{e}"
        );
    }

    #[test]
    fn families_without_anything_in_common() {
        let ip = |s: &str| -> IpAddr { s.parse().unwrap() };
        let m = crate::network::family_mismatch;
        let s = |a: &str, b: &str| Some((a.to_string(), b.to_string()));
        assert_eq!(
            m(&[ip("2001:db8::6")], &[ip("198.51.100.1")]),
            s("IPv6", "IPv4")
        );
        assert_eq!(
            m(&[ip("198.51.100.9")], &[ip("2001:db8::1")]),
            s("IPv4", "IPv6")
        );
        assert_eq!(
            m(
                &[ip("2001:db8::6")],
                &[ip("198.51.100.1"), ip("2001:db8::1")]
            ),
            None
        );
        assert_eq!(
            m(
                &[ip("2001:db8::6"), ip("198.51.100.9")],
                &[ip("198.51.100.1")]
            ),
            None
        );
        assert_eq!(m(&[], &[ip("198.51.100.1")]), None);
    }

    #[tokio::test]
    async fn internal_addresses_are_refused_with_the_usual_message() {
        let ident = crate::ident::IdentFile::new(None);
        let plan = p(&[], false, true);
        let e = connect_addrs(&ident, "x", "localhost", &[sa("127.0.0.1:6667")], &plan)
            .await
            .err()
            .unwrap()
            .to_string();
        assert_eq!(
            e,
            format!("localhost: {}", crate::network::INTERNAL_REFUSED)
        );
    }
}
