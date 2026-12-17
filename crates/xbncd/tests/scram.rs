//! SASL SCRAM-SHA-256 towards a network: the password never travels, the
//! server's signature is checked, and PLAIN is the fallback.

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;
use xbncd::db::{self, Db, NewNetwork};

/// A network that offers SCRAM-SHA-256 (and PLAIN) and acts like the server
/// side of RFC 7677 with a fixed nonce suffix and salt. `scram_ok = false`
/// makes it refuse SCRAM (an account without SCRAM credentials).
async fn scram_network(
    password: &'static str,
    scram_ok: bool,
) -> (u16, mpsc::UnboundedReceiver<String>) {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = l.local_addr().unwrap().port();
    let (tx, rx) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        let (s, _) = l.accept().await.unwrap();
        let (r, mut w) = s.into_split();
        let mut lines = BufReader::new(r).lines();
        let mut auth_msg = String::new();
        let salt = b"xbnc-test-salt";
        let iter = 4096u32;
        let mut salted = [0u8; 32];
        ring::pbkdf2::derive(
            ring::pbkdf2::PBKDF2_HMAC_SHA256,
            std::num::NonZeroU32::new(iter).unwrap(),
            salt,
            password.as_bytes(),
            &mut salted,
        );
        let hmac = |k: &[u8], d: &[u8]| {
            ring::hmac::sign(&ring::hmac::Key::new(ring::hmac::HMAC_SHA256, k), d)
                .as_ref()
                .to_vec()
        };
        while let Ok(Some(l)) = lines.next_line().await {
            let _ = tx.send(l.clone());
            let mut out: Vec<String> = Vec::new();
            if l.starts_with("CAP LS") {
                out.push(":net CAP * LS :sasl=SCRAM-SHA-256,PLAIN server-time".into());
            } else if l.starts_with("CAP REQ") {
                out.push(format!(":net CAP * ACK :{}", l.split_once(':').unwrap().1));
            } else if l == "AUTHENTICATE SCRAM-SHA-256" || l == "AUTHENTICATE PLAIN" {
                out.push("AUTHENTICATE +".into());
            } else if let Some(data) = l.strip_prefix("AUTHENTICATE ") {
                if data == "*" {
                    out.push(":net 906 alice :SASL aborted".into());
                } else if data == "+" {
                    out.push(":net 903 alice :SASL authentication successful".into());
                } else {
                    let text = String::from_utf8(B64.decode(data).unwrap()).unwrap();
                    if let Some(bare) = text.strip_prefix("n,,") {
                        if !scram_ok {
                            out.push(":net 904 alice :SASL authentication failed".into());
                        } else {
                            let client_first_bare = bare.to_string();
                            let cnonce = bare.split("r=").nth(1).unwrap();
                            let sf = format!("r={cnonce}SERVER,s={},i={iter}", B64.encode(salt));
                            auth_msg = format!("{client_first_bare},{sf}");
                            out.push(format!("AUTHENTICATE {}", B64.encode(&sf)));
                        }
                    } else if text.starts_with("c=biws") {
                        let (without, proof) = text.rsplit_once(",p=").unwrap();
                        let auth = format!("{auth_msg},{without}");
                        let client_key = hmac(&salted, b"Client Key");
                        let stored = ring::digest::digest(&ring::digest::SHA256, &client_key);
                        let sig = hmac(stored.as_ref(), auth.as_bytes());
                        let want: Vec<u8> =
                            client_key.iter().zip(&sig).map(|(a, b)| a ^ b).collect();
                        if B64.decode(proof).unwrap() == want {
                            let server_sig = hmac(&hmac(&salted, b"Server Key"), auth.as_bytes());
                            out.push(format!(
                                "AUTHENTICATE {}",
                                B64.encode(format!("v={}", B64.encode(server_sig)))
                            ));
                        } else {
                            out.push(":net 904 alice :SASL authentication failed".into());
                        }
                    } else if text.starts_with("alice\0alice\0") {
                        let ok = text == format!("alice\0alice\0{password}");
                        out.push(if ok {
                            ":net 903 alice :SASL authentication successful".into()
                        } else {
                            ":net 904 alice :bad".into()
                        });
                    }
                }
            } else if l == "CAP END" {
                out.push(":net 001 alice :Welcome".into());
                out.push(":net 422 alice :No MOTD".into());
            }
            for o in out {
                if w.write_all(format!("{o}\r\n").as_bytes()).await.is_err() {
                    return;
                }
            }
        }
    });
    (port, rx)
}

async fn run(scram_ok: bool) -> Vec<String> {
    let (port, mut rx) = scram_network("correct horse", scram_ok).await;
    let dir = tempfile::tempdir().unwrap();
    let cfg_path = dir.path().join("xbnc.toml");
    std::fs::write(
        &cfg_path,
        format!(
            "secret_key_file = \"{d}/secret.key\"\n[database]\npath = \"{d}/xbnc.db\"\n[[listen]]\naddress = \"127.0.0.1:0\"\n[limits]\nprivate_networks = true\n",
            d = dir.path().display()
        ),
    )
    .unwrap();
    let cfg = xbncd::Config::load(&cfg_path).unwrap();
    let db = Db::open_config(&cfg).unwrap();
    let enc = xbncd::crypto::SecretBox::load(&cfg.secret_key_file, true)
        .unwrap()
        .encrypt("correct horse");
    db.with(|c| {
        let uid = db::create_user(c, "alice", "h", false)?;
        db::create_network(
            c,
            uid,
            &NewNetwork {
                name: "net".into(),
                host: "127.0.0.1".into(),
                port,
                tls: false,
                nick: "alice".into(),
                username: "alice".into(),
                realname: "Alice".into(),
                server_password_enc: None,
                sasl_username: Some("alice".into()),
                sasl_password_enc: Some(enc.clone()),
            },
            10,
        )?;
        Ok(())
    })
    .unwrap();
    let _running = xbncd::start(cfg, true).await.unwrap();
    let mut seen = Vec::new();
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(10);
    while let Ok(Some(l)) = tokio::time::timeout_at(deadline, rx.recv()).await {
        let done = l == "CAP END";
        seen.push(l);
        if done {
            break;
        }
    }
    seen
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn scram_is_used_and_the_password_never_travels() {
    let seen = run(true).await;
    assert!(
        seen.contains(&"AUTHENTICATE SCRAM-SHA-256".to_string()),
        "{seen:#?}"
    );
    assert!(
        !seen.contains(&"AUTHENTICATE PLAIN".to_string()),
        "{seen:#?}"
    );
    // After the server's signature is accepted the client answers "+".
    assert!(seen.contains(&"AUTHENTICATE +".to_string()), "{seen:#?}");
    let all = seen.join("\n");
    assert!(!all.contains(&B64.encode("correct horse")) && !all.contains("correct horse"));
    assert!(seen.last().is_some_and(|l| l == "CAP END"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn plain_is_the_fallback_when_scram_fails() {
    let seen = run(false).await;
    let i = seen
        .iter()
        .position(|l| l == "AUTHENTICATE SCRAM-SHA-256")
        .expect("SCRAM first");
    let j = seen
        .iter()
        .position(|l| l == "AUTHENTICATE PLAIN")
        .expect("then PLAIN");
    assert!(i < j, "{seen:#?}");
    assert!(seen.last().is_some_and(|l| l == "CAP END"));
}
