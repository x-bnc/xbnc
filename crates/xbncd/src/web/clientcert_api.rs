//! Certificates a user's IRC clients log in with, instead of a password.

use super::{audit, ApiError, ApiResult, AppState, Auth};
use crate::db;
use axum::extract::{Path, State};
use axum::routing::{delete, get};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/me/client-certs", get(list).post(add))
        .route("/me/client-certs/{fp}", delete(remove))
}

/// A SHA-256 fingerprint as clients and openssl show it (with or without
/// colons or spaces, any case), normalized to 64 lower-case hex digits.
pub fn normalize(fp: &str) -> Option<String> {
    let hex: String = fp
        .chars()
        .filter(|c| !matches!(c, ':' | ' ' | '-'))
        .collect::<String>()
        .to_ascii_lowercase();
    let hex = hex.strip_prefix("sha256=").unwrap_or(&hex).to_string();
    (hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit())).then_some(hex)
}

async fn list(State(st): State<AppState>, a: Auth) -> ApiResult<Json<Value>> {
    a.require_session()?;
    let uid = a.user.id;
    let certs = st.ctx.db.call(move |c| db::client_certs(c, uid)).await?;
    // Whether the IRC ports ask clients for certificates (not on a port
    // shared with the panel).
    let shared = st.ctx.config.web.as_ref().is_some_and(|w| w.shared);
    let tls_ports = st
        .ctx
        .config
        .listen
        .iter()
        .filter(|l| l.tls_cert.is_some())
        .count();
    Ok(Json(json!({
        "certs": certs.into_iter().map(|(fp, label, created, used)| json!({
            "fingerprint": fp, "label": label, "created_at": created, "last_used": used,
        })).collect::<Vec<_>>(),
        "available": tls_ports > usize::from(shared),
    })))
}

#[derive(Deserialize)]
struct AddReq {
    fingerprint: String,
    #[serde(default)]
    label: String,
    current_password: String,
}

async fn add(
    State(st): State<AppState>,
    a: Auth,
    Json(req): Json<AddReq>,
) -> ApiResult<Json<Value>> {
    a.require_session()?;
    // A certificate is a way in, like a password: adding one needs it.
    if !crate::crypto::verify_password(&a.user.password_hash, &req.current_password) {
        return Err(ApiError::bad(
            "Your xBNC password is not correct (the one of this panel, not of the e-mail)",
        ));
    }
    let fp = normalize(&req.fingerprint).ok_or_else(|| {
        ApiError::bad("That is not a SHA-256 fingerprint (64 hexadecimal digits)")
    })?;
    let label: String = req
        .label
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(60)
        .collect();
    let label = if label.is_empty() {
        "IRC client".to_string()
    } else {
        label
    };
    let uid = a.user.id;
    let (f2, l2) = (fp.clone(), label.clone());
    let count = st
        .ctx
        .db
        .call(move |c| Ok(db::client_certs(c, uid)?.len()))
        .await?;
    if count >= 20 {
        return Err(ApiError::bad("At most 20 certificates per account"));
    }
    let added = st
        .ctx
        .db
        .call(move |c| db::add_client_cert(c, uid, &f2, &l2))
        .await?;
    if !added {
        return Err(ApiError::bad("That certificate is already registered"));
    }
    audit(
        &st.ctx,
        &a.user,
        "me.client_cert",
        format!("added {label} {}", &fp[..16]),
    )
    .await;
    Ok(Json(json!({ "fingerprint": fp, "label": label })))
}

async fn remove(
    State(st): State<AppState>,
    a: Auth,
    Path(fp): Path<String>,
) -> ApiResult<Json<Value>> {
    a.require_session()?;
    let fp = normalize(&fp).ok_or_else(|| ApiError::not_found("Certificate"))?;
    let uid = a.user.id;
    let f2 = fp.clone();
    if !st
        .ctx
        .db
        .call(move |c| db::delete_client_cert(c, uid, &f2))
        .await?
    {
        return Err(ApiError::not_found("Certificate"));
    }
    audit(
        &st.ctx,
        &a.user,
        "me.client_cert",
        format!("removed {}", &fp[..16]),
    )
    .await;
    Ok(Json(json!({ "ok": true })))
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn fingerprints() {
        let h = "AB:CD:".repeat(16);
        let want = "abcd".repeat(16);
        assert_eq!(normalize(&h[..h.len() - 1]).as_deref(), Some(want.as_str()));
        assert_eq!(
            normalize(&format!("sha256={want}")).as_deref(),
            Some(want.as_str())
        );
        assert_eq!(normalize("abcd"), None);
        assert_eq!(normalize(&"zz".repeat(32)), None);
    }
}
