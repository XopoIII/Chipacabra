# Localization

English · [Russian](ru/localization.md) · [Chinese](zh/localization.md)

Chipacabra keeps its desktop GUI, TUI and documentation site strings in flat key/value
catalogs so translators can work in Weblate or Crowdin without touching application
code. English is canonical; every other locale falls back to English for a missing key
and unknown system locales also fall back to English.

## Source layout

```text
locales/
  manifest.json          # supported locales, native names, direction and htmlLang
  gui/<code>.json        # desktop GUI catalog, e.g. en.json, ru.json, zh.json, es.json
  tui/<code>.json        # terminal UI catalog
site/i18n/
  en.mjs, ru.mjs, zh.mjs # documentation site navigation and descriptions
```

- Every file under `locales/gui/` and `locales/tui/` is a flat UTF-8 JSON object with
  string keys and non-empty string values: `{"nav.updates": "Updates", ...}`. JSON
  files are directly compatible with Weblate's **JSON file** (monolingual) format and
  Crowdin's **JSON** format, so there is no separate export step.
- `en.json` is the canonical key set for its component (GUI and TUI have separate
  catalogs because the TUI has its own compact set of strings). Other locales must
  contain exactly the same keys and non-empty values.
- Named placeholders such as `{count}`, `{provider}` or `{percent}` must be preserved
  verbatim; only their order and surrounding text are translated. The key
  `settings.lang.native` in the TUI catalogs must equal the `nativeName` in
  `locales/manifest.json`.
- `locales/manifest.json` lists supported locales in UI order with `code`, `nativeName`,
  `direction` (`ltr` or `rtl`) and optional `htmlLang` (for example `zh` maps to
  `zh-CN`). The GUI sets `document.documentElement.lang` and `dir` from this manifest.
- The desktop GUI discovers catalogs from the manifest and the JSON files at build
  time; the TUI compiles its `locales/tui/<code>.json` catalogs into `cpc`, with one
  table entry in `crates/chipacabra-cli/src/tui/i18n/mod.rs`.
- The documentation site still publishes pages in English, Russian and Simplified
  Chinese (`docs/<lang>/` and `site/i18n/<lang>.mjs`); adding a docs locale is a
  separate, larger translation effort described below.

## Adding or updating a language

1. Copy `locales/gui/en.json` to `locales/gui/<code>.json` and translate the values.
   Do the same for `locales/tui/en.json` → `locales/tui/<code>.json`.
2. Add an entry to `locales/manifest.json`:
   ```json
   { "code": "it", "nativeName": "Italiano", "direction": "ltr" }
   ```
   Use a short, file-name-safe code matching the catalog file names.
3. For the TUI, mirror `locales/manifest.json` and `locales/tui/<code>.json` into
   `crates/chipacabra-cli/locales/` (so `cargo publish` bundles them) and add
   `("<code>", include_str!("../../../locales/tui/<code>.json"))` to `CATALOG_SOURCES` in
   `crates/chipacabra-cli/src/tui/i18n/mod.rs`.
4. Run the checks and tests:
   ```sh
   node scripts/check-locales.mjs
   node scripts/check-rtl.mjs
   cargo test --workspace
   npm run test --prefix crates/chipacabra-gui/ui
   ```
   The GUI language picker, system locale detection and the TUI language cycle pick up
   the new locale from the manifest and catalog table; no UI components are duplicated.
5. Open a pull request with the catalogs and manifest change. CI checks key parity,
   placeholder parity, non-empty values and the TUI catalog table on every push.

For a translation update, edit values in the existing locale file and keep the English
keys and placeholders unchanged. Unknown keys and missing keys both fail
`scripts/check-locales.mjs`.

## Weblate and Crowdin

Both services can point straight at this repository layout:

- **Weblate** (per component): add a component with file format **JSON file**,
  monolingual, source file `locales/gui/en.json`, translation file mask
  `locales/gui/*.json` (and a second component with `locales/tui/en.json` /
  `locales/tui/*.json`). Enable *Synchronize with repository* or pull translations
  with a pull request; map Weblate language codes such as `zh_Hans` to the repository
  code `zh` in the component language settings.
- **Crowdin**: add a JSON file-based source group with `locales/gui/en.json` and a
  translation pattern `locales/gui/%two_letters_code%.json`, plus the same pair for the
  TUI. Set the language mapping if Crowdin uses a regional code for a locale in the
  manifest.

Weblate/Crowdin pull requests only change `locales/**/*.json`; review them with the
same checks above. `locales/manifest.json` is managed in the repository, not translated.

## Fallback, missing keys and RTL

- **Fallback:** the GUI `translate()` helper and the TUI `pick()`/`t()` lookup use the
  active locale first, then English, then the raw key (`?` in the TUI). Structured
  backend messages fall back to their embedded English `fallback` text when a key is
  unknown. The frontend tests cover partial catalogs with missing keys, and the TUI
  tests cover the same lookup table fallback and unknown-key handling.
- **Missing-key tests:** `crates/chipacabra-gui/ui/src/i18n/i18n.test.ts` verifies that
  every supported locale has the English key set and exercises fallback with partial
  catalogs; `crates/chipacabra-cli/src/tui/i18n/mod.rs` tests key parity, non-empty
  values, the manifest/table order and English fallback for a partial catalog.
- **RTL-safe layout:** all GUI CSS uses logical properties (`inset-inline-*`,
  `margin-inline-*`, `padding-inline-*`, `border-inline-*`, `text-align: start/end`) and
  the indeterminate progress animation has an explicit `:dir(rtl)` override. The
  manifest `direction` sets `dir` on `<html>`, so an `rtl` locale only needs its
  manifest entry and catalogs. `node scripts/check-rtl.mjs` (and `styles.test.ts`) audits
  GUI/page CSS and inline styles and rejects physical `left`/`right` properties.

## Documentation languages

The docs site (`site/`) and the root `README*.md`/`CHANGELOG*.md` mirrors remain in
English, Russian and Simplified Chinese. Adding another docs language means creating
`docs/<lang>/` mirrors for every English page, adding `site/i18n/<lang>.mjs` and a
`<lang>` entry in `scripts/build-docs-site.mjs`/`site/astro.config.mjs`, and updating
`scripts/check-docs.sh` to enforce the new mirror. Application UI locales and
documentation locales are independent: the Spanish UI catalog was added through the
flow above without duplicating any components.

## CI gate

`.github/workflows/ci.yml` runs `node scripts/check-locales.mjs` and
`node scripts/check-rtl.mjs` in the static-checks job. The GUI frontend tests and the
Rust workspace tests run the missing-key, fallback and manifest parity tests as part of
the normal test matrix.
