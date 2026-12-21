// Release notes from GitHub (Markdown) turned into simple blocks the panel
// draws itself: headings, paragraphs, lists, code and rules. No HTML from
// the notes ever reaches the page, and links are kept only for http(s).
//
// The notes of a release also explain how to install from scratch, how to
// update by hand and how to check the download; the panel shows its own
// update command, so those sections are left out. Since 1.1.8 the notes are
// in English and, after the line `<!-- xbnc:es -->`, in Spanish: the panel
// shows the part in the user's language.

export type Inline =
  | { kind: "text"; text: string }
  | { kind: "bold"; text: string }
  | { kind: "code"; text: string }
  | { kind: "link"; text: string; href: string };

export type Block =
  | { kind: "heading"; level: number; text: Inline[] }
  | { kind: "para"; text: Inline[] }
  | { kind: "list"; items: Inline[][] }
  | { kind: "code"; text: string }
  | { kind: "rule" };

/** Titles of the sections about installing, updating by hand and checking
 * the download, in English and Spanish. */
const INSTALL =
  /^(installation|install|installing|instalaci[oó]n|instalar|updating from an earlier version|updating|actualizar desde una versi[oó]n anterior|actualizar|checking the download|comprobar la descarga)$/i;

/** Where the Spanish part of the notes starts. */
export const SPANISH_MARK = "<!-- xbnc:es -->";

/** The part of the notes in `lang`: the Spanish part for Spanish, the
 * English one for any other language. Notes without the mark are kept whole. */
export function notesFor(md: string, lang: string): string {
  const at = md.indexOf(SPANISH_MARK);
  if (at < 0) return md;
  const es = lang.toLowerCase().split(/[-_]/)[0] === "es";
  return es ? md.slice(at + SPANISH_MARK.length) : md.slice(0, at);
}

/** The title of a line that opens a section: "## Title" or "**Title**". */
function sectionTitle(line: string): string | null {
  const h = /^#{1,6}\s+(.+?)\s*#*\s*$/.exec(line);
  if (h) return h[1].replace(/\*\*/g, "").trim();
  const b = /^\*\*([^*]+)\*\*:?\s*$/.exec(line);
  return b ? b[1].trim() : null;
}

/** "**bold**, `code` and [links](https://…)". */
export function parseInline(s: string): Inline[] {
  const out: Inline[] = [];
  const re = /\*\*([^*]+)\*\*|`([^`]+)`|\[([^\]]+)\]\(([^)\s]+)\)/g;
  let last = 0;
  for (let m = re.exec(s); m; m = re.exec(s)) {
    if (m.index > last) out.push({ kind: "text", text: s.slice(last, m.index) });
    if (m[1] !== undefined) out.push({ kind: "bold", text: m[1] });
    else if (m[2] !== undefined) out.push({ kind: "code", text: m[2] });
    else if (/^https?:\/\//i.test(m[4])) out.push({ kind: "link", text: m[3], href: m[4] });
    else out.push({ kind: "text", text: m[3] });
    last = re.lastIndex;
  }
  if (last < s.length) out.push({ kind: "text", text: s.slice(last) });
  return out;
}

export function parseNotes(md: string): Block[] {
  const lines = md.replace(/\r\n?/g, "\n").split("\n");
  const blocks: Block[] = [];
  let para: string[] = [];
  let list: Inline[][] | null = null;
  let skipping = false;
  const flush = () => {
    if (para.length) blocks.push({ kind: "para", text: parseInline(para.join(" ")) });
    para = [];
    if (list) blocks.push({ kind: "list", items: list });
    list = null;
  };
  for (let i = 0; i < lines.length; i++) {
    const raw = lines[i];
    const line = raw.trim();
    // Code blocks, kept as they are (and skipped with their section).
    if (line.startsWith("```")) {
      const code: string[] = [];
      for (i++; i < lines.length && !lines[i].trim().startsWith("```"); i++) code.push(lines[i]);
      if (!skipping) {
        flush();
        blocks.push({ kind: "code", text: code.join("\n") });
      }
      continue;
    }
    // The heading that GitHub shows above the Spanish part.
    if (/^#{1,6}\s+español\s*$/i.test(line)) continue;
    const title = sectionTitle(line);
    if (title !== null) {
      flush();
      skipping = INSTALL.test(title);
      if (skipping) {
        // A rule just before the installation section goes with it.
        if (blocks.length && blocks[blocks.length - 1].kind === "rule") blocks.pop();
        continue;
      }
      const level = line.startsWith("#") ? Math.min(line.indexOf(" "), 6) : 4;
      blocks.push({ kind: "heading", level, text: parseInline(title) });
      continue;
    }
    if (/^(-{3,}|\*{3,}|_{3,})$/.test(line)) {
      // A rule ends a skipped section too.
      flush();
      skipping = false;
      blocks.push({ kind: "rule" });
      continue;
    }
    if (skipping) continue;
    if (!line) {
      flush();
      continue;
    }
    const item = /^[-*+]\s+(.*)$/.exec(line);
    if (item) {
      if (para.length) {
        blocks.push({ kind: "para", text: parseInline(para.join(" ")) });
        para = [];
      }
      (list ??= []).push(parseInline(item[1]));
      continue;
    }
    if (list && /^\s{2,}\S/.test(raw)) {
      // The continuation of a list item.
      const last = list[list.length - 1];
      last.push({ kind: "text", text: " " }, ...parseInline(line));
      continue;
    }
    if (list) {
      blocks.push({ kind: "list", items: list });
      list = null;
    }
    para.push(line);
  }
  flush();
  // No rule left at the very start or end.
  while (blocks.length && blocks[0].kind === "rule") blocks.shift();
  while (blocks.length && blocks[blocks.length - 1].kind === "rule") blocks.pop();
  return blocks;
}

/** How xBNC was installed (`install_kind` of `/updates`). */
export type InstallKind = "deb" | "rpm" | "script" | "docker" | "other";

/** The command that updates this installation to `v`. */
export function updateCommand(kind: InstallKind, v: string): string | null {
  switch (kind) {
    case "deb":
      return `sudo apt install ./xbnc_${v}_*.deb`;
    case "rpm":
      return `sudo dnf install ./xbnc-${v}-*.rpm`;
    case "script":
      return `unzip -o xbnc-${v}.zip && cd xbnc\nsudo ./scripts/update.sh`;
    case "docker":
      return `unzip -o xbnc-${v}.zip && cd xbnc\ndocker compose up -d --build`;
    default:
      return null;
  }
}

