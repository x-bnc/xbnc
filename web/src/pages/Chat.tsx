import { memo, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type FormEvent, type KeyboardEvent } from "react";
import { useSearchParams } from "react-router-dom";
import { ArrowDown, Bell, BellOff, Hash, MessageSquare, Send, Users as UsersIcon, ChevronLeft, X } from "lucide-react";
import { api, errorText, type HistoryMessage, type Network } from "../lib/api";
import { colorFor, formatDay, formatTime, stripFormatting } from "../lib/format";
import {
  DEFAULT_ISUPPORT,
  applyStatus,
  banMask,
  channelPowers,
  fold,
  inputToLine,
  isChannel,
  mentions,
  parseIrc,
  parseIsupport,
  safeNick,
  splitMember,
  statusChanges,
  type IrcMsg,
  type Isupport,
} from "../lib/irc";
import { useMe } from "../lib/session";
import { useToast } from "../lib/toast";
import { Empty, Field, Loading, Modal } from "../components/ui";
import { t } from "../lib/i18n";

interface Line {
  key: string;
  id?: number;
  ts: number;
  nick: string;
  command: string;
  text: string;
  self: boolean;
  mention: boolean;
  /** user@host of whoever joined, left or quit, when known. */
  mask?: string;
  /** The channel of a JOIN or PART. */
  chan?: string;
}

/** "user@host" from a prefix like "nick!user@host". */
function maskOf(prefix: string): string | undefined {
  const i = prefix.indexOf("!");
  return i > 0 && prefix.includes("@", i) ? prefix.slice(i + 1) : undefined;
}

interface Conv {
  name: string;
  topic?: string;
  members: Map<string, string>; // folded nick -> nick with prefix symbol
  joined: boolean;
  lines: Line[];
  loaded: boolean;
  more: boolean;
  unread: number;
  highlight: number;
  marker: number;
}

function newConv(name: string): Conv {
  return { name, members: new Map(), joined: false, lines: [], loaded: false, more: false, unread: 0, highlight: 0, marker: 0 };
}

const eventCommands = new Set(["JOIN", "PART", "QUIT", "KICK", "NICK", "TOPIC", "MODE"]);
/** Lines that never count as unread: events and replies of the server. */
const quietCommands = new Set([...eventCommands, "SERVER"]);

/** "1h 2m 9s" from seconds. */
function duration(secs: number): string {
  const s = Math.max(0, Math.floor(secs));
  const d = Math.floor(s / 86400), h = Math.floor((s % 86400) / 3600), m = Math.floor((s % 3600) / 60);
  return [d ? `${d}d` : "", h ? `${h}h` : "", m ? `${m}m` : "", `${s % 60}s`].filter(Boolean).join(" ");
}

/** A server reply as a sentence; the parameters as they come for the rest. */
function numericText(cmd: string, p: string[]): string {
  const a = p.slice(1); // without your own nick
  const last = a.at(-1) ?? "";
  switch (cmd) {
    case "311":
      return t("{nick} is {mask} ({name})", { nick: a[0], mask: `${a[1]}@${a[2]}`, name: last });
    case "314":
      return t("{nick} was {mask} ({name})", { nick: a[0], mask: `${a[1]}@${a[2]}`, name: last });
    case "319":
      return t("{nick} is on {channels}", { nick: a[0], channels: last });
    case "312":
      return t("{nick} is connected to {server} ({info})", { nick: a[0], server: a[1], info: last });
    case "317": {
      const signon = Number(a[2]);
      return signon > 0
        ? t("{nick} has been idle {idle}, connected since {date}", { nick: a[0], idle: duration(Number(a[1])), date: new Date(signon * 1000).toLocaleString() })
        : t("{nick} has been idle {idle}", { nick: a[0], idle: duration(Number(a[1])) });
    }
    case "301":
      return t("{nick} is away: {message}", { nick: a[0], message: last });
    case "313":
      return t("{nick} is an IRC operator", { nick: a[0] });
    case "330":
      return t("{nick} is logged in as {account}", { nick: a[0], account: a[1] });
    case "671":
      return t("{nick} is using a secure connection", { nick: a[0] });
    case "318":
    case "369":
      return t("End of the information about {nick}", { nick: a[0] });
    case "322":
      return t("{channel} ({users}): {topic}", { channel: a[0], users: a[1], topic: last });
    case "381":
      return t("You are now an IRC operator");
    default:
      return a.join(" ");
  }
}

/** Replies of a JOIN that the chat already shows its own way (topic, members). */
const JOIN_NUMERICS = new Set(["332", "333", "329", "353", "366", "324"]);
/** Replies that are always shown, even without a command typed in the panel. */
const ALWAYS_NUMERICS = new Set(["381", "491"]);
/** How long after a command its replies go to the conversation it was typed in. */
const REPLY_WINDOW_MS = 15000;
/**
 * At most this many channels of a /list are shown: a large network has tens
 * of thousands, which would freeze the page. The rest are counted.
 */
const LIST_SHOWN_MAX = 500;

function eventText(l: Line): string {
  const why = (r: string) => (r ? ` (${r})` : "");
  switch (l.command) {
    // With user@host and the channel, so it is clear who came in and from where.
    case "JOIN":
      return l.mask && l.chan
        ? t("{nick} ({mask}) joined {channel}", { nick: l.nick, mask: l.mask, channel: l.chan })
        : t("{nick} joined", { nick: l.nick });
    case "PART":
      return (
        (l.mask && l.chan
          ? t("{nick} ({mask}) left {channel}", { nick: l.nick, mask: l.mask, channel: l.chan })
          : t("{nick} left", { nick: l.nick })) + why(l.text)
      );
    case "QUIT":
      return (l.mask ? t("{nick} ({mask}) quit", { nick: l.nick, mask: l.mask }) : t("{nick} quit", { nick: l.nick })) + why(l.text);
    case "KICK": {
      const [victim, ...rest] = l.text.split(" ");
      return t("{nick} kicked {victim}", { nick: l.nick, victim }) + why(rest.join(" "));
    }
    case "NICK":
      return t("{nick} is now known as {new}", { nick: l.nick, new: l.text });
    case "TOPIC":
      return t("{nick} changed the topic to: {topic}", { nick: l.nick, topic: l.text });
    case "MODE":
      return t("{nick} set mode {mode}", { nick: l.nick, mode: l.text });
    default:
      return l.text;
  }
}

const URL_RE = /(https?:\/\/[^\s<>"']+)/g;

function Linkified({ text }: { text: string }) {
  const parts = text.split(URL_RE);
  return (
    <>
      {parts.map((p, i) =>
        i % 2 === 1 ? (
          <a key={i} href={p} target="_blank" rel="noopener noreferrer nofollow">
            {p}
          </a>
        ) : (
          p
        ),
      )}
    </>
  );
}

const ChatLine = memo(function ChatLine({ l }: { l: Line }) {
  if (l.command === "SERVER") {
    return (
      <div className="log-line notice server">
        <time dateTime={new Date(l.ts).toISOString()}>{formatTime(l.ts)}</time>
        <span className="who">{l.nick || "*"}</span>
        <span className="text">
          <Linkified text={stripFormatting(l.text)} />
        </span>
      </div>
    );
  }
  if (eventCommands.has(l.command)) {
    return (
      <div className="log-line event">
        <time dateTime={new Date(l.ts).toISOString()}>{formatTime(l.ts)}</time>
        <span className="who">*</span>
        <span className="text">{eventText(l)}</span>
      </div>
    );
  }
  const raw = stripFormatting(l.text);
  const action = raw.startsWith("\x01ACTION ");
  const text = action ? raw.slice(8).replace(/\x01$/, "") : raw;
  const notice = l.command === "NOTICE";
  return (
    <div className={`log-line${action ? " action" : ""}${notice ? " notice" : ""}${l.mention ? " mention" : ""}`}>
      <time dateTime={new Date(l.ts).toISOString()}>{formatTime(l.ts)}</time>
      <span className="who" style={{ color: colorFor(l.nick) }}>
        {action ? `* ${l.nick}` : notice ? `-${l.nick}-` : l.nick}
      </span>
      <span className="text">
        <Linkified text={text} />
      </span>
    </div>
  );
});

/**
 * Private conversations the user closed, per network, with when: a closed
 * conversation comes back by itself when a newer message arrives.
 */
function closedKey(nid: number) {
  return `xbnc.chat.closed.${nid}`;
}
function readClosed(nid: number): Record<string, number> {
  try {
    const v = JSON.parse(localStorage.getItem(closedKey(nid)) ?? "{}");
    return v && typeof v === "object" ? v : {};
  } catch {
    return {};
  }
}
function writeClosed(nid: number, v: Record<string, number>) {
  try {
    localStorage.setItem(closedKey(nid), JSON.stringify(v));
  } catch {
    // Storage may be full or blocked: closing still works for this visit.
  }
}

export function ChatPage() {
  const me = useMe();
  const toast = useToast();
  const [params, setParams] = useSearchParams();
  const [nets, setNets] = useState<Network[] | null>(null);
  const nid = Number(params.get("network")) || nets?.find((n) => n.enabled)?.id || null;
  const wanted = params.get("target");

  useEffect(() => {
    api
      .get<Network[]>("/networks")
      .then((all) => setNets(all.filter((n) => n.user_id === me.user.id)))
      .catch((e) => toast.error(errorText(e)));
  }, [me.user.id]);

  if (!nets) return <Loading />;
  if (!nets.length) {
    return (
      <div className="page">
        <Empty title={t("You have no networks")}>{t("Add a network to chat from the panel.")}</Empty>
      </div>
    );
  }
  return (
    <ChatNetwork
      key={nid ?? 0}
      nets={nets}
      nid={nid}
      wanted={wanted}
      onPick={(id, target) => {
        const p = new URLSearchParams();
        p.set("network", String(id));
        if (target) p.set("target", target);
        setParams(p, { replace: true });
      }}
    />
  );
}

function ChatNetwork({
  nets,
  nid,
  wanted,
  onPick,
}: {
  nets: Network[];
  nid: number | null;
  wanted: string | null;
  onPick: (id: number, target?: string) => void;
}) {
  const toast = useToast();
  const [convs, setConvs] = useState<Map<string, Conv>>(new Map());
  const [current, setCurrent] = useState<string | null>(wanted ? fold(wanted) : null);
  const [status, setStatus] = useState<"connecting" | "open" | "closed">("connecting");
  const [nick, setNick] = useState("");
  const [input, setInput] = useState("");
  const [showList, setShowList] = useState(true);
  // The people column: open on wide screens; on a phone it replaces the chat.
  const [showMembers, setShowMembers] = useState(() => window.matchMedia("(min-width: 861px)").matches);
  const ws = useRef<WebSocket | null>(null);
  const linesBox = useRef<HTMLDivElement | null>(null);
  // Follow new lines only while the user is at the bottom: reading older
  // messages must not jump.
  const atBottom = useRef(true);
  const [behind, setBehind] = useState(false);
  // Scroll height before loading older messages, to keep the view in place.
  const keepFrom = useRef<number | null>(null);
  const isup = useRef<Isupport>(DEFAULT_ISUPPORT);
  // Hosts seen for nicks (JOIN, messages, NAMES), for kick + ban masks.
  const hosts = useRef<Map<string, string>>(new Map());
  const [menu, setMenu] = useState<string | null>(null);
  const nickRef = useRef("");
  const currentRef = useRef<string | null>(current);
  currentRef.current = current;
  // Where the replies of the last command typed go, and until when.
  const replyTo = useRef<{ target: string; cmd: string; until: number } | null>(null);
  // The server's name, for the tab of its messages.
  const serverName = useRef("");
  // The /list being received: where it goes, channels shown and received.
  const listing = useRef<{ target: string; shown: number; total: number } | null>(null);
  const history = useRef<string[]>([]);
  const histPos = useRef(-1);
  const markTimer = useRef<number | undefined>(undefined);
  const net = nets.find((n) => n.id === nid);

  const update = useCallback((fn: (m: Map<string, Conv>) => void) => {
    setConvs((prev) => {
      const next = new Map(prev);
      fn(next);
      return next;
    });
  }, []);

  // A copy of a conversation to change. The member list (thousands of
  // entries in big channels) is copied only when it is going to change, so
  // a new message does not rebuild it.
  const conv = (m: Map<string, Conv>, name: string, withMembers = false): Conv => {
    const k = fold(name);
    let c = m.get(k);
    if (!c) {
      c = newConv(name);
      m.set(k, c);
    } else {
      c = { ...c, members: withMembers ? new Map(c.members) : c.members, lines: [...c.lines] };
      m.set(k, c);
    }
    return c;
  };

  const addLine = (m: Map<string, Conv>, target: string, l: Line) => {
    const c = conv(m, target);
    if (l.id && c.lines.some((x) => x.id === l.id)) return;
    c.lines.push(l);
    if (c.lines.length > 2000) c.lines.splice(0, c.lines.length - 2000);
    const viewing = currentRef.current === fold(target) && document.visibilityState === "visible";
    if (!viewing && !l.self && !quietCommands.has(l.command) && l.ts > c.marker) {
      c.unread += 1;
      if (l.mention || !isChannel(target)) c.highlight += 1;
    }
  };

  const handle = useCallback((msg: IrcMsg) => {
    const time = msg.tags.get("time");
    const msgid = msg.tags.get("msgid");
    const ts = time ? Date.parse(time) : Date.now();
    const id = msgid?.startsWith("x") ? Number(msgid.slice(1)) : undefined;
    const myNick = nickRef.current;
    const self = fold(msg.nick) === fold(myNick);
    const p = msg.params;
    const host = msg.prefix.includes("@") ? msg.prefix.split("@")[1] : "";
    if (host && msg.nick) hosts.current.set(fold(msg.nick), host);
    switch (msg.command) {
      case "001":
        nickRef.current = p[0];
        setNick(p[0]);
        serverName.current = msg.prefix;
        break;
      case "005":
        isup.current = parseIsupport(p.slice(1, -1), isup.current);
        break;
      case "MODE": {
        if (!isChannel(p[0] ?? "")) {
          // Your own modes (after /mode yournick +x, or set by the server).
          if (fold(p[0] ?? "") === fold(myNick)) serverLine(msg, t("Your modes: {modes}", { modes: p.slice(1).join(" ") }), ts);
          break;
        }
        const changes = statusChanges(p[1] ?? "", p.slice(2), isup.current);
        update((m) => {
          const c = conv(m, p[0], changes.length > 0);
          for (const ch of changes) {
            const k = fold(ch.nick);
            const entry = c.members.get(k);
            if (entry === undefined) continue;
            const { symbols, nick: bare } = splitMember(entry, isup.current);
            c.members.set(k, applyStatus(symbols, ch, isup.current) + bare);
          }
          addLine(m, p[0], { key: `${ts}-mode-${p.slice(1).join(" ")}`, ts, nick: msg.nick, command: "MODE", text: p.slice(1).join(" "), self, mention: false });
        });
        break;
      }
      case "NICK":
        if (self) {
          nickRef.current = p[0];
          setNick(p[0]);
        }
        update((m) => {
          for (const [k, c0] of m) {
            if (!c0.members.has(fold(msg.nick))) continue;
            const c = conv(m, c0.name, true);
            const sym = splitMember(c.members.get(fold(msg.nick))!, isup.current).symbols;
            c.members.delete(fold(msg.nick));
            c.members.set(fold(p[0]), sym + p[0]);
            addLine(m, c.name, { key: `${ts}-${k}-nick`, ts, nick: msg.nick, command: "NICK", text: p[0], self, mention: false });
          }
        });
        break;
      case "JOIN":
        update((m) => {
          const c = conv(m, p[0], true);
          if (self) {
            c.joined = true;
            c.members = new Map();
          } else {
            c.members.set(fold(msg.nick), msg.nick);
            addLine(m, p[0], { key: `${ts}-join-${msg.nick}`, ts, nick: msg.nick, command: "JOIN", text: "", self, mention: false, mask: maskOf(msg.prefix), chan: p[0] });
          }
        });
        break;
      case "PART":
      case "KICK": {
        const who = msg.command === "KICK" ? p[1] : msg.nick;
        update((m) => {
          const c = conv(m, p[0], true);
          if (fold(who) === fold(myNick)) c.joined = false;
          c.members.delete(fold(who));
          const text = msg.command === "KICK" ? `${p[1]} ${p[2] ?? ""}`.trim() : (p[1] ?? "");
          addLine(m, p[0], { key: `${ts}-${msg.command}-${who}`, ts, nick: msg.nick, command: msg.command, text, self, mention: false, mask: msg.command === "PART" ? maskOf(msg.prefix) : undefined, chan: p[0] });
        });
        break;
      }
      case "QUIT":
        update((m) => {
          for (const [, c0] of m) {
            if (!c0.members.has(fold(msg.nick))) continue;
            const c = conv(m, c0.name, true);
            c.members.delete(fold(msg.nick));
            addLine(m, c.name, { key: `${ts}-quit-${msg.nick}`, ts, nick: msg.nick, command: "QUIT", text: p[0] ?? "", self, mention: false, mask: maskOf(msg.prefix) });
          }
        });
        break;
      case "TOPIC":
      case "332":
        update((m) => {
          const chan = msg.command === "TOPIC" ? p[0] : p[1];
          const topic = msg.command === "TOPIC" ? p[1] : p[2];
          const c = conv(m, chan);
          c.topic = topic;
          if (msg.command === "TOPIC") addLine(m, chan, { key: `${ts}-topic`, ts, nick: msg.nick, command: "TOPIC", text: topic, self, mention: false });
        });
        break;
      case "353":
        update((m) => {
          const c = conv(m, p[2], true);
          for (const item of (p[3] ?? "").split(" ").filter(Boolean)) {
            // With userhost-in-names: @nick!user@host.
            const [entry, mask] = item.split("!");
            const { nick: bare } = splitMember(entry, isup.current);
            if (!bare) continue;
            c.members.set(fold(bare), entry);
            const h = mask?.split("@")[1];
            if (h) hosts.current.set(fold(bare), h);
          }
        });
        break;
      case "MARKREAD": {
        const when = p[1]?.startsWith("timestamp=") ? Date.parse(p[1].slice(10)) : 0;
        update((m) => {
          const c = conv(m, p[0]);
          c.marker = Math.max(c.marker, when || 0);
          const left = c.lines.filter((l) => l.ts > c.marker && !l.self && !quietCommands.has(l.command));
          c.unread = c.loaded ? left.length : Math.min(c.unread, left.length);
          c.highlight = c.loaded ? left.filter((l) => l.mention || !isChannel(c.name)).length : Math.min(c.highlight, c.unread);
        });
        break;
      }
      case "PRIVMSG":
      case "NOTICE": {
        if (!msg.nick.includes(".") && msg.nick.startsWith("*")) {
          // *status and other services of the bouncer: show in their own tab.
        }
        const target = isChannel(p[0]) ? p[0] : self ? p[0] : msg.nick;
        if (!target || target === "*") break;
        const text = p[1] ?? "";
        update((m) =>
          addLine(m, target, {
            key: id ? `id-${id}` : `${ts}-${msg.nick}-${text.length}-${Math.random()}`,
            id,
            ts,
            nick: msg.nick,
            command: msg.command,
            text,
            self,
            mention: !self && isChannel(target) && mentions(text, myNick),
          }),
        );
        break;
      }
      case "WALLOPS":
        serverLine(msg, `${msg.nick || msg.prefix}: ${p.at(-1) ?? ""}`, ts, true);
        break;
      default: {
        if (!/^\d{3}$/.test(msg.command)) break;
        // A /list: xBNC sends its replies only to the client that asked,
        // however long it takes; show the first channels and count the rest.
        const l = listing.current;
        if (l && (msg.command === "321" || msg.command === "322" || msg.command === "323")) {
          if (msg.command === "322") {
            l.total++;
            if (l.shown >= LIST_SHOWN_MAX) break;
            l.shown++;
          }
          const line =
            msg.command === "321"
              ? t("Channel list:")
              : msg.command === "323"
                ? l.total > l.shown
                  ? t("Showing {shown} of {total} channels. To narrow it: /list >50 (channels with more than 50 people) or /list *word*.", { shown: l.shown, total: l.total })
                  : t("{total} channels.", { total: l.total })
                : numericText("322", p);
          if (msg.command === "323") listing.current = null;
          update((m) =>
            addLine(m, l.target, { key: `list-${ts}-${l.total}-${msg.command}`, ts, nick: "*", command: "SERVER", text: line, self: false, mention: false }),
          );
          break;
        }
        const text = numericText(msg.command, p);
        const r = replyTo.current;
        const answering = r !== null && Date.now() < r.until && !(r.cmd === "JOIN" && JOIN_NUMERICS.has(msg.command));
        const isError = Number(msg.command) >= 400 && msg.command !== "422";
        if (answering) {
          serverLine(msg, text, ts);
        } else if (ALWAYS_NUMERICS.has(msg.command)) {
          serverLine(msg, text, ts, true);
        } else if (isError) {
          toast.error(text);
        }
        // Anything else (the burst when connecting or joining) stays hidden.
      }
    }
  }, []);

  /**
   * A reply of the server: in the conversation where the command was typed
   * (or the server tab), as its own kind of line.
   */
  const serverLine = (msg: IrcMsg, text: string, ts: number, toServerTab = false) => {
    const r = replyTo.current;
    const target = !toServerTab && r && Date.now() < r.until ? r.target : serverName.current || msg.prefix || "*server";
    update((m) =>
      addLine(m, target, {
        key: `srv-${ts}-${msg.command}-${Math.random()}`,
        ts,
        nick: "*",
        command: "SERVER",
        text,
        self: false,
        mention: false,
      }),
    );
  };

  // The connection: the panel is one more client of the network.
  useEffect(() => {
    if (!nid) return;
    let closed = false;
    let retry = 1000;
    let timer: number | undefined;
    const open = () => {
      setStatus("connecting");
      const proto = location.protocol === "https:" ? "wss" : "ws";
      const s = new WebSocket(`${proto}://${location.host}/api/v1/networks/${nid}/chat`);
      ws.current = s;
      s.onopen = () => {
        setStatus("open");
        retry = 1000;
      };
      s.onmessage = (ev) => {
        const data = JSON.parse(ev.data);
        if (data.type === "line") {
          const m = parseIrc(data.line);
          if (m) handle(m);
        } else if (data.type === "error") {
          toast.error(data.text);
        }
      };
      s.onclose = () => {
        setStatus("closed");
        if (!closed) timer = window.setTimeout(open, (retry = Math.min(retry * 2, 30000)));
      };
    };
    open();
    // Private conversations stored in the history.
    api
      .get<{ target: string; last_ts: number }[]>(`/networks/${nid}/conversations`)
      .then((list) => {
        const closed = readClosed(nid);
        update((m) => {
          for (const c of list) {
            // Closed by the user and nothing newer since then.
            if ((closed[fold(c.target)] ?? -1) >= c.last_ts) continue;
            if (!c.target.startsWith("*") && !m.has(fold(c.target))) m.set(fold(c.target), newConv(c.target));
          }
        });
      })
      .catch(() => {});
    return () => {
      closed = true;
      window.clearTimeout(timer);
      ws.current?.close();
    };
  }, [nid]);

  const send = (line: string) => {
    if (ws.current?.readyState === WebSocket.OPEN) {
      ws.current.send(JSON.stringify({ line }));
      return true;
    }
    toast.error(t("No connection to xBNC; reconnecting…"));
    return false;
  };

  // Load the history of the conversation being viewed.
  const cur = current ? convs.get(current) : undefined;
  useEffect(() => {
    if (!nid || !cur || cur.loaded) return;
    const p = new URLSearchParams({ target: cur.name, limit: "150" });
    api
      .get<{ messages: HistoryMessage[]; more: boolean }>(`/networks/${nid}/history?${p}`)
      .then((r) =>
        update((m) => {
          const c = conv(m, cur.name);
          const old: Line[] = r.messages
            .slice()
            .reverse()
            .map((h) => ({
              key: `id-${h.id}`,
              id: h.id,
              ts: h.ts,
              nick: h.nick,
              command: h.command,
              text: h.text,
              self: h.outgoing,
              mask: maskOf(h.sender),
              chan: h.target,
              mention: !h.outgoing && isChannel(h.target) && mentions(h.text, nickRef.current),
            }));
          const ids = new Set(old.map((l) => l.id));
          c.lines = [...old, ...c.lines.filter((l) => !l.id || !ids.has(l.id))];
          c.loaded = true;
          c.more = r.more;
        }),
      )
      .catch((e) => toast.error(errorText(e)));
  }, [nid, cur?.name, cur?.loaded]);

  const loadOlder = async () => {
    if (!nid || !cur) return;
    const first = cur.lines.find((l) => l.id);
    if (!first?.id) return;
    const p = new URLSearchParams({ target: cur.name, limit: "150", before_id: String(first.id) });
    try {
      const r = await api.get<{ messages: HistoryMessage[]; more: boolean }>(`/networks/${nid}/history?${p}`);
      if (r.messages.length) keepFrom.current = linesBox.current?.scrollHeight ?? null;
      update((m) => {
        const c = conv(m, cur.name);
        const older: Line[] = r.messages
          .slice()
          .reverse()
          .map((h) => ({ key: `id-${h.id}`, id: h.id, ts: h.ts, nick: h.nick, command: h.command, text: h.text, self: h.outgoing, mention: false, mask: maskOf(h.sender), chan: h.target }));
        c.lines = [...older, ...c.lines];
        c.more = r.more;
      });
    } catch (e) {
      toast.error(errorText(e));
    }
  };

  // Viewing a conversation marks it read (for every device).
  useEffect(() => {
    if (!cur || !cur.lines.length) return;
    const last = cur.lines[cur.lines.length - 1].ts;
    if (cur.unread) update((m) => {
      const c = conv(m, cur.name);
      c.unread = 0;
      c.highlight = 0;
    });
    if (last <= cur.marker) return;
    window.clearTimeout(markTimer.current);
    markTimer.current = window.setTimeout(() => {
      send(`MARKREAD ${cur.name} timestamp=${new Date(last).toISOString()}`);
    }, 800);
  }, [cur?.name, cur?.lines.length]);

  // Scrolling of the conversation. Only the message box scrolls (never the
  // page), it follows new lines only when the user was already at the
  // bottom, and loading older messages keeps the same lines in view.
  const onScroll = () => {
    const el = linesBox.current;
    if (!el) return;
    atBottom.current = el.scrollHeight - el.scrollTop - el.clientHeight < 40;
    if (atBottom.current) setBehind(false);
  };
  const toBottom = () => {
    const el = linesBox.current;
    if (!el) return;
    el.scrollTop = el.scrollHeight;
    atBottom.current = true;
    setBehind(false);
  };
  useLayoutEffect(() => {
    atBottom.current = true;
    toBottom();
  }, [cur?.name]);
  useLayoutEffect(() => {
    const el = linesBox.current;
    if (!el) return;
    if (keepFrom.current !== null) {
      el.scrollTop += el.scrollHeight - keepFrom.current;
      keepFrom.current = null;
    } else if (atBottom.current) {
      el.scrollTop = el.scrollHeight;
    } else {
      setBehind(true);
    }
  }, [cur?.lines.length]);

  // Pick the wanted conversation, or the first channel, once known.
  useEffect(() => {
    if (current && convs.has(current)) return;
    const first = [...convs.values()].find((c) => c.joined) ?? [...convs.values()][0];
    if (first && !current) setCurrent(fold(first.name));
  }, [convs, current]);

  const list = useMemo(() => {
    const all = [...convs.values()];
    const chans = all.filter((c) => isChannel(c.name)).sort((a, b) => a.name.localeCompare(b.name));
    const privs = all
      .filter((c) => !isChannel(c.name))
      .sort((a, b) => (b.lines.at(-1)?.ts ?? 0) - (a.lines.at(-1)?.ts ?? 0));
    return { chans, privs };
  }, [convs]);

  const pick = (c: Conv) => {
    setCurrent(fold(c.name));
    setShowList(false);
    if (nid) onPick(nid, c.name);
  };

  // Closes a private conversation (the history stays): it is hidden until
  // a newer message arrives.
  const closeConv = (c: Conv) => {
    if (isChannel(c.name) || !nid) return;
    const k = fold(c.name);
    const closed = readClosed(nid);
    closed[k] = Math.max(Date.now(), c.lines.at(-1)?.ts ?? 0);
    // Keep the list small: forget closings older than 90 days.
    const old = Date.now() - 90 * 86400000;
    for (const [t, when] of Object.entries(closed)) if (when < old) delete closed[t];
    writeClosed(nid, closed);
    update((m) => void m.delete(k));
    if (current === k) {
      setCurrent(null);
      setShowList(true);
      onPick(nid);
    }
  };

  // What the user can do to a member of the current channel.
  const myEntry = cur && isChannel(cur.name) ? cur.members.get(fold(nick)) : undefined;
  const powers = channelPowers(myEntry ? splitMember(myEntry, isup.current).symbols : "", isup.current);
  const memberAction = (target: string, action: "op" | "deop" | "voice" | "devoice" | "kick" | "ban", reason = "") => {
    if (!cur || !isChannel(cur.name) || !safeNick(target)) return;
    const why = reason.replace(/[\r\n\0]+/g, " ").trim().slice(0, 300);
    const kick = `KICK ${cur.name} ${target}${why ? ` :${why}` : ""}`;
    const lines = {
      op: [`MODE ${cur.name} +o ${target}`],
      deop: [`MODE ${cur.name} -o ${target}`],
      voice: [`MODE ${cur.name} +v ${target}`],
      devoice: [`MODE ${cur.name} -v ${target}`],
      kick: [kick],
      ban: [`MODE ${cur.name} +b ${banMask(target, hosts.current.get(fold(target)))}`, kick],
    }[action];
    for (const l of lines) if (!send(l)) return;
    setMenu(null);
  };
  const openPrivate = (target: string) => {
    if (nid) {
      const closed = readClosed(nid);
      if (fold(target) in closed) {
        delete closed[fold(target)];
        writeClosed(nid, closed);
      }
    }
    update((all) => void conv(all, target));
    setCurrent(fold(target));
    setMenu(null);
    if (nid) onPick(nid, target);
  };

  const submit = (e: FormEvent) => {
    e.preventDefault();
    const r = inputToLine(input, cur?.name ?? null);
    if (!r) return;
    if ("action" in r) {
      // /clear: empties the view of this conversation (the history is kept).
      if (cur) update((all) => void (conv(all, cur.name).lines = []));
      setInput("");
      return;
    }
    if ("error" in r) {
      toast.error(
        r.error === "blocked"
          ? t("That command belongs to the connection and is not available in the panel chat. To disconnect, use the network's page.")
          : r.error === "no-target"
            ? t("Choose a conversation first.")
            : t("The command is missing something."),
      );
      return;
    }
    const verb = r.line.split(" ")[0].toUpperCase();
    if (verb !== "PRIVMSG" && verb !== "NOTICE") {
      // Its replies (WHOIS, MOTD, LIST…) are shown where it was typed.
      replyTo.current = { target: cur?.name ?? (serverName.current || "*server"), cmd: verb, until: Date.now() + REPLY_WINDOW_MS };
      if (verb === "LIST") listing.current = { target: replyTo.current.target, shown: 0, total: 0 };
    }
    if (send(r.line)) {
      history.current.unshift(input);
      history.current = history.current.slice(0, 50);
      histPos.current = -1;
      setInput("");
      // A message to someone new opens the conversation.
      const m = r.line.match(/^PRIVMSG (\S+) :/);
      if (m && fold(m[1]) !== current) {
        update((all) => void conv(all, m[1]));
        setCurrent(fold(m[1]));
      }
    }
  };

  const onKey = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "ArrowUp" && history.current.length) {
      e.preventDefault();
      histPos.current = Math.min(histPos.current + 1, history.current.length - 1);
      setInput(history.current[histPos.current]);
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      histPos.current = Math.max(histPos.current - 1, -1);
      setInput(histPos.current < 0 ? "" : history.current[histPos.current]);
    } else if (e.key === "Tab" && cur && isChannel(cur.name)) {
      // Nick completion.
      const words = input.split(" ");
      const lastWord = words.at(-1) ?? "";
      if (!lastWord) return;
      const match = [...cur.members.values()]
        .map((n) => n.replace(/^[~&@%+]+/, ""))
        .find((n) => fold(n).startsWith(fold(lastWord)));
      if (match) {
        e.preventDefault();
        words[words.length - 1] = words.length === 1 ? `${match}: ` : `${match} `;
        setInput(words.join(" "));
      }
    }
  };

  const memberMap = cur && isChannel(cur.name) ? cur.members : null;
  const members = useMemo(() => (memberMap ? [...memberMap.values()].sort(memberOrder) : []), [memberMap]);
  const menuEntry = menu && cur ? cur.members.get(fold(menu)) : undefined;

  let lastDay = "";
  return (
    <div className="page chat-page">
      <header className="chat-head">
        <button className="icon-btn chat-back" onClick={() => setShowList(true)} aria-label={t("Conversations")}>
          <ChevronLeft size={20} />
        </button>
        <select
          className="input chat-net"
          value={nid ?? ""}
          onChange={(e) => onPick(Number(e.target.value))}
          aria-label={t("Network")}
        >
          {nets.map((n) => (
            <option key={n.id} value={n.id} disabled={!n.enabled}>
              {n.name}
            </option>
          ))}
        </select>
        <div className="chat-title">
          <strong>{cur?.name ?? t("Chat")}</strong>
          {cur?.topic && <span className="chat-topic" title={cur.topic}>{stripFormatting(cur.topic)}</span>}
        </div>
        <span className={`pill pill-${status === "open" ? "connected" : status === "connecting" ? "connecting" : "disconnected"}`}>
          <span className="dot" />
          {status === "open" ? nick || net?.nick : status === "connecting" ? t("Connecting") : t("Offline")}
        </span>
        {cur && nid && <MuteButton nid={nid} target={cur.name} />}
        {cur && !isChannel(cur.name) && (
          <button className="icon-btn" onClick={() => closeConv(cur)} aria-label={t("Close the conversation with {nick}", { nick: cur.name })} title={t("Close")}>
            <X size={18} />
          </button>
        )}
        {members.length > 0 && (
          <button className="icon-btn" onClick={() => setShowMembers((v) => !v)} aria-pressed={showMembers} aria-label={t("People in the channel")}>
            <UsersIcon size={18} />
            <span className="small">{members.length}</span>
          </button>
        )}
      </header>
      <div className={`chat${showList ? " list-open" : ""}${showMembers && members.length ? " members-open" : ""}`}>
        <aside className="chat-convs" aria-label={t("Conversations")}>
          {list.chans.length > 0 && <div className="chat-group">{t("Channels")}</div>}
          {list.chans.map((c) => (
            <ConvButton key={c.name} c={c} active={fold(c.name) === current} onClick={() => pick(c)} />
          ))}
          {list.privs.length > 0 && <div className="chat-group">{t("Private")}</div>}
          {list.privs.map((c) => (
            <ConvButton key={c.name} c={c} active={fold(c.name) === current} onClick={() => pick(c)} onClose={() => closeConv(c)} />
          ))}
          {!list.chans.length && !list.privs.length && <p className="small faint" style={{ padding: 10 }}>{t("Type /join #channel to join a channel.")}</p>}
        </aside>
        <section className="chat-main">
          <div className="log-lines chat-lines" role="log" aria-live="polite" ref={linesBox} onScroll={onScroll}>
            {cur?.more && (
              <button className="btn btn-ghost chat-older" onClick={loadOlder}>
                {t("Load earlier messages")}
              </button>
            )}
            {cur?.lines.map((l) => {
              const day = formatDay(l.ts);
              const showDay = day !== lastDay;
              lastDay = day;
              return (
                <div key={l.key}>
                  {showDay && <div className="log-day">{day}</div>}
                  <ChatLine l={l} />
                </div>
              );
            })}
            {cur && !cur.lines.length && cur.loaded && <p className="small faint" style={{ padding: 12 }}>{t("No messages here yet.")}</p>}
          </div>
          {behind && (
            <button className="btn chat-jump" onClick={toBottom}>
              <ArrowDown size={16} /> {t("New messages")}
            </button>
          )}
          <form className="chat-input" onSubmit={submit}>
            <input
              className="input"
              value={input}
              onChange={(e) => setInput(e.target.value)}
              onKeyDown={onKey}
              placeholder={cur ? t("Write in {target}…", { target: cur.name }) : t("Type /join #channel")}
              aria-label={t("Message")}
              maxLength={2000}
              autoComplete="off"
            />
            <button className="btn btn-primary" type="submit" disabled={status !== "open"} aria-label={t("Send")}>
              <Send size={17} />
            </button>
          </form>
        </section>
        {showMembers && members.length > 0 && <MemberList members={members} isup={isup.current} onOpen={setMenu} />}
      </div>
      {menu && cur && isChannel(cur.name) && (
        <MemberMenu
          nick={menu}
          channel={cur.name}
          symbols={menuEntry ? splitMember(menuEntry, isup.current).symbols : ""}
          inChannel={menuEntry !== undefined}
          isSelf={fold(menu) === fold(nick)}
          powers={powers}
          onPrivate={() => openPrivate(menu)}
          onAction={(a, why) => memberAction(menu, a, why)}
          onClose={() => setMenu(null)}
        />
      )}
    </div>
  );
}

function memberOrder(a: string, b: string): number {
  const rank = (s: string) => "~&@%+".indexOf(s[0]) + 1 || 9;
  return rank(a) - rank(b) || a.replace(/^[~&@%+]+/, "").localeCompare(b.replace(/^[~&@%+]+/, ""));
}

/**
 * Mutes or unmutes the notifications of one conversation (the same list as
 * Your account → Notifications).
 */
function MuteButton({ nid, target }: { nid: number; target: string }) {
  const key = `${nid}:${target.toLowerCase()}`;
  const [muted, setMuted] = useState<boolean | null>(null);
  const [wholeNet, setWholeNet] = useState(false);
  useEffect(() => {
    setMuted(null);
    api
      .get<{ settings: { muted: string[] } }>("/me/notifications")
      .then((r) => {
        setWholeNet(r.settings.muted.includes(`${nid}:*`));
        setMuted(r.settings.muted.includes(key));
      })
      .catch(() => {});
  }, [key, nid]);
  if (muted === null) return null;
  if (wholeNet) {
    const why = t("The whole network is muted (Your account → Notifications).");
    return (
      <span className="icon-btn" title={why} aria-label={why}>
        <BellOff size={18} />
      </span>
    );
  }
  const toggle = async () => {
    try {
      const r = await api.get<{ settings: { muted: string[] } & Record<string, unknown> }>("/me/notifications");
      const list = r.settings.muted.filter((m) => m !== key);
      if (!muted) list.push(key);
      await api.put("/me/notifications", { ...r.settings, muted: list });
      setMuted(!muted);
    } catch {
      // The bell keeps its state; the settings page shows the error.
    }
  };
  const label = muted ? t("Turn on notifications for {target}", { target }) : t("Mute notifications for {target}", { target });
  return (
    <button className="icon-btn" onClick={toggle} aria-pressed={muted} aria-label={label} title={label}>
      {muted ? <BellOff size={18} /> : <Bell size={18} />}
    </button>
  );
}

/**
 * The people in a channel. It does not re-render when messages arrive
 * (the list only changes with joins, parts and modes), and rows have a
 * fixed height so the browser can skip drawing the ones out of view.
 */
const MemberList = memo(function MemberList({
  members,
  isup,
  onOpen,
}: {
  members: string[];
  isup: Isupport;
  onOpen: (nick: string) => void;
}) {
  return (
    <aside className="chat-members" aria-label={t("People in the channel")}>
      {members.map((m) => {
        const { symbols, nick: bare } = splitMember(m, isup);
        return (
          <button key={bare} className="chat-member" onClick={() => onOpen(bare)} title={t("Options for {nick}", { nick: bare })}>
            <span className="faint">{symbols}</span>
            <span style={{ color: colorFor(bare) }}>{bare}</span>
          </button>
        );
      })}
    </aside>
  );
});

type MemberActionKind = "op" | "deop" | "voice" | "devoice" | "kick" | "ban";

/** The options for one person in a channel: private message and, with op, modes and kicks. */
function MemberMenu({
  nick,
  channel,
  symbols,
  inChannel,
  isSelf,
  powers,
  onPrivate,
  onAction,
  onClose,
}: {
  nick: string;
  channel: string;
  symbols: string;
  inChannel: boolean;
  isSelf: boolean;
  powers: { op: boolean; halfop: boolean };
  onPrivate: () => void;
  onAction: (a: MemberActionKind, reason?: string) => void;
  onClose: () => void;
}) {
  // Kick with a message and kick + ban ask for the reason first.
  const [asking, setAsking] = useState<"kick" | "ban" | null>(null);
  const [reason, setReason] = useState("");
  const isOp = /[~&@]/.test(symbols);
  const isVoice = symbols.includes("+");
  return (
    <Modal title={nick} onClose={onClose}>
      <p className="small muted" style={{ margin: 0 }}>
        {inChannel ? t("In {channel}", { channel }) : t("No longer in {channel}", { channel })}
      </p>
      {!isSelf && (
        <button className="btn btn-primary" onClick={onPrivate}>
          <MessageSquare size={17} /> {t("Send a private message")}
        </button>
      )}
      {inChannel && (powers.op || powers.halfop) && !asking && (
        <div className="member-actions">
          {powers.op &&
            (isOp ? (
              <button className="btn" onClick={() => onAction("deop")}>{t("Take op")}</button>
            ) : (
              <button className="btn" onClick={() => onAction("op")}>{t("Give op")}</button>
            ))}
          {isVoice ? (
            <button className="btn" onClick={() => onAction("devoice")}>{t("Take voice")}</button>
          ) : (
            <button className="btn" onClick={() => onAction("voice")}>{t("Give voice")}</button>
          )}
          {!isSelf && (
            <>
              <button className="btn" onClick={() => onAction("kick")}>{t("Kick")}</button>
              <button className="btn" onClick={() => setAsking("kick")}>{t("Kick with a message")}</button>
              <button className="btn btn-danger" onClick={() => setAsking("ban")}>{t("Kick and ban")}</button>
            </>
          )}
        </div>
      )}
      {asking && (
        <form
          className="stack"
          onSubmit={(e) => {
            e.preventDefault();
            onAction(asking, reason);
          }}
        >
          <Field label={t("Reason")} value={reason} onChange={(e) => setReason(e.target.value)} maxLength={300} autoFocus />
          {asking === "ban" && <p className="small muted" style={{ margin: 0 }}>{t("{nick} will be banned from {channel} and kicked out.", { nick, channel })}</p>}
          <div className="row row-end">
            <button type="button" className="btn btn-ghost" onClick={() => setAsking(null)}>{t("Cancel")}</button>
            <button type="submit" className={asking === "ban" ? "btn btn-danger-solid" : "btn btn-primary"} disabled={!reason.trim()}>
              {asking === "ban" ? t("Kick and ban") : t("Kick")}
            </button>
          </div>
        </form>
      )}
    </Modal>
  );
}

function ConvButton({ c, active, onClick, onClose }: { c: Conv; active: boolean; onClick: () => void; onClose?: () => void }) {
  if (onClose) {
    return (
      <div className="conv-row">
        <ConvButton c={c} active={active} onClick={onClick} />
        <button className="icon-btn conv-close" onClick={onClose} aria-label={t("Close the conversation with {nick}", { nick: c.name })} title={t("Close")}>
          <X size={15} />
        </button>
      </div>
    );
  }
  return (
    <button className="conv" aria-pressed={active} onClick={onClick}>
      <span className="row" style={{ gap: 6, minWidth: 0 }}>
        {isChannel(c.name) ? <Hash size={14} aria-hidden /> : <MessageSquare size={14} aria-hidden />}
        <span className="chat-conv-name" style={{ opacity: isChannel(c.name) && !c.joined ? 0.55 : 1 }}>
          {isChannel(c.name) ? c.name.replace(/^#/, "") : c.name}
        </span>
      </span>
      {c.unread > 0 && (
        <span className={`chat-badge${c.highlight ? " hot" : ""}`} aria-label={t("{n} unread", { n: c.unread })}>
          {c.unread > 99 ? "99+" : c.unread}
        </span>
      )}
    </button>
  );
}
