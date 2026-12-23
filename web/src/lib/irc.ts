/** A parsed IRC line (enough for the panel chat). */
export interface IrcMsg {
  /** IRCv3 message tags. A Map: their names come from the server. */
  tags: Map<string, string>;
  prefix: string;
  nick: string;
  command: string;
  params: string[];
}

const TAG_ESCAPES = new Map([
  [":", ";"],
  ["s", " "],
  ["\\", "\\"],
  ["r", "\r"],
  ["n", "\n"],
]);

function unescapeTag(v: string): string {
  return v.replace(/\\(.)/g, (_, c: string) => TAG_ESCAPES.get(c) ?? c);
}

export function parseIrc(line: string): IrcMsg | null {
  let rest = line;
  // The tags come from the IRC server: kept in a Map, so no name (not even
  // "__proto__") can change how the panel's objects behave.
  const tags = new Map<string, string>();
  if (rest.startsWith("@")) {
    const sp = rest.indexOf(" ");
    if (sp < 0) return null;
    for (const kv of rest.slice(1, sp).split(";")) {
      const eq = kv.indexOf("=");
      const key = eq < 0 ? kv : kv.slice(0, eq);
      if (key) tags.set(key, eq < 0 ? "" : unescapeTag(kv.slice(eq + 1)));
    }
    rest = rest.slice(sp + 1);
  }
  let prefix = "";
  if (rest.startsWith(":")) {
    const sp = rest.indexOf(" ");
    if (sp < 0) return null;
    prefix = rest.slice(1, sp);
    rest = rest.slice(sp + 1);
  }
  const params: string[] = [];
  while (rest.length) {
    if (rest.startsWith(":")) {
      params.push(rest.slice(1));
      break;
    }
    const sp = rest.indexOf(" ");
    if (sp < 0) {
      params.push(rest);
      break;
    }
    if (sp > 0) params.push(rest.slice(0, sp));
    rest = rest.slice(sp + 1);
  }
  const command = (params.shift() ?? "").toUpperCase();
  if (!command) return null;
  const nick = prefix.split("!")[0];
  return { tags, prefix, nick, command, params };
}

/** RFC 1459 case folding (what most networks use). */
export function fold(s: string): string {
  return s.toLowerCase().replace(/\[/g, "{").replace(/\]/g, "}").replace(/\\/g, "|").replace(/~/g, "^");
}

export const isChannel = (t: string) => /^[#&!+]/.test(t);

/** Does `text` mention `nick` as a word? */
export function mentions(text: string, nick: string): boolean {
  if (!nick) return false;
  const f = fold(text);
  const n = fold(nick);
  let i = f.indexOf(n);
  const word = (c: string | undefined) => c !== undefined && /[\w\-[\]\\`^{}|]/.test(c);
  while (i >= 0) {
    if (!word(f[i - 1]) && !word(f[i + n.length])) return true;
    i = f.indexOf(n, i + 1);
  }
  return false;
}

/** Commands of the connection itself, which the panel chat cannot send. */
export const PANEL_BLOCKED = new Set(["QUIT", "PASS", "USER", "CAP", "AUTHENTICATE", "PING", "PONG", "BOUNCER", "SERVER", "SERVICE"]);

/**
 * Commands whose last parameter is free text: from that position on, the
 * words go together as one parameter (":reason with spaces"), as an IRC
 * client does. Position counted from 0.
 */
const TRAILING_FROM: Record<string, number> = {
  KILL: 1,
  WALLOPS: 0,
  GLOBOPS: 0,
  LOCOPS: 0,
  OPERWALL: 0,
  KNOCK: 1,
  GLINE: 2,
  KLINE: 2,
  ZLINE: 2,
  SHUN: 2,
  SETNAME: 0,
};

/** A command not known to the panel, sent to the network as typed. */
export function rawLine(cmd: string, args: string[]): string {
  const name = cmd.toUpperCase();
  const from = TRAILING_FROM[name];
  const parts = args.filter((a) => a !== "");
  if (from !== undefined && parts.length > from && !parts[from].startsWith(":")) {
    const tail = parts.slice(from).join(" ");
    return [name, ...parts.slice(0, from), ":" + tail].join(" ");
  }
  return [name, ...parts].join(" ");
}

/**
 * Turns what the user types into an IRC line. Returns null for an empty
 * input, { action } for what the panel does by itself and { error } when
 * the command cannot be used here. Any other command goes to the network as
 * typed, as in an IRC client (/whois, /oper, /list, /motd, /kill…).
 */
export function inputToLine(
  input: string,
  target: string | null,
): { line: string } | { action: "clear" } | { error: string } | null {
  const text = input.replace(/[\r\n]+/g, " ");
  if (!text.trim()) return null;
  if (!text.startsWith("/") || text.startsWith("//")) {
    if (!target) return { error: "no-target" };
    return { line: `PRIVMSG ${target} :${text.startsWith("//") ? text.slice(1) : text}` };
  }
  const [cmd, ...args] = text.slice(1).split(" ");
  const rest = args.join(" ");
  switch (cmd.toLowerCase()) {
    case "me":
      return target ? { line: `PRIVMSG ${target} :\x01ACTION ${rest}\x01` } : { error: "no-target" };
    case "msg":
    case "query": {
      const [to, ...m] = args;
      return to && m.length ? { line: `PRIVMSG ${to} :${m.join(" ")}` } : { error: "usage" };
    }
    case "notice": {
      const [to, ...m] = args;
      return to && m.length ? { line: `NOTICE ${to} :${m.join(" ")}` } : { error: "usage" };
    }
    case "join":
    case "j":
      return args[0] ? { line: `JOIN ${args[0]}${args[1] ? " " + args[1] : ""}` } : { error: "usage" };
    case "part":
    case "leave": {
      const chan = args[0] && isChannel(args[0]) ? args[0] : target;
      const why = args[0] && isChannel(args[0]) ? args.slice(1).join(" ") : rest;
      return chan ? { line: `PART ${chan}${why ? " :" + why : ""}` } : { error: "usage" };
    }
    case "topic":
      return target ? { line: rest ? `TOPIC ${target} :${rest}` : `TOPIC ${target}` } : { error: "no-target" };
    case "nick":
      return args[0] ? { line: `NICK ${args[0]}` } : { error: "usage" };
    case "away":
      return { line: rest ? `AWAY :${rest}` : "AWAY" };
    case "back":
      return { line: "AWAY" };
    case "mode":
      return { line: `MODE ${rest || target}` };
    case "op":
    case "deop":
    case "voice":
    case "devoice": {
      if (!target || !args[0]) return { error: "usage" };
      const m = { op: "+o", deop: "-o", voice: "+v", devoice: "-v" }[cmd.toLowerCase()]!;
      return { line: `MODE ${target} ${m} ${args[0]}` };
    }
    case "kick": {
      if (!target || !args[0]) return { error: "usage" };
      return { line: `KICK ${target} ${args[0]}${args.length > 1 ? " :" + args.slice(1).join(" ") : ""}` };
    }
    case "invite":
      return args[0] ? { line: `INVITE ${args[0]} ${args[1] ?? target ?? ""}`.trim() } : { error: "usage" };
    case "whois":
      return args[0] ? { line: `WHOIS ${args[0]}` } : { error: "usage" };
    case "names":
      return args[0] || target ? { line: `NAMES ${args[0] ?? target}` } : { error: "usage" };
    case "ctcp": {
      const [to, what, ...m] = args;
      if (!to || !what) return { error: "usage" };
      return { line: `PRIVMSG ${to} :\x01${what.toUpperCase()}${m.length ? " " + m.join(" ") : ""}\x01` };
    }
    case "ns":
    case "cs":
    case "ms":
    case "hs":
    case "bs": {
      if (!rest) return { error: "usage" };
      const bot = { ns: "NickServ", cs: "ChanServ", ms: "MemoServ", hs: "HostServ", bs: "BotServ" }[cmd.toLowerCase()]!;
      return { line: `PRIVMSG ${bot} :${rest}` };
    }
    case "quote":
    case "raw": {
      if (!rest.trim()) return { error: "usage" };
      const first = rest.trim().split(" ")[0].toUpperCase();
      return PANEL_BLOCKED.has(first) ? { error: "blocked" } : { line: rest.trim() };
    }
    case "clear":
      return { action: "clear" };
    default: {
      if (!/^[A-Za-z][A-Za-z0-9]*$/.test(cmd)) return { error: "usage" };
      if (PANEL_BLOCKED.has(cmd.toUpperCase())) return { error: "blocked" };
      return { line: rawLine(cmd, args) };
    }
  }
}

/** What the panel needs from RPL_ISUPPORT (005). */
export interface Isupport {
  /** Channel modes that give a status, highest first (PREFIX=(qaohv)~&@%+). */
  prefixModes: string;
  /** Their symbols, in the same order. */
  prefixSymbols: string;
  /** CHANMODES=A,B,C,D: A and B always take a parameter, C only when set. */
  chanmodes: [string, string, string, string];
}

export const DEFAULT_ISUPPORT: Isupport = {
  prefixModes: "qaohv",
  prefixSymbols: "~&@%+",
  chanmodes: ["beI", "k", "l", "imnpst"],
};

/** Updates `cur` with the tokens of one 005 line (params without the nick and the trailing text). */
export function parseIsupport(tokens: string[], cur: Isupport): Isupport {
  const next: Isupport = { ...cur, chanmodes: [...cur.chanmodes] as Isupport["chanmodes"] };
  for (const tok of tokens) {
    const m = /^PREFIX=\(([A-Za-z]+)\)(\S+)$/.exec(tok);
    if (m && m[1].length === m[2].length) {
      next.prefixModes = m[1];
      next.prefixSymbols = m[2];
    }
    if (tok.startsWith("CHANMODES=")) {
      const parts = tok.slice(10).split(",");
      if (parts.length >= 4) next.chanmodes = [parts[0], parts[1], parts[2], parts[3]];
    }
  }
  return next;
}

/** Splits a member entry (`@+nick`) into its status symbols and its nick. */
export function splitMember(entry: string, isup: Isupport): { symbols: string; nick: string } {
  let i = 0;
  while (i < entry.length && isup.prefixSymbols.includes(entry[i])) i++;
  return { symbols: entry.slice(0, i), nick: entry.slice(i) };
}

/** A status change in a channel MODE line: `nick` gains or loses `symbol`. */
export interface StatusChange {
  nick: string;
  symbol: string;
  add: boolean;
}

/**
 * The status changes (op, voice…) in a channel MODE line, e.g.
 * `+ov-b alice bob *!*@x`. Other modes are skipped with their parameters.
 */
export function statusChanges(modes: string, args: string[], isup: Isupport): StatusChange[] {
  const out: StatusChange[] = [];
  const [a, b, c] = isup.chanmodes;
  let add = true;
  let next = 0;
  for (const ch of modes) {
    if (ch === "+" || ch === "-") {
      add = ch === "+";
      continue;
    }
    const p = isup.prefixModes.indexOf(ch);
    if (p >= 0) {
      const nick = args[next++];
      if (nick) out.push({ nick, symbol: isup.prefixSymbols[p], add });
    } else if (a.includes(ch) || b.includes(ch) || (c.includes(ch) && add)) {
      next++;
    }
  }
  return out;
}

/** The status symbols after a change, kept in the network's order (highest first). */
export function applyStatus(symbols: string, change: StatusChange, isup: Isupport): string {
  const set = new Set(symbols);
  if (change.add) set.add(change.symbol);
  else set.delete(change.symbol);
  return [...isup.prefixSymbols].filter((s) => set.has(s)).join("");
}

/** What a member's own status lets them do in a channel. */
export function channelPowers(symbols: string, isup: Isupport): { op: boolean; halfop: boolean } {
  // Operators and anything above them (~ & @) can do everything; halfops (%) voice, kick and ban.
  const opAt = isup.prefixModes.indexOf("o");
  const halfAt = isup.prefixModes.indexOf("h");
  const rank = (s: string) => isup.prefixSymbols.indexOf(s);
  const best = Math.min(...[...symbols].map(rank).filter((r) => r >= 0), Infinity);
  const op = opAt >= 0 && best <= opAt;
  const halfop = op || (halfAt >= 0 && best <= halfAt);
  return { op, halfop };
}

/** The ban mask for a nick: `*!*@host` when the host is known, otherwise `nick!*@*`. */
export function banMask(nick: string, host?: string): string {
  return host && /^[^\s!@*]+$/.test(host) ? `*!*@${host}` : `${nick}!*@*`;
}

/** Is `s` usable as a nick or a reason on one IRC line (no spaces in a nick, no line breaks)? */
export function safeNick(s: string): boolean {
  return /^[^\s,*?!@:#&][^\s,*?!@]*$/.test(s);
}
