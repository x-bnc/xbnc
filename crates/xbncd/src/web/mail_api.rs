//! E-mail from the panel: the server's mail server (superadministrators),
//! each user's recovery address, and password reset links.
//!
//! A reset link is a random 256-bit token sent to the recovery address; only
//! its SHA-256 is stored, it works once, for 30 minutes, and only the newest
//! link of an account works. Asking for a link answers the same whether the
//! account exists or not, and the e-mail is sent in the background so the
//! time it takes does not tell either.

use super::{audit, client_ip, hash_token, random_token, ApiError, ApiResult, AppState, Auth};
use crate::db;
use crate::notify::{self, SmtpConfig};
use crate::rbac::Perm;
use crate::server::Ctx;
use axum::extract::{ConnectInfo, Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// How long a reset link works.
const RESET_MINUTES: i64 = 30;
/// How long an invitation works.
const INVITE_HOURS: i64 = 48;
/// One new link per account in this time.
const RESET_COOLDOWN_MS: i64 = 2 * 60_000;
/// Link requests per address in `REQUEST_WINDOW`.
const REQUESTS_PER_IP: usize = 5;
const REQUEST_WINDOW: Duration = Duration::from_secs(15 * 60);

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/settings/smtp",
            get(get_smtp).put(put_smtp).delete(delete_smtp),
        )
        .route("/settings/smtp/test", post(test_smtp))
        .route("/me/email", get(get_email).put(put_email))
        .route("/users/{id}/email", get(get_user_email).put(put_user_email))
        .route("/users/{id}/invite", post(invite_user))
        .route("/auth/reset", get(reset_available))
        .route("/auth/reset/request", post(reset_request))
        .route("/auth/reset/check", post(reset_check))
        .route("/auth/reset/confirm", post(reset_confirm))
}

// ---------------------------------------------------- server mail server

fn superadmin(a: &Auth) -> ApiResult<()> {
    a.require_session()?;
    a.require(Perm::EditSettings)
}

/// A mail server as the panel shows it: never with its password.
fn shown(c: &SmtpConfig) -> Value {
    json!({
        "host": c.host,
        "port": c.port,
        "security": c.security,
        "username": c.username,
        "from": c.from,
        "password_set": !c.password.is_empty(),
    })
}

async fn get_smtp(State(st): State<AppState>, a: Auth) -> ApiResult<Json<Value>> {
    superadmin(&a)?;
    let ctx = st.ctx.clone();
    let panel = st.ctx.db.call(move |c| notify::panel_smtp(&ctx, c)).await?;
    let file = st.ctx.config.smtp.as_ref();
    let source = if panel.is_some() {
        "panel"
    } else if file.is_some() {
        "file"
    } else {
        "none"
    };
    Ok(Json(json!({
        "source": source,
        "smtp": panel.as_ref().or(file).map(shown),
        "file": file.map(shown),
    })))
}

#[derive(Deserialize)]
struct SmtpReq {
    host: String,
    port: u16,
    security: String,
    #[serde(default)]
    username: String,
    /// Empty keeps the stored password (only for the same server and user).
    #[serde(default)]
    password: String,
    from: String,
}

async fn put_smtp(
    State(st): State<AppState>,
    a: Auth,
    Json(req): Json<SmtpReq>,
) -> ApiResult<Json<Value>> {
    superadmin(&a)?;
    let ctx = st.ctx.clone();
    let old = st.ctx.db.call(move |c| notify::panel_smtp(&ctx, c)).await?;
    let mut cfg = SmtpConfig {
        host: req.host.trim().to_string(),
        port: req.port,
        security: req.security,
        username: req.username.trim().to_string(),
        password: req.password,
        from: req.from.trim().to_string(),
    };
    if cfg.password.is_empty() && !cfg.username.is_empty() {
        // The stored password is only reused for the same server and user,
        // so it can never be sent to a server typed in later.
        match old.filter(|o| o.host == cfg.host && o.username == cfg.username) {
            Some(o) => cfg.password = o.password,
            None => return Err(ApiError::bad("Type the password of the mail server")),
        }
    }
    cfg.validate_panel()
        .map_err(|e| ApiError::bad(e.to_string()))?;
    let (ctx, c2) = (st.ctx.clone(), cfg.clone());
    st.ctx
        .db
        .call(move |c| notify::save_panel_smtp(&ctx, c, Some(&c2)))
        .await?;
    audit(
        &st.ctx,
        &a.user,
        "settings.smtp",
        format!("{}:{} ({})", cfg.host, cfg.port, cfg.security),
    )
    .await;
    Ok(Json(json!({ "source": "panel", "smtp": shown(&cfg) })))
}

async fn delete_smtp(State(st): State<AppState>, a: Auth) -> ApiResult<Json<Value>> {
    superadmin(&a)?;
    let ctx = st.ctx.clone();
    st.ctx
        .db
        .call(move |c| notify::save_panel_smtp(&ctx, c, None))
        .await?;
    audit(&st.ctx, &a.user, "settings.smtp", "removed".into()).await;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct TestReq {
    to: String,
}

async fn test_smtp(
    State(st): State<AppState>,
    a: Auth,
    Json(req): Json<TestReq>,
) -> ApiResult<Json<Value>> {
    superadmin(&a)?;
    let to = req.to.trim().to_string();
    valid_email(&to)?;
    let cfg = notify::server_smtp(&st.ctx)
        .await
        .ok_or_else(|| ApiError::bad("E-mail is not configured on this server"))?;
    let lang = st.ctx.settings.get().lang_for(&a.user.language);
    let body = format!(
        "{}\n\n{}",
        crate::i18n::tr(lang, "mail_test_body", &[]),
        crate::network::BRAND
    );
    match notify::send_mail(
        &cfg,
        st.ctx.tls_client.clone(),
        &to,
        &crate::i18n::tr(lang, "mail_test_subject", &[]),
        &body,
    )
    .await
    {
        Ok(()) => Ok(Json(json!({ "ok": true }))),
        // The mail server's answer helps to fix the settings.
        Err(e) => Ok(Json(json!({ "ok": false, "error": format!("{e:#}") }))),
    }
}

// ------------------------------------------------------ recovery address

pub(super) fn valid_email(e: &str) -> ApiResult<()> {
    let ok = e.len() <= 200
        && !e.contains(['\r', '\n', ' ', '<', '>', ',', ';', '"', '\0'])
        && e.split_once('@')
            .is_some_and(|(u, d)| !u.is_empty() && d.contains('.') && !d.starts_with('.'));
    if ok {
        Ok(())
    } else {
        Err(ApiError::bad("invalid e-mail address"))
    }
}

async fn email_of(ctx: &Arc<Ctx>, uid: i64) -> ApiResult<Option<String>> {
    let c2 = ctx.clone();
    Ok(ctx
        .db
        .call(move |c| {
            Ok(db::user_email_enc(c, uid)?
                .and_then(|enc| c2.secrets.decrypt(&enc).ok())
                .map(|s| s.expose().to_string()))
        })
        .await?)
}

async fn get_email(State(st): State<AppState>, a: Auth) -> ApiResult<Json<Value>> {
    a.require_session()?;
    let email = email_of(&st.ctx, a.user.id).await?;
    Ok(Json(json!({
        "email": email.unwrap_or_default(),
        "reset_available": reset_link_base(&st).is_some() && notify::server_smtp(&st.ctx).await.is_some(),
    })))
}

#[derive(Deserialize)]
struct EmailReq {
    email: String,
    current_password: String,
}

async fn put_email(
    State(st): State<AppState>,
    a: Auth,
    Json(req): Json<EmailReq>,
) -> ApiResult<Json<Value>> {
    a.require_session()?;
    // Whoever controls the recovery address can take over the account, so
    // changing it needs the password, like changing the password does.
    if !crate::crypto::verify_password(&a.user.password_hash, &req.current_password) {
        return Err(ApiError::bad(
            "Your xBNC password is not correct (the one of this panel, not of the e-mail)",
        ));
    }
    let email = req.email.trim().to_string();
    if !email.is_empty() {
        valid_email(&email)?;
    }
    let enc = (!email.is_empty()).then(|| st.ctx.secrets.encrypt(&email));
    let uid = a.user.id;
    st.ctx
        .db
        .call(move |c| {
            db::set_user_email_enc(c, uid, enc.as_deref())?;
            // A link sent to the old address stops working.
            db::clear_password_resets(c, uid)
        })
        .await?;
    audit(
        &st.ctx,
        &a.user,
        "me.email",
        if email.is_empty() {
            "removed"
        } else {
            "changed"
        }
        .into(),
    )
    .await;
    Ok(Json(json!({ "email": email })))
}

// ------------------------------------------- recovery address of others

/// An administrator works on another account they may manage (or their own).
async fn managed_user(st: &AppState, a: &Auth, id: i64) -> ApiResult<crate::db::User> {
    a.require_session()?;
    let u = st
        .ctx
        .db
        .call(move |c| db::get_user_by_id(c, id))
        .await?
        .ok_or_else(|| ApiError::not_found("User"))?;
    if u.id != a.user.id {
        a.require(Perm::ManageUsers)?;
        if !a.role.can_manage_role(crate::rbac::Role::from_db(&u.role)) {
            return Err(ApiError::forbidden());
        }
    }
    Ok(u)
}

async fn get_user_email(
    State(st): State<AppState>,
    a: Auth,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let u = managed_user(&st, &a, id).await?;
    let email = email_of(&st.ctx, u.id).await?;
    Ok(Json(json!({
        "email": email.unwrap_or_default(),
        "invite_available": reset_link_base(&st).is_some() && notify::server_smtp(&st.ctx).await.is_some(),
    })))
}

#[derive(Deserialize)]
struct UserEmailReq {
    email: String,
}

/// An administrator sets someone's recovery address (no password needed:
/// they could already set that user's password).
async fn put_user_email(
    State(st): State<AppState>,
    a: Auth,
    Path(id): Path<i64>,
    Json(req): Json<UserEmailReq>,
) -> ApiResult<Json<Value>> {
    let u = managed_user(&st, &a, id).await?;
    if u.id == a.user.id {
        // Your own address goes through Your account, with your password.
        return Err(ApiError::forbidden());
    }
    let email = req.email.trim().to_string();
    set_email(&st, u.id, &email).await?;
    audit(
        &st.ctx,
        &a.user,
        "user.email",
        format!(
            "{} {}",
            u.username,
            if email.is_empty() {
                "removed"
            } else {
                "changed"
            }
        ),
    )
    .await;
    Ok(Json(json!({ "email": email })))
}

/// Stores (or removes, with "") a recovery address; pending links stop working.
pub(super) async fn set_email(st: &AppState, uid: i64, email: &str) -> ApiResult<()> {
    if !email.is_empty() {
        valid_email(email)?;
    }
    let enc = (!email.is_empty()).then(|| st.ctx.secrets.encrypt(email));
    st.ctx
        .db
        .call(move |c| {
            db::set_user_email_enc(c, uid, enc.as_deref())?;
            db::clear_password_resets(c, uid)
        })
        .await?;
    Ok(())
}

async fn invite_user(
    State(st): State<AppState>,
    a: Auth,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let u = managed_user(&st, &a, id).await?;
    send_invite(&st, &a.user, &u).await?;
    Ok(Json(json!({ "ok": true })))
}

/// E-mails a new account a link to choose its first password (48 hours).
/// Errors explain what is missing, for the administrator.
pub(super) async fn send_invite(
    st: &AppState,
    by: &crate::db::User,
    user: &crate::db::User,
) -> ApiResult<()> {
    let base = reset_link_base(st).ok_or_else(|| {
        ApiError::bad("Invitations need the public address of the panel (public_url)")
    })?;
    let cfg = notify::server_smtp(&st.ctx)
        .await
        .ok_or_else(|| ApiError::bad("E-mail is not configured on this server"))?;
    let email = email_of(&st.ctx, user.id)
        .await?
        .ok_or_else(|| ApiError::bad("This user has no e-mail address"))?;
    let token = random_token();
    let (hash, uid) = (hash_token(&token), user.id);
    let expires = db::now_ms() + INVITE_HOURS * 3_600_000;
    st.ctx
        .db
        .call(move |c| db::create_password_link(c, &hash, uid, expires, "invite"))
        .await?;
    let lang = st.ctx.settings.get().lang_for(&user.language);
    let tr = |k: &str, a: &[&str]| crate::i18n::tr(lang, k, a);
    let body = format!(
        "{}\n\n{}\n{base}/reset#{token}\n\n{}\n\n{}",
        tr("mail_invite_hello", &[&by.username, &user.username]),
        tr("mail_invite_link", &[&INVITE_HOURS.to_string()]),
        tr("mail_invite_user", &[&user.username]),
        crate::network::BRAND
    );
    notify::send_mail(
        &cfg,
        st.ctx.tls_client.clone(),
        &email,
        &tr("mail_invite_subject", &[]),
        &body,
    )
    .await
    .map_err(|e| ApiError::bad(format!("The invitation could not be sent: {e:#}")))?;
    audit(&st.ctx, by, "user.invite", user.username.clone()).await;
    Ok(())
}

// ------------------------------------------------------- password resets

/// The address reset links point to: `public_url`, else the panel address
/// from the configuration. Never taken from the request (a forged Host
/// header must not send links elsewhere).
fn reset_link_base(st: &AppState) -> Option<String> {
    let w = st.ctx.config.web.as_ref()?;
    if let Some(u) = &w.public_url {
        return Some(u.trim_end_matches('/').to_string());
    }
    let addr: SocketAddr = w.address.parse().ok()?;
    let url = crate::server::panel_url(w, addr, &st.ctx.config.hostname);
    // A loopback address is useless in an e-mail.
    let host = url.split("://").nth(1).unwrap_or("");
    if host.starts_with("127.") || host.starts_with("[::1]") || host.starts_with("localhost") {
        return None;
    }
    Some(url)
}

async fn reset_available(State(st): State<AppState>) -> Json<Value> {
    let ok = reset_link_base(&st).is_some() && notify::server_smtp(&st.ctx).await.is_some();
    Json(json!({ "available": ok }))
}

/// Requests per address, for the reset forms.
fn too_many(ip: IpAddr) -> bool {
    static SEEN: OnceLock<Mutex<HashMap<IpAddr, VecDeque<Instant>>>> = OnceLock::new();
    let mut m = SEEN
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    m.retain(|_, q| {
        while q
            .front()
            .is_some_and(|t| now.duration_since(*t) > REQUEST_WINDOW)
        {
            q.pop_front();
        }
        !q.is_empty()
    });
    let q = m.entry(ip).or_default();
    if q.len() >= REQUESTS_PER_IP {
        return true;
    }
    q.push_back(now);
    false
}

fn busy() -> ApiError {
    ApiError::new(
        StatusCode::TOO_MANY_REQUESTS,
        "rate_limited",
        "Too many requests; wait a few minutes and try again",
    )
}

#[derive(Deserialize)]
struct ResetReq {
    username: String,
}

async fn reset_request(
    State(st): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(req): Json<ResetReq>,
) -> ApiResult<Json<Value>> {
    let ip = client_ip(&st.cfg, peer, &headers);
    if st.ctx.limiter.is_blocked(ip) || too_many(ip) {
        return Err(busy());
    }
    super::dnsbl_check(&st.ctx, ip).await?;
    let username = req.username.trim().to_string();
    if username.is_empty() || username.len() > 64 {
        return Err(ApiError::bad("Type your user name"));
    }
    if let Some(base) = reset_link_base(&st) {
        let ctx = st.ctx.clone();
        tokio::spawn(async move {
            if let Err(e) = send_reset(&ctx, &base, &username, ip).await {
                tracing::warn!(error = %e, "password reset e-mail not sent");
            }
        });
    }
    // The same answer whether the account exists, has an address or not.
    Ok(Json(json!({ "ok": true })))
}

async fn send_reset(ctx: &Arc<Ctx>, base: &str, username: &str, ip: IpAddr) -> anyhow::Result<()> {
    let Some(cfg) = notify::server_smtp(ctx).await else {
        return Ok(());
    };
    let name = username.to_string();
    let c2 = ctx.clone();
    let found = ctx
        .db
        .call(move |c| {
            let Some(u) = db::get_user(c, &name)? else {
                return Ok(None);
            };
            // Accounts whose password lives in a directory (LDAP) or an
            // identity provider change it there.
            let external = db::identities_of(c, u.id)?
                .iter()
                .any(|(p, _, _)| p == "ldap");
            if !u.enabled || external {
                return Ok(None);
            }
            let Some(email) = db::user_email_enc(c, u.id)?
                .and_then(|enc| c2.secrets.decrypt(&enc).ok())
                .map(|s| s.expose().to_string())
            else {
                return Ok(None);
            };
            if db::last_password_reset(c, u.id)?
                .is_some_and(|t| db::now_ms() - t < RESET_COOLDOWN_MS)
            {
                return Ok(None);
            }
            Ok(Some((u, email)))
        })
        .await?;
    let Some((user, email)) = found else {
        return Ok(());
    };
    let token = random_token();
    let (hash, uid) = (hash_token(&token), user.id);
    let expires = db::now_ms() + RESET_MINUTES * 60_000;
    ctx.db
        .call(move |c| db::create_password_reset(c, &hash, uid, expires))
        .await?;
    let lang = ctx.settings.get().lang_for(&user.language);
    let tr = |k: &str, a: &[&str]| crate::i18n::tr(lang, k, a);
    let body = format!(
        "{}\n\n{}\n{base}/reset#{token}\n\n{}\n{}\n\n{}",
        tr("mail_reset_hello", &[&user.username]),
        tr("mail_reset_link", &[&RESET_MINUTES.to_string()]),
        tr("mail_reset_ignore", &[]),
        tr("mail_reset_from", &[&ip.to_string()]),
        crate::network::BRAND
    );
    notify::send_mail(
        &cfg,
        ctx.tls_client.clone(),
        &email,
        &tr("mail_reset_subject", &[]),
        &body,
    )
    .await?;
    let _ = ctx
        .db
        .call(move |c| {
            db::audit(
                c,
                "web:-",
                "user.reset_link",
                &format!("{} from {ip}", user.username),
            )
        })
        .await;
    Ok(())
}

#[derive(Deserialize)]
struct CheckReq {
    token: String,
}

async fn reset_check(
    State(st): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(req): Json<CheckReq>,
) -> ApiResult<Json<Value>> {
    let ip = client_ip(&st.cfg, peer, &headers);
    if st.ctx.limiter.is_blocked(ip) {
        return Err(busy());
    }
    let hash = hash_token(req.token.trim());
    let purpose = st
        .ctx
        .db
        .call(move |c| db::password_link_purpose(c, &hash))
        .await?;
    if purpose.is_none() {
        st.ctx.limiter.record_failure(ip);
    }
    Ok(Json(
        json!({ "valid": purpose.is_some(), "purpose": purpose }),
    ))
}

#[derive(Deserialize)]
struct ConfirmReq {
    token: String,
    password: String,
}

async fn reset_confirm(
    State(st): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(req): Json<ConfirmReq>,
) -> ApiResult<Json<Value>> {
    let ip = client_ip(&st.cfg, peer, &headers);
    if st.ctx.limiter.is_blocked(ip) {
        return Err(busy());
    }
    crate::crypto::check_password_policy(&req.password)
        .map_err(|e| ApiError::bad(e.to_string()))?;
    let pw_hash = crate::crypto::hash_password(&req.password)?;
    let hash = hash_token(req.token.trim());
    let user = st
        .ctx
        .db
        .call(move |c| {
            let purpose = db::password_link_purpose(c, &hash)?;
            let Some(uid) = db::take_password_reset(c, &hash)? else {
                return Ok(None);
            };
            let Some(u) = db::get_user_by_id(c, uid)?.filter(|u| u.enabled) else {
                return Ok(None);
            };
            db::set_password_by_id(c, uid, &pw_hash)?;
            // Every session ends: whoever had the old password is out.
            db::delete_user_sessions(c, uid, None)?;
            Ok(Some((u, purpose.as_deref() == Some("invite"))))
        })
        .await?;
    let Some((user, invited)) = user else {
        st.ctx.limiter.record_failure(ip);
        return Err(ApiError::bad(
            "This link is not valid any more; ask for a new one",
        ));
    };
    audit(
        &st.ctx,
        &user,
        "me.password",
        if invited {
            format!("chosen with an invitation from {ip}")
        } else {
            format!("changed with a reset link from {ip}")
        },
    )
    .await;
    if invited {
        // Their first password: nothing to warn about.
        return Ok(Json(json!({ "ok": true })));
    }
    // Tell the owner, in case it was not them.
    let ctx = st.ctx.clone();
    tokio::spawn(async move {
        let Ok(Some(email)) = email_of(&ctx, user.id).await else {
            return;
        };
        let Some(cfg) = notify::server_smtp(&ctx).await else {
            return;
        };
        let lang = ctx.settings.get().lang_for(&user.language);
        let tr = |k: &str, a: &[&str]| crate::i18n::tr(lang, k, a);
        let body = format!(
            "{}\n{}\n\n{}",
            tr("mail_changed_body", &[&user.username, &ip.to_string()]),
            tr("mail_changed_help", &[]),
            crate::network::BRAND
        );
        if let Err(e) = notify::send_mail(
            &cfg,
            ctx.tls_client.clone(),
            &email,
            &tr("mail_changed_subject", &[]),
            &body,
        )
        .await
        {
            tracing::warn!(error = %e, "password change e-mail not sent");
        }
    });
    Ok(Json(json!({ "ok": true })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e_mail_addresses() {
        assert!(valid_email("alice@example.org").is_ok());
        assert!(valid_email("a.b+c@mail.example.org").is_ok());
        for bad in [
            "",
            "alice",
            "alice@",
            "@example.org",
            "alice@example",
            "alice@.org",
            "a b@example.org",
            "alice@example.org\r\nBcc: x@y.z",
            "a<b>@example.org",
            "a,b@example.org",
        ] {
            assert!(valid_email(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn request_limit_per_address() {
        let ip: IpAddr = "192.0.2.77".parse().unwrap();
        for _ in 0..REQUESTS_PER_IP {
            assert!(!too_many(ip));
        }
        assert!(too_many(ip));
        assert!(!too_many("192.0.2.78".parse().unwrap()));
    }
}
