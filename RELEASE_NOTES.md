# Release notes

English · [Russian](RELEASE_NOTES.ru.md) · [Chinese](RELEASE_NOTES.zh.md)

## Chipacabra v0.29.0

Hardens frontend and release quality with strict Oxc lint and formatting gates, a modular GUI codebase, accessibility improvements for dialogs and status announcements, and refreshed dependencies.

### Highlights

- **Strict frontend quality gates:** Oxlint and Oxfmt are enforced with all correctness, suspicious, pedantic and perf rules as errors, clippy-style limits (cognitive complexity 15, depth 5, params 4, 500 lines per file, 120 lines per function, no `any` or non-null assertions). The 500-line file cap now covers `.rs`, `.ts`, `.tsx` and `.css`.
- **Modular GUI architecture:** `App.tsx` is reduced from ~3,800 lines to ~34, with hooks and controllers under `src/app/`, dialogs, inspector, cleanup, updates and list views split into focused modules, CSS split into `src/styles/*.css`, and tests split per feature while preserving behavior.
- **Accessibility:** dialogs share a focus trap that focuses the first control, cycles Tab/Shift+Tab inside the dialog and restores focus on close; the status bar is a live `<output>` region, error notices use `role="alert"`, and `:focus-visible` styles cover links, textareas and focusable elements.
- **Build and CI hardening:** shellcheck, a `CHIPACABRA_CLI_ONLY=1` installer smoke test and PowerShell syntax checks for install and deployment scripts run in CI and pre-commit; Vitest coverage thresholds are 99% statements, 98% functions, 90% branches and 99% lines; frontend builds split vendor, xterm and lucide chunks without size warnings.
- **Dependency refresh and fixes:** Rust workspace and GUI lockfiles, frontend (`lucide-solid` 1.97) and docs site (Astro 7.5.5, Starlight 0.43.4) dependencies are updated; ureq 3.6.1 plain-HTTP proxy forwarding is covered by tests; Solid dev reactivity warnings in inspector copy feedback, the active-sources list and the apps dock filter are fixed, and jsdom canvas warnings are silenced in tests.
