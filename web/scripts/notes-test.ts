// Unit tests for the release notes shown in Settings → Updates.
// Run: node --experimental-strip-types scripts/notes-test.ts
import assert from "node:assert/strict";
import { notesFor, parseInline, parseNotes, updateCommand } from "../src/lib/notes.ts";

let n = 0;
const test = (name: string, fn: () => void) => {
  fn();
  n++;
  console.log(`ok - ${name}`);
};

const RELEASE = `## [1.1.7] - 2026-12-16

A security release: it fixes the points of an outside review.

### Security

- **Internal addresses.** Only for \`administrators\`.
- Sign-in limits per [account](https://xbnc.org/wiki/#security)
  and per IPv6 /64.

### Changed

- An administrator can connect it, or turn on \`[limits] private_networks = true\`.

---

**Installation**

\`\`\`bash
unzip xbnc-1.1.7.zip && cd xbnc
sudo ./scripts/install.sh
\`\`\`

Nothing has to be installed first.
`;

test("headings, lists, bold, code and links", () => {
  const b = parseNotes(RELEASE);
  assert.deepEqual(b[0], { kind: "heading", level: 2, text: [{ kind: "text", text: "[1.1.7] - 2026-12-16" }] });
  assert.equal(b[1].kind, "para");
  assert.deepEqual(b[2], { kind: "heading", level: 3, text: [{ kind: "text", text: "Security" }] });
  assert.equal(b[3].kind, "list");
  if (b[3].kind !== "list") throw new Error();
  assert.equal(b[3].items.length, 2);
  assert.deepEqual(b[3].items[0], [
    { kind: "bold", text: "Internal addresses." },
    { kind: "text", text: " Only for " },
    { kind: "code", text: "administrators" },
    { kind: "text", text: "." },
  ]);
  // A continuation line joins its item.
  assert.deepEqual(b[3].items[1].at(-1), { kind: "text", text: "and per IPv6 /64." });
  assert.ok(b[3].items[1].some((i) => i.kind === "link" && i.href === "https://xbnc.org/wiki/#security"));
});

test("the installation section and its rule are left out", () => {
  const b = parseNotes(RELEASE);
  const text = JSON.stringify(b);
  assert.ok(!text.includes("install.sh"), text);
  assert.ok(!text.includes("Installation"), text);
  assert.ok(!text.includes("Nothing has to be installed"), text);
  assert.notEqual(b.at(-1)?.kind, "rule");
  // In Spanish and as a heading too; what follows another heading stays.
  const es = parseNotes("Cambios.\n\n## Instalación\n\nsudo ./scripts/install.sh\n\n## Notas\n\nHola.");
  assert.deepEqual(
    es.map((x) => x.kind),
    ["para", "heading", "para"],
  );
});

test("only http(s) links, no HTML", () => {
  assert.deepEqual(parseInline("[x](javascript:alert(1))"), [{ kind: "text", text: "x" }, { kind: "text", text: ")" }]);
  assert.deepEqual(parseInline("<img src=x onerror=alert(1)>"), [{ kind: "text", text: "<img src=x onerror=alert(1)>" }]);
  assert.deepEqual(parseInline("see [docs](http://example.org/a)"), [
    { kind: "text", text: "see " },
    { kind: "link", text: "docs", href: "http://example.org/a" },
  ]);
});

test("code blocks keep their lines", () => {
  const b = parseNotes("Before\n\n```\na  b\n  c\n```\nAfter");
  assert.deepEqual(b[1], { kind: "code", text: "a  b\n  c" });
  assert.equal(b[2].kind, "para");
});

test("the update command matches the installation", () => {
  assert.equal(updateCommand("script", "1.1.8"), "unzip -o xbnc-1.1.8.zip && cd xbnc\nsudo ./scripts/update.sh");
  assert.equal(updateCommand("deb", "1.1.8"), "sudo apt install ./xbnc_1.1.8_*.deb");
  assert.equal(updateCommand("rpm", "1.1.8"), "sudo dnf install ./xbnc-1.1.8-*.rpm");
  assert.equal(updateCommand("docker", "1.1.8"), "unzip -o xbnc-1.1.8.zip && cd xbnc\ndocker compose up -d --build");
  assert.equal(updateCommand("other", "1.1.8"), null);
});

// The shape packaging/release-notes.sh writes (1.1.8 and later).
const BOTH = `## [1.1.8] - 2026-12-20

Connections that try every address.

### Fixed

- A server with several addresses.

---

**Installation**

\`\`\`bash
unzip xbnc-1.1.8.zip && cd xbnc
sudo ./scripts/install.sh
\`\`\`

**Updating from an earlier version**

\`\`\`bash
unzip xbnc-1.1.8.zip && cd xbnc
sudo ./scripts/update.sh
\`\`\`

**Checking the download**

\`\`\`bash
sha256sum -c SHA256SUMS --ignore-missing
\`\`\`

<!-- xbnc:es -->

## Español

## [1.1.8] - 2026-12-20

Conexiones que prueban todas las direcciones.

---

**Instalación**

\`\`\`bash
sudo ./scripts/install.sh
\`\`\`

**Actualizar desde una versión anterior**

\`\`\`bash
sudo ./scripts/update.sh
\`\`\`

**Comprobar la descarga**

\`\`\`bash
sha256sum -c SHA256SUMS --ignore-missing
\`\`\`
`;

test("each language sees its own part, without the install and update sections", () => {
  for (const [lang, first, other] of [
    ["en", "Connections that try every address.", "Conexiones"],
    ["en-GB", "Connections that try every address.", "Conexiones"],
    ["de", "Connections that try every address.", "Conexiones"],
    ["es", "Conexiones que prueban todas las direcciones.", "Connections"],
    ["es-AR", "Conexiones que prueban todas las direcciones.", "Connections"],
  ]) {
    const b = parseNotes(notesFor(BOTH, lang));
    const text = JSON.stringify(b);
    assert.equal(b[0].kind, "heading", lang);
    assert.deepEqual(b[1], { kind: "para", text: [{ kind: "text", text: first }] }, lang);
    for (const gone of [other, "install.sh", "update.sh", "SHA256SUMS", "Español", "xbnc:es", "Installation", "Instalación"]) {
      assert.ok(!text.includes(gone), `${lang}: ${gone} in ${text}`);
    }
    assert.notEqual(b.at(-1)?.kind, "rule", lang);
  }
  // Notes of older releases have no Spanish part: kept whole.
  assert.equal(notesFor("Only English.", "es"), "Only English.");
});

console.log(`${n} tests passed`);
