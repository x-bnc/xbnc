import { useCallback, useEffect, useState, type FormEvent } from "react";
import { Link } from "react-router-dom";
import { ArrowRightLeft, Plus, RefreshCw, ShieldCheck, ShieldAlert, Trash2 } from "lucide-react";
import { api, errorText, type CertProbe, type NetConnection, type Network, type User } from "../lib/api";
import { useMe } from "../lib/session";
import { useToast } from "../lib/toast";
import { Callout, Confirm, Field, Loading, Switch } from "./ui";
import { t, tx } from "../lib/i18n";

/**
 * The connection of a network beyond its main server, the same as these
 * `*status` commands: backup servers (servers, addserver, delserver, jump),
 * trusted certificates (fingerprints, addfingerprint, delfingerprint) and
 * the local address (showbindhost, setbindhost, clearbindhost).
 */
export function NetworkConnection({ net, onReconnect }: { net: Network; onReconnect: () => void }) {
  const toast = useToast();
  const [c, setC] = useState<NetConnection | null>(null);

  const load = useCallback(
    () =>
      api
        .get<NetConnection>(`/networks/${net.id}/connection`)
        .then(setC)
        .catch((e) => toast.error(errorText(e))),
    [net.id],
  );
  useEffect(() => {
    load();
  }, [load, net.host, net.port, net.tls]);

  if (!c) return <Loading />;
  return (
    <>
      <Servers net={net} c={c} reload={load} />
      <Certificates net={net} c={c} reload={load} />
      <BindHost net={net} c={c} reload={load} onReconnect={onReconnect} />
    </>
  );
}

function Servers({ net, c, reload }: { net: Network; c: NetConnection; reload: () => void }) {
  const toast = useToast();
  const [f, setF] = useState({ host: "", port: 6697, tls: true, password: "" });
  const [busy, setBusy] = useState(false);
  const [removing, setRemoving] = useState<number | null>(null);
  const backups = c.servers.length - 1;

  const add = async (e: FormEvent) => {
    e.preventDefault();
    setBusy(true);
    try {
      await api.post(`/networks/${net.id}/servers`, { host: f.host.trim(), port: Number(f.port), tls: f.tls, password: f.password || undefined });
      toast.ok(t("Backup server {server} added.", { server: `${f.host.trim()}:${f.port}` }));
      setF({ host: "", port: 6697, tls: true, password: "" });
      reload();
    } catch (err) {
      toast.error(errorText(err));
    } finally {
      setBusy(false);
    }
  };

  const remove = async (i: number) => {
    try {
      await api.del(`/networks/${net.id}/servers/${i}`);
      toast.ok(t("Server removed."));
      setRemoving(null);
      reload();
    } catch (err) {
      toast.error(errorText(err));
    }
  };

  const jump = async (i: number) => {
    try {
      await api.post(`/networks/${net.id}/jump`, { server: i });
      toast.ok(t("Reconnecting to {server}…", { server: `${c.servers[i].host}:${c.servers[i].port}` }));
      setTimeout(reload, 2500);
    } catch (err) {
      toast.error(errorText(err));
    }
  };

  return (
    <section className="panel stack">
      <div>
        <h3>{t("Servers")}</h3>
        <p className="small muted">{t("If the main server does not answer, xBNC tries the backups in turn. The main server is the one in Connection, above.")}</p>
      </div>
      <div className="table-wrap">
        <table>
          <thead>
            <tr>
              <th>{t("Server")}</th>
              <th>{t("State")}</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {c.servers.map((s, i) => (
              <tr key={`${s.host}:${s.port}`}>
                <td className="mono">
                  {s.host}:{s.tls ? "+" : ""}
                  {s.port}
                </td>
                <td>
                  <span className="row" style={{ gap: 6, flexWrap: "wrap" }}>
                    <span className="badge">{s.main ? t("Main|server") : t("Backup|server")}</span>
                    <span className="badge">{s.tls ? "TLS" : t("No TLS")}</span>
                    {s.has_password && <span className="badge">{t("Password")}</span>}
                    {s.in_use && <span className="badge badge-ok">{t("In use")}</span>}
                  </span>
                </td>
                <td className="actions">
                  {net.enabled && !s.in_use && (
                    <button type="button" className="btn btn-sm btn-ghost" onClick={() => jump(i)}>
                      <RefreshCw size={15} />{" "}{t("Connect to this one")}
                    </button>
                  )}
                  {!s.main && (
                    <button type="button" className="btn btn-sm btn-ghost btn-danger" onClick={() => setRemoving(i)} aria-label={t("Remove {server}", { server: `${s.host}:${s.port}` })}>
                      <Trash2 size={15} />
                    </button>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {backups < c.max_servers - 1 && (
        <form className="stack-sm" onSubmit={add}>
          <strong className="small">{t("Add a backup server")}</strong>
          <div className="grid-2">
            <Field label={t("Server")} value={f.host} onChange={(e) => setF({ ...f, host: e.target.value.trim() })} placeholder="irc2.example.org" mono required />
            <Field label={t("Port")} type="number" min={1} max={65535} value={f.port} onChange={(e) => setF({ ...f, port: Number(e.target.value) })} required />
          </div>
          <div className="grid-2">
            <Field
              label={t("Server password")}
              type="password"
              value={f.password}
              onChange={(e) => setF({ ...f, password: e.target.value })}
              placeholder={t("None")}
              hint={t("Only if this server asks for one (/PASS).")}
              autoComplete="new-password"
            />
            <div className="field" style={{ justifyContent: "flex-end" }}>
              <Switch checked={f.tls} onChange={(v) => setF({ ...f, tls: v })} label="TLS" />
            </div>
          </div>
          <div className="row row-end">
            <button className="btn" disabled={busy || !f.host}>
              <Plus size={17} />{" "}{t("Add server")}
            </button>
          </div>
        </form>
      )}
      {removing != null && (
        <Confirm title={t("Remove {server}", { server: `${c.servers[removing].host}:${c.servers[removing].port}` })} confirmLabel={t("Remove")} onClose={() => setRemoving(null)} onConfirm={() => remove(removing)}>
          <p>{t("xBNC will stop using this backup server.")}</p>
        </Confirm>
      )}
    </section>
  );
}

function Certificates({ net, c, reload }: { net: Network; c: NetConnection; reload: () => void }) {
  const toast = useToast();
  const [fp, setFp] = useState("");
  const [probe, setProbe] = useState<CertProbe | null>(null);
  const [server, setServer] = useState(0);
  const [reading, setReading] = useState(false);
  const tlsServers = c.servers.map((s, i) => ({ s, i })).filter(({ s }) => s.tls);

  const trust = async (value: string) => {
    try {
      await api.post(`/networks/${net.id}/fingerprints`, { fingerprint: value });
      toast.ok(t("Certificate trusted. It applies on the next connection."));
      setFp("");
      setProbe((p) => (p ? { ...p, trusted: true } : p));
      reload();
    } catch (err) {
      toast.error(errorText(err));
    }
  };

  const untrust = async (sha256: string) => {
    try {
      await api.del(`/networks/${net.id}/fingerprints/${sha256}`);
      toast.ok(t("The certificate is no longer trusted."));
      reload();
    } catch (err) {
      toast.error(errorText(err));
    }
  };

  const read = async () => {
    setReading(true);
    setProbe(null);
    try {
      setProbe(await api.post<CertProbe>(`/networks/${net.id}/certificate`, { server }));
    } catch (err) {
      toast.error(errorText(err));
    } finally {
      setReading(false);
    }
  };

  return (
    <section className="panel stack">
      <div>
        <h3>{t("Trusted certificates")}</h3>
        <p className="small muted">
          {t("For a server whose certificate does not validate (self-signed, expired or for another name): trust exactly that certificate by its SHA-256 fingerprint, instead of accepting any certificate.")}
        </p>
      </div>
      {c.fingerprints.length > 0 ? (
        <ul className="stack-sm" style={{ listStyle: "none", margin: 0, padding: 0 }}>
          {c.fingerprints.map((f) => (
            <li key={f.sha256} className="spread" style={{ gap: 12 }}>
              <code className="small" style={{ wordBreak: "break-all" }}>{f.pretty}</code>
              <button type="button" className="btn btn-sm btn-ghost btn-danger" onClick={() => untrust(f.sha256)}>{t("Remove")}</button>
            </li>
          ))}
        </ul>
      ) : (
        <p className="small faint">{t("No trusted certificates: every server must have a valid certificate.")}</p>
      )}

      {tlsServers.length > 0 && (
        <div className="stack-sm">
          <strong className="small">{t("Read a server's certificate")}</strong>
          <div className="row" style={{ alignItems: "flex-end", flexWrap: "wrap" }}>
            {tlsServers.length > 1 && (
              <select className="input" style={{ maxWidth: 320 }} value={server} onChange={(e) => setServer(Number(e.target.value))} aria-label={t("Server")}>
                {tlsServers.map(({ s, i }) => (
                  <option key={i} value={i}>
                    {s.host}:{s.port}
                  </option>
                ))}
              </select>
            )}
            <button type="button" className="btn" onClick={read} disabled={reading}>
              {reading ? t("Reading…") : tlsServers.length > 1 ? t("Read certificate") : t("Read the certificate of {server}", { server: `${tlsServers[0].s.host}:${tlsServers[0].s.port}` })}
            </button>
          </div>
          {probe && (
            <Callout kind={probe.valid ? "info" : "warn"}>
              <div className="stack-sm">
                <span className="row" style={{ gap: 6 }}>
                  {probe.valid ? <ShieldCheck size={16} /> : <ShieldAlert size={16} />}
                  <strong>{probe.valid ? t("The certificate of {server} is valid: there is no need to trust it.", { server: probe.server }) : t("The certificate of {server} does not validate.", { server: probe.server })}</strong>
                </span>
                {probe.error && <span className="small">{probe.error}</span>}
                <code className="small" style={{ wordBreak: "break-all" }}>SHA-256 {probe.pretty}</code>
                {!probe.valid && !probe.trusted && (
                  <>
                    <span className="small">{t("Check that this fingerprint is the one the network publishes before trusting it.")}</span>
                    <div>
                      <button type="button" className="btn btn-primary" onClick={() => trust(probe.sha256)}>
                        <ShieldCheck size={17} />{" "}{t("Trust this certificate")}
                      </button>
                    </div>
                  </>
                )}
                {probe.trusted && <span className="small">{t("This certificate is already trusted.")}</span>}
              </div>
            </Callout>
          )}
        </div>
      )}

      {c.fingerprints.length < c.max_fingerprints && (
        <form
          className="row"
          style={{ alignItems: "flex-end" }}
          onSubmit={(e) => {
            e.preventDefault();
            trust(fp);
          }}
        >
          <div style={{ flex: 1, minWidth: 220 }}>
            <Field label={t("Or paste a fingerprint (SHA-256)")} value={fp} onChange={(e) => setFp(e.target.value)} placeholder="AB:CD:EF:…" mono />
          </div>
          <button className="btn" disabled={!fp.trim()}>
            {t("Trust")}
          </button>
        </form>
      )}
    </section>
  );
}

function BindHost({ net, c, reload, onReconnect }: { net: Network; c: NetConnection; reload: () => void; onReconnect: () => void }) {
  const toast = useToast();
  const [value, setValue] = useState(c.bind_host);
  const [busy, setBusy] = useState(false);
  const [saved, setSaved] = useState(false);
  useEffect(() => setValue(c.bind_host), [c.bind_host]);

  const setFallback = async (on: boolean) => {
    setBusy(true);
    try {
      await api.put(`/networks/${net.id}/bind-fallback`, { on });
      toast.ok(on ? t("The other family will be used when the local address cannot connect.") : t("Only the local address will be used to connect."));
      reload();
    } catch (err) {
      toast.error(errorText(err));
    } finally {
      setBusy(false);
    }
  };

  const save = async (e: FormEvent) => {
    e.preventDefault();
    setBusy(true);
    try {
      const r = await api.put<{ bind_host: string }>(`/networks/${net.id}/bind-host`, { bind_host: value.trim() });
      setValue(r.bind_host);
      toast.ok(r.bind_host ? t("Local address saved: {address}. It applies on the next connection.", { address: r.bind_host }) : t("Local address removed: xBNC chooses it automatically."));
      setSaved(true);
      reload();
    } catch (err) {
      toast.error(errorText(err));
    } finally {
      setBusy(false);
    }
  };

  const auto = t("automatic");
  const inUse = c.local_address ?? "—";
  return (
    <section className="panel stack">
      <div>
        <h3>{t("Local address (bindhost)")}</h3>
        <p className="small muted">
          {t("The address of this server xBNC connects to the network from. Other people see the host of its reverse DNS (PTR). Empty: the server's usual address.")}
        </p>
      </div>
      <div className="small">
        {tx("This network: {net}. All networks of {owner}: {user}. In use now: {used}.", {
          net: <strong className="mono">{c.bind_host || auto}</strong>,
          owner: net.owner,
          user: <strong className="mono">{c.user_bind_host || auto}</strong>,
          used: <strong className="mono">{inUse}</strong>,
        })}
      </div>
      {c.bind_mismatch && (
        <Callout kind="warn">
          {c.bind_fallback
            ? t("The local address is {local} and the server only has {server} addresses, so xBNC connects over {server} from this server's normal address.", c.bind_mismatch)
            : t("The local address is {local} and the server only has {server} addresses: this network cannot connect. Change the local address, or turn on the other family below.", c.bind_mismatch)}
        </Callout>
      )}
      {c.can_bind ? (
        <form className="stack-sm" onSubmit={save}>
          <div className="row" style={{ alignItems: "flex-end" }}>
            <div style={{ flex: 1, minWidth: 220 }}>
              <Field
                label={t("Local address for this network")}
                value={value}
                onChange={(e) => {
                  setValue(e.target.value);
                  setSaved(false);
                }}
                placeholder={t("IP address or host name, for example {example}", { example: "bnc.example.org" })}
                mono
              />
            </div>
            <button className="btn btn-primary" disabled={busy || value.trim() === c.bind_host}>
              {busy ? t("Checking…") : t("Save")}
            </button>
          </div>
          <p className="small faint">
            {t("It must be an address of this server, or a name that points to one; xBNC checks it before saving. The same as /msg *status setbindhost.")}{" "}
            <Link to="/users">{t("Default for all of a user's networks: in Users.")}</Link>
          </p>
          <Switch
            checked={c.bind_fallback}
            disabled={busy}
            onChange={(v) => void setFallback(v)}
            label={t("Use the other family if the local address cannot connect")}
            description={t("With a local address of only IPv4 or only IPv6: if no server address of that family answers, xBNC connects over the other family from this server's normal address. Off: only from the local address. The same as /msg *status bindfallback.")}
          />
          {saved && net.enabled && (
            <div>
              <button type="button" className="btn" onClick={onReconnect}>
                <RefreshCw size={17} />{" "}{t("Reconnect now to use it")}
              </button>
            </div>
          )}
        </form>
      ) : (
        <p className="small faint">{t("Only an administrator can change it.")}</p>
      )}
    </section>
  );
}

/** `*status movenetwork`: gives the network to another user (administrators). */
export function MoveNetwork({ net, onMoved }: { net: Network; onMoved: () => void }) {
  const me = useMe();
  const toast = useToast();
  const [users, setUsers] = useState<User[] | null>(null);
  const [to, setTo] = useState("");
  const [name, setName] = useState(net.name);
  const [confirm, setConfirm] = useState(false);
  const allowed = me.permissions.manage_users && me.permissions.manage_all_networks;

  useEffect(() => {
    if (!allowed) return;
    api
      .get<User[]>("/users")
      .then((u) => setUsers(u.filter((x) => x.username !== net.owner)))
      .catch(() => setUsers([]));
  }, [allowed, net.owner]);

  if (!allowed || !users || users.length === 0) return null;

  const move = async () => {
    try {
      await api.post(`/networks/${net.id}/move`, { user: to, name: name.trim() || undefined });
      toast.ok(t("Network moved to {user}. It reconnects as its new owner.", { user: to }));
      setConfirm(false);
      onMoved();
    } catch (err) {
      toast.error(errorText(err));
    }
  };

  return (
    <section className="panel stack">
      <div>
        <h3>{t("Move to another user")}</h3>
        <p className="small muted">{t("The network, its channels and its history go to the other user, who connects with the new login. The same as /msg *status movenetwork.")}</p>
      </div>
      <div className="grid-2">
        <div className="field">
          <label htmlFor="move-to">{t("New owner")}</label>
          <select id="move-to" className="input" value={to} onChange={(e) => setTo(e.target.value)}>
            <option value="">{t("Choose a user")}</option>
            {users.map((u) => (
              <option key={u.id} value={u.username}>
                {u.username}
              </option>
            ))}
          </select>
        </div>
        <Field label={t("Name with the new owner")} value={name} onChange={(e) => setName(e.target.value.trim())} />
      </div>
      <div className="row row-end">
        <button type="button" className="btn" disabled={!to} onClick={() => setConfirm(true)}>
          <ArrowRightLeft size={17} />{" "}{t("Move network")}
        </button>
      </div>
      {confirm && (
        <Confirm title={t("Move {name} to {user}", { name: net.name, user: to })} confirmLabel={t("Move network")} primary onClose={() => setConfirm(false)} onConfirm={move}>
          <p>{t("{owner} will no longer have this network. It reconnects as {user}/{name}.", { owner: net.owner, user: to, name: name || net.name })}</p>
        </Confirm>
      )}
    </section>
  );
}
