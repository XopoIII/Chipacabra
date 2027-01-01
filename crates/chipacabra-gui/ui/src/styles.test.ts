import { readdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";

const cssSources = [
  "styles.css",
  ...readdirSync(resolve("src", "styles"))
    .filter((file) => file.endsWith(".css"))
    .toSorted()
    .map((file) => `styles/${file}`),
].map((file) => readFileSync(resolve("src", file), "utf8"));
const css = cssSources.join("\n");
const allTsx = sourceFiles(resolve("src"))
  .filter((file) => file.endsWith(".tsx") && !file.endsWith(".test.tsx"))
  .map((file) => readFileSync(file, "utf8"))
  .join("\n");

function sourceFiles(directory: string): string[] {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = resolve(directory, entry.name);
    if (entry.isDirectory()) return sourceFiles(path);
    return entry.name.endsWith(".tsx") ? [path] : [];
  });
}

function rootBlock(source: string): string {
  const start = source.indexOf(":root {");
  const end = source.indexOf("}", start);
  return source.slice(start, end);
}

function balancedBlock(source: string, selector: string): string {
  const start = source.indexOf(selector);
  if (start < 0) return "";
  const open = source.indexOf("{", start);
  let depth = 0;
  for (let index = open; index < source.length; index += 1) {
    if (source[index] === "{") depth += 1;
    else if (source[index] === "}") {
      depth -= 1;
      if (depth === 0) return source.slice(open, index);
    }
  }
  return "";
}

function darkBlock(source: string): string {
  const media = source.indexOf("@media (prefers-color-scheme: dark)");
  const start = source.indexOf("{", media);
  let depth = 0;
  for (let index = start; index < source.length; index += 1) {
    if (source[index] === "{") depth += 1;
    else if (source[index] === "}") {
      depth -= 1;
      if (depth === 0) return source.slice(start, index);
    }
  }
  return "";
}

function definedVariables(block: string): Set<string> {
  const names = new Set<string>();
  for (const match of block.matchAll(/(--[a-z0-9-]+)\s*:/gu)) {
    if (match[1] !== undefined) names.add(match[1]);
  }
  return names;
}

function tokenSizes(block: string): Map<number, number> {
  return new Map(
    [...block.matchAll(/--fs-(\d+):\s*(\d+)px/gu)].map((match) => [
      Number(match[1]),
      Number(match[2]),
    ]),
  );
}

describe("Obsidian Minimal visual contract", () => {
  it("supports system, dark and light themes with consistent tokens", () => {
    expect(css).toContain("color-scheme: light dark");
    expect(css).toContain("@media (prefers-color-scheme: dark)");
    expect(css).toContain(':root[data-theme="dark"]');
    expect(css).toContain(':root[data-theme="light"]');

    const light = definedVariables(rootBlock(css));
    const dark = definedVariables(darkBlock(css));
    for (const token of [
      "--bg-base",
      "--bg-surface",
      "--bg-elevated",
      "--bg-recessed",
      "--text",
      "--text-secondary",
      "--border",
      "--divider",
      "--accent",
      "--fresh",
      "--warn",
      "--danger",
    ]) {
      expect(light.has(token), `light ${token}`).toBe(true);
      expect(dark.has(token), `dark ${token}`).toBe(true);
    }
  });

  it("keeps the window opaque so WebView2 keeps subpixel text antialiasing", () => {
    expect(css).toMatch(/html,\s*body\s*\{[^}]*background:\s*var\(--bg-base\)/su);
    expect(css).toMatch(/\.window\s*\{[^}]*background:\s*var\(--bg-base\)/su);
    expect(css).toMatch(/\.window\s*\{[^}]*overflow:\s*hidden/su);
    expect(css).not.toContain("backdrop-filter");
    expect(css).not.toContain("font-smoothing");
  });

  it("styles every visual class rendered by the app and its components", () => {
    const classes = new Set<string>();
    for (const match of allTsx.matchAll(/class="([^"]+)"/gu)) {
      for (const token of (match[1] ?? "").split(/\s+/u)) {
        if (token) classes.add(token);
      }
    }
    for (const token of [
      "window",
      "rail",
      "workspace",
      "toolbar",
      "stage",
      "inspector",
      "group-card",
      "item-row",
      "focused",
      "checked",
      "removing",
      "modal-backdrop",
      "modal-card",
      "action-bar",
    ]) {
      classes.add(token);
    }
    expect(classes.size).toBeGreaterThan(40);
    for (const className of classes) {
      expect(css.includes(`.${className}`), `.${className}`).toBe(true);
    }
  });

  it("defines every CSS variable it uses", () => {
    const defined = definedVariables(rootBlock(css));
    const referenced = new Set<string>();
    for (const match of css.matchAll(/var\((--[a-z0-9-]+)/gu)) {
      const name = match[1];
      if (name !== undefined && name !== "--tile-color") referenced.add(name);
    }
    expect(referenced.size).toBeGreaterThan(15);
    for (const token of referenced) {
      expect(defined.has(token), `missing ${token}`).toBe(true);
    }
  });

  it("includes three-pane desktop layout, responsive slide-over inspector and reduced motion", () => {
    expect(css).toMatch(/\.window\s*\{[^}]*display:\s*grid/su);
    expect(css).toContain("@media (max-width: 840px)");
    expect(css).toContain(".inspector.open");
    expect(css).toContain("@media (prefers-reduced-motion: reduce)");
  });

  it("keeps stage and modal children from shrinking so cards scroll instead of clipping", () => {
    expect(css).toMatch(/\.stage\s*\{[^}]*overflow-y:\s*auto/su);
    expect(css).toMatch(/\.stage\s*>\s*\*\s*\{[^}]*flex-shrink:\s*0/su);
    expect(css).toMatch(/\.modal-body\s*\{[^}]*overflow-y:\s*auto/su);
    expect(css).toMatch(/\.modal-body\s*>\s*\*\s*\{[^}]*flex-shrink:\s*0/su);
  });

  it("keeps physical directional CSS out of layouts and mirrors the progress animation in RTL", () => {
    expect(css).not.toMatch(/(?:^|[;{\s])(?:margin|padding)-(?:left|right)\s*:/mu);
    expect(css).not.toMatch(/(?:^|[;{\s])border-(?:left|right)(?:-[a-z-]+)?\s*:/mu);
    expect(css).not.toMatch(/(?:^|[;{\s])(?:left|right)\s*:/mu);
    expect(css).not.toMatch(/text-align\s*:\s*(?:left|right)\b/u);
    expect(css).not.toMatch(/float\s*:\s*(?:left|right)\b/u);
    expect(css).toContain("text-align: start");
    expect(css).toContain("inset-inline-start");
    expect(css).toContain(":dir(rtl)");
    expect(css).toContain("progress-indeterminate-rtl");
  });
});

describe("Text size token presets", () => {
  it("uses whole-pixel, readable font sizes through token presets", () => {
    expect(css).not.toMatch(/font-size:\s*\d+\.\d+px/u);
    // No raw pixel font sizes remain; all sizes come from --fs-* tokens.
    expect(css).not.toMatch(/font-size:\s*\d+px/u);
    expect(css).toMatch(/font-size:\s*var\(--fs-13\)/u);
    const standard = tokenSizes(rootBlock(css));
    const large = tokenSizes(balancedBlock(css, ':root[data-text-size="large"]'));
    const extraLarge = tokenSizes(balancedBlock(css, ':root[data-text-size="extra-large"]'));
    expect(standard.size).toBeGreaterThanOrEqual(7);
    expect(large.size).toBe(standard.size);
    expect(extraLarge.size).toBe(standard.size);
    for (const [size, value] of standard) {
      expect(value).toBeGreaterThanOrEqual(11);
      expect(Number.isInteger(value)).toBe(true);
      expect(large.get(size), `large --fs-${size}`).toBeGreaterThan(value);
      expect(extraLarge.get(size), `extra-large --fs-${size}`).toBeGreaterThan(
        large.get(size) ?? 0,
      );
    }
    const usedTokens = new Set(
      [...css.matchAll(/var\(--fs-(\d+)\)/gu)].map((match) => Number(match[1])),
    );
    for (const size of usedTokens) {
      expect(standard.has(size), `--fs-${size} defined`).toBe(true);
    }
  });
});

it("has balanced braces", () => {
  let depth = 0;
  for (const char of css) {
    if (char === "{") depth += 1;
    else if (char === "}") depth -= 1;
    expect(depth).toBeGreaterThanOrEqual(0);
  }
  expect(depth).toBe(0);
});
