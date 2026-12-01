// Unit tests for the IRC helpers of the panel chat.
// Run: node --experimental-strip-types scripts/irc-test.ts
import assert from "node:assert/strict";
import {
  DEFAULT_ISUPPORT as D,
  applyStatus,
  banMask,
  channelPowers,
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

console.log(`${n} passed, 0 failed`);
