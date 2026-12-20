//! The panel as an IRC client (chat over WebSocket), mentions, per-channel
//! history and notification settings, against a real bouncer and the
//! scripted IRC server.

mod common;
use common::*;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_tungstenite::tungstenite::{client::IntoClientRequest, Message as Ws};

/// A minimal HTTP/1.1 client for the panel API.
struct Http {
    addr: std::net::SocketAddr,
    cookie: String,
    csrf: String,
}

async fn raw(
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
    (status, head.to_string(), body.to_string())
}

impl Http {
    async fn login(addr: std::net::SocketAddr) -> Http {
        Http::login_as(addr, "alice", PASSWORD).await
    }

    async fn login_as(addr: std::net::SocketAddr, user: &str, password: &str) -> Http {
        let body = json!({"username": user, "password": password}).to_string();
        let (status, head, body) = raw(addr, "POST", "/api/v1/auth/login", "", &body).await;
        assert_eq!(status, 200, "{head}{body}");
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
        Http { addr, cookie, csrf }
    }

    async fn call(&self, method: &str, path: &str, body: Value) -> (u16, Value) {
        let headers = format!("Cookie: {}\r\nX-CSRF-Token: {}\r\n", self.cookie, self.csrf);
        let b = if body.is_null() {
            String::new()
        } else {
            body.to_string()
        };
        let (status, _, body) = raw(self.addr, method, path, &headers, &b).await;
        // Chunked bodies: take the JSON between the first { or [ and the end.
        let start = body.find(['{', '[']).unwrap_or(0);
        let end = body.rfind(['}', ']']).map(|e| e + 1).unwrap_or(body.len());
        (
            status,
            serde_json::from_str(&body[start..end]).unwrap_or(Value::Null),
        )
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn panel_chat_mentions_and_channel_history() {
    let mut h = Harness::start().await;
    let web = h.running.as_ref().unwrap().web_addr.unwrap();
    let http = Http::login(web).await;
    let (_, nets) = http.call("GET", "/api/v1/networks", Value::Null).await;
    let nid = nets[0]["id"].as_i64().unwrap();

    // The chat: the panel attaches as one more client of the user.
    let mut req = format!("ws://{web}/api/v1/networks/{nid}/chat")
        .into_client_request()
        .unwrap();
    req.headers_mut()
        .insert("Cookie", http.cookie.parse().unwrap());
    req.headers_mut()
        .insert("Origin", format!("http://{web}").parse().unwrap());
    let (mut ws, _) = tokio_tungstenite::connect_async(req).await.unwrap();
    async fn until(
        ws: &mut (impl StreamExt<Item = Result<Ws, tokio_tungstenite::tungstenite::Error>> + Unpin),
        needle: &str,
    ) -> String {
        loop {
            let m = tokio::time::timeout(std::time::Duration::from_secs(5), ws.next())
                .await
                .unwrap_or_else(|_| panic!("never got {needle}"))
                .unwrap()
                .unwrap();
            if let Ws::Text(t) = m {
                let v: Value = serde_json::from_str(&t).unwrap();
                let line = v["line"].as_str().unwrap_or("").to_string();
                if line.contains(needle) || t.contains(needle) {
                    return line;
                }
            }
        }
    }
    until(&mut ws, " 366 ").await;
    // Messages from the network arrive live, with their time.
    h.ircd
        .send(":bob!b@fake PRIVMSG #test :alice: are you there?");
    let l = until(&mut ws, "are you there?").await;
    assert!(l.starts_with("@") && l.contains("time="), "{l}");
    // Writing from the panel goes to the network as the user.
    ws.send(Ws::Text(
        json!({"line": "PRIVMSG #test :yes, from the panel"})
            .to_string()
            .into(),
    ))
    .await
    .unwrap();
    h.ircd.expect("PRIVMSG #test :yes, from the panel").await;
    until(&mut ws, "yes, from the panel").await; // echo-message
                                                 // Commands outside the allowed list are refused.
    ws.send(Ws::Text(json!({"line": "QUIT :bye"}).to_string().into()))
        .await
        .unwrap();
    until(&mut ws, "not available in the panel chat").await;
    // Any other command goes to the network, as from an IRC client.
    for line in [
        "OPER y2k secret",
        "LIST",
        "WHOWAS bob",
        "KILL bob :flooding the network",
    ] {
        ws.send(Ws::Text(json!({ "line": line }).to_string().into()))
            .await
            .unwrap();
        h.ircd.expect(line).await;
    }
    // Reading in the panel moves the read marker for every device.
    let ts = xbncd::util::format_server_time(xbncd::db::now_ms());
    ws.send(Ws::Text(
        json!({"line": format!("MARKREAD #test timestamp={ts}")})
            .to_string()
            .into(),
    ))
    .await
    .unwrap();
    until(&mut ws, "MARKREAD #test timestamp=").await;
    // The panel counts as a connected client.
    let (_, st) = http
        .call("GET", &format!("/api/v1/networks/{nid}"), Value::Null)
        .await;
    assert!(
        st.to_string().contains("(panel)") || st.to_string().contains("\"web\""),
        "{st}"
    );

    // Mentions.
    let (_, m) = http.call("GET", "/api/v1/mentions", Value::Null).await;
    assert_eq!(m["mentions"][0]["text"], "alice: are you there?", "{m}");
    assert_eq!(m["mentions"][0]["network"], "fake");
    assert_eq!(m["mentions"].as_array().unwrap().len(), 1);

    // A channel that is not stored.
    let (s, _) = http
        .call(
            "PUT",
            &format!("/api/v1/networks/{nid}/channels/%23test/history"),
            json!({"retention_days": -1}),
        )
        .await;
    assert_eq!(s, 200);
    let (_, ch) = http
        .call(
            "GET",
            &format!("/api/v1/networks/{nid}/channels"),
            Value::Null,
        )
        .await;
    assert_eq!(ch[0]["retention_days"], -1, "{ch}");
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    h.ircd.send(":bob!b@fake PRIVMSG #test :this is not kept");
    until(&mut ws, "this is not kept").await;
    let (_, hist) = http
        .call(
            "GET",
            &format!("/api/v1/networks/{nid}/history?target=%23test&q=kept"),
            Value::Null,
        )
        .await;
    assert_eq!(hist["messages"].as_array().unwrap().len(), 0, "{hist}");
    let (s, _) = http
        .call(
            "PUT",
            &format!("/api/v1/networks/{nid}/channels/%23nowhere/history"),
            json!({"retention_days": 5}),
        )
        .await;
    assert_eq!(s, 404);

    // Notification settings: validated, token masked, test reports errors.
    let (s, v) = http
        .call(
            "PUT",
            "/api/v1/me/notifications",
            json!({"enabled": true, "webhook_url": "http://plain"}),
        )
        .await;
    assert_eq!(s, 400, "{v}");
    let (s, v) = http
        .call("PUT", "/api/v1/me/notifications", json!({"enabled": true, "telegram_token": "123:secretsecret", "telegram_chat": "42", "push": false}))
        .await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["settings"]["telegram_token"], "…cret");
    let (_, v) = http
        .call("GET", "/api/v1/me/notifications", Value::Null)
        .await;
    assert_eq!(v["settings"]["telegram_token"], "…cret");
    assert_eq!(v["email_available"], false);
    // Saving with the masked token keeps it.
    let (s, _) = http
        .call("PUT", "/api/v1/me/notifications", json!({"enabled": true, "telegram_token": "…cret", "telegram_chat": "42", "push": false}))
        .await;
    assert_eq!(s, 200);
    // A new token pasted after the hint is refused (it used to keep the old one).
    let (s, v) = http
        .call("PUT", "/api/v1/me/notifications", json!({"enabled": true, "telegram_token": "…cret456:newtoken", "telegram_chat": "42", "push": false}))
        .await;
    assert_eq!(s, 400, "{v}");
    assert_eq!(
        v["message"],
        "Bot token: empty the field and paste the whole token"
    );
    // A whole new token replaces it.
    let (s, v) = http
        .call("PUT", "/api/v1/me/notifications", json!({"enabled": true, "telegram_token": "456:anothertoken", "telegram_chat": "42", "push": false}))
        .await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["settings"]["telegram_token"], "…oken");
    let (_, k) = http.call("GET", "/api/v1/push/key", Value::Null).await;
    assert_eq!(k["public_key"].as_str().unwrap().len(), 87, "{k}");
    let (s, _) = http
        .call("POST", "/api/v1/me/push", json!({"endpoint": "https://push.example.org/x", "keys": {"p256dh": "bad", "auth": "bad"}}))
        .await;
    assert_eq!(s, 400);
    drop(ws);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn developer_mode_installs_changed_plugins_and_streams_logs() {
    let h = Harness::start().await;
    let web = h.running.as_ref().unwrap().web_addr.unwrap();
    let http = Http::login(web).await;
    let (st, dev) = http
        .call("PUT", "/api/v1/plugins/dev", json!({"enabled": true}))
        .await;
    assert_eq!(st, 200, "{dev}");
    assert_eq!(dev["enabled"], true);
    let folder = std::path::PathBuf::from(dev["folder"].as_str().unwrap());

    let mut req = format!("ws://{web}/api/v1/plugins/logs")
        .into_client_request()
        .unwrap();
    req.headers_mut()
        .insert("Cookie", http.cookie.parse().unwrap());
    req.headers_mut()
        .insert("Origin", format!("http://{web}").parse().unwrap());
    let (mut ws, _) = tokio_tungstenite::connect_async(req).await.unwrap();

    std::fs::write(
        folder.join("dice.wasm"),
        include_bytes!("../../../sdk/c/examples/dice.wasm"),
    )
    .unwrap();
    let line = loop {
        let m = tokio::time::timeout(std::time::Duration::from_secs(10), ws.next())
            .await
            .expect("a log line")
            .unwrap()
            .unwrap();
        if let Ws::Text(t) = m {
            break serde_json::from_str::<Value>(&t).unwrap();
        }
    };
    assert_eq!(line["level"], "info", "{line}");
    assert!(
        line["text"].as_str().unwrap().starts_with("installed"),
        "{line}"
    );
    let (_, list) = http.call("GET", "/api/v1/plugins", Value::Null).await;
    let p = list["plugins"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == line["plugin"])
        .unwrap()
        .clone();
    assert_eq!(p["installed_by"], "developer mode");
    // It is turned on in the networks of whoever enabled developer mode.
    let (_, nets) = http.call("GET", "/api/v1/networks", Value::Null).await;
    let nid = nets[0]["id"].as_i64().unwrap();
    let (_, np) = http
        .call(
            "GET",
            &format!("/api/v1/networks/{nid}/plugins"),
            Value::Null,
        )
        .await;
    let dice = np["plugins"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == "dice")
        .unwrap()
        .clone();
    assert_eq!(dice["enabled"], true, "{np}");

    // A manifest next to the file is packed in by itself.
    let mut manifest: Value =
        serde_json::from_str(include_str!("../../../sdk/c/examples/dice.json")).unwrap();
    manifest["version"] = json!("9.9.9");
    std::fs::write(folder.join("dice.json"), manifest.to_string()).unwrap();
    let line = loop {
        let m = tokio::time::timeout(std::time::Duration::from_secs(10), ws.next())
            .await
            .expect("a log line")
            .unwrap()
            .unwrap();
        if let Ws::Text(t) = m {
            break serde_json::from_str::<Value>(&t).unwrap();
        }
    };
    assert!(
        line["text"]
            .as_str()
            .unwrap()
            .starts_with("installed 9.9.9"),
        "{line}"
    );

    // A broken file is reported, not installed.
    std::fs::write(folder.join("broken.wasm"), b"not wasm").unwrap();
    let line = loop {
        let m = tokio::time::timeout(std::time::Duration::from_secs(10), ws.next())
            .await
            .expect("a log line")
            .unwrap()
            .unwrap();
        if let Ws::Text(t) = m {
            break serde_json::from_str::<Value>(&t).unwrap();
        }
    };
    assert_eq!(line["level"], "error", "{line}");
    assert_eq!(line["plugin"], "broken.wasm");

    // A WebSocket from another site is refused.
    let mut req = format!("ws://{web}/api/v1/plugins/logs")
        .into_client_request()
        .unwrap();
    req.headers_mut()
        .insert("Cookie", http.cookie.parse().unwrap());
    req.headers_mut()
        .insert("Origin", "https://evil.example".parse().unwrap());
    assert!(tokio_tungstenite::connect_async(req).await.is_err());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn plugin_catalog_one_click_install() {
    let h = Harness::start().await;
    let web = h.running.as_ref().unwrap().web_addr.unwrap();
    let http = Http::login(web).await;
    let (st, cat) = http
        .call("GET", "/api/v1/plugins/catalog", Value::Null)
        .await;
    assert_eq!(st, 200, "{cat}");
    let ids: Vec<&str> = cat["plugins"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    for id in ["seen", "remind", "tell", "poll", "chanstats", "antiflood"] {
        assert!(ids.contains(&id), "{id} missing from {ids:?}");
    }
    let (st, r) = http
        .call("POST", "/api/v1/plugins/catalog/remind", Value::Null)
        .await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["id"], "remind");
    let (_, cat) = http
        .call("GET", "/api/v1/plugins/catalog", Value::Null)
        .await;
    let remind = cat["plugins"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == "remind")
        .unwrap()
        .clone();
    assert_eq!(remind["installed_version"], "1.1.0");
    let (st, _) = http
        .call("POST", "/api/v1/plugins/catalog/nope", Value::Null)
        .await;
    assert_eq!(st, 404);
    // The menu count: with the remote catalogue off there is nothing new.
    let (st, n) = http
        .call("GET", "/api/v1/plugins/catalog-news", Value::Null)
        .await;
    assert_eq!(st, 200, "{n}");
    assert_eq!(n, json!({"new": [], "updates": []}));
    let (st, _) = http
        .call("POST", "/api/v1/plugins/catalog-news", Value::Null)
        .await;
    assert_eq!(st, 200);
}

/// A tiny SMTP server; returns the port and every message (whole sessions).
async fn fake_smtp() -> (u16, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
    use tokio::io::{AsyncBufReadExt, BufReader};
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = l.local_addr().unwrap().port();
    let got = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let g = got.clone();
    tokio::spawn(async move {
        loop {
            let Ok((s, _)) = l.accept().await else { return };
            let g = g.clone();
            tokio::spawn(async move {
                let mut s = BufReader::new(s);
                s.get_mut().write_all(b"220 hi\r\n").await.unwrap();
                let (mut all, mut data) = (String::new(), false);
                loop {
                    let mut line = String::new();
                    if s.read_line(&mut line).await.unwrap_or(0) == 0 {
                        break;
                    }
                    all.push_str(&line);
                    if data {
                        if line == ".\r\n" {
                            data = false;
                            s.get_mut().write_all(b"250 ok\r\n").await.unwrap();
                        }
                        continue;
                    }
                    let r: &[u8] = if line.starts_with("DATA") {
                        data = true;
                        b"354 go\r\n"
                    } else if line.starts_with("QUIT") {
                        let _ = s.get_mut().write_all(b"221 bye\r\n").await;
                        break;
                    } else {
                        b"250 ok\r\n"
                    };
                    s.get_mut().write_all(r).await.unwrap();
                }
                g.lock().unwrap().push(all);
            });
        }
    });
    (port, got)
}

/// Own keywords notify like the nick; muted conversations and quiet hours
/// do not notify.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn keywords_muting_and_quiet_hours() {
    let h = Harness::start().await;
    let web = h.running.as_ref().unwrap().web_addr.unwrap();
    let http = Http::login(web).await;
    let (_, nets) = http.call("GET", "/api/v1/networks", Value::Null).await;
    let nid = nets[0]["id"].as_i64().unwrap();
    let (port, got) = fake_smtp().await;
    let (s, b) = http
        .call(
            "PUT",
            "/api/v1/settings/smtp",
            json!({"host": "127.0.0.1", "port": port, "security": "none", "username": "",
                   "password": "", "from": "xbnc@example.org"}),
        )
        .await;
    assert_eq!(s, 200, "{b}");
    let (s, _) = http
        .call("PUT", "/api/v1/me/timezone", json!({"timezone": "UTC"}))
        .await;
    assert_eq!(s, 200);
    let (_, cur) = http
        .call("GET", "/api/v1/me/notifications", Value::Null)
        .await;
    let mut base = cur["settings"].clone();
    base["enabled"] = json!(true);
    base["push"] = json!(false);
    base["only_when_away"] = json!(false);
    base["login_notice"] = json!("off");
    base["email"] = json!("alice@example.org");
    base["keywords"] = json!(["release"]);
    let put = |v: Value| {
        let http = &http;
        async move {
            let (s, b) = http.call("PUT", "/api/v1/me/notifications", v).await;
            assert_eq!(s, 200, "{b}");
        }
    };
    let count = || got.lock().unwrap().len();
    let wait_for = |n: usize| {
        let got = got.clone();
        async move {
            for _ in 0..100 {
                if got.lock().unwrap().len() >= n {
                    return;
                }
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
            panic!("expected {n} e-mails");
        }
    };
    put(base.clone()).await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;

    // A keyword (whole word, any case) notifies.
    h.ircd.send(":bob!b@fake PRIVMSG #test :The RELEASE is out");
    wait_for(1).await;
    assert!(got.lock().unwrap()[0].contains("The RELEASE is out"));
    // Part of a word does not.
    h.ircd.send(":bob!b@fake PRIVMSG #test :prereleases happen");
    tokio::time::sleep(std::time::Duration::from_millis(700)).await;
    assert_eq!(count(), 1);

    // A muted channel stays quiet, even for the nick.
    let mut muted = base.clone();
    muted["muted"] = json!([format!("{nid}:#test")]);
    put(muted).await;
    h.ircd
        .send(":bob!b@fake PRIVMSG #test :release again, alice");
    tokio::time::sleep(std::time::Duration::from_millis(700)).await;
    assert_eq!(count(), 1, "muted");

    // Quiet hours around now (UTC) stay quiet too.
    let now = xbncd::db::now_ms() / 60_000 % 1440;
    let hm = |m: i64| format!("{:02}:{:02}", (m.rem_euclid(1440)) / 60, m.rem_euclid(60));
    let mut quiet = base.clone();
    quiet["quiet_from"] = json!(hm(now - 30));
    quiet["quiet_to"] = json!(hm(now + 30));
    put(quiet).await;
    h.ircd.send(":bob!b@fake PRIVMSG #test :release at night");
    tokio::time::sleep(std::time::Duration::from_millis(700)).await;
    assert_eq!(count(), 1, "quiet hours");

    // Back to normal: it notifies again.
    put(base.clone()).await;
    h.ircd.send(":bob!b@fake PRIVMSG #test :release in the day");
    wait_for(2).await;
}

/// The raw traffic of a network, captured on demand, with passwords hidden.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn raw_traffic_capture() {
    let mut h = Harness::start().await;
    let web = h.running.as_ref().unwrap().web_addr.unwrap();
    let http = Http::login(web).await;
    let (_, nets) = http.call("GET", "/api/v1/networks", Value::Null).await;
    let nid = nets[0]["id"].as_i64().unwrap();
    let path = format!("/api/v1/networks/{nid}/raw");
    let (_, r) = http.call("GET", &path, Value::Null).await;
    assert_eq!(r["seconds_left"], 0, "nothing until started");
    let (s, _) = http.call("POST", &path, json!({"minutes": 5})).await;
    assert_eq!(s, 200);
    h.ircd.send(":bob!b@fake PRIVMSG #test :raw hello");
    let mut c = Client::connect(h.addr).await;
    c.send(&format!("PASS alice:{PASSWORD}")).await;
    c.send("NICK alice").await;
    c.send("USER alice 0 * :A").await;
    c.read_until(" 001 ").await;
    c.send("PRIVMSG NickServ :IDENTIFY alice topsecret").await;
    h.ircd.expect("PRIVMSG NickServ").await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let (_, r) = http.call("GET", &path, Value::Null).await;
    let all = r.to_string();
    assert!(
        all.contains("raw hello") && all.contains("\"dir\":\"in\""),
        "{all}"
    );
    assert!(
        all.contains("\"dir\":\"out\"") && all.contains("NickServ"),
        "{all}"
    );
    assert!(!all.contains("topsecret"), "passwords hidden: {all}");
    assert!(r["seconds_left"].as_u64().unwrap() > 250);
    let last = r["lines"].as_array().unwrap().last().unwrap()["seq"]
        .as_u64()
        .unwrap();
    let (_, r2) = http
        .call("GET", &format!("{path}?since={last}"), Value::Null)
        .await;
    assert_eq!(r2["lines"].as_array().unwrap().len(), 0);
    let (s, _) = http.call("DELETE", &path, Value::Null).await;
    assert_eq!(s, 200);
    let (_, r) = http.call("GET", &path, Value::Null).await;
    assert_eq!(r["lines"].as_array().unwrap().len(), 0);
}

/// The `*status` commands the panel offers (1.1.6): backup servers, jumping
/// to one, trusted certificates, the local address, channel state and
/// order, restarting a module, deleting history by kind, the notice to every
/// user, the message of the day and moving a network.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_commands_in_the_panel() {
    let mut h = Harness::start().await;
    let web = h.running.as_ref().unwrap().web_addr.unwrap();
    let http = Http::login(web).await;
    let (_, nets) = http.call("GET", "/api/v1/networks", Value::Null).await;
    let nid = nets[0]["id"].as_i64().unwrap();
    let net = format!("/api/v1/networks/{nid}");
    let irc_port = h.ircd.addr.port();

    // The connection: main server in use, nothing trusted, automatic address.
    let (st, c) = http
        .call("GET", &format!("{net}/connection"), Value::Null)
        .await;
    assert_eq!(st, 200, "{c}");
    assert_eq!(c["servers"].as_array().unwrap().len(), 1);
    assert_eq!(c["servers"][0]["main"], true);
    assert_eq!(c["servers"][0]["in_use"], true);
    assert_eq!(c["bind_host"], "");
    assert_eq!(c["can_bind"], true);
    assert_eq!(c["local_address"], "127.0.0.1");

    // Backup servers.
    let servers = format!("{net}/servers");
    let (st, r) = http
        .call(
            "POST",
            &servers,
            json!({"host": "localhost", "port": irc_port, "tls": false, "password": "srvpass"}),
        )
        .await;
    assert_eq!(st, 200, "{r}");
    let (st, r) = http
        .call(
            "POST",
            &servers,
            json!({"host": "LOCALHOST", "port": irc_port}),
        )
        .await;
    assert_eq!(st, 400, "duplicate: {r}");
    let (st, _) = http
        .call("POST", &servers, json!({"host": "bad host", "port": 6667}))
        .await;
    assert_eq!(st, 400);
    let (st, _) = http
        .call(
            "POST",
            &servers,
            json!({"host": "irc2.example.org", "port": 6697, "tls": true}),
        )
        .await;
    assert_eq!(st, 200);
    let (_, c) = http
        .call("GET", &format!("{net}/connection"), Value::Null)
        .await;
    assert_eq!(c["servers"].as_array().unwrap().len(), 3, "{c}");
    assert_eq!(c["servers"][1]["has_password"], true);
    assert!(!c.to_string().contains("srvpass"), "password never shown");
    let (st, _) = http
        .call("DELETE", &format!("{servers}/2"), Value::Null)
        .await;
    assert_eq!(st, 200);
    let (st, _) = http
        .call("DELETE", &format!("{servers}/0"), Value::Null)
        .await;
    assert_eq!(st, 404, "the main server is changed in Configuration");
    let (st, _) = http
        .call("DELETE", &format!("{servers}/9"), Value::Null)
        .await;
    assert_eq!(st, 404);

    // Jump to the backup (the same test server under another name).
    let (st, r) = http
        .call("POST", &format!("{net}/jump"), json!({"server": 1}))
        .await;
    assert_eq!(st, 200, "{r}");
    h.ircd.expect("PASS srvpass").await;
    h.ircd.expect("NICK").await;
    let mut in_use = Value::Null;
    for _ in 0..50 {
        let (_, c) = http
            .call("GET", &format!("{net}/connection"), Value::Null)
            .await;
        in_use = c["servers"][1]["in_use"].clone();
        if in_use == true {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert_eq!(in_use, true);
    let (st, _) = http
        .call("POST", &format!("{net}/jump"), json!({"server": 7}))
        .await;
    assert_eq!(st, 404);

    // Trusted certificates.
    let fps = format!("{net}/fingerprints");
    let fp = "3f9a00112233445566778899aabbccddeeff0123456789abcdef1032547698c2";
    let (st, _) = http
        .call(
            "POST",
            &fps,
            json!({"fingerprint": xbncd::certs::colon_hex(fp)}),
        )
        .await;
    assert_eq!(st, 200);
    let (st, _) = http.call("POST", &fps, json!({"fingerprint": fp})).await;
    assert_eq!(st, 400, "already trusted");
    let (st, _) = http.call("POST", &fps, json!({"fingerprint": "abc"})).await;
    assert_eq!(st, 400);
    let (_, c) = http
        .call("GET", &format!("{net}/connection"), Value::Null)
        .await;
    assert_eq!(c["fingerprints"][0]["sha256"], fp);
    let (st, _) = http
        .call("DELETE", &format!("{fps}/{fp}"), Value::Null)
        .await;
    assert_eq!(st, 200);
    let (st, _) = http
        .call("DELETE", &format!("{fps}/{fp}"), Value::Null)
        .await;
    assert_eq!(st, 404);

    // Reading a server's certificate: a plain-text server has none...
    let cert = format!("{net}/certificate");
    let (st, r) = http.call("POST", &cert, json!({"server": 0})).await;
    assert_eq!(st, 400, "{r}");
    // ...and a TLS one shows its fingerprint and that it does not validate.
    let (pem, key) = xbncd::certs::generate("irc.self-signed.test").unwrap();
    let (chain, key) = xbncd::certs::parse(&pem, &key).unwrap();
    let tls = std::sync::Arc::new(
        rustls::ServerConfig::builder_with_provider(std::sync::Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(chain, key)
        .unwrap(),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let tport = l.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((s, _)) = l.accept().await {
            let _ = tokio_rustls::TlsAcceptor::from(tls.clone()).accept(s).await;
        }
    });
    let (st, _) = http
        .call(
            "POST",
            &servers,
            json!({"host": "127.0.0.1", "port": tport, "tls": true}),
        )
        .await;
    assert_eq!(st, 200);
    let (st, r) = http.call("POST", &cert, json!({"server": 2})).await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(
        r["sha256"],
        xbncd::certs::fingerprints(&pem).unwrap().sha256
    );
    assert_eq!(r["valid"], false);
    assert_eq!(r["trusted"], false);
    let (st, _) = http
        .call("DELETE", &format!("{servers}/2"), Value::Null)
        .await;
    assert_eq!(st, 200);

    // Local address: an address of this machine, a name of it, or automatic.
    let bind = format!("{net}/bind-host");
    let (st, r) = http
        .call("PUT", &bind, json!({"bind_host": "127.0.0.1"}))
        .await;
    assert_eq!((st, r["bind_host"].as_str()), (200, Some("127.0.0.1")));
    let (st, r) = http
        .call("PUT", &bind, json!({"bind_host": "203.0.113.250"}))
        .await;
    assert_eq!(st, 400);
    assert!(
        r.to_string().contains("not an address of this server"),
        "{r}"
    );
    let (st, _) = http
        .call("PUT", &bind, json!({"bind_host": "bad_name!"}))
        .await;
    assert_eq!(st, 400);
    let (st, r) = http
        .call("PUT", &bind, json!({"bind_host": "LocalHost."}))
        .await;
    assert_eq!((st, r["bind_host"].as_str()), (200, Some("localhost")));
    let (_, c) = http
        .call("GET", &format!("{net}/connection"), Value::Null)
        .await;
    assert_eq!(c["bind_host"], "localhost");
    // A local address of the same family as the server: no warning.
    assert_eq!(c["bind_mismatch"], Value::Null);
    let (st, r) = http.call("PUT", &bind, json!({"bind_host": ""})).await;
    assert_eq!((st, r["bind_host"].as_str()), (200, Some("")));
    // The other family when the local address cannot connect.
    assert_eq!(c["bind_fallback"], true);
    let fb = format!("{net}/bind-fallback");
    let (st, r) = http.call("PUT", &fb, json!({"on": false})).await;
    assert_eq!((st, r["bind_fallback"].as_bool()), (200, Some(false)));
    let (_, c) = http
        .call("GET", &format!("{net}/connection"), Value::Null)
        .await;
    assert_eq!(c["bind_fallback"], false);
    let (st, _) = http.call("PUT", &fb, json!({"on": true})).await;
    assert_eq!(st, 200);
    let uid = nets[0]["user_id"].as_i64().unwrap();
    let ubind = format!("/api/v1/users/{uid}/bind-host");
    let (st, r) = http
        .call("PUT", &ubind, json!({"bind_host": "127.0.0.1"}))
        .await;
    assert_eq!(st, 200, "{r}");
    let (_, r) = http.call("GET", &ubind, Value::Null).await;
    assert_eq!(r["bind_host"], "127.0.0.1");
    let (_, c) = http
        .call("GET", &format!("{net}/connection"), Value::Null)
        .await;
    assert_eq!(c["user_bind_host"], "127.0.0.1");
    let (st, _) = http.call("PUT", &ubind, json!({"bind_host": ""})).await;
    assert_eq!(st, 200);

    // Channels: hidden from the clients, disabled, and their order.
    let chan = format!("{net}/channels/%23test/state");
    let chans = format!("{net}/channels");
    let (st, r) = http.call("PUT", &chan, json!({"detached": true})).await;
    assert_eq!(st, 200, "{r}");
    let (_, list) = http.call("GET", &chans, Value::Null).await;
    let test = list
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "#test")
        .unwrap()
        .clone();
    assert_eq!(test["detached"], true, "{list}");
    let (st, _) = http.call("PUT", &chan, json!({"detached": false})).await;
    assert_eq!(st, 200);
    let (_, list) = http.call("GET", &chans, Value::Null).await;
    assert_eq!(list[0]["detached"], false);
    // After the reconnections above, wait until the channel is joined again:
    // only a joined channel is left with PART when it is turned off.
    let deadline = std::time::Instant::now() + WAIT;
    loop {
        let (_, list) = http.call("GET", &chans, Value::Null).await;
        let joined = list
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["name"] == "#test" && c["joined"] == true);
        if joined {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "#test never joined: {list}"
        );
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    let (st, _) = http.call("PUT", &chan, json!({"disabled": true})).await;
    assert_eq!(st, 200);
    h.ircd.expect("PART #test").await;
    // The test server does not answer PART; a real one does.
    h.ircd.send(":alice!u@fake PART #test");
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    let (_, list) = http.call("GET", &chans, Value::Null).await;
    assert_eq!(list[0]["disabled"], true);
    let (st, _) = http.call("PUT", &chan, json!({"disabled": false})).await;
    assert_eq!(st, 200);
    h.ircd.expect("JOIN #test").await;
    let (st, _) = http
        .call(
            "PUT",
            &format!("{net}/channels/%23nope/state"),
            json!({"disabled": true}),
        )
        .await;
    assert_eq!(st, 404);
    let (st, _) = http.call("POST", &chans, json!({"name": "#second"})).await;
    assert_eq!(st, 200);
    h.ircd.expect("JOIN #second").await;
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    let order = format!("{net}/channel-order");
    let (st, r) = http
        .call("PUT", &order, json!({"channels": ["#second", "#test"]}))
        .await;
    assert_eq!(st, 200, "{r}");
    let (_, list) = http.call("GET", &chans, Value::Null).await;
    let names: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["saved"] == true)
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["#second", "#test"]);
    let (st, _) = http
        .call("PUT", &order, json!({"channels": ["#nope"]}))
        .await;
    assert_eq!(st, 400);

    // Restarting a module; deleting history by kind.
    let (st, r) = http
        .call("POST", &format!("{net}/restart/away"), Value::Null)
        .await;
    assert_eq!(st, 200, "{r}");
    let (st, _) = http
        .call("POST", &format!("{net}/restart/nope"), Value::Null)
        .await;
    assert_eq!(st, 404);
    h.ircd.send(":bob!b@fake PRIVMSG alice :a private one");
    h.ircd.send(":bob!b@fake PRIVMSG #test :a channel one");
    tokio::time::sleep(std::time::Duration::from_millis(400)).await;
    let (st, r) = http
        .call(
            "DELETE",
            &format!("{net}/history/kind?kind=queries"),
            Value::Null,
        )
        .await;
    assert_eq!(st, 200, "{r}");
    assert!(r["deleted"].as_u64().unwrap() >= 1, "{r}");
    let (_, hist) = http
        .call("GET", &format!("{net}/history?target=%23test"), Value::Null)
        .await;
    assert!(
        hist.to_string().contains("a channel one"),
        "channels kept: {hist}"
    );
    let (st, _) = http
        .call(
            "DELETE",
            &format!("{net}/history/kind?kind=other"),
            Value::Null,
        )
        .await;
    assert_eq!(st, 400);

    // A notice to every connected user.
    let mut c = Client::connect(h.addr).await;
    c.send(&format!("PASS alice:{PASSWORD}")).await;
    c.send("NICK alice").await;
    c.send("USER alice 0 * :A").await;
    c.read_until(" 001 ").await;
    let (st, r) = http
        .call(
            "POST",
            "/api/v1/admin/broadcast",
            json!({"message": "maintenance at noon"}),
        )
        .await;
    assert_eq!(st, 200, "{r}");
    assert!(r["networks"].as_u64().unwrap() >= 1);
    c.read_until("maintenance at noon").await;
    let (st, _) = http
        .call("POST", "/api/v1/admin/broadcast", json!({"message": "  "}))
        .await;
    assert_eq!(st, 400);

    // The message of the day.
    let (st, r) = http.call("GET", "/api/v1/admin/motd", Value::Null).await;
    assert_eq!(st, 200);
    assert_eq!(r["lines"], json!([]));
    let (st, r) = http
        .call(
            "PUT",
            "/api/v1/admin/motd",
            json!({"lines": ["", "Welcome", "", "Be nice", ""]}),
        )
        .await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["lines"], json!(["Welcome", "", "Be nice"]));
    let (_, r) = http.call("GET", "/api/v1/admin/motd", Value::Null).await;
    assert_eq!(r["lines"], json!(["Welcome", "", "Be nice"]));
    let many: Vec<String> = (0..30).map(|i| format!("line {i}")).collect();
    let (st, _) = http
        .call("PUT", "/api/v1/admin/motd", json!({"lines": many}))
        .await;
    assert_eq!(st, 400);
    let (st, r) = http
        .call("PUT", "/api/v1/admin/motd", json!({"lines": []}))
        .await;
    assert_eq!((st, r["lines"].clone()), (200, json!([])));

    // A user without administration cannot choose addresses or send notices.
    let (st, r) = http
        .call(
            "POST",
            "/api/v1/users",
            json!({"username": "carol", "password": "carol-password-1", "role": "user"}),
        )
        .await;
    assert_eq!(st, 201, "{r}");
    let carol = Http::login_as(web, "carol", "carol-password-1").await;
    let (st, _) = carol
        .call("PUT", &bind, json!({"bind_host": "127.0.0.1"}))
        .await;
    assert!(st == 403 || st == 404, "{st}");
    let (st, _) = carol
        .call("POST", "/api/v1/admin/broadcast", json!({"message": "x"}))
        .await;
    assert_eq!(st, 403);
    let (st, _) = carol.call("GET", "/api/v1/admin/motd", Value::Null).await;
    assert_eq!(st, 403);
    let (st, _) = carol.call("PUT", &ubind, json!({"bind_host": ""})).await;
    assert_eq!(st, 403);
    let (st, _) = carol
        .call("GET", &format!("{net}/connection"), Value::Null)
        .await;
    assert_eq!(st, 404, "other users' networks are not visible");

    // Moving the network to carol.
    let (st, r) = http
        .call("POST", &format!("{net}/move"), json!({"user": "nobody"}))
        .await;
    assert_eq!(st, 400, "{r}");
    let (st, r) = http
        .call(
            "POST",
            &format!("{net}/move"),
            json!({"user": "carol", "name": "moved"}),
        )
        .await;
    assert_eq!(st, 200, "{r}");
    let (_, n) = carol.call("GET", &net, Value::Null).await;
    assert_eq!(n["name"], "moved", "{n}");
    assert_eq!(n["owner"], "carol");
}

/// SSRF: an account without administration cannot point a network at this
/// machine or its local network, neither when saving (panel, backup server,
/// certificate reading) nor when connecting; an administrator can.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn internal_addresses_only_for_administrators() {
    let h = Harness::start_with_limits("private_networks = false").await;
    let web = h.running.as_ref().unwrap().web_addr.unwrap();
    let ctx = h.running.as_ref().unwrap().ctx.clone();
    let alice = Http::login(web).await;
    // alice (an administrator) connected to the test server on 127.0.0.1
    // when the harness started (it waits for her NICK).
    let (st, r) = alice
        .call(
            "POST",
            "/api/v1/users",
            json!({"username": "carol", "password": "carol-password-1", "role": "user"}),
        )
        .await;
    assert_eq!(st, 201, "{r}");
    let carol = Http::login_as(web, "carol", "carol-password-1").await;
    let net = |host: &str| json!({"name": "n", "host": host, "port": 6667, "tls": false, "nick": "carol"});
    for host in [
        "127.0.0.1",
        "10.1.2.3",
        "192.168.1.10",
        "169.254.169.254",
        "::1",
        "fd00::5",
        "localhost",
    ] {
        let (st, r) = carol.call("POST", "/api/v1/networks", net(host)).await;
        assert_eq!(st, 400, "{host}: {r}");
        assert!(r.to_string().contains("Internal address"), "{host}: {r}");
    }
    let (st, r) = carol
        .call("POST", "/api/v1/networks", net("203.0.113.7"))
        .await;
    assert_eq!(st, 201, "{r}");
    let nid = r["id"].as_i64().unwrap();
    let (st, _) = carol
        .call(
            "PATCH",
            &format!("/api/v1/networks/{nid}"),
            json!({"host": "10.0.0.5"}),
        )
        .await;
    assert_eq!(st, 400);
    let (st, _) = carol
        .call(
            "POST",
            &format!("/api/v1/networks/{nid}/servers"),
            json!({"host": "192.168.1.1", "port": 6667}),
        )
        .await;
    assert_eq!(st, 400);
    // An administrator creating it for carol is refused too: the rule is
    // about the owner (turn on [limits] private_networks to allow it).
    let (_, users) = alice.call("GET", "/api/v1/users", Value::Null).await;
    let carol_id = users
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["username"] == "carol")
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    let mut body = net("127.0.0.1");
    body["user_id"] = json!(carol_id);
    let (st, _) = alice.call("POST", "/api/v1/networks", body).await;
    assert_eq!(st, 400);

    // Connecting checks again (a network saved some other way, or a name
    // that now resolves to an internal address).
    let port = h.ircd.addr.port();
    let bad =
        h.db.call(move |c| {
            xbncd::db::create_network(
                c,
                carol_id,
                &xbncd::db::NewNetwork {
                    name: "inside".into(),
                    host: "127.0.0.1".into(),
                    port,
                    tls: false,
                    nick: "carol".into(),
                    username: "carol".into(),
                    realname: "carol".into(),
                    server_password_enc: None,
                    sasl_username: None,
                    sasl_password_enc: None,
                },
                10,
            )
        })
        .await
        .unwrap();
    xbncd::server::restart_network(&ctx, bad).await.unwrap();
    let mut err = String::new();
    for _ in 0..50 {
        let (_, n) = carol
            .call("GET", &format!("/api/v1/networks/{bad}"), Value::Null)
            .await;
        err = n["status"]["last_error"].as_str().unwrap_or("").to_string();
        if !err.is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert!(err.contains("internal address"), "{err}");

    // alice's own network may use them.
    let (_, nets) = alice.call("GET", "/api/v1/networks", Value::Null).await;
    let anet = nets
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["owner"] == "alice")
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    let (st, r) = alice
        .call(
            "POST",
            &format!("/api/v1/networks/{anet}/servers"),
            json!({"host": "10.1.2.3", "port": 6667}),
        )
        .await;
    assert_eq!(st, 200, "{r}");
}

/// When a server cannot be reached, the error says which address was tried
/// and what happened (1.1.8): here a port nobody listens on.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn connection_errors_name_each_address() {
    let h = Harness::start().await;
    let web = h.running.as_ref().unwrap().web_addr.unwrap();
    let ctx = h.running.as_ref().unwrap().ctx.clone();
    let alice = Http::login(web).await;
    let closed = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let uid =
        h.db.call(|c| Ok(xbncd::db::get_user(c, "alice")?.unwrap().id))
            .await
            .unwrap();
    let id =
        h.db.call(move |c| {
            xbncd::db::create_network(
                c,
                uid,
                &xbncd::db::NewNetwork {
                    name: "closed".into(),
                    host: "127.0.0.1".into(),
                    port: closed,
                    tls: false,
                    nick: "alice".into(),
                    username: "alice".into(),
                    realname: "alice".into(),
                    server_password_enc: None,
                    sasl_username: None,
                    sasl_password_enc: None,
                },
                10,
            )
        })
        .await
        .unwrap();
    xbncd::server::restart_network(&ctx, id).await.unwrap();
    let mut err = String::new();
    for _ in 0..50 {
        let (_, n) = alice
            .call("GET", &format!("/api/v1/networks/{id}"), Value::Null)
            .await;
        err = n["status"]["last_error"].as_str().unwrap_or("").to_string();
        if !err.is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert_eq!(
        err,
        format!("connection failed: 127.0.0.1: 127.0.0.1:{closed}: connection refused")
    );
}
