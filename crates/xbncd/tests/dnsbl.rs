//! DNS blocklists: a listed address cannot log in over IRC, in the panel or
//! with an API token; exceptions and turning it off let it in again.
//! (Its own test binary: the fake resolver is global to the process.)

mod common;
use common::*;
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

async fn http(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    headers: &str,
    body: &str,
) -> (u16, String, String) {
    let mut s = tokio::net::TcpStream::connect(addr).await.unwrap();
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{headers}\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).await.unwrap();
    let mut out = Vec::new();
    s.read_to_end(&mut out).await.unwrap();
    let text = String::from_utf8_lossy(&out).to_string();
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let status = head.split(' ').nth(1).unwrap().parse().unwrap();
    let start = body.find(['{', '[']).unwrap_or(0);
    let end = body.rfind(['}', ']']).map(|e| e + 1).unwrap_or(body.len());
    (status, head.to_string(), body[start..end].to_string())
}

fn listed_everywhere(_ip: std::net::IpAddr, zone: &str) -> Vec<std::net::IpAddr> {
    if zone == "bl.test" {
        vec!["127.0.0.2".parse().unwrap()]
    } else {
        Vec::new()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn listed_addresses_cannot_log_in() {
    xbncd::dnsbl::set_test_resolver(listed_everywhere);
    let h = Harness::start().await;
    let web = h.running.as_ref().unwrap().web_addr.unwrap();
    let login = json!({"username": "alice", "password": PASSWORD}).to_string();
    let (s, head, body) = http(web, "POST", "/api/v1/auth/login", "", &login).await;
    assert_eq!(s, 200, "{body}");
    let cookie = head
        .lines()
        .find(|l| {
            l.to_ascii_lowercase()
                .starts_with("set-cookie: xbnc_session=")
        })
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .split_once(": ")
        .unwrap()
        .1
        .to_string();
    let csrf = serde_json::from_str::<Value>(&body).unwrap()["csrf"]
        .as_str()
        .unwrap()
        .to_string();
    let auth = format!("Cookie: {cookie}\r\nX-CSRF-Token: {csrf}\r\n");
    // An API token, to try it later.
    let (s, _, tok) = http(
        web,
        "POST",
        "/api/v1/tokens",
        &auth,
        &json!({"name": "t", "scope": "read"}).to_string(),
    )
    .await;
    assert!(s == 200 || s == 201, "{tok}");
    let token = serde_json::from_str::<Value>(&tok).unwrap()["token"]
        .as_str()
        .unwrap()
        .to_string();

    // The address checker works before turning blocking on.
    let (s, _, r) = http(
        web,
        "POST",
        "/api/v1/security/dnsbl/check",
        &auth,
        &json!({"ip": "203.0.113.7", "zones": ["bl.test", "clean.test"]}).to_string(),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert!(r.contains("\"zone\":\"bl.test\""), "{r}");

    let (_, _, cur) = http(web, "GET", "/api/v1/settings", &auth, "").await;
    let mut settings: Value = serde_json::from_str(&cur).unwrap();
    let settings = settings.get_mut("current").cloned().unwrap_or(settings);
    let mut on = settings.clone();
    on["dnsbl"] = json!({"enabled": true, "zones": ["clean.test", "bl.test=127.0.0.2"], "exceptions": [], "cache_minutes": 60});
    let (s, _, r) = http(web, "PUT", "/api/v1/settings", &auth, &on.to_string()).await;
    assert_eq!(s, 200, "{r}");

    // IRC: refused before the login, with the zone named.
    let mut c = Client::connect(h.addr).await;
    c.send("NICK alice").await;
    let seen = c.read_until("ERROR").await;
    assert!(seen.iter().any(|l| l.contains("bl.test")), "{seen:#?}");
    // Panel and API token: refused too.
    let (s, _, r) = http(web, "POST", "/api/v1/auth/login", "", &login).await;
    assert_eq!(s, 403, "{r}");
    assert!(r.contains("bl.test"), "{r}");
    let (s, _, r) = http(
        web,
        "GET",
        "/api/v1/networks",
        &format!("Authorization: Bearer {token}\r\n"),
        "",
    )
    .await;
    assert_eq!(s, 403, "{r}");

    // An exception lets the address in (the cache is cleared on save).
    let mut except = on.clone();
    except["dnsbl"]["exceptions"] = json!(["127.0.0.0/8", "::1"]);
    let (s, _, r) = http(web, "PUT", "/api/v1/settings", &auth, &except.to_string()).await;
    assert_eq!(s, 200, "{r}");
    let (s, _, r) = http(web, "POST", "/api/v1/auth/login", "", &login).await;
    assert_eq!(s, 200, "{r}");
    // Answers that are not the configured code do not block.
    let mut other = on.clone();
    other["dnsbl"]["zones"] = json!(["bl.test=127.0.0.9"]);
    let (s, _, r) = http(web, "PUT", "/api/v1/settings", &auth, &other.to_string()).await;
    assert_eq!(s, 200, "{r}");
    let (s, _, _) = http(web, "POST", "/api/v1/auth/login", "", &login).await;
    assert_eq!(s, 200);
    let (_, _, r) = http(web, "GET", "/api/v1/security", &auth, "").await;
    assert!(
        r.contains("DNS blocklist"),
        "the refusals are in the login log: {r}"
    );
}
