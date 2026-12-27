/** Safe, zero-dependency parser for release notes in HTML, Markdown, or plain text. */

export type NoteInline =
  | { type: "text"; text: string }
  | { type: "bold"; content: NoteInline[] }
  | { type: "italic"; content: NoteInline[] }
  | { type: "strike"; content: NoteInline[] }
  | { type: "code"; text: string }
  | { type: "link"; label: string; href: string }
  | { type: "break" };

export type NoteBlock =
  | { type: "heading"; level: 1 | 2 | 3; content: NoteInline[] }
  | { type: "paragraph"; content: NoteInline[] }
  | { type: "list"; ordered: boolean; items: NoteInline[][] }
  | { type: "quote"; content: NoteInline[] }
  | { type: "code"; text: string }
  | { type: "divider" };

const HTML_TAG_RE =
  /<\/?(?:h[1-6]|p|ul|ol|li|br|div|section|article|blockquote|pre|code|strong|b|em|i|a|hr|table|tr|td|th|details|summary|span)\b[^>]*>/i;
const ESCAPED_HTML_RE =
  /&lt;\/?(?:h[1-6]|p|ul|ol|li|br|div|blockquote|pre|code|strong|b|em|i|a|hr)\b[^&]*&gt;/i;
const SKIP_TAGS = new Set([
  "SCRIPT",
  "STYLE",
  "NOSCRIPT",
  "IFRAME",
  "OBJECT",
  "EMBED",
  "HEAD",
  "META",
  "LINK",
  "TITLE",
]);

const NAMED_ENTITIES: Record<string, string> = {
  amp: "&",
  lt: "<",
  gt: ">",
  quot: '"',
  apos: "'",
  nbsp: " ",
  mdash: "—",
  ndash: "–",
  bull: "•",
  hellip: "…",
  copy: "©",
  reg: "®",
  trade: "™",
};

/** Decodes common named and numeric HTML entities. */
export function decodeHtmlEntities(input: string): string {
  return input.replace(/&(#x[0-9a-f]+|#[0-9]+|[a-z]+);/gi, (match, body: string) => {
    const lower = body.toLowerCase();
    if (lower.startsWith("#x")) {
      const code = Number.parseInt(lower.slice(2), 16);
      return Number.isFinite(code) && code > 0 && code <= 0x10ffff
        ? String.fromCodePoint(code)
        : match;
    }
    if (lower.startsWith("#")) {
      const code = Number.parseInt(lower.slice(1), 10);
      return Number.isFinite(code) && code > 0 && code <= 0x10ffff
        ? String.fromCodePoint(code)
        : match;
    }
    return NAMED_ENTITIES[lower] ?? match;
  });
}

/** Validates that a URL uses http(s) before turning it into a clickable link. */
function safeHref(raw: string | null | undefined): string | null {
  if (!raw) return null;
  const trimmed = raw.trim();
  if (!/^https?:\/\//i.test(trimmed)) return null;
  try {
    const parsed = new URL(trimmed);
    return parsed.protocol === "http:" || parsed.protocol === "https:" ? parsed.href : null;
  } catch {
    return null;
  }
}

/** Collapses redundant whitespace inside inline text while preserving single spaces. */
function cleanText(text: string): string {
  return text.replace(/\r\n?/g, "\n").replace(/[ \t\n]+/g, " ");
}

/** Trims leading/trailing whitespace-only inline tokens. */
function trimInlines(inlines: NoteInline[]): NoteInline[] {
  const out = [...inlines];
  while (out.length > 0) {
    const first = out[0]!;
    if (first.type === "break") {
      out.shift();
    } else if (first.type === "text") {
      const trimmed = first.text.replace(/^\s+/, "");
      if (trimmed === "") {
        out.shift();
      } else {
        out[0] = { type: "text", text: trimmed };
        break;
      }
    } else {
      break;
    }
  }
  while (out.length > 0) {
    const last = out[out.length - 1]!;
    if (last.type === "break") {
      out.pop();
    } else if (last.type === "text") {
      const trimmed = last.text.replace(/\s+$/, "");
      if (trimmed === "") {
        out.pop();
      } else {
        out[out.length - 1] = { type: "text", text: trimmed };
        break;
      }
    } else {
      break;
    }
  }
  return out;
}

/** Splits a plain text segment into text and clickable http(s) autolinks. */
function linkifyText(text: string): NoteInline[] {
  const result: NoteInline[] = [];
  const urlRe = /https?:\/\/[^\s<>()]+/gi;
  let lastIndex = 0;
  for (const match of text.matchAll(urlRe)) {
    const start = match.index ?? 0;
    if (start > lastIndex) {
      result.push({ type: "text", text: text.slice(lastIndex, start) });
    }
    let rawUrl = match[0];
    let trailing = "";
    while (/[.,;:!?)\]]$/.test(rawUrl)) {
      trailing = rawUrl.slice(-1) + trailing;
      rawUrl = rawUrl.slice(0, -1);
    }
    const href = safeHref(rawUrl);
    if (href) {
      result.push({ type: "link", label: rawUrl, href });
    } else {
      result.push({ type: "text", text: rawUrl });
    }
    if (trailing) {
      result.push({ type: "text", text: trailing });
    }
    lastIndex = start + match[0].length;
  }
  if (lastIndex < text.length) {
    result.push({ type: "text", text: text.slice(lastIndex) });
  }
  return result;
}

/** Parses inline Markdown formatting (code, links, bold, italic, strike, bare URLs). */
export function parseInlineMarkdown(input: string): NoteInline[] {
  const tokens: NoteInline[] = [];
  const pattern =
    /(`[^`\n]+`)|(\[([^\]\n]+)\]\(((?:[^()\s]|\([^()\s]*\))+)\))|(\*\*([^*\n]+)\*\*|__([^_\n]+)__)|(~~([^~\n]+)~~)|(\*([^*\n]+)\*)/g;
  let lastIndex = 0;
  for (const match of input.matchAll(pattern)) {
    const start = match.index ?? 0;
    if (start > lastIndex) {
      tokens.push(...linkifyText(input.slice(lastIndex, start)));
    }
    if (match[1]) {
      tokens.push({ type: "code", text: match[1].slice(1, -1) });
    } else if (match[2] && match[3] && match[4]) {
      const href = safeHref(match[4]);
      if (href) {
        tokens.push({ type: "link", label: match[3], href });
      } else {
        tokens.push({ type: "text", text: match[3] });
      }
    } else if (match[5]) {
      const inner = match[6] ?? match[7] ?? "";
      tokens.push({ type: "bold", content: parseInlineMarkdown(inner) });
    } else if (match[8] && match[9]) {
      tokens.push({ type: "strike", content: parseInlineMarkdown(match[9]) });
    } else if (match[10] && match[11]) {
      tokens.push({ type: "italic", content: parseInlineMarkdown(match[11]) });
    }
    lastIndex = start + match[0].length;
  }
  if (lastIndex < input.length) {
    tokens.push(...linkifyText(input.slice(lastIndex)));
  }
  return tokens;
}

/** Strips HTML comments repeatedly so nested or split comment tokens cannot survive. */
function stripHtmlComments(input: string): string {
  let current = input;
  for (;;) {
    const start = current.indexOf("<!--");
    if (start === -1) return current;
    const end = current.indexOf("-->", start + 4);
    if (end === -1) return current;
    current = current.slice(0, start) + current.slice(end + 3);
  }
}

/** Parses Markdown and plain text release notes into structured blocks. */
function parseMarkdownBlocks(raw: string): NoteBlock[] {
  const cleaned = decodeHtmlEntities(stripHtmlComments(raw)).replace(/\r\n?/g, "\n");
  const lines = cleaned.split("\n");
  const blocks: NoteBlock[] = [];
  let index = 0;

  while (index < lines.length) {
    const line = lines[index]!;
    const trimmed = line.trim();
    if (trimmed === "") {
      index += 1;
      continue;
    }

    if (trimmed.startsWith("```")) {
      const codeLines: string[] = [];
      index += 1;
      while (index < lines.length && !lines[index]!.trim().startsWith("```")) {
        codeLines.push(lines[index]!);
        index += 1;
      }
      if (index < lines.length) index += 1;
      blocks.push({ type: "code", text: codeLines.join("\n") });
      continue;
    }

    const heading = trimmed.match(/^(#{1,6})\s+(.+?)\s*#*$/);
    if (heading) {
      const level = Math.min(3, heading[1]!.length) as 1 | 2 | 3;
      blocks.push({ type: "heading", level, content: parseInlineMarkdown(heading[2]!) });
      index += 1;
      continue;
    }

    if (/^([-*_])\1{2,}$/.test(trimmed)) {
      blocks.push({ type: "divider" });
      index += 1;
      continue;
    }

    if (trimmed.startsWith(">")) {
      const quoteLines: string[] = [];
      while (index < lines.length && lines[index]!.trim().startsWith(">")) {
        quoteLines.push(lines[index]!.trim().replace(/^>\s?/, ""));
        index += 1;
      }
      blocks.push({ type: "quote", content: parseInlineMarkdown(quoteLines.join(" ")) });
      continue;
    }

    const bulletMatch = line.match(/^\s*(?:[-*+•·])\s+(.*)$/);
    if (bulletMatch) {
      const items: NoteInline[][] = [];
      while (index < lines.length) {
        const m = lines[index]!.match(/^\s*(?:[-*+•·])\s+(.*)$/);
        if (!m) break;
        const itemText = m[1]!
          .replace(/^\[x\]\s+/i, "✓ ")
          .replace(/^\[ \]\s+/, "☐ ");
        items.push(parseInlineMarkdown(itemText.trim()));
        index += 1;
      }
      blocks.push({ type: "list", ordered: false, items });
      continue;
    }

    const orderedMatch = line.match(/^\s*\d+[.)]\s+(.*)$/);
    if (orderedMatch) {
      const items: NoteInline[][] = [];
      while (index < lines.length) {
        const m = lines[index]!.match(/^\s*\d+[.)]\s+(.*)$/);
        if (!m) break;
        items.push(parseInlineMarkdown(m[1]!.trim()));
        index += 1;
      }
      blocks.push({ type: "list", ordered: true, items });
      continue;
    }

    const paraLines: string[] = [];
    while (index < lines.length) {
      const current = lines[index]!;
      const currentTrimmed = current.trim();
      if (
        currentTrimmed === "" ||
        currentTrimmed.startsWith("```") ||
        currentTrimmed.startsWith(">") ||
        /^(#{1,6})\s+/.test(currentTrimmed) ||
        /^([-*_])\1{2,}$/.test(currentTrimmed) ||
        /^\s*(?:[-*+•·])\s+/.test(current) ||
        /^\s*\d+[.)]\s+/.test(current)
      ) {
        break;
      }
      paraLines.push(currentTrimmed);
      index += 1;
    }
    const content: NoteInline[] = [];
    for (let i = 0; i < paraLines.length; i += 1) {
      if (i > 0) content.push({ type: "break" });
      content.push(...parseInlineMarkdown(paraLines[i]!));
    }
    blocks.push({ type: "paragraph", content: trimInlines(content) });
  }

  return blocks;
}

/** Extracts inline tokens from an HTML node subtree. */
function htmlNodesToInlines(nodes: Iterable<Node>): NoteInline[] {
  const out: NoteInline[] = [];
  for (const node of nodes) {
    if (node.nodeType === 3) {
      const cleaned = cleanText(node.textContent ?? "");
      if (cleaned) out.push(...linkifyText(cleaned));
      continue;
    }
    if (node.nodeType !== 1) continue;
    const el = node as Element;
    const tag = el.tagName.toUpperCase();
    if (SKIP_TAGS.has(tag)) continue;
    if (tag === "BR") {
      out.push({ type: "break" });
    } else if (tag === "STRONG" || tag === "B") {
      const inner = htmlNodesToInlines(Array.from(el.childNodes));
      if (inner.length > 0) out.push({ type: "bold", content: inner });
    } else if (tag === "EM" || tag === "I") {
      const inner = htmlNodesToInlines(Array.from(el.childNodes));
      if (inner.length > 0) out.push({ type: "italic", content: inner });
    } else if (tag === "DEL" || tag === "S" || tag === "STRIKE") {
      const inner = htmlNodesToInlines(Array.from(el.childNodes));
      if (inner.length > 0) out.push({ type: "strike", content: inner });
    } else if (tag === "CODE" || tag === "KBD") {
      const text = (el.textContent ?? "").trim();
      if (text) out.push({ type: "code", text });
    } else if (tag === "A") {
      const label = cleanText(el.textContent ?? "").trim();
      const href = safeHref(el.getAttribute("href"));
      if (href) {
        out.push({ type: "link", label: label || href, href });
      } else if (label) {
        out.push({ type: "text", text: label });
      }
    } else if (tag === "IMG") {
      const alt = (el.getAttribute("alt") ?? "").trim();
      if (alt) out.push({ type: "text", text: alt });
    } else {
      out.push(...htmlNodesToInlines(Array.from(el.childNodes)));
    }
  }
  return out;
}

/** Collects list items from a `<ul>` or `<ol>`, flattening nested sublists cleanly. */
function htmlListItems(listEl: Element): NoteInline[][] {
  const items: NoteInline[][] = [];
  for (const child of Array.from(listEl.children)) {
    const tag = child.tagName.toUpperCase();
    if (tag !== "LI") continue;
    const directNodes: Node[] = [];
    const nestedLists: Element[] = [];
    for (const part of Array.from(child.childNodes)) {
      if (part.nodeType === 1) {
        const partTag = (part as Element).tagName.toUpperCase();
        if (partTag === "UL" || partTag === "OL") {
          nestedLists.push(part as Element);
          continue;
        }
      }
      directNodes.push(part);
    }
    const content = trimInlines(htmlNodesToInlines(directNodes));
    if (content.length > 0) items.push(content);
    for (const nested of nestedLists) {
      items.push(...htmlListItems(nested));
    }
  }
  return items;
}

/** Walks HTML block nodes into structured `NoteBlock[]`. */
function htmlNodesToBlocks(nodes: Iterable<Node>, blocks: NoteBlock[]) {
  let pendingInline: Node[] = [];
  const flushInline = () => {
    if (pendingInline.length === 0) return;
    const content = trimInlines(htmlNodesToInlines(pendingInline));
    pendingInline = [];
    if (content.length > 0) {
      blocks.push({ type: "paragraph", content });
    }
  };

  for (const node of nodes) {
    if (node.nodeType !== 1) {
      pendingInline.push(node);
      continue;
    }
    const el = node as Element;
    const tag = el.tagName.toUpperCase();
    if (SKIP_TAGS.has(tag)) continue;

    if (/^H[1-6]$/.test(tag)) {
      flushInline();
      const rawLevel = Number.parseInt(tag.slice(1), 10);
      const level = Math.min(3, Math.max(1, rawLevel)) as 1 | 2 | 3;
      const content = trimInlines(htmlNodesToInlines(Array.from(el.childNodes)));
      if (content.length > 0) blocks.push({ type: "heading", level, content });
    } else if (tag === "UL" || tag === "OL") {
      flushInline();
      const items = htmlListItems(el);
      if (items.length > 0) blocks.push({ type: "list", ordered: tag === "OL", items });
    } else if (tag === "PRE") {
      flushInline();
      const text = (el.textContent ?? "").replace(/\r\n?/g, "\n").trim();
      if (text) blocks.push({ type: "code", text });
    } else if (tag === "BLOCKQUOTE") {
      flushInline();
      const content = trimInlines(htmlNodesToInlines(Array.from(el.childNodes)));
      if (content.length > 0) blocks.push({ type: "quote", content });
    } else if (tag === "HR") {
      flushInline();
      blocks.push({ type: "divider" });
    } else if (
      tag === "P" ||
      tag === "DIV" ||
      tag === "SECTION" ||
      tag === "ARTICLE" ||
      tag === "DETAILS" ||
      tag === "SUMMARY" ||
      tag === "TR"
    ) {
      flushInline();
      htmlNodesToBlocks(Array.from(el.childNodes), blocks);
    } else if (tag === "TABLE" || tag === "TBODY" || tag === "THEAD") {
      flushInline();
      htmlNodesToBlocks(Array.from(el.childNodes), blocks);
    } else {
      pendingInline.push(node);
    }
  }
  flushInline();
}

/** Parses release notes in HTML, escaped HTML, Markdown, or plain text into safe blocks. */
export function parseReleaseNotes(raw: string): NoteBlock[] {
  const trimmed = raw.trim();
  if (!trimmed) return [];

  const normalized =
    !HTML_TAG_RE.test(trimmed) && ESCAPED_HTML_RE.test(trimmed)
      ? decodeHtmlEntities(trimmed)
      : trimmed;

  if (HTML_TAG_RE.test(normalized) && typeof DOMParser !== "undefined") {
    const doc = new DOMParser().parseFromString(normalized, "text/html");
    const blocks: NoteBlock[] = [];
    htmlNodesToBlocks(Array.from(doc.body.childNodes), blocks);
    if (blocks.length > 0) return blocks;
  }

  return parseMarkdownBlocks(normalized);
}
