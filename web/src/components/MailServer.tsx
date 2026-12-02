import { useEffect, useState, type FormEvent } from "react";
import { Mail } from "lucide-react";
import { api, errorText } from "../lib/api";
import { useToast } from "../lib/toast";
import { useMe } from "../lib/session";
import { Callout, Confirm, Field, SelectField } from "./ui";
import { MailProviderHint } from "./MailProviderHint";
import { t, tx } from "../lib/i18n";

interface Smtp {
  host: string;
  port: number;
  security: "starttls" | "tls" | "none";
  username: string;
  from: string;
  password_set: boolean;
}

interface SmtpResp {
  source: "panel" | "file" | "none";
  smtp: Smtp | null;
  file: Smtp | null;
}

const EMPTY: Smtp = { host: "", port: 587, security: "starttls", username: "", from: "", password_set: false };

/**
 * The server's mail server (superadministrators): used for notifications,
 * password reset links and test e-mails. Saved here it replaces [smtp] of
 * xbnc.toml without a restart; removing it goes back to the file.
 */
export function MailServer() {
  const toast = useToast();
  const me = useMe();
  const [data, setData] = useState<SmtpResp | null>(null);
  const [form, setForm] = useState<Smtp>(EMPTY);
  const [password, setPassword] = useState("");
  const [to, setTo] = useState("");
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [confirm, setConfirm] = useState(false);

  const load = () =>
    api
      .get<SmtpResp>("/settings/smtp")
      .then((d) => {
        setData(d);
        setForm(d.smtp ?? EMPTY);
        setPassword("");
      })
      .catch((e) => setError(errorText(e)));
  useEffect(() => {
    load();
  }, []);

  if (!data) return error ? <Callout kind="bad">{error}</Callout> : null;

  const sameAccount = data.source === "panel" && data.smtp && data.smtp.host === form.host.trim() && data.smtp.username === form.username.trim();
  const keepsPassword = sameAccount && data.smtp?.password_set;

  const save = async (e: FormEvent) => {
    e.preventDefault();
    setBusy("save");
    setError(null);
    try {
      await api.put("/settings/smtp", { host: form.host, port: Number(form.port), security: form.security, username: form.username, password, from: form.from });
      toast.ok(t("Mail server saved."));
      await load();
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(null);
    }
  };

  const test = async () => {
    setBusy("test");
    setError(null);
    try {
      const r = await api.post<{ ok: boolean; error?: string }>("/settings/smtp/test", { to: to.trim() });
      if (r.ok) toast.ok(t("Test e-mail sent to {to}. Check the inbox (and the spam folder).", { to: to.trim() }));
      else setError(t("The mail server answered: {error}", { error: r.error ?? "" }));
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(null);
    }
  };

  const remove = async () => {
    setBusy("remove");
    try {
      await api.del("/settings/smtp");
      setConfirm(false);
      toast.ok(data.file ? t("Back to the mail server of xbnc.toml.") : t("Mail server removed."));
      await load();
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(null);
    }
  };

  const set = (patch: Partial<Smtp>) => setForm((f) => ({ ...f, ...patch }));

  return (
    <section className="panel stack-sm">
      <div className="panel-head">
        <div>
          <h2>
            <Mail size={20} aria-hidden /> {t("E-mail (SMTP)")}
          </h2>
          <p>{t("The mail server xBNC uses to send notifications, password reset links and test e-mails. Only sending is needed (SMTP); POP3 and IMAP are not used.")}</p>
        </div>
      </div>
      <p className="small muted" style={{ margin: 0 }}>
        {data.source === "panel"
          ? t("In use: the mail server saved here.")
          : data.source === "file"
            ? tx("In use: the {section} section of {file}. Saving here replaces it without a restart.", { section: <code>[smtp]</code>, file: <code>xbnc.toml</code> })
            : t("No mail server yet: e-mail notifications and password reset links are off.")}
      </p>
      {error && <Callout kind="bad">{error}</Callout>}
      <form className="stack-sm" onSubmit={save}>
        <div className="grid-2">
          <Field label={t("Server")} value={form.host} onChange={(e) => set({ host: e.target.value })} placeholder="smtp.example.org" maxLength={253} autoComplete="off" required />
          <Field label={t("Port")} type="number" min={1} max={65535} value={form.port} onChange={(e) => set({ port: Number(e.target.value) })} required />
          <SelectField
            label={t("Security")}
            value={form.security}
            onChange={(v) => set({ security: v as Smtp["security"], port: v === "tls" ? 465 : form.port === 465 ? 587 : form.port })}
            options={[
              { value: "starttls", label: t("STARTTLS (port 587, the usual one)") },
              { value: "tls", label: t("TLS (port 465)") },
              { value: "none", label: t("None (only a relay on this machine)") },
            ]}
          />
          <Field label={t("Sender address")} type="email" value={form.from} onChange={(e) => set({ from: e.target.value })} placeholder="xbnc@example.org" maxLength={200} required />
          <Field label={t("User name")} value={form.username} onChange={(e) => set({ username: e.target.value })} autoComplete="off" maxLength={200} hint={t("Empty if the server does not ask for one.")} />
          <Field
            label={t("Password")}
            type="password"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            autoComplete="new-password"
            maxLength={500}
            placeholder={keepsPassword ? "••••••••" : ""}
            hint={keepsPassword ? t("Saved. Leave it empty to keep it.") : t("Stored encrypted. It is never shown again.")}
          />
        </div>
        <MailProviderHint host={form.host} />
        <div className="row">
          <button className="btn btn-primary" disabled={busy !== null}>
            {busy === "save" ? t("Saving…") : t("Save mail server")}
          </button>
          {data.source === "panel" && (
            <button type="button" className="btn btn-ghost" onClick={() => setConfirm(true)} disabled={busy !== null}>
              {data.file ? t("Use xbnc.toml again") : t("Remove")}
            </button>
          )}
        </div>
      </form>
      {data.source !== "none" && (
        <div className="row" style={{ alignItems: "flex-end" }}>
          <div style={{ flex: 1, minWidth: 220 }}>
            <Field label={t("Send a test e-mail to")} type="email" value={to} onChange={(e) => setTo(e.target.value)} placeholder={me.user.username + "@example.org"} maxLength={200} />
          </div>
          <button type="button" className="btn" onClick={test} disabled={busy !== null || !to.includes("@")}>
            {busy === "test" ? t("Sending…") : t("Send test e-mail")}
          </button>
        </div>
      )}
      {confirm && (
        <Confirm
          title={data.file ? t("Use xbnc.toml again") : t("Remove the mail server")}
          confirmLabel={data.file ? t("Use xbnc.toml again") : t("Remove")}
          onConfirm={remove}
          onClose={() => setConfirm(false)}
          busy={busy === "remove"}
        >
          <p>{data.file ? t("The mail server saved here is deleted and xBNC uses the [smtp] section of xbnc.toml again.") : t("Without a mail server, e-mail notifications and password reset links stop working.")}</p>
        </Confirm>
      )}
    </section>
  );
}
