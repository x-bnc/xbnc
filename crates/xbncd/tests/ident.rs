//! With `[ident]`, each connection to an IRC server has a rule in the
//! oidentd file that answers with the network's user name, keyed by the
//! connection's local port, for as long as the connection is open.

mod common;
use common::*;
use std::time::Duration;

fn rules(path: &std::path::Path) -> Vec<(u16, String)> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let mut out = Vec::new();
    let mut port = None;
    for l in text.lines() {
        if let Some(p) = l.strip_prefix("lport ").and_then(|r| r.strip_suffix(" {")) {
            port = p.parse().ok();
        } else if let Some(r) = l
            .trim()
            .strip_prefix("reply \"")
            .and_then(|r| r.strip_suffix('"'))
        {
            out.push((port.take().unwrap(), r.to_string()));
        }
    }
    out
}

async fn wait_for(
    path: &std::path::Path,
    ok: impl Fn(&[(u16, String)]) -> bool,
) -> Vec<(u16, String)> {
    let deadline = tokio::time::Instant::now() + WAIT;
    loop {
        let r = rules(path);
        if ok(&r) {
            return r;
        }
        if tokio::time::Instant::now() > deadline {
            panic!("oidentd file never matched; it has {r:?}");
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_connection_answers_with_the_users_ident() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(".oidentd.conf");
    // Left by an earlier run: its port is closed now.
    std::fs::write(&file, "lport 1 {\n\treply \"stale\"\n}\n").unwrap();
    let extra = format!("[ident]\noidentd_file = \"{}\"", file.display());
    let mut h = Harness::start_all(None, &[], &[], "", &extra).await;

    let peer = h.ircd.peers.lock().unwrap()[0];
    let r = wait_for(&file, |r| !r.is_empty()).await;
    assert_eq!(
        r,
        vec![(peer.port(), "alice".to_string())],
        "one rule, for this connection"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o644, "oidentd reads it with its own user");
    }

    // The network drops the connection: its rule goes, and the new
    // connection gets its own.
    h.ircd.send("__CLOSE__");
    h.ircd.expect("NICK alice").await;
    let peer2 = *h.ircd.peers.lock().unwrap().last().unwrap();
    assert_ne!(peer.port(), peer2.port());
    wait_for(&file, |r| r == [(peer2.port(), "alice".to_string())]).await;

    // Also from a chosen local address (*status setbindhost).
    let (mut c, _) = Client::login(h.addr, "alice/fake").await;
    c.send("PRIVMSG *status :setbindhost 127.0.0.1").await;
    c.read_until("127.0.0.1").await;
    c.send("PRIVMSG *status :jump").await;
    h.ircd.expect("NICK alice").await;
    let peer3 = *h.ircd.peers.lock().unwrap().last().unwrap();
    wait_for(&file, |r| r == [(peer3.port(), "alice".to_string())]).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn without_ident_no_file_is_written() {
    let h = Harness::start().await;
    assert_eq!(h.ircd.peers.lock().unwrap().len(), 1);
    assert!(!h._dir.path().join(".oidentd.conf").exists());
}
