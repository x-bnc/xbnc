//! Notifications of mentions and private messages while the user is away:
//! Telegram, Discord, a web address of their own, e-mail and Web Push.

use crate::db;
use crate::server::Ctx;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tracing::warn;

/// A user's notification settings (stored encrypted: they hold tokens).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct NotifySettings {
    pub enabled: bool,
    /// Only while no IRC client (or panel chat) of the user is connected.
    pub only_when_away: bool,
    pub privates: bool,
    pub mentions: bool,
    pub telegram_token: String,
    pub telegram_chat: String,
    pub discord_webhook: String,
    /// WhatsApp Cloud API (Meta): access token, sender phone number id and
    /// the number to write to (international format).
    pub whatsapp_token: String,
    pub whatsapp_phone_id: String,
    pub whatsapp_to: String,
    /// An approved message template (needed when the user has not written to
    /// the business number in the last 24 hours) and its language code.
    /// Empty: a plain text message.
    pub whatsapp_template: String,
    pub whatsapp_lang: String,
    pub webhook_url: String,
    pub email: String,
    pub push: bool,
    /// The user's own mail server for their e-mails (empty: the server's).
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_security: String,
    pub smtp_username: String,
    pub smtp_password: String,
    pub smtp_from: String,
    /// When to tell the user that someone signed in to their account:
    /// "off", "new" (from an address not seen in the last 90 days) or "all".
    pub login_notice: String,
    /// Words that notify like the nick does (whole words, any case).
    pub keywords: Vec<String>,
    /// Do not disturb from this time to that one ("HH:MM", the user's time
    /// zone; may cross midnight). Both empty: always.
    pub quiet_from: String,
    pub quiet_to: String,
    /// Conversations that never notify: "network_id:#channel" (or a nick),
    /// or "network_id:*" for a whole network.
    pub muted: Vec<String>,
}

impl Default for NotifySettings {
    fn default() -> Self {
        NotifySettings {
            enabled: false,
            only_when_away: true,
            privates: true,
            mentions: true,
            telegram_token: String::new(),
            telegram_chat: String::new(),
            discord_webhook: String::new(),
            whatsapp_token: String::new(),
            whatsapp_phone_id: String::new(),
            whatsapp_to: String::new(),
            whatsapp_template: String::new(),
            whatsapp_lang: "en".into(),
            webhook_url: String::new(),
            email: String::new(),
            push: true,
            smtp_host: String::new(),
            smtp_port: 587,
            smtp_security: "starttls".into(),
            smtp_username: String::new(),
            smtp_password: String::new(),
            smtp_from: String::new(),
            login_notice: "new".into(),
            keywords: Vec::new(),
            quiet_from: String::new(),
            quiet_to: String::new(),
            muted: Vec::new(),
        }
    }
}

impl NotifySettings {
    pub fn validate(&self) -> Result<()> {
        let tok_ok = self.telegram_token.is_empty()
            || (self.telegram_token.len() <= 100
                && self
                    .telegram_token
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == ':' || c == '_' || c == '-'));
        if !tok_ok {
            bail!("invalid Telegram bot token");
        }
        if !self.telegram_chat.is_empty()
            && (self.telegram_chat.len() > 64
                || !self
                    .telegram_chat
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '@' || c == '_'))
        {
            bail!("invalid Telegram chat id");
        }
        if self.telegram_token.is_empty() != self.telegram_chat.is_empty() {
            bail!("Telegram needs both the bot token and the chat id");
        }
        let wa = [
            &self.whatsapp_token,
            &self.whatsapp_phone_id,
            &self.whatsapp_to,
        ];
        if wa.iter().any(|v| !v.is_empty()) {
            if wa.iter().any(|v| v.is_empty()) {
                bail!("WhatsApp needs the access token, the phone number id and your number");
            }
            if self.whatsapp_token.len() > 1024
                || !self
                    .whatsapp_token
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c))
            {
                bail!("invalid WhatsApp access token");
            }
            if self.whatsapp_phone_id.len() > 32
                || !self.whatsapp_phone_id.chars().all(|c| c.is_ascii_digit())
            {
                bail!("invalid WhatsApp phone number id");
            }
            let digits = self.whatsapp_to.trim_start_matches('+');
            if !(8..=15).contains(&digits.len()) || !digits.chars().all(|c| c.is_ascii_digit()) {
                bail!("your WhatsApp number must be in international format, like +34600111222");
            }
            if self.whatsapp_template.len() > 512
                || !self
                    .whatsapp_template
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                || self.whatsapp_lang.len() > 10
                || !self
                    .whatsapp_lang
                    .chars()
                    .all(|c| c.is_ascii_alphabetic() || c == '_')
            {
                bail!("invalid WhatsApp template or language");
            }
        }
        if !self.discord_webhook.is_empty()
            && !(self
                .discord_webhook
                .starts_with("https://discord.com/api/webhooks/")
                || self
                    .discord_webhook
                    .starts_with("https://discordapp.com/api/webhooks/"))
        {
            bail!("the Discord webhook must start with https://discord.com/api/webhooks/");
        }
        for u in [&self.discord_webhook, &self.webhook_url] {
            if !u.is_empty() && (u.len() > 500 || crate::http::Url::parse(u).is_none_or(|p| !p.tls))
            {
                bail!("web addresses must be valid https:// addresses");
            }
        }
        if !self.email.is_empty()
            && (self.email.len() > 200
                || self.email.contains(['\r', '\n', ' ', '<', '>', ','])
                || !self.email.contains('@'))
        {
            bail!("invalid e-mail address");
        }
        if !["off", "new", "all"].contains(&self.login_notice.as_str()) {
            bail!("login_notice must be off, new or all");
        }
        if self.keywords.len() > 20 {
            bail!("at most 20 keywords");
        }
        for k in &self.keywords {
            let n = k.trim().chars().count();
            if !(2..=50).contains(&n) || k.chars().any(char::is_control) {
                bail!("a keyword must have 2 to 50 characters");
            }
        }
        if self.quiet_from.is_empty() != self.quiet_to.is_empty()
            || (!self.quiet_from.is_empty()
                && (hhmm(&self.quiet_from).is_none() || hhmm(&self.quiet_to).is_none()))
        {
            bail!("quiet hours need a start and an end time (HH:MM)");
        }
        if self.muted.len() > 500
            || self.muted.iter().any(|m| {
                m.len() > 200
                    || m.chars().any(char::is_control)
                    || !m
                        .split_once(':')
                        .is_some_and(|(n, t)| n.parse::<i64>().is_ok() && !t.is_empty())
            })
        {
            bail!("invalid muted conversation");
        }
        if let Some(cfg) = self.user_smtp() {
            cfg.validate_panel()?;
            // A user's own server: only the usual submission ports, always
            // encrypted (the password must not travel in clear), and only
            // public addresses (checked again when connecting).
            if ![25, 465, 587, 2525].contains(&cfg.port) {
                bail!("the mail server port must be 465, 587, 25 or 2525");
            }
            if cfg.security == "none" {
                bail!("your own mail server must use TLS or STARTTLS");
            }
            if let Ok(ip) = cfg.host.parse::<std::net::IpAddr>() {
                if crate::dcc::is_internal(ip) {
                    bail!("the mail server must be a public address");
                }
            }
        }
        Ok(())
    }

    /// Whether `minute` (minutes after local midnight) is inside the quiet hours.
    pub fn quiet_at(&self, minute: u32) -> bool {
        let (Some(a), Some(b)) = (hhmm(&self.quiet_from), hhmm(&self.quiet_to)) else {
            return false;
        };
        match a.cmp(&b) {
            std::cmp::Ordering::Equal => false,
            std::cmp::Ordering::Less => (a..b).contains(&minute),
            // Crosses midnight, e.g. 23:00 to 08:00.
            std::cmp::Ordering::Greater => minute >= a || minute < b,
        }
    }

    /// Whether a conversation (already case-folded) is muted.
    pub fn is_muted(&self, network_id: i64, target_cf: &str) -> bool {
        let all = format!("{network_id}:*");
        let one = format!("{network_id}:{target_cf}");
        self.muted
            .iter()
            .any(|m| m == &all || m.to_lowercase() == one)
    }

    /// The keywords, trimmed and without empty ones.
    pub fn clean_keywords(&self) -> Vec<String> {
        self.keywords
            .iter()
            .map(|k| k.trim().to_string())
            .filter(|k| !k.is_empty())
            .collect()
    }

    /// The user's own mail server, when they set one.
    pub fn user_smtp(&self) -> Option<SmtpConfig> {
        if self.smtp_host.trim().is_empty() {
            return None;
        }
        Some(SmtpConfig {
            host: self.smtp_host.trim().to_string(),
            port: self.smtp_port,
            security: self.smtp_security.clone(),
            username: self.smtp_username.clone(),
            password: self.smtp_password.clone(),
            from: if self.smtp_from.trim().is_empty() {
                self.smtp_username.trim().to_string()
            } else {
                self.smtp_from.trim().to_string()
            },
        })
    }
}

/// "HH:MM" as minutes after midnight.
fn hhmm(s: &str) -> Option<u32> {
    let (h, m) = s.trim().split_once(':')?;
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60 && s.trim().len() == 5).then_some(h * 60 + m)
}

pub fn load(ctx: &Ctx, conn: &crate::sql::Conn, user_id: i64) -> Result<NotifySettings> {
    let s = match db::notify_settings(conn, user_id)? {
        Some(enc) => {
            let json = ctx.secrets.decrypt(&enc)?;
            serde_json::from_str(json.expose()).unwrap_or_default()
        }
        None => NotifySettings::default(),
    };
    ctx.notify.remember_keywords(user_id, &s);
    Ok(s)
}

pub fn save(ctx: &Ctx, conn: &crate::sql::Conn, user_id: i64, s: &NotifySettings) -> Result<()> {
    s.validate()?;
    let enc = ctx.secrets.encrypt(&serde_json::to_string(s)?);
    db::set_notify_settings(conn, user_id, &enc)?;
    ctx.notify.remember_keywords(user_id, s);
    Ok(())
}

/// What to tell the user.
#[derive(Debug, Clone, Serialize)]
pub struct Highlight {
    pub network: String,
    pub network_id: i64,
    pub conversation: String,
    pub from: String,
    pub text: String,
    pub private: bool,
    pub ts: i64,
    /// A keyword of the user matched (not the nick).
    #[serde(default)]
    pub keyword: bool,
}

impl Highlight {
    pub fn title(&self) -> String {
        if self.private {
            format!("{} ({})", self.from, self.network)
        } else {
            format!("{} {} ({})", self.from, self.conversation, self.network)
        }
    }

    pub fn line(&self) -> String {
        if self.private {
            format!("[{}] <{}> {}", self.network, self.from, self.text)
        } else {
            format!(
                "[{} {}] <{}> {}",
                self.network, self.conversation, self.from, self.text
            )
        }
    }
}

/// At most this many notifications per user in RATE_WINDOW; the rest are
/// counted and mentioned in the next one.
const RATE_MAX: usize = 10;
const RATE_WINDOW: Duration = Duration::from_secs(300);

#[derive(Default)]
pub struct Notifier {
    sent: Mutex<HashMap<i64, (VecDeque<std::time::Instant>, u32)>>,
    /// Keywords of each user whose settings were read (networks check every
    /// channel message against them, so they must not touch the database).
    keywords: Mutex<HashMap<i64, Arc<Vec<String>>>>,
}

impl Notifier {
    fn remember_keywords(&self, user_id: i64, s: &NotifySettings) {
        let k = if s.enabled {
            s.clean_keywords()
        } else {
            Vec::new()
        };
        self.keywords
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(user_id, Arc::new(k));
    }

    /// Whether a channel message has one of the user's keywords. The first
    /// call for a user reads their settings in the background (and answers
    /// no); xBNC also reads everyone's at startup (`preload`).
    pub fn keyword_hit(&self, ctx: &Arc<Ctx>, user_id: i64, text: &str) -> bool {
        let known = self
            .keywords
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&user_id)
            .cloned();
        match known {
            Some(k) => k.iter().any(|w| crate::modules::mentions(text, w)),
            None => {
                self.keywords
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(user_id, Arc::new(Vec::new()));
                let ctx = ctx.clone();
                tokio::spawn(async move {
                    let c2 = ctx.clone();
                    let _ = ctx.db.call(move |c| load(&c2, c, user_id)).await;
                });
                false
            }
        }
    }
    /// Ok(Some(skipped)) when a notification may go out now.
    fn allow(&self, user_id: i64) -> Option<u32> {
        let mut m = self.sent.lock().unwrap_or_else(|e| e.into_inner());
        let (q, skipped) = m.entry(user_id).or_default();
        let now = std::time::Instant::now();
        while q
            .front()
            .is_some_and(|t| now.duration_since(*t) > RATE_WINDOW)
        {
            q.pop_front();
        }
        if q.len() >= RATE_MAX {
            *skipped += 1;
            return None;
        }
        q.push_back(now);
        Some(std::mem::take(skipped))
    }
}

/// Called by a network when a mention or a private message arrives.
pub fn highlight(ctx: &Arc<Ctx>, user_id: i64, h: Highlight) {
    let ctx = ctx.clone();
    tokio::spawn(async move {
        let c2 = ctx.clone();
        let settings = match ctx.db.call(move |c| load(&c2, c, user_id)).await {
            Ok(s) => s,
            Err(e) => {
                warn!(error = %e, "cannot read notification settings");
                return;
            }
        };
        if !settings.enabled
            || (h.private && !settings.privates)
            || (!h.private && !h.keyword && !settings.mentions)
            || (settings.only_when_away && ctx.registry.clients_of(user_id) > 0)
            || settings.is_muted(h.network_id, &h.conversation.to_lowercase())
        {
            return;
        }
        if !settings.quiet_from.is_empty() {
            // Quiet hours are in the user's time zone.
            let uid = user_id;
            let zone = ctx
                .db
                .call(move |c| Ok(db::get_user_by_id(c, uid)?.map(|u| u.timezone)))
                .await
                .ok()
                .flatten()
                .unwrap_or_default();
            let (_, _, _, hh, mm, _, _) = crate::tz::Zone::parse_or_utc(&zone).local(h.ts);
            if settings.quiet_at(hh as u32 * 60 + mm as u32) {
                return;
            }
        }
        let Some(skipped) = ctx.notify.allow(user_id) else {
            return;
        };
        for (channel, r) in deliver(&ctx, user_id, &settings, &h, skipped).await {
            if let Err(e) = r {
                warn!(user_id, channel, error = %e, "notification failed");
            }
        }
    });
}

/// Sends to every configured channel; returns each result.
pub async fn deliver(
    ctx: &Arc<Ctx>,
    user_id: i64,
    s: &NotifySettings,
    h: &Highlight,
    skipped: u32,
) -> Vec<(&'static str, Result<()>)> {
    let mut text = h.line();
    if skipped > 0 {
        text.push_str(&format!(" (+{skipped})"));
    }
    let mut body = serde_json::to_value(h).unwrap_or_default();
    body["skipped"] = skipped.into();
    let push = PushMsg {
        title: h.title(),
        url: format!(
            "/chat?network={}&target={}",
            h.network_id,
            urlencode(&h.conversation)
        ),
        tag: format!("{}:{}", h.network_id, h.conversation),
    };
    send_all(ctx, user_id, s, &h.title(), &text, body, &push).await
}

/// What a Web Push notification shows and opens.
pub struct PushMsg {
    pub title: String,
    pub url: String,
    pub tag: String,
}

/// Sends one message to every channel the user configured.
async fn send_all(
    ctx: &Arc<Ctx>,
    user_id: i64,
    s: &NotifySettings,
    title: &str,
    text: &str,
    webhook_body: serde_json::Value,
    push: &PushMsg,
) -> Vec<(&'static str, Result<()>)> {
    let text = text.to_string();
    let tls = ctx.tls_client.clone();
    let mut out = Vec::new();
    if !s.telegram_token.is_empty() {
        let url = format!(
            "https://api.telegram.org/bot{}/sendMessage",
            s.telegram_token
        );
        let body = serde_json::json!({ "chat_id": s.telegram_chat, "text": text, "disable_web_page_preview": true });
        out.push(("telegram", post_json(&url, &body, tls.clone()).await));
    }
    if !s.whatsapp_token.is_empty() {
        let (url, body) = whatsapp_request(s, &text);
        let auth = format!("Bearer {}", s.whatsapp_token);
        let data = serde_json::to_vec(&body).unwrap_or_default();
        let r = crate::http::request_public(
            "POST",
            &url,
            Some(("application/json", &data)),
            tls.clone(),
            64 * 1024,
            Duration::from_secs(15),
            &[("Authorization", auth.as_str())],
        )
        .await
        .and_then(|r| {
            if (200..300).contains(&r.status) {
                Ok(())
            } else {
                // Meta explains what is wrong (expired token, no template…).
                let why = String::from_utf8_lossy(&r.body);
                bail!(
                    "WhatsApp answered {}: {}",
                    r.status,
                    why.chars().take(300).collect::<String>()
                )
            }
        });
        out.push(("whatsapp", r));
    }
    if !s.discord_webhook.is_empty() {
        let body = serde_json::json!({ "content": text, "allowed_mentions": { "parse": [] } });
        out.push((
            "discord",
            post_json(&s.discord_webhook, &body, tls.clone()).await,
        ));
    }
    if !s.webhook_url.is_empty() {
        out.push((
            "webhook",
            post_json(&s.webhook_url, &webhook_body, tls.clone()).await,
        ));
    }
    if !s.email.is_empty() {
        let r = mail_user(ctx, s, &format!("xBNC: {title}"), &text).await;
        out.push(("email", r));
    }
    if s.push {
        out.push(("push", push_all(ctx, user_id, push, &text).await));
    }
    out
}

/// Reads every user's keywords at startup, so the first matching message
/// after a restart already notifies.
pub async fn preload(ctx: Arc<Ctx>) {
    let c2 = ctx.clone();
    let _ = ctx
        .db
        .call(move |c| {
            for u in db::list_users(c)? {
                let _ = load(&c2, c, u.id);
            }
            Ok(())
        })
        .await;
}

/// Days an address is remembered for the "new address" sign-in notice.
pub const KNOWN_ADDRESS_DAYS: i64 = 90;

/// After a successful sign-in (`source`: "web" or "irc"): tells the user,
/// as their notification settings say, and the administrators when the
/// alert rules ask for it. `new_address`: no sign-in of this user from this
/// address in the last `KNOWN_ADDRESS_DAYS` days.
pub fn login_notice(
    ctx: &Arc<Ctx>,
    username: String,
    ip: std::net::IpAddr,
    source: &'static str,
    new_address: bool,
) {
    let ctx = ctx.clone();
    tokio::spawn(async move {
        let name = username.clone();
        let c2 = ctx.clone();
        let found = ctx
            .db
            .call(move |c| {
                let Some(u) = db::get_user(c, &name)? else {
                    return Ok(None);
                };
                let s = load(&c2, c, u.id)?;
                Ok(Some((u, s)))
            })
            .await;
        let Ok(Some((user, s))) = found else {
            return;
        };
        if new_address && ctx.settings.get().alerts.notify_logins {
            crate::alerts::login_event(&ctx, &user.username, ip, source).await;
        }
        let wanted = match s.login_notice.as_str() {
            "all" => true,
            "new" => new_address,
            _ => false,
        };
        if !s.enabled || !wanted {
            return;
        }
        if ctx.notify.allow(user.id).is_none() {
            return;
        }
        let lang = ctx.settings.get().lang_for(&user.language);
        let tr = |k: &str, a: &[&str]| crate::i18n::tr(lang, k, a);
        let how = tr(
            if source == "irc" {
                "login_source_irc"
            } else {
                "login_source_web"
            },
            &[],
        );
        let title = tr("login_notice_title", &[&user.username]);
        let text = tr("login_notice", &[&user.username, &ip.to_string(), &how]);
        let body = serde_json::json!({
            "event": "login",
            "user": user.username,
            "ip": ip.to_string(),
            "source": source,
            "new_address": new_address,
            "ts": db::now_ms(),
        });
        let push = PushMsg {
            title: title.clone(),
            url: "/profile#sessions".into(),
            tag: "login".into(),
        };
        for (channel, r) in send_all(&ctx, user.id, &s, &title, &text, body, &push).await {
            if let Err(e) = r {
                warn!(user = %user.username, channel, error = %e, "sign-in notice failed");
            }
        }
    });
}

/// A newer xBNC version, for the administrators with notifications on
/// (once per version: see `updates::announce_once`).
pub fn update_notice(ctx: &Arc<Ctx>, version: String, url: String) {
    let ctx = ctx.clone();
    tokio::spawn(async move {
        let c2 = ctx.clone();
        let admins = ctx
            .db
            .call(move |c| {
                let mut out = Vec::new();
                for u in db::list_users(c)? {
                    if u.enabled && (u.role == "superadmin" || u.role == "admin") {
                        let s = load(&c2, c, u.id)?;
                        if s.enabled {
                            out.push((u, s));
                        }
                    }
                }
                Ok(out)
            })
            .await
            .unwrap_or_default();
        for (user, s) in admins {
            if ctx.notify.allow(user.id).is_none() {
                continue;
            }
            let lang = ctx.settings.get().lang_for(&user.language);
            let tr = |k: &str, a: &[&str]| crate::i18n::tr(lang, k, a);
            let title = tr("update_notice_title", &[&version]);
            let text = tr("update_notice", &[&version, crate::network::VERSION, &url]);
            let body = serde_json::json!({
                "event": "update",
                "version": version,
                "current": crate::network::VERSION,
                "url": url,
                "ts": db::now_ms(),
            });
            let push = PushMsg {
                title: title.clone(),
                url: "/settings#updates".into(),
                tag: "update".into(),
            };
            for (channel, r) in send_all(&ctx, user.id, &s, &title, &text, body, &push).await {
                if let Err(e) = r {
                    warn!(user = %user.username, channel, error = %e, "update notice failed");
                }
            }
        }
    });
}

/// Sends an e-mail to the user's notification address, through their own
/// mail server when they set one, otherwise the server's.
pub async fn mail_user(
    ctx: &Arc<Ctx>,
    s: &NotifySettings,
    subject: &str,
    body: &str,
) -> Result<()> {
    let (cfg, public_only) = match s.user_smtp() {
        Some(own) => (own, true),
        None => (
            server_smtp(ctx)
                .await
                .context("e-mail is not configured on this server")?,
            false,
        ),
    };
    send_mail_opts(
        &cfg,
        ctx.tls_client.clone(),
        &s.email,
        subject,
        body,
        public_only,
    )
    .await
}

/// Graph API version used for WhatsApp.
const WHATSAPP_API: &str = "https://graph.facebook.com/v21.0";

/// The WhatsApp Cloud API call for one notification: a text message, or the
/// template with the notification as its single body parameter.
fn whatsapp_request(s: &NotifySettings, text: &str) -> (String, serde_json::Value) {
    let url = format!("{WHATSAPP_API}/{}/messages", s.whatsapp_phone_id);
    let to = s.whatsapp_to.trim_start_matches('+');
    // WhatsApp limits a text to 4096 characters (a template parameter to 1024).
    let body = if s.whatsapp_template.is_empty() {
        let t: String = text.chars().take(4000).collect();
        serde_json::json!({
            "messaging_product": "whatsapp",
            "to": to,
            "type": "text",
            "text": { "body": t, "preview_url": false },
        })
    } else {
        let t: String = text.replace(['\n', '\t'], " ").chars().take(1000).collect();
        serde_json::json!({
            "messaging_product": "whatsapp",
            "to": to,
            "type": "template",
            "template": {
                "name": s.whatsapp_template,
                "language": { "code": if s.whatsapp_lang.is_empty() { "en" } else { &s.whatsapp_lang } },
                "components": [{ "type": "body", "parameters": [{ "type": "text", "text": t }] }],
            },
        })
    };
    (url, body)
}

async fn post_json(
    url: &str,
    body: &serde_json::Value,
    tls: Arc<rustls::ClientConfig>,
) -> Result<()> {
    let data = serde_json::to_vec(body)?;
    let r = crate::http::request_public(
        "POST",
        url,
        Some(("application/json", &data)),
        tls,
        64 * 1024,
        Duration::from_secs(15),
        &[],
    )
    .await?;
    if !(200..300).contains(&r.status) {
        bail!("the server answered {}", r.status);
    }
    Ok(())
}

/// The server's push key, created on first use.
pub async fn vapid(ctx: &Arc<Ctx>) -> Result<crate::push::Vapid> {
    let c2 = ctx.clone();
    ctx.db
        .call(move |c| {
            if let Some(enc) = db::get_setting(c, "push.vapid")? {
                use base64::Engine;
                let raw = base64::engine::general_purpose::STANDARD
                    .decode(c2.secrets.decrypt(&enc)?.expose())?;
                return crate::push::Vapid::from_pkcs8(&raw);
            }
            let v = crate::push::Vapid::generate()?;
            use base64::Engine;
            let enc = c2
                .secrets
                .encrypt(&base64::engine::general_purpose::STANDARD.encode(v.pkcs8()));
            db::set_setting(c, "push.vapid", &enc)?;
            Ok(v)
        })
        .await
}

async fn push_all(ctx: &Arc<Ctx>, user_id: i64, m: &PushMsg, text: &str) -> Result<()> {
    let subs = ctx
        .db
        .call(move |c| db::push_subscriptions(c, user_id))
        .await?;
    if subs.is_empty() {
        return Ok(());
    }
    let v = vapid(ctx).await?;
    let payload = serde_json::json!({
        "title": m.title,
        "body": text,
        "url": m.url,
        "tag": m.tag,
    })
    .to_string();
    let subject = format!("mailto:xbnc@{}", ctx.config.hostname);
    let mut last_err = None;
    for s in subs {
        match crate::push::send(
            ctx.tls_client.clone(),
            &v,
            &subject,
            &s.endpoint,
            &s.p256dh,
            &s.auth,
            payload.as_bytes(),
        )
        .await
        {
            Ok(true) => {}
            Ok(false) => {
                let ep = s.endpoint.clone();
                let _ = ctx
                    .db
                    .call(move |c| db::delete_push_subscription(c, user_id, &ep))
                    .await;
            }
            Err(e) => last_err = Some(e),
        }
    }
    last_err.map_or(Ok(()), Err)
}

pub fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

// ------------------------------------------------------------ e-mail

/// Settings key of the mail server set from the panel (encrypted JSON).
pub const SMTP_SETTING: &str = "smtp.server";

/// The mail server set from the panel, if any.
pub fn panel_smtp(ctx: &Ctx, conn: &crate::sql::Conn) -> Result<Option<SmtpConfig>> {
    match db::get_setting(conn, SMTP_SETTING)? {
        Some(enc) => {
            let json = ctx.secrets.decrypt(&enc)?;
            Ok(Some(serde_json::from_str(json.expose())?))
        }
        None => Ok(None),
    }
}

/// Stores the mail server set from the panel (`None` goes back to xbnc.toml).
pub fn save_panel_smtp(ctx: &Ctx, conn: &crate::sql::Conn, cfg: Option<&SmtpConfig>) -> Result<()> {
    match cfg {
        Some(c) => {
            c.validate_panel()?;
            let enc = ctx.secrets.encrypt(&serde_json::to_string(c)?);
            db::set_setting(conn, SMTP_SETTING, &enc)
        }
        None => db::delete_setting(conn, SMTP_SETTING),
    }
}

/// The server's mail server: the one set from the panel, else `[smtp]` of
/// xbnc.toml, else none.
pub async fn server_smtp(ctx: &Arc<Ctx>) -> Option<SmtpConfig> {
    let c2 = ctx.clone();
    match ctx.db.call(move |c| panel_smtp(&c2, c)).await {
        Ok(Some(cfg)) => Some(cfg),
        Ok(None) => ctx.config.smtp.clone(),
        Err(e) => {
            warn!(error = %e, "cannot read the mail server settings; using xbnc.toml");
            ctx.config.smtp.clone()
        }
    }
}

/// `[smtp]` in xbnc.toml, or the mail server set from the panel.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct SmtpConfig {
    pub host: String,
    #[serde(default = "default_smtp_port")]
    pub port: u16,
    /// "starttls" (default), "tls" (port 465) or "none" (local relays only).
    #[serde(default = "default_security")]
    pub security: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    pub from: String,
}

fn default_smtp_port() -> u16 {
    587
}
fn default_security() -> String {
    "starttls".into()
}

impl SmtpConfig {
    pub fn validate(&self) -> Result<()> {
        if self.host.is_empty() || self.from.is_empty() || !self.from.contains('@') {
            bail!("smtp needs host and from");
        }
        if !["starttls", "tls", "none"].contains(&self.security.as_str()) {
            bail!("smtp.security must be starttls, tls or none");
        }
        if self.from.contains(['\r', '\n', '<', '>']) {
            bail!("invalid smtp.from");
        }
        Ok(())
    }

    /// Stricter checks for a mail server typed in the panel (xbnc.toml keeps
    /// the checks of 1.0.0, so a working file never stops being accepted).
    pub fn validate_panel(&self) -> Result<()> {
        self.validate()?;
        if self.from.len() > 200 || self.from.contains([' ', ',']) {
            bail!("invalid smtp.from");
        }
        if self.host.len() > 253
            || !self
                .host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '_'))
        {
            bail!("invalid smtp.host");
        }
        if self.port == 0 {
            bail!("invalid smtp.port");
        }
        if self.username.len() > 200
            || self.password.len() > 500
            || self.username.contains(['\r', '\n', '\0'])
            || self.password.contains(['\r', '\n', '\0'])
        {
            bail!("invalid smtp user name or password");
        }
        Ok(())
    }
}

async fn reply<S: AsyncRead + AsyncWrite + Unpin>(s: &mut BufReader<S>) -> Result<(u16, String)> {
    let mut all = String::new();
    loop {
        let mut line = String::new();
        if s.read_line(&mut line).await? == 0 {
            bail!("the mail server closed the connection");
        }
        if line.len() > 1000 || all.len() > 16_000 {
            bail!("reply too long");
        }
        all.push_str(&line);
        if line.len() < 4 || line.as_bytes()[3] != b'-' {
            let code = line
                .get(..3)
                .and_then(|c| c.parse().ok())
                .context("invalid reply")?;
            return Ok((code, all));
        }
    }
}

async fn cmd<S: AsyncRead + AsyncWrite + Unpin>(
    s: &mut BufReader<S>,
    line: &str,
    want: u16,
) -> Result<String> {
    s.get_mut()
        .write_all(format!("{line}\r\n").as_bytes())
        .await?;
    let (code, text) = reply(s).await?;
    if code / 100 != want / 100 {
        let shown = if line.starts_with("AUTH") {
            "AUTH"
        } else {
            line
        };
        bail!("{shown}: {}", text.trim());
    }
    Ok(text)
}

async fn session<S: AsyncRead + AsyncWrite + Unpin>(
    s: &mut BufReader<S>,
    cfg: &SmtpConfig,
    to: &str,
    data: &str,
    greeted: bool,
) -> Result<()> {
    if !greeted {
        cmd(s, "EHLO xbnc", 250).await?;
    }
    if !cfg.username.is_empty() {
        use base64::Engine;
        let tok = base64::engine::general_purpose::STANDARD
            .encode(format!("\0{}\0{}", cfg.username, cfg.password));
        cmd(s, &format!("AUTH PLAIN {tok}"), 235).await?;
    }
    cmd(s, &format!("MAIL FROM:<{}>", cfg.from), 250).await?;
    cmd(s, &format!("RCPT TO:<{to}>"), 250).await?;
    cmd(s, "DATA", 354).await?;
    cmd(s, &format!("{data}\r\n."), 250).await?;
    let _ = cmd(s, "QUIT", 221).await;
    Ok(())
}

/// A Subject header value: plain when it is ASCII, otherwise UTF-8
/// encoded words (RFC 2047), so accents ("sesión") read well in every mail
/// program instead of showing as "sesiÃ³n".
fn mail_subject(subject: &str) -> String {
    use base64::Engine;
    let s = subject.replace(['\r', '\n'], " ");
    if s.is_ascii() {
        return s;
    }
    // Each encoded word holds at most 45 bytes (60 in base64, under the
    // 75-character limit), cut between characters; words go on folded lines.
    let mut words = Vec::new();
    let mut chunk = String::new();
    for c in s.chars() {
        if chunk.len() + c.len_utf8() > 45 {
            words.push(std::mem::take(&mut chunk));
        }
        chunk.push(c);
    }
    if !chunk.is_empty() {
        words.push(chunk);
    }
    words
        .iter()
        .map(|w| {
            format!(
                "=?UTF-8?B?{}?=",
                base64::engine::general_purpose::STANDARD.encode(w)
            )
        })
        .collect::<Vec<_>>()
        .join("\r\n ")
}

/// The body and its transfer encoding: ASCII text goes as it is (7bit, with
/// dot-stuffing); text with accents goes in base64, which every mail server
/// accepts, even one without 8BITMIME.
fn mail_body(body: &str) -> (&'static str, String) {
    use base64::Engine;
    let mut lines = String::new();
    for l in body.lines() {
        lines.push_str(l);
        lines.push_str("\r\n");
    }
    if lines.is_ascii() {
        let mut text = String::new();
        for l in lines.split_inclusive("\r\n") {
            // Dot-stuffing.
            if l.starts_with('.') {
                text.push('.');
            }
            text.push_str(l);
        }
        return ("7bit", text);
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(lines.as_bytes());
    let mut text = String::new();
    for part in b64.as_bytes().chunks(76) {
        text.push_str(std::str::from_utf8(part).unwrap_or_default());
        text.push_str("\r\n");
    }
    ("base64", text)
}

/// Sends a short plain-text mail.
pub async fn send_mail(
    cfg: &SmtpConfig,
    tls: Arc<rustls::ClientConfig>,
    to: &str,
    subject: &str,
    body: &str,
) -> Result<()> {
    send_mail_opts(cfg, tls, to, subject, body, false).await
}

/// Sends a short plain-text mail. With `public_only` (a mail server chosen
/// by a user) the name is resolved once, private and local addresses are
/// refused, and the checked address is the one used.
pub async fn send_mail_opts(
    cfg: &SmtpConfig,
    tls: Arc<rustls::ClientConfig>,
    to: &str,
    subject: &str,
    body: &str,
    public_only: bool,
) -> Result<()> {
    if to.contains(['\r', '\n', '<', '>']) {
        bail!("invalid address");
    }
    let (encoding, text) = mail_body(body);
    let date = time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc2822)
        .unwrap_or_default();
    let data = format!(
        "From: xBNC <{}>\r\nTo: <{to}>\r\nSubject: {}\r\nDate: {date}\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: {encoding}\r\n\r\n{}",
        cfg.from,
        mail_subject(subject),
        text.trim_end()
    );
    let fut = async {
        let tcp = if public_only {
            let addrs: Vec<std::net::SocketAddr> =
                tokio::net::lookup_host((cfg.host.as_str(), cfg.port))
                    .await?
                    .collect();
            let Some(addr) = addrs.first().copied() else {
                bail!("cannot resolve {}", cfg.host);
            };
            if addrs.iter().any(|a| crate::dcc::is_internal(a.ip())) {
                bail!("{} is a private or local address", cfg.host);
            }
            tokio::net::TcpStream::connect(addr).await?
        } else {
            tokio::net::TcpStream::connect((cfg.host.as_str(), cfg.port)).await?
        };
        let name = rustls_pki_types::ServerName::try_from(cfg.host.clone())?;
        if cfg.security == "tls" {
            let s = tokio_rustls::TlsConnector::from(tls)
                .connect(name, tcp)
                .await?;
            let mut s = BufReader::new(s);
            reply(&mut s).await?;
            return session(&mut s, cfg, to, &data, false).await;
        }
        let mut s = BufReader::new(tcp);
        reply(&mut s).await?;
        let ehlo = cmd(&mut s, "EHLO xbnc", 250).await?;
        if cfg.security == "none" {
            return session(&mut s, cfg, to, &data, true).await;
        }
        if !ehlo.to_ascii_uppercase().contains("STARTTLS") {
            bail!("the mail server does not offer STARTTLS");
        }
        cmd(&mut s, "STARTTLS", 220).await?;
        let tcp = s.into_inner();
        let t = tokio_rustls::TlsConnector::from(tls)
            .connect(name, tcp)
            .await?;
        let mut t = BufReader::new(t);
        session(&mut t, cfg, to, &data, false).await
    };
    tokio::time::timeout(Duration::from_secs(30), fut)
        .await
        .context("the mail server did not answer in time")?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_validation() {
        let mut s = NotifySettings::default();
        assert!(s.validate().is_ok());
        s.telegram_token = "123:abc".into();
        assert!(s.validate().is_err(), "chat id missing");
        s.telegram_chat = "-100123".into();
        assert!(s.validate().is_ok());
        s.discord_webhook = "https://evil.example/api/webhooks/1".into();
        assert!(s.validate().is_err());
        s.discord_webhook = "https://discord.com/api/webhooks/1/x".into();
        s.webhook_url = "http://plain.example".into();
        assert!(s.validate().is_err());
        s.webhook_url.clear();
        s.email = "a@b.c\r\nBcc: x".into();
        assert!(s.validate().is_err());
    }

    #[test]
    fn rate_limit() {
        let n = Notifier::default();
        for _ in 0..RATE_MAX {
            assert_eq!(n.allow(1), Some(0));
        }
        assert_eq!(n.allow(1), None);
        assert_eq!(n.allow(1), None);
        assert_eq!(n.allow(2), Some(0));
    }

    /// A minimal SMTP server: checks what xBNC sends.
    #[tokio::test]
    async fn sends_mail_over_smtp() {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = l.local_addr().unwrap().port();
        let server = tokio::spawn(async move {
            let (s, _) = l.accept().await.unwrap();
            let mut s = BufReader::new(s);
            s.get_mut().write_all(b"220 hi\r\n").await.unwrap();
            let mut got = String::new();
            let mut in_data = false;
            loop {
                let mut line = String::new();
                if s.read_line(&mut line).await.unwrap() == 0 {
                    break;
                }
                got.push_str(&line);
                if in_data {
                    if line == ".\r\n" {
                        in_data = false;
                        s.get_mut().write_all(b"250 queued\r\n").await.unwrap();
                    }
                    continue;
                }
                let reply: &[u8] = if line.starts_with("EHLO") {
                    b"250-hi\r\n250 AUTH PLAIN\r\n"
                } else if line.starts_with("AUTH") {
                    b"235 ok\r\n"
                } else if line.starts_with("DATA") {
                    in_data = true;
                    b"354 go\r\n"
                } else if line.starts_with("QUIT") {
                    s.get_mut().write_all(b"221 bye\r\n").await.unwrap();
                    break;
                } else {
                    b"250 ok\r\n"
                };
                s.get_mut().write_all(reply).await.unwrap();
            }
            got
        });
        let cfg = SmtpConfig {
            host: "127.0.0.1".into(),
            port,
            security: "none".into(),
            username: "u".into(),
            password: "p".into(),
            from: "xbnc@example.org".into(),
        };
        let tls = crate::server::tls_client_config().unwrap();
        send_mail(
            &cfg,
            tls,
            "alice@example.org",
            "xBNC: bob #xbnc-dev",
            "[undernet #xbnc-dev] <bob> alice: hola\n.dot",
        )
        .await
        .unwrap();
        let got = server.await.unwrap();
        assert!(got.contains("RCPT TO:<alice@example.org>"), "{got}");
        assert!(got.contains("Subject: xBNC: bob #xbnc-dev"), "{got}");
        assert!(got.contains("\r\n..dot\r\n"), "dot-stuffing: {got}");
        assert!(got.contains("Content-Transfer-Encoding: 7bit"), "{got}");
    }

    #[test]
    fn whatsapp_settings_and_requests() {
        let mut s = NotifySettings {
            whatsapp_token: "EAAG123abc".into(),
            whatsapp_phone_id: "1234567890".into(),
            whatsapp_to: "+34600111222".into(),
            ..Default::default()
        };
        s.validate().unwrap();
        let (url, body) = whatsapp_request(&s, "[undernet #xbnc] <bob> hi");
        assert_eq!(url, "https://graph.facebook.com/v21.0/1234567890/messages");
        assert_eq!(body["to"], "34600111222");
        assert_eq!(body["type"], "text");
        assert_eq!(body["text"]["body"], "[undernet #xbnc] <bob> hi");
        s.whatsapp_template = "xbnc_alert".into();
        s.whatsapp_lang = "es".into();
        let (_, body) = whatsapp_request(&s, "line one\nline two");
        assert_eq!(body["type"], "template");
        assert_eq!(body["template"]["name"], "xbnc_alert");
        assert_eq!(body["template"]["language"]["code"], "es");
        assert_eq!(
            body["template"]["components"][0]["parameters"][0]["text"],
            "line one line two"
        );
        let long = "x".repeat(9000);
        s.whatsapp_template.clear();
        let (_, body) = whatsapp_request(&s, &long);
        assert_eq!(body["text"]["body"].as_str().unwrap().len(), 4000);
        for (field, bad) in [
            ("to", "600111222000000000"),
            ("to", "+34 600 111 222"),
            ("phone", "12ab"),
            ("token", "tok en"),
            ("template", "Bad Name"),
            ("partial", ""),
        ] {
            let mut b = s.clone();
            match field {
                "to" => b.whatsapp_to = bad.into(),
                "phone" => b.whatsapp_phone_id = bad.into(),
                "token" => b.whatsapp_token = bad.into(),
                "template" => b.whatsapp_template = bad.into(),
                _ => b.whatsapp_to.clear(),
            }
            assert!(b.validate().is_err(), "{field} {bad:?}");
        }
    }

    #[test]
    fn keywords_quiet_hours_and_muting() {
        let mut s = NotifySettings {
            keywords: vec!["xbnc".into(), " release ".into()],
            quiet_from: "23:00".into(),
            quiet_to: "08:00".into(),
            muted: vec!["3:*".into(), "1:#xbnc-dev".into()],
            ..Default::default()
        };
        s.validate().unwrap();
        assert_eq!(s.clean_keywords(), ["xbnc", "release"]);
        // Across midnight: 23:00 to 08:00.
        assert!(s.quiet_at(23 * 60));
        assert!(s.quiet_at(2 * 60 + 30));
        assert!(!s.quiet_at(8 * 60));
        assert!(!s.quiet_at(12 * 60));
        s.quiet_from = "13:00".into();
        s.quiet_to = "15:00".into();
        assert!(s.quiet_at(14 * 60) && !s.quiet_at(15 * 60) && !s.quiet_at(12 * 60));
        assert!(s.is_muted(3, "#anything"));
        assert!(s.is_muted(1, "#xbnc-dev"));
        assert!(!s.is_muted(1, "#xbnc"));
        assert!(!s.is_muted(2, "#xbnc-dev"));
        for bad in [
            NotifySettings {
                quiet_from: "23:00".into(),
                ..Default::default()
            },
            NotifySettings {
                quiet_from: "24:00".into(),
                quiet_to: "08:00".into(),
                ..Default::default()
            },
            NotifySettings {
                quiet_from: "8:00".into(),
                quiet_to: "09:00".into(),
                ..Default::default()
            },
            NotifySettings {
                keywords: vec!["x".into()],
                ..Default::default()
            },
            NotifySettings {
                keywords: vec!["ok".into(); 21],
                ..Default::default()
            },
            NotifySettings {
                muted: vec!["#xbnc".into()],
                ..Default::default()
            },
            NotifySettings {
                muted: vec!["1:".into()],
                ..Default::default()
            },
        ] {
            assert!(bad.validate().is_err(), "{bad:?}");
        }
    }

    #[test]
    fn subjects_and_bodies_with_accents_are_encoded() {
        use base64::Engine;
        let dec = |s: &str| {
            String::from_utf8(base64::engine::general_purpose::STANDARD.decode(s).unwrap()).unwrap()
        };
        assert_eq!(mail_subject("xBNC: test e-mail"), "xBNC: test e-mail");
        assert_eq!(
            mail_subject("a\r\nBcc: x"),
            "a  Bcc: x",
            "no header injection"
        );
        let s = mail_subject("xBNC: Nuevo inicio de sesión en y2k");
        assert!(s.is_ascii() && s.starts_with("=?UTF-8?B?"), "{s}");
        let words: Vec<&str> = s.split("\r\n ").collect();
        let back: String = words
            .iter()
            .map(|w| dec(w.trim_start_matches("=?UTF-8?B?").trim_end_matches("?=")))
            .collect();
        assert_eq!(back, "xBNC: Nuevo inicio de sesión en y2k");
        assert!(words.iter().all(|w| w.len() <= 75), "{s}");
        // Long subjects fold into several words, cut between characters.
        let long = "ñ".repeat(60);
        let s = mail_subject(&long);
        assert!(s.contains("\r\n "), "{s}");
        let (enc, text) = mail_body("Hola,\nla contraseña de y2k.\n.punto");
        assert_eq!(enc, "base64");
        assert!(text.lines().all(|l| l.len() <= 76));
        assert_eq!(
            dec(&text.replace("\r\n", "")),
            "Hola,\r\nla contraseña de y2k.\r\n.punto\r\n"
        );
        let (enc, text) = mail_body("plain\n.dot");
        assert_eq!(enc, "7bit");
        assert_eq!(text, "plain\r\n..dot\r\n");
    }
}
