import { useEffect, useState, type FormEvent } from "react";
import { Megaphone, ScrollText } from "lucide-react";
import { api, errorText } from "../lib/api";
import { useMe } from "../lib/session";
import { useToast } from "../lib/toast";
import { Callout } from "./ui";
import { Fold } from "./Fold";
import { t } from "../lib/i18n";

/** `*status broadcast`: a notice to every connected user (administrators). */
export function Broadcast() {
  const me = useMe();
  const toast = useToast();
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  if (!me.permissions.manage_users) return null;

  const send = async (e: FormEvent) => {
    e.preventDefault();
    setBusy(true);
    try {
      const r = await api.post<{ networks: number }>("/admin/broadcast", { message: text.trim() });
      toast.ok(t("Notice sent to {n} connected networks.", { n: r.networks }));
      setText("");
    } catch (err) {
      toast.error(errorText(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Fold id="notice" icon={<Megaphone size={20} />} title={t("Notice to every user")} className="stack-sm">
      <div className="panel-head">
        <div>
          <p>{t("A message from xBNC in the IRC clients of everyone connected now, for example before maintenance. The same as /msg *status broadcast.")}</p>
        </div>
      </div>
      <form className="row" style={{ alignItems: "flex-end" }} onSubmit={send}>
        <div className="field" style={{ flex: 1, minWidth: 240 }}>
          <label htmlFor="broadcast-text">{t("Message")}</label>
          <input id="broadcast-text" className="input" value={text} maxLength={400} onChange={(e) => setText(e.target.value)} placeholder={t("xBNC restarts at 22:00 for an update.")} />
        </div>
        <button className="btn btn-primary" disabled={busy || !text.trim()}>
          <Megaphone size={17} />{" "}{t("Send notice")}
        </button>
      </form>
    </Fold>
  );
}

/** The message of the day IRC clients see when they connect (`*status setmotd`). */
export function Motd() {
  const toast = useToast();
  const [text, setText] = useState<string | null>(null);
  const [saved, setSaved] = useState("");
  const [max, setMax] = useState({ lines: 20, length: 400 });
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api
      .get<{ lines: string[]; max_lines: number; max_length: number }>("/admin/motd")
      .then((r) => {
        const v = r.lines.join("\n");
        setText(v);
        setSaved(v);
        setMax({ lines: r.max_lines, length: r.max_length });
      })
      .catch((e) => setError(errorText(e)));
  }, []);

  if (error && text == null) return <Callout kind="bad">{error}</Callout>;
  if (text == null) return null;
  const lines = text.split("\n");

  const save = async (e: FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError(null);
    try {
      const r = await api.put<{ lines: string[] }>("/admin/motd", { lines });
      const v = r.lines.join("\n");
      setText(v);
      setSaved(v);
      toast.ok(r.lines.length ? t("Message of the day saved.") : t("Message of the day removed."));
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Fold id="motd" icon={<ScrollText size={20} />} title={t("Message of the day")} className="stack-sm">
      <div className="panel-head">
        <div>
          <p>{t("What IRC clients show when they connect to xBNC. Empty: none. The same as /msg *status setmotd and clearmotd.")}</p>
        </div>
      </div>
      {error && <Callout kind="bad">{error}</Callout>}
      <form className="stack-sm" onSubmit={save}>
        <textarea
          className="input input-mono"
          rows={Math.min(Math.max(lines.length + 1, 4), 12)}
          value={text}
          onChange={(e) => setText(e.target.value)}
          aria-label={t("Message of the day")}
          maxLength={max.lines * (max.length + 1)}
        />
        <div className="spread">
          <span className={`small ${lines.length > max.lines || lines.some((l) => l.length > max.length) ? "error" : "faint"}`}>
            {t("{n} of {max} lines, up to {len} characters each.", { n: text.trim() ? lines.length : 0, max: max.lines, len: max.length })}
          </span>
          <button className="btn btn-primary" disabled={busy || text === saved}>
            {busy ? t("Saving…") : t("Save")}
          </button>
        </div>
      </form>
    </Fold>
  );
}
