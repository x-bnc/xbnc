//! Tests against a real IRC server (not the scripted one). Ignored unless
//! asked for:
//!
//!   XBNC_IRCD=127.0.0.1:6667 cargo test -p xbncd --test real_ircd -- --ignored
//!
//! CI runs them against Ergo and InspIRCd. Nicks and channels get a random
//! suffix, so a shared test server works too.

mod common;
use common::{Client, PASSWORD};
use std::net::SocketAddr;
use std::time::Duration;
use xbncd::db::{self, Db, NewNetwork};

fn ircd() -> Option<(String, u16)> {
    let v = std::env::var("XBNC_IRCD").ok()?;
    let (h, p) = v.rsplit_once(':')?;
    Some((h.to_string(), p.parse().ok()?))
}

fn suffix() -> String {
    format!("{:04}", db::now_ms() % 10_000)
}

/// A plain IRC client talking to the real server directly.
async fn direct(host: &str, port: u16, nick: &str) -> Client {
    direct_greeting(host, port, nick, &[" 001 "]).await.0
}

/// Registers directly on the real server and reads until a line containing
/// one of `until`; returns the lines read. Some servers refuse connections from an
/// address that just connected (connection throttling, as in Hybrid): then
/// it waits and tries again.
async fn direct_greeting(
    host: &str,
    port: u16,
    nick: &str,
    until: &[&str],
) -> (Client, Vec<String>) {
    let addr: SocketAddr = tokio::net::lookup_host((host, port))
        .await
        .unwrap()
        .next()
        .unwrap();
    let mut why = String::from("closed");
    for _ in 0..6 {
        let mut c = Client::connect(addr).await;
        c.send(&format!("NICK {nick}")).await;
        c.send(&format!("USER {nick} 0 * :{nick}")).await;
        // Answer the server's PING during registration (some servers send one).
        let deadline = tokio::time::Instant::now() + Duration::from_secs(15);
        let mut seen = Vec::new();
        loop {
            let l = tokio::time::timeout_at(deadline, c.lines.next_line())
                .await
                .expect("registration timed out");
            let Ok(Some(l)) = l else {
                why = "connection closed".into();
                break;
            };
            if let Some(rest) = l.strip_prefix("PING ") {
                c.send(&format!("PONG {rest}")).await;
            }
            if l.starts_with("ERROR") {
                why = l;
                break;
            }
            let done = until.iter().any(|u| l.contains(u));
            seen.push(l);
            if done {
                return (c, seen);
            }
        }
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
    panic!("the server did not accept a direct connection: {why}");
}

async fn start_bouncer(
    host: &str,
    port: u16,
    nick: &str,
    chan: &str,
) -> (tempfile::TempDir, xbncd::Running) {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("xbnc.toml");
    std::fs::write(
        &p,
        format!(
            "secret_key_file = \"{d}/secret.key\"\n[database]\npath = \"{d}/xbnc.db\"\n[[listen]]\naddress = \"127.0.0.1:0\"\n[limits]\nprivate_networks = true\n",
            d = dir.path().display()
        ),
    )
    .unwrap();
    let cfg = xbncd::Config::load(&p).unwrap();
    let db = Db::open(&cfg.database.path).unwrap();
    let hash = xbncd::crypto::hash_password(PASSWORD).unwrap();
    db.with(|c| {
        let uid = db::create_user(c, "alice", &hash, true)?;
        let nid = db::create_network(
            c,
            uid,
            &NewNetwork {
                name: "real".into(),
                host: host.into(),
                port,
                tls: false,
                nick: nick.into(),
                username: "alice".into(),
                realname: "xBNC test".into(),
                server_password_enc: None,
                sasl_username: None,
                sasl_password_enc: None,
            },
            10,
        )?;
        db::upsert_channel(c, nid, chan, &chan.to_lowercase(), None, false)
    })
    .unwrap();
    drop(db);
    let running = xbncd::start(cfg, true).await.unwrap();
    (dir, running)
}

async fn bouncer_client(addr: SocketAddr, device: &str, nick: &str, chan: &str) -> Client {
    let mut c = Client::connect(addr).await;
    c.send(&format!("PASS alice/real@{device}:{PASSWORD}"))
        .await;
    c.send(&format!("NICK {nick}")).await;
    c.send("USER alice 0 * :Alice").await;
    c.read_until(&format!("366 {nick} {chan}")).await;
    c
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "needs a real IRC server: set XBNC_IRCD=host:port"]
async fn bouncer_against_a_real_server() {
    let Some((host, port)) = ircd() else {
        eprintln!("XBNC_IRCD not set; skipping");
        return;
    };
    let s = suffix();
    let (alice, bob_nick, chan) = (format!("xa{s}"), format!("xb{s}"), format!("#xbnc{s}"));

    let (_dir, running) = start_bouncer(&host, port, &alice, &chan).await;
    let addr = running.local_addrs[0];
    // Give the bouncer time to register and join.
    tokio::time::sleep(Duration::from_secs(3)).await;

    let mut bob = direct(&host, port, &bob_nick).await;
    bob.send(&format!("JOIN {chan}")).await;
    bob.read_until(&format!("366 {bob_nick} {chan}")).await;

    // The device sees the channel, with bob in it.
    let mut laptop = bouncer_client(addr, "laptop", &alice, &chan).await;
    laptop.send(&format!("NAMES {chan}")).await;
    let names = laptop.read_until(&format!("366 {alice} {chan}")).await;
    assert!(
        names
            .iter()
            .any(|l| l.contains(" 353 ") && l.contains(&bob_nick)),
        "{names:#?}"
    );

    // Messages both ways.
    bob.send(&format!("PRIVMSG {chan} :hola desde la red"))
        .await;
    laptop.read_until("hola desde la red").await;
    laptop
        .send(&format!("PRIVMSG {chan} :hola desde xBNC"))
        .await;
    bob.read_until("hola desde xBNC").await;

    // A second device of the same user sees what the first one sent.
    let mut phone = bouncer_client(addr, "phone", &alice, &chan).await;
    laptop.send(&format!("PRIVMSG {chan} :sincronizado")).await;
    phone.read_until("sincronizado").await;
    drop(phone);

    // Offline: what arrives while the laptop is away is played back once.
    drop(laptop);
    tokio::time::sleep(Duration::from_millis(500)).await;
    bob.send(&format!("PRIVMSG {chan} :mientras no estabas 1"))
        .await;
    bob.send(&format!("PRIVMSG {alice} :privado mientras no estabas"))
        .await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    let mut laptop = Client::connect(addr).await;
    laptop
        .send(&format!("PASS alice/real@laptop:{PASSWORD}"))
        .await;
    laptop.send(&format!("NICK {alice}")).await;
    laptop.send("USER alice 0 * :Alice").await;
    laptop.read_until("mientras no estabas 1").await;
    laptop.read_until("privado mientras no estabas").await;
    let again = laptop.drain(Duration::from_secs(1)).await;
    assert!(
        !again.iter().any(|l| l.contains("mientras no estabas 1")),
        "replayed twice"
    );

    // Nick changes and parts from the network reach the device.
    bob.send(&format!("NICK {bob_nick}x")).await;
    let l = laptop.read_until(&format!("{bob_nick}x")).await;
    assert!(l.last().unwrap().contains(" NICK "), "{l:#?}");
    bob.send(&format!("PART {chan} :adios")).await;
    laptop.read_until("PART").await;

    // The bouncer stays on the network when every device leaves.
    drop(laptop);
    tokio::time::sleep(Duration::from_secs(1)).await;
    bob.send(&format!("WHOIS {alice}")).await;
    let whois = bob.read_until(" 318 ").await;
    assert!(
        whois.iter().any(|l| l.contains(" 311 ")),
        "alice left the network: {whois:#?}"
    );
}

/// Splits a raw line into (source, command, params) for comparisons.
fn parts(l: &str) -> (String, String, Vec<String>) {
    let m = xbnc_proto::Message::parse(l).unwrap();
    (
        m.prefix.clone().unwrap_or_default(),
        m.command.clone(),
        m.params.clone(),
    )
}

/// A client of the bouncer gets the same greeting as a direct client of the
/// same server (server name, version, modes, ISUPPORT), and TAGMSG from a
/// client never comes back as "421 Unknown command", whether the server
/// supports it or not.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "needs a real IRC server: set XBNC_IRCD=host:port"]
async fn clients_see_the_network_as_if_connected_directly() {
    let Some((host, port)) = ircd() else {
        eprintln!("XBNC_IRCD not set; skipping");
        return;
    };
    let s = suffix();
    let (alice, bob_nick, chan) = (format!("ya{s}"), format!("yb{s}"), format!("#xbnc-dev{s}"));
    let (_dir, running) = start_bouncer(&host, port, &alice, &chan).await;
    let addr = running.local_addrs[0];
    tokio::time::sleep(Duration::from_secs(3)).await;

    // What a direct client gets. Servers limit connections per address
    // (InspIRCd allows 3 by default), so this one closes before bob comes.
    let (mut yc, direct_lines) =
        direct_greeting(&host, port, &format!("yc{s}"), &[" 376 ", " 422 "]).await;
    yc.send("QUIT").await;
    drop(yc);
    tokio::time::sleep(Duration::from_secs(1)).await;
    let mut bob = direct(&host, port, &bob_nick).await;
    let pick = |lines: &[String], n: &str| {
        lines
            .iter()
            .map(|l| parts(l))
            .find(|(_, c, _)| c == n)
            .unwrap_or_else(|| panic!("no {n} in {lines:#?}"))
    };

    let mut laptop = Client::connect(addr).await;
    laptop.send("CAP LS 302").await;
    laptop.send("CAP REQ :message-tags").await;
    laptop
        .send(&format!("PASS alice/real@laptop:{PASSWORD}"))
        .await;
    laptop.send(&format!("NICK {alice}")).await;
    laptop.send("USER alice 0 * :Alice").await;
    laptop.read_until(" ACK ").await;
    laptop.send("CAP END").await;
    let ours = laptop.read_until(&format!("366 {alice} {chan}")).await;

    for n in ["001", "002", "003", "004"] {
        let (dsrc, _, dp) = pick(&direct_lines, n);
        let (bsrc, _, bp) = pick(&ours, n);
        assert_eq!(bsrc, dsrc, "{n}: source");
        if n == "004" {
            assert_eq!(bp[1..], dp[1..], "004: server, version and modes");
        }
        if n == "002" || n == "003" {
            assert_eq!(bp[1..], dp[1..], "{n}");
        }
    }
    // Every ISUPPORT token of the server reaches the client.
    let tokens = |lines: &[String]| -> Vec<String> {
        lines
            .iter()
            .map(|l| parts(l))
            .filter(|(_, c, _)| c == "005")
            .flat_map(|(_, _, p)| p[1..p.len() - 1].to_vec())
            .collect()
    };
    let ours_t = tokens(&ours);
    for t in tokens(&direct_lines) {
        assert!(ours_t.contains(&t), "005 token {t} missing: {ours_t:#?}");
    }
    assert!(
        ours.iter()
            .any(|l| l.contains("NOTICE") && l.contains("xBNC v")),
        "{ours:#?}"
    );

    // TAGMSG (mIRC sends typing notifications) never comes back as 421.
    laptop.send(&format!("@+typing=active TAGMSG {chan}")).await;
    laptop
        .send(&format!("PRIVMSG {chan} :after the typing notice"))
        .await;
    bob.send(&format!("JOIN {chan}")).await;
    bob.read_until(&format!("366 {bob_nick} {chan}")).await;
    laptop.send(&format!("PRIVMSG {chan} :hello bob")).await;
    bob.read_until("hello bob").await;
    let back = laptop.drain(Duration::from_secs(2)).await;
    assert!(!back.iter().any(|l| l.contains(" 421 ")), "{back:#?}");
}
