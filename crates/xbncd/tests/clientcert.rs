//! IRC clients logging in with a TLS client certificate (no password):
//! plain registration and SASL EXTERNAL.

mod common;
use common::*;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use xbncd::db::{self, Db, NewNetwork};

#[derive(Debug)]
struct NoVerify(Arc<rustls::crypto::CryptoProvider>);
impl rustls::client::danger::ServerCertVerifier for NoVerify {
    fn verify_server_cert(
        &self,
        _: &rustls_pki_types::CertificateDer<'_>,
        _: &[rustls_pki_types::CertificateDer<'_>],
        _: &rustls_pki_types::ServerName<'_>,
        _: &[u8],
        _: rustls_pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        m: &[u8],
        c: &rustls_pki_types::CertificateDer<'_>,
        d: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(m, c, d, &self.0.signature_verification_algorithms)
    }
    fn verify_tls13_signature(
        &self,
        m: &[u8],
        c: &rustls_pki_types::CertificateDer<'_>,
        d: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(m, c, d, &self.0.signature_verification_algorithms)
    }
    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}

struct Tls {
    lines: tokio::io::Lines<
        BufReader<tokio::io::ReadHalf<tokio_rustls::client::TlsStream<tokio::net::TcpStream>>>,
    >,
    w: tokio::io::WriteHalf<tokio_rustls::client::TlsStream<tokio::net::TcpStream>>,
}

impl Tls {
    async fn connect(addr: std::net::SocketAddr, cert: Option<&rcgen::CertifiedKey>) -> Tls {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let b = rustls::ClientConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .unwrap()
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(NoVerify(provider)));
        let cfg = match cert {
            Some(c) => b
                .with_client_auth_cert(
                    vec![c.cert.der().clone()],
                    rustls_pki_types::PrivateKeyDer::Pkcs8(c.key_pair.serialize_der().into()),
                )
                .unwrap(),
            None => b.with_no_client_auth(),
        };
        let tcp = tokio::net::TcpStream::connect(addr).await.unwrap();
        let s = tokio_rustls::TlsConnector::from(Arc::new(cfg))
            .connect(
                rustls_pki_types::ServerName::try_from("localhost").unwrap(),
                tcp,
            )
            .await
            .unwrap();
        let (r, w) = tokio::io::split(s);
        Tls {
            lines: BufReader::new(r).lines(),
            w,
        }
    }
    async fn send(&mut self, l: &str) {
        let _ = self.w.write_all(format!("{l}\r\n").as_bytes()).await;
    }
    async fn until(&mut self, needle: &str) -> Vec<String> {
        let mut seen = Vec::new();
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            match tokio::time::timeout_at(deadline, self.lines.next_line()).await {
                Ok(Ok(Some(l))) => {
                    let done = l.contains(needle);
                    seen.push(l);
                    if done {
                        return seen;
                    }
                }
                _ => panic!("never got {needle:?}: {seen:#?}"),
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clients_log_in_with_their_certificate() {
    let ircd = FakeIrcd::start().await;
    let dir = tempfile::tempdir().unwrap();
    let server = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
    std::fs::write(dir.path().join("cert.pem"), server.cert.pem()).unwrap();
    std::fs::write(dir.path().join("key.pem"), server.key_pair.serialize_pem()).unwrap();
    let cfg_path = dir.path().join("xbnc.toml");
    std::fs::write(
        &cfg_path,
        format!(
            "secret_key_file = \"{d}/secret.key\"\n[database]\npath = \"{d}/xbnc.db\"\n[[listen]]\naddress = \"127.0.0.1:0\"\ntls_cert = \"{d}/cert.pem\"\ntls_key = \"{d}/key.pem\"\n[limits]\nprivate_networks = true\n",
            d = dir.path().display()
        ),
    )
    .unwrap();
    let cfg = xbncd::Config::load(&cfg_path).unwrap();
    let db = Db::open_config(&cfg).unwrap();
    let mine = rcgen::generate_simple_self_signed(vec!["alice".into()]).unwrap();
    let stranger = rcgen::generate_simple_self_signed(vec!["mallory".into()]).unwrap();
    let fp = xbncd::server::cert_fingerprint(mine.cert.der());
    let hash = xbncd::crypto::hash_password(PASSWORD).unwrap();
    db.with(|c| {
        let uid = db::create_user(c, "alice", &hash, false)?;
        db::create_user(c, "bob", &hash, false)?;
        db::create_network(
            c,
            uid,
            &NewNetwork {
                name: "fake".into(),
                host: "127.0.0.1".into(),
                port: ircd.addr.port(),
                tls: false,
                nick: "alice".into(),
                username: "alice".into(),
                realname: "Alice".into(),
                server_password_enc: None,
                sasl_username: None,
                sasl_password_enc: None,
            },
            10,
        )?;
        assert!(db::add_client_cert(c, uid, &fp, "laptop")?);
        assert!(
            !db::add_client_cert(c, uid, &fp, "again")?,
            "one owner per certificate"
        );
        Ok(())
    })
    .unwrap();
    let running = xbncd::start(cfg, true).await.unwrap();
    let addr = running.local_addrs[0];

    // No password: the registered certificate logs in.
    let mut c = Tls::connect(addr, Some(&mine)).await;
    c.send("NICK alice").await;
    c.send("USER alice/fake 0 * :Alice").await;
    c.until(" 001 ").await;

    // A certificate nobody registered still needs the password.
    let mut c = Tls::connect(addr, Some(&stranger)).await;
    c.send("NICK m").await;
    c.send("USER alice 0 * :M").await;
    c.until(" 464 ").await;

    // Alice's certificate does not open Bob's account.
    let mut c = Tls::connect(addr, Some(&mine)).await;
    c.send("NICK x").await;
    c.send("USER bob 0 * :X").await;
    c.until(" 464 ").await;

    // SASL EXTERNAL, offered only with a certificate.
    let mut c = Tls::connect(addr, None).await;
    c.send("CAP LS 302").await;
    let ls = c.until("CAP").await;
    assert!(!ls.join(" ").contains("EXTERNAL"), "{ls:?}");
    let mut c = Tls::connect(addr, Some(&mine)).await;
    c.send("CAP LS 302").await;
    let ls = c.until("CAP").await;
    assert!(ls.join(" ").contains("sasl=PLAIN,EXTERNAL"), "{ls:?}");
    c.send("CAP REQ :sasl").await;
    c.until("ACK").await;
    c.send("AUTHENTICATE EXTERNAL").await;
    c.until("AUTHENTICATE +").await;
    c.send("AUTHENTICATE +").await;
    c.until(" 903 ").await;
    c.send("NICK alice").await;
    c.send("USER alice/fake 0 * :Alice").await;
    c.send("CAP END").await;
    c.until(" 001 ").await;
    let used = db.with(|c| Ok(db::client_certs(c, 1)?[0].3)).unwrap();
    assert!(used.is_some(), "last use is recorded");
}

/// With two-step verification, a password alone (IRC has no second step)
/// does not reach the administration commands of `*status`; a client
/// certificate does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn admin_commands_need_a_certificate_with_two_step_verification() {
    let ircd = FakeIrcd::start().await;
    let dir = tempfile::tempdir().unwrap();
    let server = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
    std::fs::write(dir.path().join("cert.pem"), server.cert.pem()).unwrap();
    std::fs::write(dir.path().join("key.pem"), server.key_pair.serialize_pem()).unwrap();
    let cfg_path = dir.path().join("xbnc.toml");
    std::fs::write(
        &cfg_path,
        format!(
            "secret_key_file = \"{d}/secret.key\"\n[database]\npath = \"{d}/xbnc.db\"\n[[listen]]\naddress = \"127.0.0.1:0\"\ntls_cert = \"{d}/cert.pem\"\ntls_key = \"{d}/key.pem\"\n",
            d = dir.path().display()
        ),
    )
    .unwrap();
    let cfg = xbncd::Config::load(&cfg_path).unwrap();
    let db = Db::open_config(&cfg).unwrap();
    let mine = rcgen::generate_simple_self_signed(vec!["alice".into()]).unwrap();
    let fp = xbncd::server::cert_fingerprint(mine.cert.der());
    let hash = xbncd::crypto::hash_password(PASSWORD).unwrap();
    let uid = db
        .with(|c| {
            let uid = db::create_user(c, "alice", &hash, true)?;
            db::create_network(
                c,
                uid,
                &NewNetwork {
                    name: "fake".into(),
                    host: "127.0.0.1".into(),
                    port: ircd.addr.port(),
                    tls: false,
                    nick: "alice".into(),
                    username: "alice".into(),
                    realname: "Alice".into(),
                    server_password_enc: None,
                    sasl_username: None,
                    sasl_password_enc: None,
                },
                10,
            )?;
            assert!(db::add_client_cert(c, uid, &fp, "laptop")?);
            Ok(uid)
        })
        .unwrap();
    let running = xbncd::start(cfg, true).await.unwrap();
    let addr = running.local_addrs[0];
    const REFUSED: &str = "two-step verification";

    // Without 2FA a password is enough.
    let mut c = Tls::connect(addr, None).await;
    c.send(&format!("PASS alice/fake:{PASSWORD}")).await;
    c.send("NICK alice").await;
    c.send("USER alice 0 * :Alice").await;
    c.until(" 001 ").await;
    c.send("PRIVMSG *status :users").await;
    let seen = c.until("1 account").await;
    assert!(!seen.join("\n").contains(REFUSED), "{seen:#?}");
    drop(c);

    db.with(|c| db::set_totp(c, uid, Some("unused"), true))
        .unwrap();

    // Earlier failures of this address (wrong 2FA codes in the panel, say):
    // one short of a block.
    let local: std::net::IpAddr = "127.0.0.1".parse().unwrap();
    for _ in 0..4 {
        assert!(!running.ctx.limiter.record_failure(local));
    }

    // With 2FA: a password login is refused, plain commands still work.
    let mut c = Tls::connect(addr, None).await;
    c.send(&format!("PASS alice/fake:{PASSWORD}")).await;
    c.send("NICK alice").await;
    c.send("USER alice 0 * :Alice").await;
    c.until(" 001 ").await;
    c.send("PRIVMSG *status :users").await;
    c.until(REFUSED).await;
    // Nor does it reach this machine's addresses.
    c.send("PRIVMSG *status :addserver 127.0.0.1 7000").await;
    c.until(REFUSED).await;
    // A password alone is not a complete sign-in: it did not clear those
    // failures (or one IRC login between panel tries would reset them).
    assert!(
        running.ctx.limiter.record_failure(local),
        "a 2FA account's password over IRC must not reset the address's failures"
    );
    running.ctx.limiter.record_success(local);

    // SASL PLAIN is a password too.
    let mut c = Tls::connect(addr, Some(&mine)).await;
    c.send("CAP LS 302").await;
    c.until("CAP").await;
    c.send("CAP REQ :sasl").await;
    c.until("ACK").await;
    c.send("AUTHENTICATE PLAIN").await;
    c.until("AUTHENTICATE +").await;
    use base64::Engine as _;
    let blob = base64::engine::general_purpose::STANDARD
        .encode(format!("alice/fake\0alice/fake\0{PASSWORD}"));
    c.send(&format!("AUTHENTICATE {blob}")).await;
    c.until(" 903 ").await;
    c.send("NICK alice").await;
    c.send("USER alice 0 * :Alice").await;
    c.send("CAP END").await;
    c.until(" 001 ").await;
    c.send("PRIVMSG *status :users").await;
    c.until(REFUSED).await;

    // The certificate logs in without a password: allowed.
    let mut c = Tls::connect(addr, Some(&mine)).await;
    c.send("NICK alice").await;
    c.send("USER alice/fake 0 * :Alice").await;
    c.until(" 001 ").await;
    c.send("PRIVMSG *status :users").await;
    let seen = c.until("1 account").await;
    assert!(!seen.join("\n").contains(REFUSED), "{seen:#?}");
    c.send("PRIVMSG *status :addserver 127.0.0.1 7000").await;
    let seen = c.until("127.0.0.1:7000").await;
    assert!(!seen.join("\n").contains(REFUSED), "{seen:#?}");
}
