//! The panel's side of the `*status` commands that configure a network and
//! the bouncer: backup servers, trusted certificates, the local address
//! (bind host), the state and order of channels, restarting a module,
//! deleting history by kind, and the administrators' notice to every user,
//! message of the day and moving a network to another user.
//!
//! Each route checks the same permission as its command and saves the same
//! data, so IRC and the panel always agree.

use super::api::load_network_pub as load_network;
use super::{audit, ApiError, ApiResult, AppState, Auth};
use crate::db;
use crate::network::{check_bind_host, BindCheck, NetCmd, MAX_FPS, MAX_SERVERS};
use crate::rbac::Perm;
use crate::server::{self, Ctx};
use axum::extract::{Path, Query, State};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/networks/{id}/connection", get(connection))
        .route("/networks/{id}/servers", post(add_server))
        .route("/networks/{id}/servers/{index}", delete(del_server))
        .route("/networks/{id}/jump", post(jump))
        .route("/networks/{id}/fingerprints", post(add_fingerprint))
        .route("/networks/{id}/fingerprints/{fp}", delete(del_fingerprint))
        .route("/networks/{id}/certificate", post(probe_certificate))
        .route("/networks/{id}/bind-host", put(set_bind_host))
        .route("/networks/{id}/bind-fallback", put(set_bind_fallback))
        .route(
            "/users/{id}/bind-host",
            get(get_user_bind_host).put(set_user_bind_host),
        )
        .route("/networks/{id}/channels/{name}/state", put(channel_state))
        .route("/networks/{id}/channel-order", put(channel_order))
        .route("/networks/{id}/restart/{name}", post(restart_module))
        .route(
            "/networks/{id}/history/kind",
            axum::routing::delete(clear_kind),
        )
        .route("/networks/{id}/move", post(move_network))
        .route("/admin/broadcast", post(broadcast))
        .route("/admin/motd", get(get_motd).put(put_motd))
}

/// How long a network may take to apply a change from the panel.
const ACK: Duration = Duration::from_secs(5);

/// Sends a command to a running network and waits until it is applied.
/// Returns false when the network is not running.
async fn ask(
    ctx: &Ctx,
    id: i64,
    make: impl FnOnce(tokio::sync::oneshot::Sender<()>) -> NetCmd,
) -> bool {
    let Some(h) = server::network_handle(ctx, id) else {
        return false;
    };
    let (tx, rx) = tokio::sync::oneshot::channel();
    if h.tx.send(make(tx)).await.is_err() {
        return false;
    }
    let _ = tokio::time::timeout(ACK, rx).await;
    true
}

fn valid_host(host: &str) -> bool {
    db::validate_network_fields("x", host, 1, "x", "x", "x").is_ok()
}

// ----------------------------------------------------------- connection

/// Servers, trusted certificates and local address of a network
/// (`*status servers`, `fingerprints` and `showbindhost`).
async fn connection(
    State(st): State<AppState>,
    a: Auth,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let (n, _) = load_network(&st.ctx, &a, id, false).await?;
    let uid = n.user_id;
    let (opts, user_bind) = st
        .ctx
        .db
        .call(move |c| Ok((db::get_net_options(c, id)?, db::get_user_bind_host(c, uid)?)))
        .await?;
    let status = if n.enabled {
        server::network_status(&st.ctx, id).await
    } else {
        None
    };
    // Only while connected or connecting: when it waits to reconnect, no
    // server is in use.
    let running = status
        .as_ref()
        .is_some_and(|s| matches!(s.state, "connected" | "connecting"));
    let in_use = if running {
        status.as_ref().map(|s| s.server_index)
    } else {
        None
    };
    let mut servers = vec![json!({
        "host": n.host,
        "port": n.port,
        "tls": n.tls,
        "has_password": n.server_password_enc.is_some(),
        "main": true,
        "in_use": in_use == Some(0),
    })];
    for (i, s) in opts.servers.iter().enumerate() {
        servers.push(json!({
            "host": s.host,
            "port": s.port,
            "tls": s.tls,
            "has_password": s.password_enc.is_some(),
            "main": false,
            "in_use": in_use == Some(i + 1),
        }));
    }
    let fps: Vec<Value> = opts
        .trusted_fps
        .iter()
        .map(|f| json!({ "sha256": f, "pretty": crate::certs::colon_hex(f) }))
        .collect();
    // A local address and a main server with no IP family in common.
    let effective = if opts.bind_host.is_empty() {
        &user_bind
    } else {
        &opts.bind_host
    };
    let mismatch = if effective.is_empty() {
        None
    } else {
        crate::network::bind_family_mismatch(effective, &n.host, n.port).await
    };
    Ok(Json(json!({
        "servers": servers,
        "max_servers": 1 + MAX_SERVERS,
        "fingerprints": fps,
        "max_fingerprints": MAX_FPS,
        "bind_host": opts.bind_host,
        "user_bind_host": user_bind,
        "bind_fallback": !opts.bind_only,
        "bind_mismatch": mismatch.map(|(local, server)| json!({"local": local, "server": server})),
        "local_address": status.and_then(|s| s.local_address),
        "can_bind": a.role.can(Perm::ManageUsers),
    })))
}

#[derive(Deserialize)]
struct ServerReq {
    host: String,
    port: u16,
    #[serde(default)]
    tls: bool,
    #[serde(default)]
    password: Option<String>,
}

/// `*status addserver`: a backup server, tried after the main one.
async fn add_server(
    State(st): State<AppState>,
    a: Auth,
    Path(id): Path<i64>,
    Json(req): Json<ServerReq>,
) -> ApiResult<Json<Value>> {
    let (n, owner) = load_network(&st.ctx, &a, id, true).await?;
    let host = req.host.trim().to_string();
    if !valid_host(&host) || req.port == 0 {
        return Err(ApiError::bad("Server: write a name or address and a port"));
    }
    super::api::refuse_internal(&st.ctx, n.user_id, &host, req.port).await?;
    let password_enc = req
        .password
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .map(|p| st.ctx.secrets.encrypt(&p));
    let mut o = st.ctx.db.call(move |c| db::get_net_options(c, id)).await?;
    let dup = (n.host.eq_ignore_ascii_case(&host) && n.port == req.port)
        || o.servers
            .iter()
            .any(|s| s.host.eq_ignore_ascii_case(&host) && s.port == req.port);
    if dup {
        return Err(ApiError::bad("That server is already in the list"));
    }
    if o.servers.len() >= MAX_SERVERS {
        return Err(ApiError::bad("This network already has 20 backup servers"));
    }
    o.servers.push(db::AltServer {
        host: host.clone(),
        port: req.port,
        tls: req.tls,
        password_enc,
    });
    st.ctx
        .db
        .call(move |c| db::set_net_options(c, id, &o))
        .await?;
    audit(
        &st.ctx,
        &a.user,
        "network.server_add",
        format!("{owner}/{} {host}:{}", n.name, req.port),
    )
    .await;
    Ok(Json(json!({ "ok": true })))
}

/// `*status delserver` for a backup server (1 = the first backup). The main
/// server is changed in the network's configuration.
async fn del_server(
    State(st): State<AppState>,
    a: Auth,
    Path((id, index)): Path<(i64, usize)>,
) -> ApiResult<Json<Value>> {
    let (n, owner) = load_network(&st.ctx, &a, id, true).await?;
    let mut o = st.ctx.db.call(move |c| db::get_net_options(c, id)).await?;
    if index == 0 || index > o.servers.len() {
        return Err(ApiError::not_found("Server"));
    }
    let gone = o.servers.remove(index - 1);
    st.ctx
        .db
        .call(move |c| db::set_net_options(c, id, &o))
        .await?;
    audit(
        &st.ctx,
        &a.user,
        "network.server_del",
        format!("{owner}/{} {}:{}", n.name, gone.host, gone.port),
    )
    .await;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct JumpReq {
    /// 0 = the main server, 1.. = the backups.
    server: usize,
}

/// `*status jump <server>`: reconnects to one server of the list.
async fn jump(
    State(st): State<AppState>,
    a: Auth,
    Path(id): Path<i64>,
    Json(req): Json<JumpReq>,
) -> ApiResult<Json<Value>> {
    let (n, owner) = load_network(&st.ctx, &a, id, false).await?;
    if !n.enabled {
        return Err(ApiError::bad("This network is disabled; enable it first"));
    }
    let o = st.ctx.db.call(move |c| db::get_net_options(c, id)).await?;
    if req.server > o.servers.len() {
        return Err(ApiError::not_found("Server"));
    }
    let server = req.server;
    if !ask(&st.ctx, id, |done| NetCmd::JumpTo { server, done }).await {
        return Err(ApiError::bad("The network is not running"));
    }
    audit(
        &st.ctx,
        &a.user,
        "network.control",
        format!("{owner}/{} jump {server}", n.name),
    )
    .await;
    Ok(Json(json!({ "ok": true })))
}

// --------------------------------------------------------- certificates

#[derive(Deserialize)]
struct FingerprintReq {
    fingerprint: String,
}

/// `*status addfingerprint`: trusts a server certificate by its SHA-256.
async fn add_fingerprint(
    State(st): State<AppState>,
    a: Auth,
    Path(id): Path<i64>,
    Json(req): Json<FingerprintReq>,
) -> ApiResult<Json<Value>> {
    let (n, owner) = load_network(&st.ctx, &a, id, true).await?;
    let fp = crate::certs::normalize_sha256(&req.fingerprint).ok_or_else(|| {
        ApiError::bad("Fingerprint: 64 hexadecimal characters (SHA-256), with or without colons")
    })?;
    let mut o = st.ctx.db.call(move |c| db::get_net_options(c, id)).await?;
    if o.trusted_fps.contains(&fp) {
        return Err(ApiError::bad("That certificate is already trusted"));
    }
    if o.trusted_fps.len() >= MAX_FPS {
        return Err(ApiError::bad(
            "This network already has 10 trusted certificates",
        ));
    }
    o.trusted_fps.push(fp.clone());
    st.ctx
        .db
        .call(move |c| db::set_net_options(c, id, &o))
        .await?;
    audit(
        &st.ctx,
        &a.user,
        "network.fingerprint_add",
        format!("{owner}/{} {}", n.name, crate::certs::colon_hex(&fp)),
    )
    .await;
    Ok(Json(json!({ "ok": true })))
}

/// `*status delfingerprint`.
async fn del_fingerprint(
    State(st): State<AppState>,
    a: Auth,
    Path((id, fp)): Path<(i64, String)>,
) -> ApiResult<Json<Value>> {
    let (n, owner) = load_network(&st.ctx, &a, id, true).await?;
    let fp =
        crate::certs::normalize_sha256(&fp).ok_or_else(|| ApiError::not_found("Certificate"))?;
    let mut o = st.ctx.db.call(move |c| db::get_net_options(c, id)).await?;
    let before = o.trusted_fps.len();
    o.trusted_fps.retain(|x| *x != fp);
    if o.trusted_fps.len() == before {
        return Err(ApiError::not_found("Certificate"));
    }
    st.ctx
        .db
        .call(move |c| db::set_net_options(c, id, &o))
        .await?;
    audit(
        &st.ctx,
        &a.user,
        "network.fingerprint_del",
        format!("{owner}/{} {}", n.name, crate::certs::colon_hex(&fp)),
    )
    .await;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct ProbeReq {
    /// 0 = the main server, 1.. = the backups.
    #[serde(default)]
    server: usize,
}

/// Shows the certificate of one of the network's own servers (its SHA-256
/// and whether it validates) so the user can decide to trust it. Only the
/// servers already saved for the network can be checked.
async fn probe_certificate(
    State(st): State<AppState>,
    a: Auth,
    Path(id): Path<i64>,
    Json(req): Json<ProbeReq>,
) -> ApiResult<Json<Value>> {
    let (n, _) = load_network(&st.ctx, &a, id, true).await?;
    let o = st.ctx.db.call(move |c| db::get_net_options(c, id)).await?;
    let (host, port, tls) = match req.server {
        0 => (n.host.clone(), n.port, n.tls),
        i => {
            let s = o
                .servers
                .get(i - 1)
                .ok_or_else(|| ApiError::not_found("Server"))?;
            (s.host.clone(), s.port, s.tls)
        }
    };
    if !tls {
        return Err(ApiError::bad("That server does not use TLS"));
    }
    let internal_ok = crate::network::internal_allowed(&st.ctx, n.user_id).await;
    match crate::certs::probe_server(
        st.ctx.tls_roots.clone(),
        &host,
        port,
        Duration::from_secs(10),
        internal_ok,
    )
    .await
    {
        Ok(p) => {
            let trusted = o.trusted_fps.contains(&p.sha256);
            Ok(Json(json!({
                "server": format!("{host}:{port}"),
                "sha256": p.sha256,
                "pretty": crate::certs::colon_hex(&p.sha256),
                "valid": p.valid,
                "error": p.error,
                "trusted": trusted,
            })))
        }
        Err(e) => Err(ApiError::bad(format!(
            "Could not read the certificate of {host}:{port}: {e:#}"
        ))),
    }
}

// --------------------------------------------------------- local address

#[derive(Deserialize)]
struct BindReq {
    /// An IP address or host name of this server; empty = automatic.
    bind_host: String,
}

/// Checks a bind host the way `*status setbindhost` does and returns what
/// to save ("" = automatic).
pub(super) async fn checked_bind_host(value: &str) -> ApiResult<String> {
    let v = value.trim();
    if v.is_empty() {
        return Ok(String::new());
    }
    match check_bind_host(v).await {
        BindCheck::Ok(v) => Ok(v),
        BindCheck::Invalid => Err(ApiError::bad(
            "Local address: write an IP address or a host name",
        )),
        BindCheck::NotLocal(shown) => Err(ApiError::bad(format!(
            "{shown} is not an address of this server"
        ))),
        BindCheck::Unresolvable(name) => Err(ApiError::bad(format!(
            "{name} could not be resolved: check the name and its DNS records (A or AAAA)"
        ))),
    }
}

/// `*status setbindhost` / `clearbindhost` (administrators).
async fn set_bind_host(
    State(st): State<AppState>,
    a: Auth,
    Path(id): Path<i64>,
    Json(req): Json<BindReq>,
) -> ApiResult<Json<Value>> {
    a.require(Perm::ManageUsers)?;
    let (n, owner) = load_network(&st.ctx, &a, id, true).await?;
    let value = checked_bind_host(&req.bind_host).await?;
    let mut o = st.ctx.db.call(move |c| db::get_net_options(c, id)).await?;
    if o.bind_host == value {
        return Ok(Json(json!({ "bind_host": value })));
    }
    o.bind_host = value.clone();
    st.ctx
        .db
        .call(move |c| db::set_net_options(c, id, &o))
        .await?;
    audit(
        &st.ctx,
        &a.user,
        "network.bind_host",
        format!(
            "{owner}/{} {}",
            n.name,
            if value.is_empty() { "-" } else { &value }
        ),
    )
    .await;
    Ok(Json(json!({ "bind_host": value })))
}

#[derive(Deserialize)]
struct FallbackReq {
    /// Connect over the other IP family when the local address cannot.
    on: bool,
}

/// `*status bindfallback on|off` (administrators).
async fn set_bind_fallback(
    State(st): State<AppState>,
    a: Auth,
    Path(id): Path<i64>,
    Json(req): Json<FallbackReq>,
) -> ApiResult<Json<Value>> {
    a.require(Perm::ManageUsers)?;
    let (n, owner) = load_network(&st.ctx, &a, id, true).await?;
    let mut o = st.ctx.db.call(move |c| db::get_net_options(c, id)).await?;
    if o.bind_only != req.on {
        return Ok(Json(json!({ "bind_fallback": req.on })));
    }
    o.bind_only = !req.on;
    st.ctx
        .db
        .call(move |c| db::set_net_options(c, id, &o))
        .await?;
    audit(
        &st.ctx,
        &a.user,
        "network.bind_fallback",
        format!("{owner}/{} {}", n.name, if req.on { "on" } else { "off" }),
    )
    .await;
    Ok(Json(json!({ "bind_fallback": req.on })))
}

/// The user whose default local address an administrator may see or
/// change (`*status setuserbindhost` / `clearuserbindhost`).
async fn bind_target(ctx: &Ctx, a: &Auth, id: i64) -> ApiResult<db::User> {
    a.require(Perm::ManageUsers)?;
    let u = ctx
        .db
        .call(move |c| db::get_user_by_id(c, id))
        .await?
        .ok_or_else(|| ApiError::not_found("User"))?;
    if u.id != a.user.id && !a.role.can_manage_role(crate::rbac::Role::from_db(&u.role)) {
        return Err(ApiError::forbidden());
    }
    Ok(u)
}

async fn get_user_bind_host(
    State(st): State<AppState>,
    a: Auth,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    bind_target(&st.ctx, &a, id).await?;
    let v = st
        .ctx
        .db
        .call(move |c| db::get_user_bind_host(c, id))
        .await?;
    Ok(Json(json!({ "bind_host": v })))
}

async fn set_user_bind_host(
    State(st): State<AppState>,
    a: Auth,
    Path(id): Path<i64>,
    Json(req): Json<BindReq>,
) -> ApiResult<Json<Value>> {
    let u = bind_target(&st.ctx, &a, id).await?;
    let value = checked_bind_host(&req.bind_host).await?;
    let v2 = value.clone();
    st.ctx
        .db
        .call(move |c| db::set_user_bind_host(c, id, &v2))
        .await?;
    audit(
        &st.ctx,
        &a.user,
        "network.bind_host",
        format!(
            "{} (all networks) {}",
            u.username,
            if value.is_empty() { "-" } else { &value }
        ),
    )
    .await;
    Ok(Json(json!({ "bind_host": value })))
}

// ------------------------------------------------------------- channels

#[derive(Deserialize)]
struct ChannelStateReq {
    /// Saved but not joined (`disablechan`), or joined (`enablechan`).
    disabled: Option<bool>,
    /// Hidden from the IRC clients while it keeps recording (`detach`).
    detached: Option<bool>,
}

async fn channel_state(
    State(st): State<AppState>,
    a: Auth,
    Path((id, name)): Path<(i64, String)>,
    Json(req): Json<ChannelStateReq>,
) -> ApiResult<Json<Value>> {
    let (n, owner) = load_network(&st.ctx, &a, id, true).await?;
    let cm = xbnc_proto::CaseMapping::Rfc1459;
    let cf = cm.fold(&name);
    let saved = st.ctx.db.call(move |c| db::list_channels(c, id)).await?;
    let Some(ch) = saved.iter().find(|c| cm.fold(&c.name) == cf) else {
        return Err(ApiError::not_found("Channel"));
    };
    let channel = ch.name.clone();
    if let Some(disabled) = req.disabled {
        let ch2 = channel.clone();
        let applied = ask(&st.ctx, id, |done| NetCmd::SetChannelDisabled {
            channel: ch2,
            disabled,
            done,
        })
        .await;
        if !applied {
            let cf2 = cf.clone();
            st.ctx
                .db
                .call(move |c| db::set_channel_disabled(c, id, &cf2, disabled))
                .await?;
        }
        audit(
            &st.ctx,
            &a.user,
            if disabled {
                "channel.disable"
            } else {
                "channel.enable"
            },
            format!("{owner}/{} {channel}", n.name),
        )
        .await;
    }
    if let Some(detached) = req.detached {
        let ch2 = channel.clone();
        let applied = ask(&st.ctx, id, |done| NetCmd::SetChannelDetached {
            channel: ch2,
            detached,
            done,
        })
        .await;
        if !applied {
            set_detached_saved(&st.ctx, id, &channel, detached).await?;
        }
        audit(
            &st.ctx,
            &a.user,
            if detached {
                "channel.detach"
            } else {
                "channel.attach"
            },
            format!("{owner}/{} {channel}", n.name),
        )
        .await;
    }
    Ok(Json(json!({ "ok": true })))
}

/// For a network that is not running: edits the `detach` module's list the
/// way `*status detach` does (and turns the module on to hide a channel).
async fn set_detached_saved(ctx: &Ctx, id: i64, channel: &str, detached: bool) -> ApiResult<()> {
    let rows = ctx.db.call(move |c| db::module_rows(c, id)).await?;
    let mut st = crate::modules::effective(&rows)
        .into_iter()
        .find(|(m, _)| m.id == "detach")
        .map(|(_, s)| s)
        .unwrap_or(crate::modules::ModState {
            enabled: false,
            config: serde_json::Map::new(),
        });
    let list = st
        .config
        .get("channels")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let mut items: Vec<String> = list
        .lines()
        .filter(|l| !l.eq_ignore_ascii_case(channel))
        .map(str::to_string)
        .collect();
    if detached {
        items.push(channel.to_string());
        st.enabled = true;
    }
    st.config
        .insert("channels".into(), Value::String(items.join("\n")));
    crate::modules::validate_plain("detach", &st.config)
        .map_err(|e| ApiError::bad(e.to_string()))?;
    ctx.db
        .call(move |c| db::set_module(c, id, "detach", &st))
        .await?;
    Ok(())
}

#[derive(Deserialize)]
struct OrderReq {
    /// Saved channels in their new order (`movechan` / `swapchans`).
    channels: Vec<String>,
}

async fn channel_order(
    State(st): State<AppState>,
    a: Auth,
    Path(id): Path<i64>,
    Json(req): Json<OrderReq>,
) -> ApiResult<Json<Value>> {
    let (n, owner) = load_network(&st.ctx, &a, id, true).await?;
    let cm = xbnc_proto::CaseMapping::Rfc1459;
    let saved = st.ctx.db.call(move |c| db::list_channels(c, id)).await?;
    let mut order: Vec<String> = Vec::new();
    for name in &req.channels {
        let cf = cm.fold(name);
        if !saved.iter().any(|c| cm.fold(&c.name) == cf) {
            return Err(ApiError::bad(format!("{name} is not a saved channel")));
        }
        if !order.contains(&cf) {
            order.push(cf);
        }
    }
    // Channels left out keep their relative order, after the ones given.
    for c in &saved {
        let cf = cm.fold(&c.name);
        if !order.contains(&cf) {
            order.push(cf);
        }
    }
    st.ctx
        .db
        .call(move |c| db::set_channel_order(c, id, &order))
        .await?;
    audit(
        &st.ctx,
        &a.user,
        "channel.order",
        format!("{owner}/{}", n.name),
    )
    .await;
    Ok(Json(json!({ "ok": true })))
}

// ---------------------------------------------------- modules and history

/// `*status reloadmod`: restarts a module or plugin on this network.
async fn restart_module(
    State(st): State<AppState>,
    a: Auth,
    Path((id, name)): Path<(i64, String)>,
) -> ApiResult<Json<Value>> {
    let (n, owner) = load_network(&st.ctx, &a, id, true).await?;
    let name = name.to_ascii_lowercase();
    if crate::modules::info(&name).is_none() && st.ctx.plugins.get(&name).is_none() {
        return Err(ApiError::not_found("Module"));
    }
    let nm = name.clone();
    if !ask(&st.ctx, id, |done| NetCmd::ReloadModule { name: nm, done }).await {
        return Err(ApiError::bad("The network is not running"));
    }
    audit(
        &st.ctx,
        &a.user,
        "module.restart",
        format!("{owner}/{} {name}", n.name),
    )
    .await;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct KindQuery {
    /// "channels" or "queries" (`clearallchannelbuffers`,
    /// `clearallquerybuffers`).
    kind: String,
}

async fn clear_kind(
    State(st): State<AppState>,
    a: Auth,
    Path(id): Path<i64>,
    Query(q): Query<KindQuery>,
) -> ApiResult<Json<Value>> {
    let (n, owner) = load_network(&st.ctx, &a, id, false).await?;
    let channels = match q.kind.as_str() {
        "channels" => true,
        "queries" => false,
        _ => return Err(ApiError::bad("kind is channels or queries")),
    };
    let chantypes = server::network_status(&st.ctx, id)
        .await
        .map(|s| s.chantypes)
        .filter(|c| !c.is_empty())
        .unwrap_or_else(|| "#&".to_string());
    let deleted = st
        .ctx
        .db
        .call(move |c| db::delete_history_kind(c, id, channels, &chantypes))
        .await?;
    audit(
        &st.ctx,
        &a.user,
        "history.delete",
        format!("{owner}/{} {} ({deleted} messages)", n.name, q.kind),
    )
    .await;
    Ok(Json(json!({ "deleted": deleted })))
}

// -------------------------------------------------------- administration

#[derive(Deserialize)]
struct MoveReq {
    /// The user who gets the network.
    user: String,
    /// New name (optional; the same by default).
    #[serde(default)]
    name: Option<String>,
}

/// `*status movenetwork`: gives a network, with its channels and history,
/// to another user. It reconnects as the new owner.
async fn move_network(
    State(st): State<AppState>,
    a: Auth,
    Path(id): Path<i64>,
    Json(req): Json<MoveReq>,
) -> ApiResult<Json<Value>> {
    a.require(Perm::ManageUsers)?;
    a.require(Perm::ManageAllNetworks)?;
    let (n, owner) = load_network(&st.ctx, &a, id, true).await?;
    let to = req.user.trim().to_string();
    let new_name = req
        .name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| n.name.clone());
    let default_max = st.ctx.settings.get().limits.max_networks_per_user;
    let (to2, nn) = (to.clone(), new_name.clone());
    let (old_uid, old_name) = (n.user_id, n.name.clone());
    let res = st
        .ctx
        .db
        .call(move |c| {
            let Some(tu) = db::get_user(c, &to2)? else {
                return Ok(Err(format!("There is no user called {to2}")));
            };
            if tu.id == old_uid && nn == old_name {
                return Ok(Err("The network already belongs to that user".to_string()));
            }
            let max = tu
                .max_networks
                .map(|m| m.max(0) as usize)
                .unwrap_or(default_max);
            Ok(match db::move_network(c, id, tu.id, &nn, max) {
                Ok(()) => Ok(()),
                Err(e) => Err(e.to_string()),
            })
        })
        .await?;
    if let Err(e) = res {
        return Err(ApiError::bad(e));
    }
    audit(
        &st.ctx,
        &a.user,
        "network.move",
        format!("{owner}/{} -> {to}/{new_name}", n.name),
    )
    .await;
    server::restart_network(&st.ctx, id)
        .await
        .map_err(|e| ApiError::bad(e.to_string()))?;
    Ok(Json(json!({ "ok": true, "user": to, "name": new_name })))
}

#[derive(Deserialize)]
struct BroadcastReq {
    message: String,
}

/// `*status broadcast`: a notice to every connected user.
async fn broadcast(
    State(st): State<AppState>,
    a: Auth,
    Json(req): Json<BroadcastReq>,
) -> ApiResult<Json<Value>> {
    a.require(Perm::ManageUsers)?;
    let text: String = req
        .message
        .chars()
        .filter(|c| !c.is_control())
        .take(400)
        .collect::<String>()
        .trim()
        .to_string();
    if text.is_empty() {
        return Err(ApiError::bad("Write the message"));
    }
    let mut sent = 0;
    for h in st.ctx.registry.handles() {
        if h.tx.try_send(NetCmd::Broadcast(text.clone())).is_ok() {
            sent += 1;
        }
    }
    audit(&st.ctx, &a.user, "broadcast", text).await;
    Ok(Json(json!({ "networks": sent })))
}

/// The message of the day xBNC shows to IRC clients (`*status setmotd`).
async fn get_motd(State(st): State<AppState>, a: Auth) -> ApiResult<Json<Value>> {
    a.require(Perm::EditSettings)?;
    Ok(Json(json!({
        "lines": st.ctx.server_motd(),
        "max_lines": server::MOTD_MAX_LINES,
        "max_length": server::MOTD_MAX_LEN,
    })))
}

#[derive(Deserialize)]
struct MotdReq {
    /// The lines; none removes it (`clearmotd`).
    lines: Vec<String>,
}

async fn put_motd(
    State(st): State<AppState>,
    a: Auth,
    Json(req): Json<MotdReq>,
) -> ApiResult<Json<Value>> {
    a.require(Perm::EditSettings)?;
    let mut lines: Vec<String> = req
        .lines
        .iter()
        .map(|l| {
            l.chars()
                .filter(|c| !c.is_control() || *c == '\x02')
                .take(server::MOTD_MAX_LEN)
                .collect::<String>()
        })
        .collect();
    // Blank lines at the ends are dropped; inside they are kept.
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    while lines.first().is_some_and(|l| l.trim().is_empty()) {
        lines.remove(0);
    }
    if lines.len() > server::MOTD_MAX_LINES {
        return Err(ApiError::bad(format!(
            "The message of the day has at most {} lines",
            server::MOTD_MAX_LINES
        )));
    }
    let n = lines.len();
    st.ctx
        .set_server_motd(lines.clone())
        .await
        .map_err(|e| ApiError::bad(e.to_string()))?;
    audit(
        &st.ctx,
        &a.user,
        "server.motd",
        format!("panel ({n} lines)"),
    )
    .await;
    Ok(Json(json!({ "lines": lines })))
}
