//! PostgreSQL-only checks (run with XBNC_TEST_POSTGRES=postgres://user@host:port).

mod common;
use xbncd::db::{self, Db, NewMessage, NewNetwork};

#[test]
fn sqlite_database_moves_to_postgres() {
    let Some(url) = common::pg_test_database() else {
        eprintln!("XBNC_TEST_POSTGRES is not set; skipped");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let lite = Db::open(&dir.path().join("xbnc.db")).unwrap();
    lite.with(|c| {
        let uid = db::create_user(c, "Ana", "hash", true)?;
        let nid = db::create_network(
            c,
            uid,
            &NewNetwork {
                name: "undernet".into(),
                host: "irc.undernet.org".into(),
                port: 6667,
                tls: false,
                nick: "ana".into(),
                username: "ana".into(),
                realname: "Ana".into(),
                server_password_enc: Some("enc".into()),
                sasl_username: None,
                sasl_password_enc: None,
            },
            10,
        )?;
        db::upsert_channel(c, nid, "#XBNC", "#xbnc", None, false)?;
        for i in 0..12 {
            db::insert_message(
                c,
                &NewMessage {
                    network_id: nid,
                    target: "#XBNC".into(),
                    target_cf: "#xbnc".into(),
                    ts: 1000 + i,
                    sender: "bob!b@h".into(),
                    command: "PRIVMSG".into(),
                    text: format!("hola número {i}"),
                    outgoing: false,
                    mention: i == 3,
                },
            )?;
        }
        Ok(())
    })
    .unwrap();
    let pg = Db::open_postgres(&url, xbncd::server::tls_client_config().unwrap()).unwrap();
    db::copy_sqlite_to_postgres(&lite, &pg, |_, _| {}).unwrap();
    pg.with(|c| {
        let u = db::get_user(c, "ana")?.expect("user names stay case-insensitive");
        assert_eq!(u.username, "Ana");
        let nets = db::list_networks(c, u.id)?;
        assert_eq!(nets[0].name, "undernet");
        let n: i64 = c.query_row("SELECT COUNT(*) FROM messages", (), |r| r.get(0))?;
        assert_eq!(n, 12);
        let found = db::search_messages(
            c,
            nets[0].id,
            &db::HistoryFilter {
                text: Some("NÚMERO 1"),
                limit: 50,
                ..Default::default()
            },
        )?;
        assert_eq!(found.len(), 3, "1, 10 and 11: case-insensitive words");
        // New rows get new ids after the copied ones.
        let id = db::create_user(c, "bob", "hash", false)?;
        assert!(id > u.id);
        Ok(())
    })
    .unwrap();
    // Copying into a database that is not empty is refused.
    assert!(db::copy_sqlite_to_postgres(&lite, &pg, |_, _| {}).is_err());
}

/// The recovery e-mail and reset links behave the same on PostgreSQL
/// (the same steps as the SQLite unit test in db.rs).
#[test]
fn password_resets_on_postgres() {
    let Some(url) = common::pg_test_database() else {
        eprintln!("XBNC_TEST_POSTGRES is not set; skipped");
        return;
    };
    let pg = Db::open_postgres(&url, xbncd::server::tls_client_config().unwrap()).unwrap();
    pg.with(|c| check_password_resets(c)).unwrap();
}

fn check_password_resets(c: &xbncd::sql::Conn) -> anyhow::Result<()> {
    use xbncd::db::*;
    let u = create_user(c, "resetme", "h", false)?;
    assert_eq!(user_email_enc(c, u)?, None);
    set_user_email_enc(c, u, Some("enc-mail"))?;
    assert_eq!(user_email_enc(c, u)?.as_deref(), Some("enc-mail"));
    let later = now_ms() + 60_000;
    create_password_reset(c, "t1", u, later)?;
    assert!(last_password_reset(c, u)?.is_some());
    create_password_reset(c, "t2", u, later)?;
    assert_eq!(
        peek_password_reset(c, "t1")?,
        None,
        "only the newest link works"
    );
    assert_eq!(peek_password_reset(c, "t2")?, Some(u));
    assert_eq!(password_link_purpose(c, "t2")?.as_deref(), Some("reset"));
    assert_eq!(take_password_reset(c, "t2")?, Some(u));
    assert_eq!(take_password_reset(c, "t2")?, None, "a link works once");
    create_password_reset(c, "old", u, now_ms() - 1)?;
    assert_eq!(peek_password_reset(c, "old")?, None, "expired");
    create_password_reset(c, "t3", u, later)?;
    set_password_by_id(c, u, "h2")?;
    assert_eq!(
        peek_password_reset(c, "t3")?,
        None,
        "a new password cancels links"
    );
    create_password_reset(c, "t4", u, later)?;
    set_user_password(c, "RESETME", "h3")?;
    assert_eq!(peek_password_reset(c, "t4")?, None);
    create_password_link(c, "inv", u, later, "invite")?;
    assert_eq!(password_link_purpose(c, "inv")?.as_deref(), Some("invite"));
    assert_eq!(take_password_reset(c, "inv")?, Some(u));
    create_password_reset(c, "t5", u, later)?;
    set_user_email_enc(c, u, None)?;
    assert_eq!(user_email_enc(c, u)?, None);
    assert!(delete_user(c, "resetme")?);
    assert_eq!(peek_password_reset(c, "t5")?, None, "gone with the account");
    record_login(c, "192.0.2.9", "bob", "web", true, "ok")?;
    record_login(c, "192.0.2.10", "bob", "web", false, "bad password")?;
    assert!(known_login_address(c, "bob", "192.0.2.9", 90)?);
    assert!(
        !known_login_address(c, "bob", "192.0.2.10", 90)?,
        "failures do not count"
    );
    assert!(!known_login_address(c, "carol", "192.0.2.9", 90)?);
    Ok(())
}

/// Moving a read marker again works on PostgreSQL (in 1.0.0 the second
/// update failed there: "column reference ts is ambiguous").
#[test]
fn read_markers_move_forward_on_postgres() {
    let Some(url) = common::pg_test_database() else {
        eprintln!("XBNC_TEST_POSTGRES is not set; skipped");
        return;
    };
    let pg = Db::open_postgres(&url, xbncd::server::tls_client_config().unwrap()).unwrap();
    pg.with(|c| {
        use xbncd::db::*;
        let u = create_user(c, "marker", "h", false)?;
        let n = create_network(
            c,
            u,
            &NewNetwork {
                name: "net".into(),
                host: "irc.example.org".into(),
                port: 6697,
                tls: true,
                nick: "marker".into(),
                username: "marker".into(),
                realname: "Marker".into(),
                server_password_enc: None,
                sasl_username: None,
                sasl_password_enc: None,
            },
            10,
        )?;
        set_read_marker(c, n, "#xbnc", "#xbnc", 5)?;
        set_read_marker(c, n, "#XBNC", "#xbnc", 9)?;
        set_read_marker(c, n, "#xbnc", "#xbnc", 3)?;
        let m = read_markers(c, n)?;
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].2, 9, "never goes back");
        Ok(())
    })
    .unwrap();
}
