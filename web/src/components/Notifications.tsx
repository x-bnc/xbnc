import { MailProviderHint } from "./MailProviderHint";
import { useEffect, useState } from "react";
import { BellRing, Globe, Mail, MessageCircle, Send, Smartphone, Trash2, Webhook } from "lucide-react";
import { api, errorText } from "../lib/api";
import { useToast } from "../lib/toast";
import { formatDate } from "../lib/format";
import { Callout, Field, SelectField, Switch } from "./ui";
import { Fold } from "./Fold";
import { t } from "../lib/i18n";

interface NotifySettings {
  enabled: boolean;
  only_when_away: boolean;
  privates: boolean;
  mentions: boolean;
  telegram_token: string;
  telegram_chat: string;
  discord_webhook: string;
  whatsapp_token: string;
  whatsapp_phone_id: string;
  whatsapp_to: string;
  whatsapp_template: string;
  whatsapp_lang: string;
  webhook_url: string;
  email: string;
  push: boolean;
  smtp_host: string;
  smtp_port: number;
  smtp_security: "starttls" | "tls";
  smtp_username: string;
  smtp_password: string;
  smtp_from: string;
  login_notice: "off" | "new" | "all";
  keywords: string[];
  quiet_from: string;
  quiet_to: string;
  muted: string[];
}

interface PushDevice {
  endpoint: string;
  label: string;
  created_at: number;
}

interface TestResult {
  channel: string;
  ok: boolean;
  error: string | null;
}

const CHANNEL_NAME: Record<string, string> = {
  telegram: "Telegram",
  discord: "Discord",
  whatsapp: "WhatsApp",
  webhook: "Webhook",
  email: "Email",
  push: "Push",
};

function b64ToBytes(b64: string): Uint8Array {
  const s = atob(b64.replace(/-/g, "+").replace(/_/g, "/") + "=".repeat((4 - (b64.length % 4)) % 4));
  return Uint8Array.from(s, (c) => c.charCodeAt(0));
}

function deviceLabel(): string {
  const ua = navigator.userAgent;
  const os = /Android/.test(ua) ? "Android" : /iPhone|iPad/.test(ua) ? "iOS" : /Mac/.test(ua) ? "macOS" : /Windows/.test(ua) ? "Windows" : /Linux/.test(ua) ? "Linux" : "";
  const br = /Firefox/.test(ua) ? "Firefox" : /Edg\//.test(ua) ? "Edge" : /Chrome/.test(ua) ? "Chrome" : /Safari/.test(ua) ? "Safari" : t("Browser");
  return os ? t("{browser} on {os}", { browser: br, os }) : br;
}

export function Notifications() {
  const toast = useToast();
  const [s, setS] = useState<NotifySettings | null>(null);
  const [emailAvailable, setEmailAvailable] = useState(false);
  const [devices, setDevices] = useState<PushDevice[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [results, setResults] = useState<TestResult[] | null>(null);
  const [thisDevice, setThisDevice] = useState<string | null>(null);
  const [ownMail, setOwnMail] = useState(false);
  // A mail server password is stored ("…" from the server): an empty field keeps it.
  const [pwSaved, setPwSaved] = useState(false);
  // The stored Telegram bot token as the server shows it ("…abcd": its last
  // characters). The field stays empty, so pasting a new token replaces it.
  const [tgSaved, setTgSaved] = useState("");
  // Keywords as typed (comma separated), and the networks to name muted ones.
  const [kw, setKw] = useState("");
  const [nets, setNets] = useState<{ id: number; name: string }[]>([]);
  const pushSupported = "serviceWorker" in navigator && "PushManager" in window && window.isSecureContext;

  const loadDevices = () => api.get<PushDevice[]>("/me/push").then(setDevices).catch(() => {});
  useEffect(() => {
    api
      .get<{ settings: NotifySettings; email_available: boolean }>("/me/notifications")
      .then((r) => {
        setS(r.settings);
        setEmailAvailable(r.email_available);
        setOwnMail(Boolean(r.settings.smtp_host));
        setPwSaved(r.settings.smtp_password === "…");
        setTgSaved(r.settings.telegram_token.startsWith("…") ? r.settings.telegram_token : "");
        setKw((r.settings.keywords ?? []).join(", "));
      })
      .catch((e) => setError(errorText(e)));
    api
      .get<{ id: number; name: string }[]>("/networks")
      .then(setNets)
      .catch(() => {});
    loadDevices();
    if (pushSupported) {
      navigator.serviceWorker
        .getRegistration("/")
        .then((reg) => reg?.pushManager.getSubscription())
        .then((sub) => setThisDevice(sub?.endpoint ?? null))
        .catch(() => {});
    }
  }, []);

  if (!s) return error ? <Callout kind="bad">{error}</Callout> : null;
  const set = <K extends keyof NotifySettings>(k: K, v: NotifySettings[K]) => setS({ ...s, [k]: v });
  const keywords = kw
    .split(",")
    .map((k) => k.trim())
    .filter(Boolean);
  const quiet = Boolean(s.quiet_from);
  const mutedLabel = (m: string) => {
    const [id, target] = [m.slice(0, m.indexOf(":")), m.slice(m.indexOf(":") + 1)];
    const name = nets.find((n) => String(n.id) === id)?.name ?? `#${id}`;
    return target === "*" ? t("All of {network}", { network: name }) : `${target} (${name})`;
  };

  const save = async () => {
    setBusy(true);
    setError(null);
    try {
      const r = await api.put<{ settings: NotifySettings }>("/me/notifications", { ...s, keywords });
      setS(r.settings);
      setPwSaved(r.settings.smtp_password === "…");
      setTgSaved(r.settings.telegram_token.startsWith("…") ? r.settings.telegram_token : "");
      toast.ok(t("Notifications saved."));
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  };

  const test = async () => {
    setBusy(true);
    setResults(null);
    try {
      await api.put("/me/notifications", s);
      const r = await api.post<{ results: TestResult[] }>("/me/notifications/test");
      setResults(r.results);
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  };

  const enablePush = async () => {
    setBusy(true);
    try {
      const perm = await Notification.requestPermission();
      if (perm !== "granted") {
        toast.error(t("The browser does not allow notifications for this page. Turn them on in the site settings."));
        return;
      }
      const reg = await navigator.serviceWorker.register("/sw.js", { scope: "/" });
      await navigator.serviceWorker.ready;
      const { public_key } = await api.get<{ public_key: string }>("/push/key");
      const sub = await reg.pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: b64ToBytes(public_key) as BufferSource });
      const json = sub.toJSON();
      await api.post("/me/push", { endpoint: json.endpoint, keys: json.keys, label: deviceLabel() });
      setThisDevice(sub.endpoint);
      if (!s.push) setS({ ...s, push: true });
      await loadDevices();
      toast.ok(t("This device will get notifications."));
    } catch (e) {
      toast.error(errorText(e));
    } finally {
      setBusy(false);
    }
  };

  const removeDevice = async (d: PushDevice) => {
    try {
      await api.del("/me/push", { endpoint: d.endpoint });
      if (d.endpoint === thisDevice) {
        const reg = await navigator.serviceWorker.getRegistration("/");
        const sub = await reg?.pushManager.getSubscription();
        await sub?.unsubscribe();
        setThisDevice(null);
      }
      await loadDevices();
    } catch (e) {
      toast.error(errorText(e));
    }
  };

  return (
    <Fold id="notifications" icon={<BellRing size={20} />} title={t("Notifications")} summary={s.enabled ? t("On") : t("Off")} className="stack">
      <p className="muted">{t("Tells you about mentions, your keywords and private messages while you are not connected: on your phone, by Telegram, WhatsApp, Discord, e-mail or a web address of your own.")}</p>
      {error && <Callout kind="bad">{error}</Callout>}
      <Switch checked={s.enabled} onChange={(v) => set("enabled", v)} label={t("Turn on notifications")} />
      <div className="stack-sm" style={{ opacity: s.enabled ? 1 : 0.55 }}>
        <Switch checked={s.only_when_away} onChange={(v) => set("only_when_away", v)} label={t("Only when I have no client connected")} />
        <Switch checked={s.mentions} onChange={(v) => set("mentions", v)} label={t("When someone writes my nick in a channel")} />
        <Switch checked={s.privates} onChange={(v) => set("privates", v)} label={t("When I get a private message")} />
        <SelectField
          label={t("When someone signs in to my account")}
          value={s.login_notice}
          onChange={(v) => set("login_notice", v as NotifySettings["login_notice"])}
          options={[
            { value: "new", label: t("From a new address (recommended)") },
            { value: "all", label: t("Every time (IRC clients reconnect often)") },
            { value: "off", label: t("Never") },
          ]}
          hint={t("In the panel or with an IRC client. A new address is one this account has not used in the last 90 days. It is sent even while you are connected.")}
        />
        <Field
          label={t("Also notify me for these words")}
          value={kw}
          onChange={(e) => setKw(e.target.value)}
          maxLength={1100}
          placeholder="xbnc, release"
          hint={t("Separated by commas, like your nick: whole words, upper or lower case. Up to 20.")}
        />
        <Switch
          checked={quiet}
          onChange={(v) => setS({ ...s, quiet_from: v ? "23:00" : "", quiet_to: v ? "08:00" : "" })}
          label={t("Do not disturb")}
          description={t("No notifications in these hours (your time zone). Messages are still kept.")}
        />
        {quiet && (
          <div className="grid-2">
            <Field label={t("From")} type="time" value={s.quiet_from} onChange={(e) => set("quiet_from", e.target.value)} required />
            <Field label={t("Until")} type="time" value={s.quiet_to} onChange={(e) => set("quiet_to", e.target.value)} required />
          </div>
        )}
        <div className="stack-sm">
          <span className="field-title">{t("Muted")}</span>
          {s.muted.length === 0 ? (
            <p className="small faint" style={{ margin: 0 }}>{t("Nothing muted. Mute a channel or a private conversation with the bell in the chat, or a whole network here.")}</p>
          ) : (
            <ul className="plain-list">
              {s.muted.map((m) => (
                <li key={m} className="row">
                  <span style={{ flex: 1 }}>{mutedLabel(m)}</span>
                  <button type="button" className="btn btn-ghost btn-sm" onClick={() => set("muted", s.muted.filter((x) => x !== m))}>
                    {t("Unmute")}
                  </button>
                </li>
              ))}
            </ul>
          )}
          {nets.some((n) => !s.muted.includes(`${n.id}:*`)) && (
            <SelectField
              label={t("Mute a whole network")}
              value=""
              onChange={(v) => v && set("muted", [...s.muted, `${v}:*`])}
              options={[{ value: "", label: t("Choose a network…") }, ...nets.filter((n) => !s.muted.includes(`${n.id}:*`)).map((n) => ({ value: String(n.id), label: n.name }))]}
            />
          )}
        </div>
      </div>

      <div className="folds">
        <Fold sub id="notify-device" icon={<Smartphone size={18} />} title={t("On your phone or computer")} summary={s.push && devices.length > 0 ? t("Set up") : undefined} className="stack-sm">
          <Switch checked={s.push} onChange={(v) => set("push", v)} label={t("Browser notifications on the devices turned on")} />
          {pushSupported ? (
            <div className="row">
              <button className="btn" onClick={enablePush} disabled={busy || Boolean(thisDevice)}>
                {thisDevice ? t("This device already gets notifications") : t("Turn on for this device")}
              </button>
            </div>
          ) : (
            <p className="small muted">{t("This browser does not support notifications, or the panel is not opened over https. On a phone, add the panel to the home screen and open it from there.")}</p>
          )}
          {devices.length > 0 && (
            <ul className="stack-sm" style={{ listStyle: "none", padding: 0 }}>
              {devices.map((d) => (
                <li key={d.endpoint} className="row" style={{ justifyContent: "space-between" }}>
                  <span>
                    {d.label || t("Device")} <span className="small faint">· {formatDate(d.created_at)}{d.endpoint === thisDevice ? ` · ${t("this one")}` : ""}</span>
                  </span>
                  <button className="icon-btn" onClick={() => removeDevice(d)} aria-label={t("Remove")}>
                    <Trash2 size={16} />
                  </button>
                </li>
              ))}
            </ul>
          )}
        </Fold>
        <Fold sub id="notify-telegram" icon={<Send size={18} />} title={t("Telegram")} summary={s.telegram_token ? t("Set up") : undefined} className="stack-sm">
          <p className="small muted">{t("Create a bot with @BotFather, write to it once and enter its token and your chat id here (@userinfobot tells you).")}</p>
          <div className="grid-2">
            <Field
              label={t("Bot token")}
              type="password"
              value={tgSaved && s.telegram_token === tgSaved ? "" : s.telegram_token}
              onChange={(e) => set("telegram_token", e.target.value.trim() || tgSaved)}
              placeholder={tgSaved}
              autoComplete="off"
              mono
              hint={
                tgSaved ? (
                  <>
                    {t("Saved (ends in {tail}). Leave it empty to keep it, or paste a new one.", { tail: tgSaved.slice(1) })}{" "}
                    <button type="button" className="btn-link" onClick={() => setS({ ...s, telegram_token: "", telegram_chat: "" })}>
                      {t("Remove")}
                    </button>
                  </>
                ) : undefined
              }
            />
            <Field label={t("Chat id")} value={s.telegram_chat} onChange={(e) => set("telegram_chat", e.target.value)} autoComplete="off" mono />
          </div>
        </Fold>
        <Fold sub id="notify-whatsapp" icon={<MessageCircle size={18} />} title="WhatsApp" summary={s.whatsapp_token ? t("Set up") : undefined} className="stack-sm">
          <p className="small muted">{t("Uses Meta's official WhatsApp Cloud API: create an app at developers.facebook.com, add WhatsApp and copy the access token and the phone number id. Outside 24 hours after your last message to that number, WhatsApp only delivers approved templates.")}</p>
          <div className="grid-2">
            <Field
              label={t("Access token")}
              type="password"
              value={s.whatsapp_token === "…" ? "" : s.whatsapp_token}
              onChange={(e) => set("whatsapp_token", e.target.value || (s.whatsapp_token === "…" ? "…" : ""))}
              placeholder={s.whatsapp_token === "…" ? "••••••••" : ""}
              autoComplete="off"
              hint={s.whatsapp_token === "…" ? t("Saved. Leave it empty to keep it.") : t("Stored encrypted. A permanent token (system user) does not expire.")}
            />
            <Field label={t("Phone number id")} value={s.whatsapp_phone_id} onChange={(e) => set("whatsapp_phone_id", e.target.value.trim())} inputMode="numeric" autoComplete="off" mono hint={t("The sender's id, not the number itself.")} />
            <Field label={t("Your WhatsApp number")} value={s.whatsapp_to} onChange={(e) => set("whatsapp_to", e.target.value.trim())} placeholder="+34600111222" autoComplete="off" mono hint={t("International format, with the country code.")} />
            <Field label={t("Template (optional)")} value={s.whatsapp_template} onChange={(e) => set("whatsapp_template", e.target.value.trim())} placeholder="xbnc_alert" autoComplete="off" mono hint={t("An approved template with one variable ({{1}}) for the text. Empty: a normal message.")} />
            {s.whatsapp_template && <Field label={t("Template language")} value={s.whatsapp_lang} onChange={(e) => set("whatsapp_lang", e.target.value.trim())} placeholder="es" autoComplete="off" mono />}
          </div>
        </Fold>
        <Fold sub id="notify-discord" icon={<Webhook size={18} />} title="Discord" summary={s.discord_webhook ? t("Set up") : undefined} className="stack-sm">
          <Field label={t("Discord webhook")} value={s.discord_webhook} onChange={(e) => set("discord_webhook", e.target.value)} placeholder="https://discord.com/api/webhooks/…" mono hint={t("In Discord: Channel settings > Integrations > Webhooks.")} />
        </Fold>
        <Fold sub id="notify-email" icon={<Mail size={18} />} title={t("E-mail")} summary={s.email ? t("Set up") : undefined} className="stack-sm">
          <Field
            label={t("E-mail")}
            type="email"
            value={s.email}
            onChange={(e) => set("email", e.target.value)}
            disabled={!emailAvailable && !ownMail && !s.email}
            hint={emailAvailable || ownMail ? undefined : t("This server has no mail server: an administrator can set one in Settings, or you can use your own below.")}
          />
          <Switch
            checked={ownMail}
            onChange={(v) => {
              setOwnMail(v);
              if (!v) {
                setS({ ...s, smtp_host: "", smtp_username: "", smtp_password: "", smtp_from: "" });
                setPwSaved(false);
              }
            }}
            label={t("Send my e-mails through my own mail server")}
            description={t("For example your e-mail provider's SMTP. Only encrypted connections; the password is stored encrypted.")}
          />
          {ownMail && (
            <>
            <div className="grid-2">
              <Field label={t("Server")} value={s.smtp_host} onChange={(e) => set("smtp_host", e.target.value)} placeholder="smtp.example.org" maxLength={253} autoComplete="off" />
              <SelectField
                label={t("Security and port")}
                value={`${s.smtp_security}:${s.smtp_port}`}
                onChange={(v) => {
                  const [sec, port] = v.split(":");
                  setS({ ...s, smtp_security: sec as NotifySettings["smtp_security"], smtp_port: Number(port) });
                }}
                options={[
                  { value: "starttls:587", label: t("STARTTLS, port 587 (the usual one)") },
                  { value: "tls:465", label: t("TLS, port 465") },
                  { value: "starttls:25", label: t("STARTTLS, port 25") },
                  { value: "starttls:2525", label: t("STARTTLS, port 2525") },
                ]}
              />
              <Field label={t("User name")} value={s.smtp_username} onChange={(e) => set("smtp_username", e.target.value)} autoComplete="off" maxLength={200} placeholder="you@example.org" />
              <Field
                label={t("Password")}
                type="password"
                value={s.smtp_password === "…" ? "" : s.smtp_password}
                onChange={(e) => set("smtp_password", e.target.value || (pwSaved ? "…" : ""))}
                placeholder={pwSaved ? "••••••••" : ""}
                autoComplete="new-password"
                maxLength={500}
                hint={pwSaved ? t("Saved. Leave it empty to keep it.") : t("Many providers ask for an app password here.")}
              />
              <Field label={t("Sender address")} type="email" value={s.smtp_from} onChange={(e) => set("smtp_from", e.target.value)} maxLength={200} placeholder={s.smtp_username || "you@example.org"} hint={t("Empty: the user name.")} />
            </div>
            <MailProviderHint host={s.smtp_host} />
            </>
          )}
        </Fold>
        <Fold sub id="notify-webhook" icon={<Globe size={18} />} title={t("Your own web address")} summary={s.webhook_url ? t("Set up") : undefined} className="stack-sm">
          <Field label={t("Your own web address (https)")} value={s.webhook_url} onChange={(e) => set("webhook_url", e.target.value)} placeholder="https://…" mono hint={t("Gets a POST with the notification as JSON.")} />
        </Fold>
      </div>
      {results && (
        <ul className="stack-sm" style={{ listStyle: "none", padding: 0 }}>
          {results.length === 0 && <li className="small muted">{t("Nothing is configured yet.")}</li>}
          {results.map((r) => (
            <li key={r.channel}>
              <span className={`pill ${r.ok ? "pill-connected" : "pill-disconnected"}`}>
                <span className="dot" />
                {CHANNEL_NAME[r.channel] ?? r.channel}
              </span>{" "}
              {r.ok ? t("Sent") : r.error}
            </li>
          ))}
        </ul>
      )}
      <div className="row row-end">
        <button className="btn" onClick={test} disabled={busy}>
          {t("Send a test notification")}
        </button>
        <button className="btn btn-primary" onClick={save} disabled={busy}>
          {t("Save notifications")}
        </button>
      </div>
    </Fold>
  );
}
