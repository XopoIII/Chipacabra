import type { JSX } from "@solidjs/web";
import { render } from "@solidjs/web";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ReleaseNotes } from "./components/ReleaseNotes";
import { decodeHtmlEntities, parseInlineMarkdown, parseReleaseNotes } from "./releaseNotes";

let dispose: (() => void) | null = null;
function mount(view: () => JSX.Element): HTMLDivElement {
  const host = document.createElement("div");
  document.body.append(host);
  dispose = render(view, host);
  return host;
}

function cleanup() {
  dispose?.();
  dispose = null;
  document.body.innerHTML = "";
}

describe("releaseNotes HTML rendering", () => {
  afterEach(cleanup);

  it("renders Sparkle HTML headings, nested lists, inline styles and strips unsafe tags", () => {
    const html =
      "<h2>Optimizations</h2><h3>Menu Bar</h3>" +
      "<ul><li>Optimized <strong>menu bar</strong> <em>rendering</em> <del>old</del> with <code>cache</code>" +
      "<ul><li>Sub-item<br/>next line</li></ul></li></ul>" +
      "<ol><li>Step 1</li></ol>" +
      "<script>alert(1)</script><style>body{color:red}</style>" +
      '<p>Read <a href="https://example.com/notes">changelog</a> or <a href="javascript:alert(1)">bad</a> <img alt="Badge" />.</p>' +
      "<div><pre>cpc upgrade</pre><blockquote>Note</blockquote><hr/><span>Trailing text</span></div>";
    const blocks = parseReleaseNotes(html);
    expect(blocks[0]).toEqual({
      type: "heading",
      level: 2,
      content: [{ type: "text", text: "Optimizations" }],
    });
    expect(blocks[1]).toEqual({
      type: "heading",
      level: 3,
      content: [{ type: "text", text: "Menu Bar" }],
    });
    const serialized = JSON.stringify(blocks);
    expect(serialized).not.toContain("alert(1)");
    expect(serialized).not.toContain("color:red");
    expect(serialized).toContain("https://example.com/notes");
    expect(serialized).toContain("Badge");
    expect(serialized).toContain("Sub-item");
    expect(blocks.some((block) => block.type === "code" && block.text === "cpc upgrade")).toBe(
      true,
    );
    expect(blocks.some((block) => block.type === "quote")).toBe(true);
    expect(blocks.some((block) => block.type === "divider")).toBe(true);

    const onOpenUrl = vi.fn();
    const container = mount(() => <ReleaseNotes text={html} onOpenUrl={onOpenUrl} />);
    expect(container.querySelector(".notes-h2")?.textContent).toBe("Optimizations");
    expect(container.querySelector(".notes-h3")?.textContent).toBe("Menu Bar");
    expect(container.querySelector("strong")?.textContent).toBe("menu bar");
    expect(container.querySelector("em")?.textContent).toBe("rendering");
    expect(container.querySelector("del")?.textContent).toBe("old");
    expect(container.querySelector("code.notes-code")?.textContent).toBe("cache");
    expect(container.querySelector("ol.notes-list.ordered li")?.textContent).toBe("Step 1");
    expect(container.querySelector("pre.notes-pre")?.textContent).toBe("cpc upgrade");
    expect(container.querySelector("blockquote.notes-quote")?.textContent).toBe("Note");
    expect(container.querySelector("hr.notes-divider")).not.toBeNull();
    expect(container.querySelector("br")).not.toBeNull();

    const linkBtn = container.querySelector("button.notes-link") as HTMLButtonElement;
    expect(linkBtn.textContent).toBe("changelog");
    linkBtn.click();
    expect(onOpenUrl).toHaveBeenCalledWith("https://example.com/notes");
  });

  it("renders links as plain spans when onOpenUrl is omitted", () => {
    const container = mount(() => (
      <ReleaseNotes text="See [docs](https://example.com/docs) for details." />
    ));
    expect(container.querySelector(".notes-link-text")?.textContent).toBe("docs");
    expect(container.querySelector("button.notes-link")).toBeNull();
  });

  it("decodes escaped HTML release notes and entities", () => {
    const escaped =
      "&lt;h1&gt;Fixes&lt;/h1&gt;&lt;ul&gt;&lt;li&gt;Fixed &amp; improved&#33;&lt;/li&gt;&lt;/ul&gt;";
    const blocks = parseReleaseNotes(escaped);
    expect(blocks).toEqual([
      { type: "heading", level: 1, content: [{ type: "text", text: "Fixes" }] },
      { type: "list", ordered: false, items: [[{ type: "text", text: "Fixed & improved!" }]] },
    ]);
    expect(decodeHtmlEntities("A &mdash; B &#x27;C&#39; &unknown; &#99999999; &#x99999999;")).toBe(
      "A — B 'C' &unknown; &#99999999; &#x99999999;",
    );
  });
});

describe("releaseNotes Markdown and edge cases", () => {
  afterEach(cleanup);

  it("parses GitHub Markdown headings, lists, tasks, code blocks, quotes, dividers and inline styles", () => {
    const md = [
      "<!-- hidden comment -->",
      "## What's Changed",
      "- [x] Added **bold**, __bold2__, *italic*, ~~old~~ and `inline()`",
      "- [ ] See [release](https://github.com/org/repo/releases/v1.0) and https://example.org/docs.",
      "",
      "1. First step",
      "2. Second step",
      "",
      "> Breaking change notice",
      "",
      "```sh",
      "cpc check",
      "```",
      "---",
      "Plain paragraph line 1",
      "Plain paragraph line 2",
      "## Next",
    ].join("\n");

    const blocks = parseReleaseNotes(md);
    expect(blocks[0]).toEqual({
      type: "heading",
      level: 2,
      content: [{ type: "text", text: "What's Changed" }],
    });
    expect(blocks[1]?.type).toBe("list");
    expect(blocks[2]?.type).toBe("list");
    if (blocks[2]?.type === "list") expect(blocks[2].ordered).toBe(true);
    expect(blocks[3]).toEqual({
      type: "quote",
      content: [{ type: "text", text: "Breaking change notice" }],
    });
    expect(blocks[4]).toEqual({ type: "code", text: "cpc check" });
    expect(blocks[5]).toEqual({ type: "divider" });
    expect(blocks[6]?.type).toBe("paragraph");

    const inline = parseInlineMarkdown("[unsafe](javascript:void(0)) and `ok`");
    expect(inline).toEqual([
      { type: "text", text: "unsafe" },
      { type: "text", text: " and " },
      { type: "code", text: "ok" },
    ]);

    expect(
      parseInlineMarkdown("[Rust](https://en.wikipedia.org/wiki/Rust_(programming_language))"),
    ).toEqual([
      {
        type: "link",
        label: "Rust",
        href: "https://en.wikipedia.org/wiki/Rust_(programming_language)",
      },
    ]);
    const pathological = `[\\](${"!".repeat(4000)}`;
    expect(parseInlineMarkdown(pathological)).toEqual([{ type: "text", text: pathological }]);
    expect(parseReleaseNotes("<!<!--inner-->-- outer -->Visible <!-- unclosed")).toEqual([
      { type: "paragraph", content: [{ type: "text", text: "Visible <!-- unclosed" }] },
    ]);
  });

  it("handles empty strings, tables, plain text and edge cases gracefully", () => {
    expect(parseReleaseNotes("   ")).toEqual([]);
    expect(parseReleaseNotes("Simple update note.")).toEqual([
      { type: "paragraph", content: [{ type: "text", text: "Simple update note." }] },
    ]);
    const tableBlocks = parseReleaseNotes(
      '<table><tbody><tr><td>Cell 1</td><td><a href="https://example.com"></a></td></tr></tbody></table>',
    );
    expect(JSON.stringify(tableBlocks)).toContain("Cell 1");
    expect(JSON.stringify(tableBlocks)).toContain("https://example.com");
    expect(parseReleaseNotes("<script>only script</script>")).toEqual([
      { type: "paragraph", content: [{ type: "text", text: "<script>only script</script>" }] },
    ]);
    expect(
      parseReleaseNotes(
        "<p><br/>  <!-- comment -->  <span>Hello</span>  <br/></p><p><strong><!-- c -->Bold</strong></p><p>https://[bad</p>",
      ),
    ).toEqual([
      { type: "paragraph", content: [{ type: "text", text: "Hello" }] },
      { type: "paragraph", content: [{ type: "bold", content: [{ type: "text", text: "Bold" }] }] },
      { type: "paragraph", content: [{ type: "text", text: "https://[bad" }] },
    ]);
  });
});
