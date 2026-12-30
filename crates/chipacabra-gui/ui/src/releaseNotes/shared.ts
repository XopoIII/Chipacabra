import type { NoteInline } from "./types";

export const HTML_TAG_RE =
  /<\/?(?:h[1-6]|p|ul|ol|li|br|div|section|article|blockquote|pre|code|strong|b|em|i|a|hr|table|tr|td|th|details|summary|span)\b[^>]*>/iu;
export const ESCAPED_HTML_RE =
  /&lt;\/?(?:h[1-6]|p|ul|ol|li|br|div|blockquote|pre|code|strong|b|em|i|a|hr)\b[^&]*&gt;/iu;
export const SKIP_TAGS = new Set([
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
  return input.replaceAll(/&(#x[0-9a-f]+|#[0-9]+|[a-z]+);/giu, (match, body: string) => {
    const lower = body.toLowerCase();
    if (lower.startsWith("#x")) {
      const code = Number.parseInt(lower.slice(2), 16);
      return Number.isFinite(code) && code > 0 && code <= 0x10ffff
        ? String.fromCodePoint(code)
        : match;
    }
    if (lower.startsWith("#")) {
      const code = Math.trunc(Number(lower.slice(1)));
      return Number.isFinite(code) && code > 0 && code <= 0x10ffff
        ? String.fromCodePoint(code)
        : match;
    }
    return NAMED_ENTITIES[lower] ?? match;
  });
}

/** Validates that a URL uses http(s) before turning it into a clickable link. */
export function safeHref(raw: string | null | undefined): string | null {
  if (!raw) return null;
  const trimmed = raw.trim();
  if (!/^https?:\/\//iu.test(trimmed)) return null;
  try {
    const parsed = new URL(trimmed);
    return parsed.protocol === "http:" || parsed.protocol === "https:" ? parsed.href : null;
  } catch {
    return null;
  }
}

/** Collapses redundant whitespace inside inline text while preserving single spaces. */
export function cleanText(text: string): string {
  return text.replaceAll(/\r\n?/gu, "\n").replaceAll(/[ \t\n]+/gu, " ");
}

/** Trims leading/trailing whitespace-only inline tokens. */
export function trimInlines(inlines: NoteInline[]): NoteInline[] {
  const out = [...inlines];
  while (out.length > 0) {
    const first = out[0];
    if (!first) break;
    if (first.type === "break") {
      out.shift();
    } else if (first.type === "text") {
      const trimmed = first.text.replace(/^\s+/u, "");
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
    const last = out.at(-1);
    if (!last) break;
    if (last.type === "break") {
      out.pop();
    } else if (last.type === "text") {
      const trimmed = last.text.replace(/\s+$/u, "");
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
export function linkifyText(text: string): NoteInline[] {
  const result: NoteInline[] = [];
  const urlRe = /https?:\/\/[^\s<>()]+/giu;
  let lastIndex = 0;
  for (const match of text.matchAll(urlRe)) {
    const start = match.index ?? 0;
    if (start > lastIndex) {
      result.push({ type: "text", text: text.slice(lastIndex, start) });
    }
    let rawUrl = match[0];
    let trailing = "";
    while (/[.,;:!?)\]]$/u.test(rawUrl)) {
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

/** Strips HTML comments repeatedly so nested or split comment tokens cannot survive. */
export function stripHtmlComments(input: string): string {
  let current = input;
  for (;;) {
    const start = current.indexOf("<!--");
    if (start === -1) return current;
    const end = current.indexOf("-->", start + 4);
    if (end === -1) return current;
    current = current.slice(0, start) + current.slice(end + 3);
  }
}
