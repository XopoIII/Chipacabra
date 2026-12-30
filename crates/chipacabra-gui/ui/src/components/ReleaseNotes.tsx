import { For, createMemo } from "solid-js";
import { parseReleaseNotes, type NoteBlock, type NoteInline } from "../releaseNotes";

function renderInline(node: NoteInline, onOpenUrl?: (url: string) => void) {
  switch (node.type) {
    case "text":
      return node.text;
    case "bold":
      return <strong>{renderInlines(node.content, onOpenUrl)}</strong>;
    case "italic":
      return <em>{renderInlines(node.content, onOpenUrl)}</em>;
    case "strike":
      return <del>{renderInlines(node.content, onOpenUrl)}</del>;
    case "code":
      return <code class="notes-code">{node.text}</code>;
    case "link":
      return onOpenUrl ? (
        <button
          class="notes-link"
          type="button"
          title={node.href}
          onClick={() => onOpenUrl(node.href)}
        >
          {node.label}
        </button>
      ) : (
        <span class="notes-link-text" title={node.href}>
          {node.label}
        </span>
      );
    case "break":
      return <br />;
  }
}

function renderInlines(nodes: NoteInline[], onOpenUrl?: (url: string) => void) {
  return <For each={nodes}>{(node) => renderInline(node, onOpenUrl)}</For>;
}

function renderBlock(block: NoteBlock, onOpenUrl?: (url: string) => void) {
  switch (block.type) {
    case "heading":
      return (
        <div class={`notes-h notes-h${block.level}`}>{renderInlines(block.content, onOpenUrl)}</div>
      );
    case "paragraph":
      return <p class="notes-p">{renderInlines(block.content, onOpenUrl)}</p>;
    case "list":
      return block.ordered ? (
        <ol class="notes-list ordered">
          <For each={block.items}>{(entry) => <li>{renderInlines(entry, onOpenUrl)}</li>}</For>
        </ol>
      ) : (
        <ul class="notes-list">
          <For each={block.items}>{(entry) => <li>{renderInlines(entry, onOpenUrl)}</li>}</For>
        </ul>
      );
    case "quote":
      return <blockquote class="notes-quote">{renderInlines(block.content, onOpenUrl)}</blockquote>;
    case "code":
      return <pre class="notes-pre">{block.text}</pre>;
    case "divider":
      return <hr class="notes-divider" />;
  }
}

export function ReleaseNotes(props: { text: string; onOpenUrl?: (url: string) => void }) {
  const blocks = createMemo(() => parseReleaseNotes(props.text));

  return (
    <div class="notes-content notes-rich">
      <For each={blocks()}>{(block) => renderBlock(block, props.onOpenUrl)}</For>
    </div>
  );
}
