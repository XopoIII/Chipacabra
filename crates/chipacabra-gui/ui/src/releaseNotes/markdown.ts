import {
  decodeHtmlEntities,
  linkifyText,
  safeHref,
  stripHtmlComments,
  trimInlines,
} from "./shared";
import type { NoteBlock, NoteInline } from "./types";

const INLINE_MARKDOWN_RE =
  /(`[^`\n]+`)|(\[([^\]\n]+)\]\(((?:[^()\s]|\([^()\s]*\))+)\))|(\*\*([^*\n]+)\*\*|__([^_\n]+)__)|(~~([^~\n]+)~~)|(\*([^*\n]+)\*)/gu;

const HEADING_RE = /^(#{1,6})\s+(.+?)\s*#*$/u;
const HEADING_START_RE = /^(#{1,6})\s+/u;
const DIVIDER_RE = /^([-*_])\1{2,}$/u;
const QUOTE_PREFIX_RE = /^>\s?/u;
const BULLET_START_RE = /^\s*(?:[-*+•·])\s+/u;
const BULLET_RE = /^\s*(?:[-*+•·])\s+(.*)$/u;
const ORDERED_START_RE = /^\s*\d+[.)]\s+/u;
const ORDERED_RE = /^\s*\d+[.)]\s+(.*)$/u;
const CHECKED_TASK_RE = /^\[x\]\s+/iu;
const UNCHECKED_TASK_RE = /^\[ \]\s+/u;

function pushInlineMatch(tokens: NoteInline[], match: RegExpMatchArray): void {
  if (match[1]) {
    tokens.push({ type: "code", text: match[1].slice(1, -1) });
    return;
  }
  if (match[2] && match[3] && match[4]) {
    const href = safeHref(match[4]);
    if (href) {
      tokens.push({ type: "link", label: match[3], href });
    } else {
      tokens.push({ type: "text", text: match[3] });
    }
    return;
  }
  if (match[5]) {
    const inner = match[6] ?? match[7] ?? "";
    tokens.push({ type: "bold", content: parseInlineMarkdown(inner) });
    return;
  }
  if (match[8] && match[9]) {
    tokens.push({ type: "strike", content: parseInlineMarkdown(match[9]) });
    return;
  }
  if (match[10] && match[11]) {
    tokens.push({ type: "italic", content: parseInlineMarkdown(match[11]) });
  }
}

/** Parses inline Markdown formatting (code, links, bold, italic, strike, bare URLs). */
export function parseInlineMarkdown(input: string): NoteInline[] {
  const tokens: NoteInline[] = [];
  let lastIndex = 0;
  for (const match of input.matchAll(INLINE_MARKDOWN_RE)) {
    const start = match.index ?? 0;
    if (start > lastIndex) {
      tokens.push(...linkifyText(input.slice(lastIndex, start)));
    }
    pushInlineMatch(tokens, match);
    lastIndex = start + match[0].length;
  }
  if (lastIndex < input.length) {
    tokens.push(...linkifyText(input.slice(lastIndex)));
  }
  return tokens;
}

function parseCodeFence(lines: string[], start: number, blocks: NoteBlock[]): number {
  const codeLines: string[] = [];
  let index = start + 1;
  while (index < lines.length) {
    const line = lines[index];
    if (line === undefined || line.trim().startsWith("```")) break;
    codeLines.push(line);
    index += 1;
  }
  if (index < lines.length) index += 1;
  blocks.push({ type: "code", text: codeLines.join("\n") });
  return index;
}

function tryParseHeading(trimmed: string, blocks: NoteBlock[]): boolean {
  const heading = trimmed.match(HEADING_RE);
  if (!heading) return false;
  const hashes = heading[1];
  const text = heading[2];
  if (!hashes || !text) return false;
  const level = Math.min(3, hashes.length) as 1 | 2 | 3;
  blocks.push({ type: "heading", level, content: parseInlineMarkdown(text) });
  return true;
}

function parseQuote(lines: string[], start: number, blocks: NoteBlock[]): number {
  const quoteLines: string[] = [];
  let index = start;
  while (index < lines.length) {
    const line = lines[index];
    if (line === undefined || !line.trim().startsWith(">")) break;
    quoteLines.push(line.trim().replace(QUOTE_PREFIX_RE, ""));
    index += 1;
  }
  blocks.push({ type: "quote", content: parseInlineMarkdown(quoteLines.join(" ")) });
  return index;
}

function parseBulletList(lines: string[], start: number, blocks: NoteBlock[]): number {
  const items: NoteInline[][] = [];
  let index = start;
  while (index < lines.length) {
    const line = lines[index];
    if (line === undefined) break;
    const match = line.match(BULLET_RE);
    if (!match) break;
    const raw = match[1];
    if (raw === undefined) break;
    const itemText = raw.replace(CHECKED_TASK_RE, "✓ ").replace(UNCHECKED_TASK_RE, "☐ ");
    items.push(parseInlineMarkdown(itemText.trim()));
    index += 1;
  }
  blocks.push({ type: "list", ordered: false, items });
  return index;
}

function parseOrderedList(lines: string[], start: number, blocks: NoteBlock[]): number {
  const items: NoteInline[][] = [];
  let index = start;
  while (index < lines.length) {
    const line = lines[index];
    if (line === undefined) break;
    const match = line.match(ORDERED_RE);
    if (!match) break;
    const raw = match[1];
    if (raw === undefined) break;
    items.push(parseInlineMarkdown(raw.trim()));
    index += 1;
  }
  blocks.push({ type: "list", ordered: true, items });
  return index;
}

function startsBlock(line: string): boolean {
  const trimmed = line.trim();
  return (
    trimmed === "" ||
    trimmed.startsWith("```") ||
    trimmed.startsWith(">") ||
    HEADING_START_RE.test(trimmed) ||
    DIVIDER_RE.test(trimmed) ||
    BULLET_START_RE.test(line) ||
    ORDERED_START_RE.test(line)
  );
}

function parseParagraph(lines: string[], start: number, blocks: NoteBlock[]): number {
  const paraLines: string[] = [];
  let index = start;
  while (index < lines.length) {
    const current = lines[index];
    if (current === undefined || startsBlock(current)) break;
    paraLines.push(current.trim());
    index += 1;
  }
  const content: NoteInline[] = [];
  for (let i = 0; i < paraLines.length; i += 1) {
    if (i > 0) content.push({ type: "break" });
    const line = paraLines[i];
    if (line !== undefined) content.push(...parseInlineMarkdown(line));
  }
  blocks.push({ type: "paragraph", content: trimInlines(content) });
  return index;
}

/** Parses Markdown and plain text release notes into structured blocks. */
export function parseMarkdownBlocks(raw: string): NoteBlock[] {
  const cleaned = decodeHtmlEntities(stripHtmlComments(raw)).replaceAll(/\r\n?/gu, "\n");
  const lines = cleaned.split("\n");
  const blocks: NoteBlock[] = [];
  let index = 0;

  while (index < lines.length) {
    const line = lines[index];
    if (line === undefined) break;
    const trimmed = line.trim();
    if (trimmed === "") {
      index += 1;
      continue;
    }
    if (trimmed.startsWith("```")) {
      index = parseCodeFence(lines, index, blocks);
      continue;
    }
    if (tryParseHeading(trimmed, blocks)) {
      index += 1;
      continue;
    }
    if (DIVIDER_RE.test(trimmed)) {
      blocks.push({ type: "divider" });
      index += 1;
      continue;
    }
    if (trimmed.startsWith(">")) {
      index = parseQuote(lines, index, blocks);
      continue;
    }
    if (BULLET_START_RE.test(line)) {
      index = parseBulletList(lines, index, blocks);
      continue;
    }
    if (ORDERED_START_RE.test(line)) {
      index = parseOrderedList(lines, index, blocks);
      continue;
    }
    index = parseParagraph(lines, index, blocks);
  }

  return blocks;
}
