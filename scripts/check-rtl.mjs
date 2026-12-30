#!/usr/bin/env node
/**
 * RTL-safe layout audit for the desktop GUI and documentation site.
 *
 * The GUI sets `dir` from `locales/manifest.json`, so layouts must use CSS logical
 * properties (`inset-inline-start`, `margin-inline-end`, `text-align: start`, ...)
 * instead of physical left/right properties. Explicit directional animations need a
 * `:dir(rtl)` override. Inline style objects must not use physical directional keys.
 *
 * Usage: node scripts/check-rtl.mjs
 */
import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const SCAN_ROOTS = [
  path.join(ROOT, "crates", "chipacabra-gui", "ui", "src"),
  path.join(ROOT, "site", "src"),
];
let failures = 0;

function fail(file, line, message) {
  failures += 1;
  console.error(`check-rtl: ${path.relative(ROOT, file)}:${line}: ${message}`);
}

function walk(directory, output = []) {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const full = path.join(directory, entry.name);
    if (entry.isDirectory()) walk(full, output);
    else output.push(full);
  }
  return output;
}

const cssPatterns = [
  [/(?:^|[;{\s])(margin|padding)-(left|right)\s*:/gm, "use margin/padding-inline-* instead of physical left/right"],
  [/(?:^|[;{\s])border-(left|right)(?:-[a-z-]+)?\s*:/gm, "use border-inline-start/end instead of border-left/right"],
  [/(?:^|[;{\s])(left|right)\s*:/gm, "use inset-inline-start/end instead of left/right"],
  [/text-align\s*:\s*(left|right)\b/gm, "use text-align: start/end"],
  [/float\s*:\s*(left|right)\b/gm, "floats are not RTL-safe; use flex/grid or inline-start/end"],
];

const stylePatterns = [
  [/\b(?:marginLeft|marginRight|paddingLeft|paddingRight|borderLeft|borderRight)\b\s*:/g, "inline style uses a physical left/right property"],
  [/textAlign\s*:\s*["'](?:left|right)["']/g, "inline textAlign uses left/right"],
  [/(?:^|[{,;]\s*)(?:left|right)\s*:/g, "inline style uses left/right"],
];

function checkPatterns(file, text, patterns) {
  for (const [pattern, message] of patterns) {
    pattern.lastIndex = 0;
    for (const match of text.matchAll(pattern)) {
      const line = text.slice(0, match.index ?? 0).split("\n").length;
      fail(file, line, `${message} (${JSON.stringify(match[0].trim())})`);
    }
  }
}

function checkInlineStyles(file, text) {
  for (const match of text.matchAll(/style=\{\{([\s\S]*?)\}\}/g)) {
    checkPatterns(file, match[1] ?? "", stylePatterns);
  }
}

for (const root of SCAN_ROOTS) {
  for (const file of walk(root)) {
    const basename = path.basename(file);
    const isTest = /\.test\.(?:ts|tsx)$/.test(basename);
    let text;
    try {
      text = readFileSync(file, "utf8");
    } catch (error) {
      fail(file, 1, `cannot read file: ${error.message}`);
      continue;
    }
    if (file.endsWith(".css")) {
      checkPatterns(file, text, cssPatterns);
    } else if (!isTest && file.endsWith(".tsx")) {
      checkInlineStyles(file, text);
    } else if (!isTest && file.endsWith(".astro")) {
      checkPatterns(file, text, cssPatterns);
      checkInlineStyles(file, text);
    }
  }
}

const guiStylesDir = path.join(ROOT, "crates", "chipacabra-gui", "ui", "src", "styles");
const guiCssFiles = [
  path.join(ROOT, "crates", "chipacabra-gui", "ui", "src", "styles.css"),
  ...readdirSync(guiStylesDir)
    .filter((file) => file.endsWith(".css"))
    .map((file) => path.join(guiStylesDir, file)),
];
const guiCss = guiCssFiles.map((file) => readFileSync(file, "utf8")).join("\n");
if (!guiCss.includes(":dir(rtl)")) {
  fail(
    path.join(ROOT, "crates", "chipacabra-gui", "ui", "src", "styles.css"),
    1,
    "directional animations must include a :dir(rtl) override",
  );
}
const guiI18n = readFileSync(
  path.join(ROOT, "crates", "chipacabra-gui", "ui", "src", "i18n", "index.ts"),
  "utf8",
);
if (!guiI18n.includes("document.documentElement.dir")) {
  fail(
    path.join(ROOT, "crates", "chipacabra-gui", "ui", "src", "i18n", "index.ts"),
    1,
    "the GUI must apply the manifest direction to document.documentElement.dir",
  );
}

if (failures > 0) {
  console.error(`\ncheck-rtl: ${failures} RTL layout issue(s).`);
  process.exit(1);
}
console.log("check-rtl: layout uses logical properties and applies the manifest direction");
