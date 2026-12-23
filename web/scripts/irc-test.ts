// Unit tests for the IRC helpers of the panel chat.
// Run: node --experimental-strip-types scripts/irc-test.ts
import assert from "node:assert/strict";
import {
  DEFAULT_ISUPPORT as D,
  applyStatus,
  banMask,
  channelPowers,
  inputToLine,
  parseIrc,
  parseIsupport,
  safeNick,
  splitMember,
  statusChanges,
} from "../src/lib/irc.ts";

let n = 0;
const test = (name: string, fn: () => void) => {
  fn();
  n++;
  console.log(`ok - ${name}`);
};

test("005 PREFIX and CHANMODES", () => {
  const i = parseIsupport(["CHANTYPES=#", "PREFIX=(ov)@+", "CHANMODES=b,k,l,imnpstr"], D);
  assert.equal(i.prefixModes, "ov");
  assert.equal(i.prefixSymbols, "@+");
  assert.deepEqual(i.chanmodes, ["b", "k", "l", "imnpstr"]);
  assert.equal(D.prefixModes, "qaohv", "the default is not changed");
  assert.equal(parseIsupport(["PREFIX=(ov)@"], D).prefixModes, "qaohv", "mismatched PREFIX ignored");
});

test("split member entries", () => {
  assert.deepEqual(splitMember("@+alice", D), { symbols: "@+", nick: "alice" });
  assert.deepEqual(splitMember("bob", D), { symbols: "", nick: "bob" });
});

test("status changes skip other modes and their parameters", () => {
  assert.deepEqual(statusChanges("+ov-b+l", ["alice", "bob", "*!*@x", "50"], D), [
    { nick: "alice", symbol: "@", add: true },
    { nick: "bob", symbol: "+", add: true },
  ]);
  assert.deepEqual(statusChanges("-l+k-o", ["key", "carol"], D), [{ nick: "carol", symbol: "@", add: false }]);
  assert.deepEqual(statusChanges("+nt", [], D), []);
  assert.deepEqual(statusChanges("+o", [], D), [], "missing nick");
});

test("apply status keeps the network order", () => {
  assert.equal(applyStatus("+", { nick: "a", symbol: "@", add: true }, D), "@+");
  assert.equal(applyStatus("@+", { nick: "a", symbol: "@", add: false }, D), "+");
  assert.equal(applyStatus("", { nick: "a", symbol: "+", add: false }, D), "");
});

test("channel powers", () => {
  assert.deepEqual(channelPowers("@", D), { op: true, halfop: true });
  assert.deepEqual(channelPowers("~", D), { op: true, halfop: true });
  assert.deepEqual(channelPowers("%+", D), { op: false, halfop: true });
  assert.deepEqual(channelPowers("+", D), { op: false, halfop: false });
  assert.deepEqual(channelPowers("", D), { op: false, halfop: false });
  const ov = parseIsupport(["PREFIX=(ov)@+"], D);
  assert.deepEqual(channelPowers("+", ov), { op: false, halfop: false });
  assert.deepEqual(channelPowers("@", ov), { op: true, halfop: true });
});

test("ban masks", () => {
  assert.equal(banMask("alice", "host.example.org"), "*!*@host.example.org");
  assert.equal(banMask("alice"), "alice!*@*");
  assert.equal(banMask("alice", "bad host"), "alice!*@*");
});

test("safe nicks", () => {
  assert.ok(safeNick("alice"));
  assert.ok(safeNick("[x]_y^"));
  assert.ok(!safeNick("a b"));
  assert.ok(!safeNick(":evil"));
  assert.ok(!safeNick("#chan"));
  assert.ok(!safeNick("a\r\nQUIT"));
  assert.ok(!safeNick(""));
});

test("any command goes to the network, as in a client", () => {
  const l = (s: string, t: string | null = "#xbnc") => inputToLine(s, t);
  assert.deepEqual(l("/whois bob"), { line: "WHOIS bob" });
  assert.deepEqual(l("/oper y2k secret"), { line: "OPER y2k secret" });
  assert.deepEqual(l("/list"), { line: "LIST" });
  assert.deepEqual(l("/motd"), { line: "MOTD" });
  assert.deepEqual(l("/whowas bob"), { line: "WHOWAS bob" });
  assert.deepEqual(l("/kill bob flooding the network"), { line: "KILL bob :flooding the network" });
  assert.deepEqual(l("/kill bob :already a trailing"), { line: "KILL bob :already a trailing" });
  assert.deepEqual(l("/wallops hello opers"), { line: "WALLOPS :hello opers" });
  assert.deepEqual(l("/quote PRIVMSG #a :raw"), { line: "PRIVMSG #a :raw" });
  assert.deepEqual(l("/ns identify secret"), { line: "PRIVMSG NickServ :identify secret" });
  assert.deepEqual(l("/ctcp bob version"), { line: "PRIVMSG bob :\x01VERSION\x01" });
  assert.deepEqual(l("/names"), { line: "NAMES #xbnc" });
  assert.deepEqual(l("/clear"), { action: "clear" });
  // The connection itself is not the panel's to touch.
  assert.deepEqual(l("/quit bye"), { error: "blocked" });
  assert.deepEqual(l("/quote QUIT :bye"), { error: "blocked" });
  assert.deepEqual(l("/pass x"), { error: "blocked" });
  assert.deepEqual(l("/ca$p"), { error: "usage" });
  // What already worked stays the same.
  assert.deepEqual(l("hello"), { line: "PRIVMSG #xbnc :hello" });
  assert.deepEqual(l("/me waves"), { line: "PRIVMSG #xbnc :\x01ACTION waves\x01" });
  assert.deepEqual(l("/op bob"), { line: "MODE #xbnc +o bob" });
});

test("tags from the server cannot touch object prototypes", () => {
  const m = parseIrc("@__proto__=x;constructor=y;prototype=z;time=2026-12-21T10:00:00.000Z;msgid=x7;+draft/reply=x1;a=b\\sc\\:d :alice!a@h PRIVMSG #xbnc :hola");
  assert.ok(m);
  assert.ok(m.tags instanceof Map, "tags are a Map");
  assert.equal(m.tags.get("time"), "2026-12-21T10:00:00.000Z");
  assert.equal(m.tags.get("msgid"), "x7");
  assert.equal(m.tags.get("+draft/reply"), "x1");
  assert.equal(m.tags.get("__proto__"), "x");
  assert.equal(m.tags.get("a"), "b c;d", "escapes are undone");
  assert.equal(({} as Record<string, unknown>).x, undefined, "Object.prototype is untouched");
  assert.equal(Object.getPrototypeOf({}), Object.prototype);
  assert.equal(parseIrc(":bob!b@h PRIVMSG #xbnc :hi")?.tags.size, 0);
});

console.log(`${n} passed, 0 failed`);
