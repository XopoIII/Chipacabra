/** Safe, zero-dependency parser for release notes in HTML, Markdown, or plain text. */

import { htmlNodesToBlocks } from "./releaseNotes/html";
import { parseMarkdownBlocks } from "./releaseNotes/markdown";
import { ESCAPED_HTML_RE, HTML_TAG_RE, decodeHtmlEntities } from "./releaseNotes/shared";
import type { NoteBlock } from "./releaseNotes/types";

export type { NoteBlock, NoteInline } from "./releaseNotes/types";
export { decodeHtmlEntities };
export { parseInlineMarkdown } from "./releaseNotes/markdown";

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
