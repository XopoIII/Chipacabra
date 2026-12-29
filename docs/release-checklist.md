# Release checklist

English · [Russian](ru/release-checklist.md) · [Chinese](zh/release-checklist.md)

Use this checklist before creating a release tag. The automated part is a safe local dry
run that runs the packaging validation and all release-time repository checks without
touching git, the network or external package channels:

```sh
sh scripts/release-checklist.sh --dry-run
```

CI runs the same dry run in the static-checks job on every push. With `--dry-run` the
script prints the tag and push commands but creates nothing. Without `--dry-run`, after
the checks pass it creates an annotated local tag `vX.Y.Z` only when the work tree is
clean and the tag does not exist; pushing the tag is always manual. See
[Package manager manifests](packaging.md) and [Building and development](development.md)
for the underlying commands.

## What the dry run validates

- **Project versions:** `Cargo.toml` workspace version and `chipacabra-core`/`chipacabra-app`
  dependency versions, `crates/chipacabra-gui/Cargo.toml`, `tauri.conf.json`,
  `ui/package.json`, both `ui/package-lock.json` version entries and the GUI version in
  `Sidebar.tsx` must match, mirroring the release workflow's preflight check.
- **Packaging validation:** `python3 scripts/test_package_manifests.py` generates and
  checks the WinGet (GUI and CLI), Homebrew cask/formula, Scoop and AUR outputs from
  synthetic assets, verifies the deterministic archive and fails on missing assets;
  `python3 scripts/test_deployment_templates.py` validates the unattended deployment
  templates.
- **Community files:** `python3 scripts/check-community.py` checks the issue templates,
  the private security advisory pointer, `CONTRIBUTING.md` and this checklist's script
  hooks.
- **Signing hooks:** `python3 scripts/check-release-signing.py` verifies that the release
  workflow keeps Windows Authenticode and macOS Developer ID/notarization hooks conditional
  on repository secrets, verifies signed artifacts and labels the unsigned path in
  `SIGNING.txt`; it requires no certificates or secrets.
- **Repository static gates:** file size, English-only artifacts, documentation mirrors
  and links, workflow action pins, localization key parity and the RTL-safe layout audit.

The full code gates still come from CI on the release commit (formatting, clippy, core
and GUI tests, frontend build and coverage, dependency policy, site build); wait for a
green run on `main` before tagging.

## Manual release steps

1. Confirm the release scope and ensure `main` CI is green.
2. Bump the version in `Cargo.toml` (workspace and dependency pins),
   `crates/chipacabra-gui/Cargo.toml`, `crates/chipacabra-gui/tauri.conf.json`,
   `crates/chipacabra-gui/ui/package.json`, `crates/chipacabra-gui/ui/package-lock.json`
   and `crates/chipacabra-gui/ui/src/components/Sidebar.tsx`.
3. Update `CHANGELOG.md` / `CHANGELOG.ru.md` / `CHANGELOG.zh.md` and
   `RELEASE_NOTES.md` / `RELEASE_NOTES.ru.md` / `RELEASE_NOTES.zh.md` together. The
   release notes describe only the current release: replace the previous release
   section instead of keeping older versions there (history lives in the changelog and
   GitHub Releases). Check that documentation does not claim unimplemented providers,
   install channels or signing guarantees.
4. Review issue templates, `CONTRIBUTING.md` and the guides in [docs/README.md](README.md)
   for released features and limitations.
5. Run `sh scripts/release-checklist.sh --dry-run` and fix every failure.
6. Commit the release changes and create the annotated tag:

   ```sh
   git tag -a vX.Y.Z -m "chipacabra vX.Y.Z"
   git push origin vX.Y.Z
   ```

7. Watch `.github/workflows/release.yml`: its preflight checks the tag against every
   project version; it builds and smoke-tests the CLI and GUI for every platform,
   generates and validates the release and package-manager manifests, uploads
   `chipacabra-packaging.tar.gz`, `SHA256SUMS`, `SIGNING.txt`, installers/archives and
   provenance attestations to the GitHub Release, and publishes the crates for stable
   tags. When signing secrets are configured the workflow verifies Authenticode on
   Windows and Developer ID/notarization/stapling on macOS and fails if verification
   fails; without secrets `SIGNING.txt` clearly labels artifacts unsigned.
8. Verify the GitHub Release assets and attestations, then validate the generated WinGet
   manifests locally on Windows before submitting them:

   ```sh
   winget validate --manifest target/packaging/winget/manifests/x/Xopoiii/Chipacabra/<version>
   winget validate --manifest target/packaging/winget/manifests/x/Xopoiii/Chipacabra/CLI/<version>
   ```

   Submit WinGet, Homebrew, Scoop and AUR updates following
   [Package manager manifests](packaging.md). Update README installation instructions
   only after a channel is actually live.
9. For prerelease tags (version with a suffix such as `v0.26.0-rc.1`), verify the
   prerelease flag and do not publish stable channel announcements.

## Roadmap and comparison note gate

Do not publish a standalone comparison or roadmap note until the distribution channels
(WinGet, Homebrew, Scoop, AUR or other live channels) and the P0 items (including
signing/notarization and supported release channels) are live. Never overstate
unimplemented support. The existing FAQ comparison may only describe current behavior
and limitations; see [FAQ](faq.md) and [Security policy](security.md).
