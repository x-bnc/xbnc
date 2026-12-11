import { useEffect, useState, type FormEvent } from "react";
import { api, errorText, translate, type Me } from "../lib/api";
import { useSession } from "../lib/session";
import { colorFor } from "../lib/format";
import { Callout, Field } from "../components/ui";
import { useTheme } from "../components/Layout";
import { getLangs, pickLoginLang, t, tk, useLang } from "../lib/i18n";
import { Heart, KeyRound, LogIn } from "lucide-react";
import { VERSION } from "../version";
import { passkeysSupported, signInWithPasskey, wasCancelled } from "../lib/webauthn";

interface Methods {
  passkeys: boolean;
  oidc: { name: string } | null;
  ldap: boolean;
}

// A short, believable IRC scene for the welcome side. It plays once.
const SCENE: [string, string, string][] = [
  ["09:12", "lucia", tk("Who's working on this project?")],
  ["09:13", "tomas", tk("y2k is the creator, he's been working hard on it.")],
  ["09:14", "y2k", tk("Still a lot to do, but I'm getting there!")],
  ["09:15", "tomas", tk("And ARI3L has been helping with the translations too.")],
];

function Scene() {
  const [shown, setShown] = useState(0);
  useEffect(() => {
    if (window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) {
      setShown(SCENE.length);
      return;
    }
    if (shown >= SCENE.length) return;
    const timer = setTimeout(() => setShown((n) => n + 1), shown === 0 ? 400 : 900);
    return () => clearTimeout(timer);
  }, [shown]);
  return (
    <div className="auth-term" aria-hidden>
      <div className="auth-term-bar">
        <span />
        <span />
        <span />
        <em>#xbnc</em>
      </div>
      <div className="auth-log">
        {SCENE.slice(0, shown).map(([time, nick, text]) => (
          <div key={time + nick}>
            <span className="t">{time}</span>
            <b style={{ color: colorFor(nick) }}>{nick}</b> {t(text)}
          </div>
        ))}
      </div>
    </div>
  );
}

function AuthFrame({ children }: { children: React.ReactNode }) {
  useTheme();
  const lang = useLang();
  return (
    <div className="auth">
      <section className="auth-side">
        <div className="auth-brand">
          <img src="/logo-xbnc-dark.png" alt="xBNC" className="auth-logo" width="172" height="57" />
        </div>
        <h1>{t("Your IRC networks, connected even when you close your client.")}</h1>
        <Scene />
      </section>
      <section className="auth-main">
        <div className="auth-lang" role="group" aria-label={t("Language")}>
          {getLangs().map((l) => (
            <button key={l.code} type="button" lang={l.code} aria-pressed={lang === l.code} className={lang === l.code ? "on" : ""} onClick={() => pickLoginLang(l.code)}>
              {l.name}
            </button>
          ))}
        </div>
        <div className="auth-card">{children}</div>
        <p className="credit">
          xBNC v{VERSION} -{" "}
          <a href="https://xbnc.org" target="_blank" rel="noopener noreferrer">
              https://xbnc.org
          </a>
          <br />
          <a className="credit-support" href="https://xbnc.org/#sponsor" target="_blank" rel="noopener noreferrer">
            <Heart size={12} aria-hidden="true" /> {t("Support xBNC")}
          </a>
        </p>
      </section>
    </div>
  );
}

export function Login() {
  const { signedIn } = useSession();
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [code, setCode] = useState("");
  const [needCode, setNeedCode] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [methods, setMethods] = useState<Methods | null>(null);
  const [resetAvailable, setResetAvailable] = useState(false);
  const [forgot, setForgot] = useState(false);

  useEffect(() => {
    api.get<Methods>("/auth/methods").then(setMethods).catch(() => {});
    api.get<{ available: boolean }>("/auth/reset").then((r) => setResetAvailable(r.available)).catch(() => {});
    const q = new URLSearchParams(window.location.search);
    const sso = q.get("sso_error");
    if (sso) {
      setError(translate(sso));
      window.history.replaceState(null, "", window.location.pathname);
    }
  }, []);

  const passkey = async () => {
    setBusy(true);
    setError(null);
    try {
      signedIn(await signInWithPasskey());
    } catch (err) {
      if (!wasCancelled(err)) setError(errorText(err));
    } finally {
      setBusy(false);
    }
  };

  const submit = async (e: FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError(null);
    try {
      const me = await api.post<Me>("/auth/login", { username, password, totp_code: needCode ? code : undefined });
      signedIn(me);
    } catch (err) {
      const msg = errorText(err);
      if ((err as { code?: string }).code === "totp_required") {
        setNeedCode(true);
      } else {
        setError(msg);
      }
    } finally {
      setBusy(false);
    }
  };

  if (forgot) return <ForgotPassword initial={username} onBack={() => setForgot(false)} />;

  return (
    <AuthFrame>
      <div>
        <h2>{needCode ? t("Two-step verification") : t("Sign in")}</h2>
        <p className="muted" style={{ marginTop: 6 }}>
          {needCode
            ? t("Open your authenticator app and enter the 6-digit code for xBNC.")
            : t("Use the same username and password as in your IRC client.")}
        </p>
      </div>
      {error && <Callout kind="bad">{error}</Callout>}
      <form className="stack" onSubmit={submit}>
        {!needCode ? (
          <>
            <Field label={t("User")} value={username} onChange={(e) => setUsername(e.target.value)} autoComplete="username" required autoFocus />
            <Field
              label={t("Password")}
              type="password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              autoComplete="current-password"
              required
            />
          </>
        ) : (
          <Field
            label={t("Verification code")}
            value={code}
            onChange={(e) => setCode(e.target.value.replace(/\D/g, "").slice(0, 6))}
            inputMode="numeric"
            autoComplete="one-time-code"
            mono
            required
            autoFocus
          />
        )}
        <button className="btn btn-primary" disabled={busy}>
          {busy ? t("Signing in…") : needCode ? t("Verify and sign in") : t("Sign in")}
        </button>
        {needCode && (
          <button type="button" className="btn btn-ghost" onClick={() => { setNeedCode(false); setCode(""); }}>{t("Back")}{" "}</button>
        )}
      </form>
      {!needCode && ((passkeysSupported && methods?.passkeys) || methods?.oidc) && (
        <div className="stack-sm">
          <div className="or-divider"><span>{t("or")}</span></div>
          {passkeysSupported && methods?.passkeys && (
            <button type="button" className="btn" onClick={passkey} disabled={busy}>
              <KeyRound size={16} aria-hidden /> {t("Sign in with a passkey")}
            </button>
          )}
          {methods?.oidc && (
            <a className="btn" href="/api/v1/auth/oidc/start">
              <LogIn size={16} aria-hidden /> {t("Sign in with {name}", { name: methods.oidc.name })}
            </a>
          )}
        </div>
      )}
      {resetAvailable ? (
        <button type="button" className="btn btn-ghost" onClick={() => setForgot(true)}>
          {t("Forgot your password?")}
        </button>
      ) : (
        <p className="small faint">{t("Forgot your password? An administrator can reset it from Users.")}</p>
      )}
    </AuthFrame>
  );
}

/** Asks for a reset link. The answer is the same whether the account exists or not. */
function ForgotPassword({ initial, onBack }: { initial: string; onBack: () => void }) {
  const [username, setUsername] = useState(initial);
  const [sent, setSent] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const submit = async (e: FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError(null);
    try {
      await api.post("/auth/reset/request", { username: username.trim() });
      setSent(true);
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  };
  return (
    <AuthFrame>
      <div>
        <h2>{t("Forgot your password?")}</h2>
        <p className="muted" style={{ marginTop: 6 }}>
          {t("Type your user name. If the account has a recovery e-mail, a link to choose a new password is sent to it.")}
        </p>
      </div>
      {error && <Callout kind="bad">{error}</Callout>}
      {sent ? (
        <Callout>{t("If that account has a recovery e-mail, the link is on its way. It works for 30 minutes. Check the spam folder too.")}</Callout>
      ) : (
        <form className="stack" onSubmit={submit}>
          <Field label={t("User")} value={username} onChange={(e) => setUsername(e.target.value)} autoComplete="username" required autoFocus maxLength={64} />
          <button className="btn btn-primary" disabled={busy || !username.trim()}>
            {busy ? t("Sending…") : t("Send me a link")}
          </button>
        </form>
      )}
      <button type="button" className="btn btn-ghost" onClick={onBack}>
        {t("Back to sign in")}
      </button>
      <p className="small faint">{t("No recovery e-mail? An administrator can reset your password from Users.")}</p>
    </AuthFrame>
  );
}

/** The page a reset link opens (/reset#token): choose a new password. */
export function ResetPassword() {
  // The token travels after # so it never reaches server logs or other sites.
  const [token] = useState(() => window.location.hash.slice(1));
  const [valid, setValid] = useState<boolean | null>(null);
  const [invited, setInvited] = useState(false);
  const [password, setPassword] = useState("");
  const [repeat, setRepeat] = useState("");
  const [done, setDone] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const mismatch = repeat.length > 0 && repeat !== password;

  useEffect(() => {
    // Out of the address bar and the history right away.
    window.history.replaceState(null, "", "/reset");
    if (!token) {
      setValid(false);
      return;
    }
    api
      .post<{ valid: boolean; purpose?: string | null }>("/auth/reset/check", { token })
      .then((r) => {
        setValid(r.valid);
        setInvited(r.purpose === "invite");
      })
      .catch((e) => {
        setError(errorText(e));
        setValid(false);
      });
  }, [token]);

  const submit = async (e: FormEvent) => {
    e.preventDefault();
    if (password !== repeat) return;
    setBusy(true);
    setError(null);
    try {
      await api.post("/auth/reset/confirm", { token, password });
      setDone(true);
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  };

  const toLogin = () => window.location.assign("/");

  return (
    <AuthFrame>
      <div>
        <h2>{invited ? t("Welcome to xBNC") : t("Choose a new password")}</h2>
        {invited && valid && !done && <p className="muted" style={{ marginTop: 6 }}>{t("Choose the password for your new account.")}</p>}
      </div>
      {error && <Callout kind="bad">{error}</Callout>}
      {done ? (
        <>
          <Callout>
            {invited
              ? t("Your password is ready. Sign in with your user name and this password, in the panel and in your IRC client.")
              : t("Your password has been changed and every session was closed. Sign in with the new one, and update it in your IRC clients.")}
          </Callout>
          <button className="btn btn-primary" onClick={toLogin}>{t("Go to sign in")}</button>
        </>
      ) : valid === null ? (
        <p className="muted">{t("Checking the link…")}</p>
      ) : !valid ? (
        <>
          <Callout kind="bad">{t("This link is not valid any more: it was already used, a newer one was sent, or it expired. Ask for a new one from the sign-in page, or ask an administrator.")}</Callout>
          <button className="btn" onClick={toLogin}>{t("Go to sign in")}</button>
        </>
      ) : (
        <form className="stack" onSubmit={submit}>
          <Field label={t("New password")} type="password" value={password} onChange={(e) => setPassword(e.target.value)} autoComplete="new-password" minLength={10} required autoFocus hint={t("At least 10 characters. You will also use it in your IRC client.")} />
          <Field label={t("Repeat the password")} type="password" value={repeat} onChange={(e) => setRepeat(e.target.value)} autoComplete="new-password" required error={mismatch ? t("The passwords do not match.") : null} />
          <button className="btn btn-primary" disabled={busy || mismatch}>
            {busy ? t("Saving…") : t("Change password")}
          </button>
        </form>
      )}
    </AuthFrame>
  );
}

export function Setup() {
  const { signedIn } = useSession();
  const [token, setToken] = useState("");
  const [username, setUsername] = useState("admin");
  const [password, setPassword] = useState("");
  const [repeat, setRepeat] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const mismatch = repeat.length > 0 && repeat !== password;

  const submit = async (e: FormEvent) => {
    e.preventDefault();
    if (password !== repeat) return;
    setBusy(true);
    setError(null);
    try {
      signedIn(await api.post<Me>("/setup", { token, username, password }));
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <AuthFrame>
      <div>
        <h2>{t("Welcome to xBNC")}</h2>
        <p className="muted" style={{ marginTop: 6 }}>{t("Create the superadministrator account. The installer shows the setup code; to see it again, run this on the server:")}</p>
      </div>
      <div className="cmd">
        <code>sudo xbncd setup-code</code>
      </div>
      {error && <Callout kind="bad">{error}</Callout>}
      <form className="stack" onSubmit={submit}>
        <Field
          label={t("Setup code")}
          value={token}
          onChange={(e) => setToken(e.target.value.toUpperCase())}
          placeholder="XXXX-XXXX-XXXX"
          mono
          required
          autoFocus
          autoComplete="off"
        />
        <Field label={t("User")} value={username} onChange={(e) => setUsername(e.target.value)} autoComplete="username" required hint={t("Letters, digits, dot, hyphen and underscore.")} />
        <Field
          label={t("Password")}
          type="password"
          value={password}
          onChange={(e) => setPassword(e.target.value)}
          autoComplete="new-password"
          minLength={10}
          required
          hint={t("At least 10 characters. You will also use it in your IRC client.")}
        />
        <Field
          label={t("Repeat the password")}
          type="password"
          value={repeat}
          onChange={(e) => setRepeat(e.target.value)}
          autoComplete="new-password"
          error={mismatch ? t("The passwords do not match.") : null}
          required
        />
        <button className="btn btn-primary" disabled={busy || mismatch}>
          {busy ? t("Creating…") : t("Create account and sign in")}
        </button>
      </form>
    </AuthFrame>
  );
}
