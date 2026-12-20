import { useCallback, useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { api, errorText } from "../lib/api";
import { useMe } from "../lib/session";
import { useToast } from "../lib/toast";
import { ago, duration, formatDate } from "../lib/format";
import { Empty, Loading, Switch, Tabs } from "../components/ui";
import { t, tk } from "../lib/i18n";

interface LoginEvent {
  ts: number;
  ip: string;
  username: string;
  source: string;
  success: boolean;
  reason: string;
}
interface Overview {
  blocked: { ip: string; remaining_seconds: number }[];
  failed_logins_24h: number;
  policy: { max_failures: number; window_seconds: number; block_seconds: number; min_password_length: number };
  events: LoginEvent[];
}
export interface WebSession {
  id: number;
  username: string;
  ip: string;
  user_agent: string;
  created_at: number;
  last_seen: number;
  expires_at: number;
  current: boolean;
}
interface AuditRow {
  ts: number;
  actor: string;
  action: string;
  detail: string;
}

type Tab = "logins" | "blocked" | "dnsbl" | "sessions" | "audit";

const REASONS: Record<string, string> = {
  ok: tk("Success"),
  "bad password": tk("Wrong password"),
  "bad password (SASL)": tk("Wrong password (SASL)"),
  "bad 2FA code": tk("Wrong 2FA code"),
  "account disabled": tk("Account suspended"),
  "DNS blocklist": tk("In a blocklist (DNSBL)"),
};

interface DnsblSettings {
  enabled: boolean;
  zones: string[];
  exceptions: string[];
  cache_minutes: number;
}

const lines = (s: string) =>
  s
    .split("\n")
    .map((x) => x.trim())
    .filter(Boolean);

/** DNS blocklists: addresses listed in a zone cannot log in. */
function DnsblCard() {
  const toast = useToast();
  const [all, setAll] = useState<Record<string, unknown> | null>(null);
  const [editable, setEditable] = useState(false);
  const [d, setD] = useState<DnsblSettings | null>(null);
  const [zones, setZones] = useState("");
  const [exceptions, setExceptions] = useState("");
  const [ip, setIp] = useState("");
  const [result, setResult] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    api
      .get<{ current: Record<string, unknown> & { dnsbl: DnsblSettings }; editable: boolean }>("/settings")
      .then((r) => {
        setAll(r.current);
        setEditable(r.editable);
        setD(r.current.dnsbl);
        setZones(r.current.dnsbl.zones.join("\n"));
        setExceptions(r.current.dnsbl.exceptions.join("\n"));
      })
      .catch((e) => toast.error(errorText(e)));
  }, []);
  if (!d || !all) return <Loading />;
  const save = async () => {
    setBusy(true);
    try {
      const dnsbl = { ...d, zones: lines(zones), exceptions: lines(exceptions) };
      await api.put("/settings", { ...all, dnsbl });
      setAll({ ...all, dnsbl });
      toast.ok(t("Blocklists saved."));
    } catch (e) {
      toast.error(errorText(e));
    } finally {
      setBusy(false);
    }
  };
  const check = async () => {
    setBusy(true);
    setResult(null);
    try {
      const r = await api.post<{ listed: boolean; zone: string | null }>("/security/dnsbl/check", { ip: ip.trim(), zones: lines(zones) });
      setResult(r.listed ? t("{ip} is listed in {zone}.", { ip: ip.trim(), zone: r.zone ?? "" }) : t("{ip} is not in any of these blocklists.", { ip: ip.trim() }));
    } catch (e) {
      toast.error(errorText(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <section className="panel stack">
      <p className="muted" style={{ margin: 0 }}>
        {t("Addresses listed in these DNS blocklists cannot log in: IRC clients, the panel and API tokens. Local and private addresses are never checked, and if a blocklist does not answer nobody is blocked.")}
      </p>
      <Switch checked={d.enabled} disabled={!editable} onChange={(v) => setD({ ...d, enabled: v })} label={t("Block addresses in blocklists")} />
      <label className="field">
        <span className="field-title">{t("Blocklists (one per line)")}</span>
        <textarea className="input mono" rows={4} value={zones} disabled={!editable} onChange={(e) => setZones(e.target.value)} spellCheck={false} />
        <span className="small faint">{t("A zone, or zone=codes to block only some answers, like rbl.example.org=127.0.0.3,127.0.0.5.")}</span>
      </label>
      <label className="field">
        <span className="field-title">{t("Never check (one per line)")}</span>
        <textarea className="input mono" rows={3} value={exceptions} disabled={!editable} onChange={(e) => setExceptions(e.target.value)} spellCheck={false} placeholder="203.0.113.7&#10;198.51.100.0/24" />
        <span className="small faint">{t("Addresses or networks of people who must always get in.")}</span>
      </label>
      <div className="row" style={{ alignItems: "flex-end" }}>
        <label className="field" style={{ maxWidth: 220 }}>
          <span className="field-title">{t("Remember answers for (minutes)")}</span>
          <input className="input" type="number" min={1} max={1440} value={d.cache_minutes} disabled={!editable} onChange={(e) => setD({ ...d, cache_minutes: Number(e.target.value) })} />
        </label>
        {editable && (
          <button className="btn btn-primary" onClick={save} disabled={busy}>
            {t("Save blocklists")}
          </button>
        )}
      </div>
      <div className="row" style={{ alignItems: "flex-end" }}>
        <label className="field" style={{ flex: 1, minWidth: 200 }}>
          <span className="field-title">{t("Check an address")}</span>
          <input className="input mono" value={ip} onChange={(e) => setIp(e.target.value)} placeholder="203.0.113.7" />
        </label>
        <button className="btn" onClick={check} disabled={busy || !ip.trim()}>
          {t("Check")}
        </button>
      </div>
      {result && <p className="small" style={{ margin: 0 }}>{result}</p>}
    </section>
  );
}

/** Short, readable description of a browser user agent. */
export function describeAgent(ua: string): string {
  if (!ua) return t("Unknown");
  const browser = /Firefox\//.test(ua) ? t("Firefox") : /Edg\//.test(ua) ? t("Edge") : /Chrome\//.test(ua) ? t("Chrome") : /Safari\//.test(ua) ? t("Safari") : t("Browser");
  const os = /Windows/.test(ua) ? t("Windows") : /Android/.test(ua) ? t("Android") : /iPhone|iPad/.test(ua) ? "iOS" : /Mac OS/.test(ua) ? "macOS" : /Linux/.test(ua) ? t("Linux") : "";
  return os ? t("{browser} on {os}", { browser, os }) : browser;
}

export function SessionsTable({ all }: { all: boolean }) {
  const toast = useToast();
  const [rows, setRows] = useState<WebSession[] | null>(null);
  const load = useCallback(() => api.get<WebSession[]>(`/sessions${all ? "?all=true" : ""}`).then(setRows).catch((e) => toast.error(errorText(e))), [all]);
  useEffect(() => {
    load();
  }, [load]);
  const revoke = async (s: WebSession) => {
    try {
      await api.del(`/sessions/${s.id}`);
      toast.ok(t("Session closed."));
      if (s.current) location.reload();
      else load();
    } catch (e) {
      toast.error(errorText(e));
    }
  };
  if (!rows) return <Loading />;
  return (
    <div className="table-wrap">
      <table>
        <thead>
          <tr>
            {all && <th>{t("User")}</th>}
            <th>{t("Device")}</th>
            <th>IP</th>
            <th>{t("Last activity")}</th>
            <th>{t("Started")}</th>
            <th />
          </tr>
        </thead>
        <tbody>
          {rows.map((s) => (
            <tr key={s.id}>
              {all && <td style={{ fontWeight: 700 }}>{s.username}</td>}
              <td>
                {describeAgent(s.user_agent)} {s.current && <span className="badge badge-accent">{t("This session")}</span>}
              </td>
              <td className="mono">{s.ip}</td>
              <td>{ago(s.last_seen)}</td>
              <td>{formatDate(s.created_at)}</td>
              <td className="actions">
                <button className="btn btn-sm btn-ghost btn-danger" onClick={() => revoke(s)}>{t("Sign out")}</button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export function SecurityPage() {
  const me = useMe();
  const toast = useToast();
  const [tab, setTab] = useState<Tab>("logins");
  const [onlyFailures, setOnlyFailures] = useState(false);
  const [data, setData] = useState<Overview | null>(null);
  const [audit, setAudit] = useState<AuditRow[] | null>(null);

  const load = useCallback(() => {
    api.get<Overview>(`/security?limit=200${onlyFailures ? "&failures=true" : ""}`).then(setData).catch((e) => toast.error(errorText(e)));
  }, [onlyFailures]);
  useEffect(() => {
    load();
  }, [load]);
  useEffect(() => {
    if (tab === "audit" && !audit) api.get<AuditRow[]>("/audit?limit=500").then(setAudit).catch((e) => toast.error(errorText(e)));
  }, [tab, audit]);

  const unblock = async (ip: string) => {
    try {
      await api.del(`/security/blocked/${encodeURIComponent(ip)}`);
      toast.ok(t("{ip} unblocked.", { ip }));
      load();
    } catch (e) {
      toast.error(errorText(e));
    }
  };

  const p = data?.policy;
  return (
    <div className="page">
      <header className="page-head">
        <div>
          <h1>{t("Security")}</h1>
          <p>
            {p
              ? t("An IP that fails {max_failures} times within {duration} is blocked for {duration2}, both on IRC and in the panel.", { max_failures: p.max_failures, duration: duration(p.window_seconds), duration2: duration(p.block_seconds) })
              : t("Logins, blocks and administrative activity.")}{" "}
            {me.permissions.edit_settings && <Link to="/settings#login-protection">{t("Change the policy")}</Link>}
          </p>
        </div>
        {data && (
          <div className="row">
            <span className={`pill ${data.failed_logins_24h ? "pill-reconnecting" : "pill-connected"}`}>{t("{n} failures in 24 h", { n: data.failed_logins_24h })}</span>
            <span className={`pill ${data.blocked.length ? "pill-disconnected" : ""}`}>{t("{n} blocked IPs", { n: data.blocked.length })}</span>
          </div>
        )}
      </header>

      <Tabs<Tab>
        value={tab}
        onChange={setTab}
        label={t("Security sections")}
        items={[
          { value: "logins", label: t("Login attempts") },
          { value: "blocked", label: t("Blocked IPs"), count: data?.blocked.length },
          { value: "dnsbl", label: t("Blocklists (DNSBL)") },
          { value: "sessions", label: t("Panel sessions") },
          { value: "audit", label: t("Audit") },
        ]}
      />

      {tab === "logins" &&
        (!data ? (
          <Loading />
        ) : (
          <div className="stack">
            <Switch checked={onlyFailures} onChange={setOnlyFailures} label={t("Failed only")} />
            {data.events.length === 0 ? (
              <Empty title={t("No attempts recorded")} />
            ) : (
              <div className="table-wrap">
                <table>
                  <thead>
                    <tr>
                      <th>{t("When")}</th>
                      <th>{t("Result")}</th>
                      <th>{t("User")}</th>
                      <th>{t("From")}</th>
                      <th>IP</th>
                    </tr>
                  </thead>
                  <tbody>
                    {data.events.map((e, i) => (
                      <tr key={i}>
                        <td title={formatDate(e.ts)}>{ago(e.ts)}</td>
                        <td>
                          <span className={`badge ${e.success ? "badge-ok" : "badge-bad"}`}>{REASONS[e.reason] ? t(REASONS[e.reason]) : e.reason}</span>
                        </td>
                        <td>{e.username || <span className="faint">{t("empty")}</span>}</td>
                        <td>{e.source === "web" ? t("Web panel") : t("IRC client")}</td>
                        <td className="mono">{e.ip}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </div>
        ))}

      {tab === "blocked" &&
        (!data ? (
          <Loading />
        ) : data.blocked.length === 0 ? (
          <Empty title={t("No blocked IPs")}>{t("When someone gets the password wrong too many times, their address will show up here.")}</Empty>
        ) : (
          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>IP</th>
                  <th>{t("Unblocked in")}</th>
                  <th />
                </tr>
              </thead>
              <tbody>
                {data.blocked.map((b) => (
                  <tr key={b.ip}>
                    <td className="mono">{b.ip}</td>
                    <td>{duration(b.remaining_seconds)}</td>
                    <td className="actions">
                      {me.permissions.manage_security && (
                        <button className="btn btn-sm" onClick={() => unblock(b.ip)}>{t("Unblock")}{" "}</button>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ))}

      {tab === "sessions" && <SessionsTable all={me.permissions.manage_security} />}

      {tab === "dnsbl" && <DnsblCard />}

      {tab === "audit" &&
        (!audit ? (
          <Loading />
        ) : audit.length === 0 ? (
          <Empty title={t("No activity yet")} />
        ) : (
          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>{t("When")}</th>
                  <th>{t("Who")}</th>
                  <th>{t("Action")}</th>
                  <th>{t("Detail")}</th>
                </tr>
              </thead>
              <tbody>
                {audit.map((a, i) => (
                  <tr key={i}>
                    <td title={formatDate(a.ts)} style={{ whiteSpace: "nowrap" }}>
                      {ago(a.ts)}
                    </td>
                    <td>{a.actor.replace(/^web:/, "").replace(/^cli:/, "terminal: ")}</td>
                    <td className="mono">{a.action}</td>
                    <td className="muted">{a.detail}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ))}
    </div>
  );
}
