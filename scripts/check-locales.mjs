#!/usr/bin/env node
/**
 * Validates the flat JSON localization catalogs and the documentation site strings.
 *
 * The JSON layout is directly consumable by Weblate ("JSON file", monolingual) and
 * Crowdin ("JSON"), so there is no separate export step. This check is the CI gate for
 * key parity, placeholder parity, non-empty values and the locale manifest. See
 * docs/localization.md for the contribution workflow.
 *
 * Usage: node scripts/check-locales.mjs
 */
import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const COMPONENTS = ["gui", "tui"];
const SITE_LOCALES_DIR = path.join(ROOT, "site", "i18n");
const TUI_MODULE = path.join(ROOT, "crates", "chipacabra-cli", "src", "tui", "i18n", "mod.rs");
const PLACEHOLDER = /\{([A-Za-z0-9_]+)\}/g;
let failures = 0;

function fail(message) {
  failures += 1;
  console.error(`check-locales: ${message}`);
}

function readJson(file) {
  try {
    return JSON.parse(readFileSync(file, "utf8"));
  } catch (error) {
    fail(`${path.relative(ROOT, file)}: ${error.message}`);
    return null;
  }
}

function isPlainObject(value) {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}

function placeholders(value) {
  return [...value.matchAll(PLACEHOLDER)].map((match) => match[1]).sort().join(",");
}

function validateFlatCatalog(component, file, value) {
  if (!isPlainObject(value)) {
    fail(`${component}/${path.basename(file)}: expected a flat JSON object`);
    return false;
  }
  let valid = true;
  for (const [key, entry] of Object.entries(value)) {
    if (typeof entry !== "string" || entry.length === 0) {
      fail(`${component}/${path.basename(file)}: ${key} must be a non-empty string`);
      valid = false;
    }
  }
  return valid;
}

const manifestFile = path.join(ROOT, "locales", "manifest.json");
const manifest = readJson(manifestFile);
let manifestLocales = [];
if (isPlainObject(manifest) && typeof manifest.default === "string" && Array.isArray(manifest.locales)) {
  const seen = new Set();
  for (const entry of manifest.locales) {
    if (!isPlainObject(entry) || typeof entry.code !== "string" || !/^[a-z]{2,3}(?:-[A-Za-z0-9]+)*$/.test(entry.code)) {
      fail(`locales/manifest.json: invalid locale entry ${JSON.stringify(entry)}`);
      continue;
    }
    if (seen.has(entry.code)) fail(`locales/manifest.json: duplicate locale ${entry.code}`);
    seen.add(entry.code);
    if (typeof entry.nativeName !== "string" || entry.nativeName.trim().length === 0) {
      fail(`locales/manifest.json: ${entry.code} needs a nativeName`);
    }
    if (entry.direction !== "ltr" && entry.direction !== "rtl") {
      fail(`locales/manifest.json: ${entry.code} direction must be ltr or rtl`);
    }
    if (entry.htmlLang !== undefined && (typeof entry.htmlLang !== "string" || entry.htmlLang.length === 0)) {
      fail(`locales/manifest.json: ${entry.code} htmlLang must be a non-empty string`);
    }
    manifestLocales.push(entry);
  }
  if (!seen.has(manifest.default)) fail(`locales/manifest.json: default ${manifest.default} is not listed`);
} else {
  fail("locales/manifest.json: expected { default, locales: [...] }");
}
manifestLocales = manifestLocales.filter((entry) => typeof entry.code === "string");

const manifestByCode = new Map(manifestLocales.map((entry) => [entry.code, entry]));
const manifestCodes = manifestLocales.map((entry) => entry.code);
const defaultCode = typeof manifest?.default === "string" ? manifest.default : "en";

for (const component of COMPONENTS) {
  const directory = path.join(ROOT, "locales", component);
  let files = [];
  try {
    files = readdirSync(directory).filter((name) => name.endsWith(".json")).sort();
  } catch (error) {
    fail(`locales/${component}: ${error.message}`);
    continue;
  }
  const expected = manifestCodes.map((code) => `${code}.json`).sort();
  for (const name of expected) {
    if (!files.includes(name)) fail(`locales/${component}/${name}: missing for manifest locale`);
  }
  for (const name of files) {
    if (!expected.includes(name)) fail(`locales/${component}/${name}: not listed in locales/manifest.json`);
  }
  const catalogs = new Map();
  for (const name of files) {
    const code = name.slice(0, -".json".length);
    const file = path.join(directory, name);
    const catalog = readJson(file);
    if (catalog !== null && validateFlatCatalog(component, file, catalog)) {
      catalogs.set(code, catalog);
      const native = catalog["settings.lang.native"];
      const definition = manifestByCode.get(code);
      if (native !== undefined && definition && native !== definition.nativeName) {
        fail(
          `locales/${component}/${name}: settings.lang.native "${native}" must match manifest nativeName "${definition.nativeName}"`,
        );
      }
    }
  }
  const canonical = catalogs.get(defaultCode);
  if (!canonical) {
    fail(`locales/${component}: canonical ${defaultCode}.json is missing`);
    continue;
  }
  const canonicalKeys = Object.keys(canonical).sort();
  for (const [code, catalog] of catalogs) {
    if (code === defaultCode) continue;
    const keys = Object.keys(catalog).sort();
    const missing = canonicalKeys.filter((key) => !(key in catalog));
    const extra = keys.filter((key) => !(key in canonical));
    if (missing.length > 0) fail(`locales/${component}/${code}.json: missing keys: ${missing.join(", ")}`);
    if (extra.length > 0) fail(`locales/${component}/${code}.json: unknown keys: ${extra.join(", ")}`);
    for (const key of canonicalKeys) {
      if (!(key in catalog)) continue;
      const expectedPlaceholders = placeholders(canonical[key]);
      const actualPlaceholders = placeholders(catalog[key]);
      if (expectedPlaceholders !== actualPlaceholders) {
        fail(
          `locales/${component}/${code}.json: ${key} placeholders [${actualPlaceholders}] must match English [${expectedPlaceholders}]`,
        );
      }
    }
  }
  console.log(
    `check-locales: ${component}: ${canonicalKeys.length} keys x ${catalogs.size} locale(s) (${[...catalogs.keys()].sort().join(", ")})`,
  );
}

try {
  const tuiModule = readFileSync(TUI_MODULE, "utf8");
  for (const code of manifestCodes) {
    const needle = `locales/tui/${code}.json`;
    if (!tuiModule.includes(needle)) {
      fail(`crates/chipacabra-cli/src/tui/i18n/mod.rs: missing include_str! for ${needle}`);
    }
  }
} catch (error) {
  fail(`cannot read ${path.relative(ROOT, TUI_MODULE)}: ${error.message}`);
}

const CLI_LOCALES_DIR = path.join(ROOT, "crates", "chipacabra-cli", "locales");
const mirrorPairs = [
  [manifestFile, path.join(CLI_LOCALES_DIR, "manifest.json")],
  ...manifestCodes.map((code) => [
    path.join(ROOT, "locales", "tui", `${code}.json`),
    path.join(CLI_LOCALES_DIR, "tui", `${code}.json`),
  ]),
];
for (const [sourceFile, mirrorFile] of mirrorPairs) {
  try {
    const expectedText = readFileSync(sourceFile, "utf8");
    const actualText = readFileSync(mirrorFile, "utf8");
    if (actualText !== expectedText) {
      fail(
        `${path.relative(ROOT, mirrorFile)} is out of sync with ${path.relative(ROOT, sourceFile)}`,
      );
    }
  } catch (error) {
    fail(`${path.relative(ROOT, mirrorFile)}: ${error.message}`);
  }
}

function flatten(value, prefix = "", output = new Map()) {
  if (!isPlainObject(value)) {
    output.set(prefix, value);
    return output;
  }
  for (const [key, entry] of Object.entries(value)) {
    const next = prefix ? `${prefix}.${key}` : key;
    if (isPlainObject(entry)) flatten(entry, next, output);
    else output.set(next, entry);
  }
  return output;
}

try {
  const files = readdirSync(SITE_LOCALES_DIR)
    .filter((name) => name.endsWith(".mjs"))
    .sort();
  if (!files.includes("en.mjs")) fail("site/i18n/en.mjs: missing canonical site locale");
  const catalogs = new Map();
  for (const name of files) {
    const code = name.slice(0, -".mjs".length);
    const url = pathToFileURL(path.join(SITE_LOCALES_DIR, name)).href;
    const module = await import(url);
    const catalog = module[code];
    if (!isPlainObject(catalog)) {
      fail(`site/i18n/${name}: expected export const ${code} = {...}`);
      continue;
    }
    const flat = flatten(catalog);
    for (const [key, entry] of flat) {
      if (typeof entry !== "string" || entry.length === 0) {
        fail(`site/i18n/${name}: ${key} must be a non-empty string`);
      }
    }
    catalogs.set(code, flat);
  }
  const canonical = catalogs.get("en");
  if (canonical) {
    const canonicalKeys = [...canonical.keys()].sort();
    for (const [code, flat] of catalogs) {
      if (code === "en") continue;
      for (const key of canonicalKeys) {
        if (!flat.has(key)) fail(`site/i18n/${code}.mjs: missing key ${key}`);
        else {
          const expectedPlaceholders = placeholders(canonical.get(key));
          const actualPlaceholders = placeholders(flat.get(key));
          if (expectedPlaceholders !== actualPlaceholders) {
            fail(`site/i18n/${code}.mjs: ${key} placeholders must match English`);
          }
        }
      }
      for (const key of flat.keys()) {
        if (!canonical.has(key)) fail(`site/i18n/${code}.mjs: unknown key ${key}`);
      }
    }
    console.log(
      `check-locales: site: ${canonicalKeys.length} strings x ${catalogs.size} locale(s) (${[...catalogs.keys()].sort().join(", ")})`,
    );
  }
} catch (error) {
  fail(`site/i18n: ${error.message}`);
}

if (failures > 0) {
  console.error(`\ncheck-locales: ${failures} localization failure(s). See docs/localization.md.`);
  process.exit(1);
}
console.log("check-locales: all catalogs are complete and in key parity");
