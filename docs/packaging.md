# Package manager manifests

English · [Russian](ru/packaging.md) · [Chinese](zh/packaging.md)

Chipacabra generates ready-to-submit package manager manifests from the release assets
on every release. The manifests are attached to the GitHub Release inside
`chipacabra-packaging.tar.gz`; they do not publish themselves to external repositories.

## Generate locally

Create the release assets in `dist/` (or download them from a release) and run:

```sh
python scripts/build-package-manifests.py \
  --version 0.25.1 \
  --dist dist \
  --out target/packaging \
  --date 2026-12-28
```

The script requires the eight release assets:

- `chipacabra-gui-x86_64-pc-windows-msvc-setup.exe`
- `cpc-x86_64-pc-windows-msvc.zip`
- `chipacabra-gui-aarch64-apple-darwin.dmg` and
  `chipacabra-gui-x86_64-apple-darwin.dmg`
- `cpc-aarch64-apple-darwin.tar.gz` and `cpc-x86_64-apple-darwin.tar.gz`
- `cpc-x86_64-unknown-linux-gnu.tar.gz`
- `Chipacabra-x86_64.AppImage`

It writes a deterministic `dist/chipacabra-packaging.tar.gz` containing:

- `winget/manifests/x/Xopoiii/...` — WinGet multi-file manifests in the
  `microsoft/winget-pkgs` directory layout for `Xopoiii.Chipacabra` (GUI NSIS installer)
  and `Xopoiii.Chipacabra.CLI` (portable `cpc.exe`);
- `homebrew/Casks/chipacabra.rb` — Homebrew cask for the macOS DMG;
- `homebrew/Formula/cpc.rb` — Homebrew formula for the `cpc` CLI on macOS and Linux;
- `scoop/cpc.json` — Scoop manifest for the Windows CLI archive;
- `aur/chipacabra-bin/` — AUR `PKGBUILD`, `.SRCINFO`, desktop entry and icon.

All outputs depend only on the asset bytes, version and `--date`, so two runs on the
same inputs produce byte-identical files and archive. Missing or empty assets fail the
run before anything is written.

## Validate

```sh
python scripts/test_package_manifests.py
```

On Windows with WinGet installed, validate the generated WinGet manifests before opening
a pull request:

```sh
winget validate --manifest target/packaging/winget/manifests/x/Xopoiii/Chipacabra/0.25.1
winget validate --manifest target/packaging/winget/manifests/x/Xopoiii/Chipacabra/CLI/0.25.1
```

`winget validate` is not available on the Linux release runner, so the release workflow
validates the outputs offline through the test suite and the strict asset checks; run the
WinGet validation locally when submitting.

## Release workflow

`.github/workflows/release.yml` runs the generator after the release assets and update
manifests are assembled. The resulting `chipacabra-packaging.tar.gz` is added to
`SHA256SUMS`, covered by the build provenance attestation and uploaded with the release
assets. Re-running a release workflow regenerates and replaces it. Run
`sh scripts/release-checklist.sh --dry-run` before tagging; see
[Release checklist](release-checklist.md).

## Submitting to channels

These channels need a maintainer account and external review; only update the main
README installation instructions after a channel is live.

- **WinGet** (`Xopoiii.Chipacabra`, `Xopoiii.Chipacabra.CLI`): fork
  `microsoft/winget-pkgs`, copy the two version directories under
  `manifests/x/Xopoiii/` from the archive, validate and open a pull request. The
  installer is currently unsigned; WinGet accepts unsigned manifests, but signing removes
  SmartScreen warnings.
- **Homebrew tap**: publish `Casks/chipacabra.rb` and `Formula/cpc.rb` in the
  `Xopoiii/homebrew-tap` repository (or submit the cask to `homebrew/cask` once macOS
  signing/notarization meets its policy).
- **Scoop**: put `bucket/cpc.json` in a Scoop bucket repository or submit it to
  `ScoopInstaller/Main`.
- **AUR**: publish the `chipacabra-bin` directory from the archive; regenerate `.SRCINFO`
  with `makepkg --printsrcinfo` after any manual PKGBUILD edit.

## Signing

Release artifacts are code-signed and notarized only when the signing secrets below are
configured. Without them the workflow keeps the unsigned path: Windows and Linux
artifacts are unsigned, the macOS GUI app is ad-hoc signed only, and every release
includes a `SIGNING.txt` asset that states the signing status of each platform. Secrets
and certificates are never stored in the repository, generated manifests or release
archives; code-signing secrets are separate from `TAURI_SIGNING_PRIVATE_KEY`, which
signs the updater artifacts.

### Windows Authenticode

Configure these GitHub Actions secrets:

- `WINDOWS_CERTIFICATE`: base64-encoded PFX code-signing certificate (for example
  `[Convert]::ToBase64String([IO.File]::ReadAllBytes('certificate.pfx'))` in PowerShell);
- `WINDOWS_CERTIFICATE_PASSWORD`: password for the PFX file.

The workflow imports the certificate into the runner's `CurrentUser\My` store, signs
`cpc.exe` with `signtool` (SHA-256 digest, DigiCert timestamp), and passes
`certificateThumbprint`, `digestAlgorithm: sha256` and `timestampUrl` to the Tauri build
so the GUI executable and NSIS installer are Authenticode-signed before Tauri creates
the Minisign updater signature. It then verifies every signed artifact with
`Get-AuthenticodeSignature`. If the secrets are missing, the same build runs unsigned
and `SIGNING.txt` says so.

### macOS Developer ID and notarization

Configure these GitHub Actions secrets:

- `MACOS_CERTIFICATE`: base64-encoded Developer ID Application `.p12` certificate (for
  example `openssl base64 -A -in certificate.p12 -out certificate-base64.txt`);
- `MACOS_CERTIFICATE_PASSWORD`: password for the `.p12` file;
- `MACOS_SIGNING_IDENTITY`: the identity name, for example
  `Developer ID Application: Your Name (TEAMID)`;
- notarization credentials, either App Store Connect API key: `MACOS_NOTARY_KEY`
  (base64-encoded `.p8` key), `MACOS_NOTARY_KEY_ID` and `MACOS_NOTARY_ISSUER`, or Apple
  ID: `MACOS_NOTARY_APPLE_ID`, `MACOS_NOTARY_PASSWORD` (app-specific password) and
  `MACOS_NOTARY_TEAM_ID`.

The workflow imports the certificate into an ephemeral keychain, signs the `cpc` CLI
binaries with the hardened runtime and a timestamp, and lets Tauri sign and notarize the
GUI app bundle. It then notarizes and staples the DMG, verifies
`codesign --verify --deep --strict`, `codesign -dv`, `spctl --assess` and
`xcrun stapler validate` (failing the build if any check fails), and deletes the
keychain and API key afterwards. Without signing secrets the macOS app stays ad-hoc
signed and the CLI binaries stay unsigned.

### What users see and how to verify

Unsigned Windows installers trigger a Microsoft Defender SmartScreen "unknown publisher"
warning; signed builds show the publisher name, although a new certificate can still
need time to accumulate SmartScreen reputation. Unsigned or ad-hoc macOS builds trigger
Gatekeeper warnings ("unidentified developer" / "cannot be verified"); Developer ID +
notarization + stapling lets a downloaded app open normally. Linux packages are unsigned
and rely on `SHA256SUMS` and repository signatures.

Every release includes `SHA256SUMS` and a `SIGNING.txt` status file, and all assets carry
GitHub build provenance attestations. Verify a downloaded asset with:

```sh
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify <asset> --repo Xopoiii/Chipacabra
```

On Windows verify Authenticode with `Get-AuthenticodeSignature <file>` (status `Valid`)
or `signtool verify /pa /v <file>`. On macOS verify the app or DMG with
`codesign --verify --deep --strict Chipacabra.app`,
`spctl --assess --type execute Chipacabra.app` and
`xcrun stapler validate Chipacabra.app`; the CLI binary can be checked with
`codesign --verify --strict cpc`.
