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

The manifests work with the current unsigned artifacts, but Windows Authenticode signing
and macOS Developer ID signing plus notarization are still required for clean first-run
trust. That work is tracked in the local work plan; secrets and certificates are never
stored in the repository or in generated manifests.
