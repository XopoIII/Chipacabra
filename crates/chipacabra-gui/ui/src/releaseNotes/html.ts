import { SKIP_TAGS, cleanText, linkifyText, safeHref, trimInlines } from "./shared";
import type { NoteBlock, NoteInline } from "./types";

const INLINE_WRAPPER_ROLES: Record<string, "bold" | "italic" | "strike"> = {
  STRONG: "bold",
  B: "bold",
  EM: "italic",
  I: "italic",
  DEL: "strike",
  S: "strike",
  STRIKE: "strike",
};

const BLOCK_CONTAINER_TAGS = new Set([
  "P",
  "DIV",
  "SECTION",
  "ARTICLE",
  "DETAILS",
  "SUMMARY",
  "TR",
  "TABLE",
  "TBODY",
  "THEAD",
]);

const HEADING_TAG_RE = /^H[1-6]$/u;

function wrapperToken(role: "bold" | "italic" | "strike", content: NoteInline[]): NoteInline {
  switch (role) {
    case "bold":
      return { type: "bold", content };
    case "italic":
      return { type: "italic", content };
    case "strike":
      return { type: "strike", content };
  }
}

function pushLink(el: Element, out: NoteInline[]): void {
  const label = cleanText(el.textContent ?? "").trim();
  const href = safeHref(el.getAttribute("href"));
  if (href) {
    out.push({ type: "link", label: label || href, href });
  } else if (label) {
    out.push({ type: "text", text: label });
  }
}

function pushSpecialInline(el: Element, tag: string, out: NoteInline[]): void {
  if (tag === "BR") {
    out.push({ type: "break" });
    return;
  }
  if (tag === "CODE" || tag === "KBD") {
    const text = (el.textContent ?? "").trim();
    if (text) out.push({ type: "code", text });
    return;
  }
  if (tag === "A") {
    pushLink(el, out);
    return;
  }
  if (tag === "IMG") {
    const alt = (el.getAttribute("alt") ?? "").trim();
    if (alt) out.push({ type: "text", text: alt });
    return;
  }
  out.push(...htmlNodesToInlines(Array.from(el.childNodes)));
}

/** Extracts inline tokens from an HTML node subtree. */
export function htmlNodesToInlines(nodes: Iterable<Node>): NoteInline[] {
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
    const role = INLINE_WRAPPER_ROLES[tag];
    if (role) {
      const inner = htmlNodesToInlines(Array.from(el.childNodes));
      if (inner.length > 0) out.push(wrapperToken(role, inner));
    } else {
      pushSpecialInline(el, tag, out);
    }
  }
  return out;
}

/** Collects list items from a `<ul>` or `<ol>`, flattening nested sublists cleanly. */
export function htmlListItems(listEl: Element): NoteInline[][] {
  const items: NoteInline[][] = [];
  for (const child of Array.from(listEl.children)) {
    const tag = child.tagName.toUpperCase();
    if (tag !== "LI") continue;
    const directNodes: Node[] = [];
    const nestedLists: Element[] = [];
    for (const part of Array.from(child.childNodes)) {
      if (part.nodeType === 1) {
        const partEl = part as Element;
        const partTag = partEl.tagName.toUpperCase();
        if (partTag === "UL" || partTag === "OL") {
          nestedLists.push(partEl);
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

function isLeafBlockTag(tag: string): boolean {
  return (
    HEADING_TAG_RE.test(tag) ||
    tag === "UL" ||
    tag === "OL" ||
    tag === "PRE" ||
    tag === "BLOCKQUOTE" ||
    tag === "HR"
  );
}

function pushHtmlBlock(el: Element, tag: string, blocks: NoteBlock[]): void {
  if (HEADING_TAG_RE.test(tag)) {
    const rawLevel = Math.trunc(Number(tag.slice(1)));
    const level = Math.min(3, Math.max(1, rawLevel)) as 1 | 2 | 3;
    const content = trimInlines(htmlNodesToInlines(Array.from(el.childNodes)));
    if (content.length > 0) blocks.push({ type: "heading", level, content });
  } else if (tag === "UL" || tag === "OL") {
    const items = htmlListItems(el);
    if (items.length > 0) blocks.push({ type: "list", ordered: tag === "OL", items });
  } else if (tag === "PRE") {
    const text = (el.textContent ?? "").replaceAll(/\r\n?/gu, "\n").trim();
    if (text) blocks.push({ type: "code", text });
  } else if (tag === "BLOCKQUOTE") {
    const content = trimInlines(htmlNodesToInlines(Array.from(el.childNodes)));
    if (content.length > 0) blocks.push({ type: "quote", content });
  } else if (tag === "HR") {
    blocks.push({ type: "divider" });
  }
}

/** Walks HTML block nodes into structured `NoteBlock[]`. */
export function htmlNodesToBlocks(nodes: Iterable<Node>, blocks: NoteBlock[]): void {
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

    if (BLOCK_CONTAINER_TAGS.has(tag)) {
      flushInline();
      htmlNodesToBlocks(Array.from(el.childNodes), blocks);
    } else if (isLeafBlockTag(tag)) {
      flushInline();
      pushHtmlBlock(el, tag, blocks);
    } else {
      pendingInline.push(node);
    }
  }
  flushInline();
}
