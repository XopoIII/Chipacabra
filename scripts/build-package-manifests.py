#!/usr/bin/env python3
"""Build ready-to-submit package manager manifests from Chipacabra release assets.

Reads the release assets from ``--dist`` and writes:

* WinGet multi-file manifests for the GUI installer and the CLI archive under
  ``winget/manifests/...`` in the layout expected by ``microsoft/winget-pkgs``;
* a Homebrew cask for the desktop app and a formula for the ``cpc`` CLI;
* a Scoop manifest for the ``cpc`` CLI;
* an AUR ``chipacabra-bin`` PKGBUILD, ``.SRCINFO``, desktop entry and icon.

Finally it packs everything into a deterministic
``chipacabra-packaging.tar.gz`` inside ``--dist`` so the release workflow can
checksum, attest and attach it. No network access is needed.
"""

from __future__ import annotations

import argparse
import datetime
import gzip
import hashlib
import io
import json
import pathlib
import shutil
import sys
import tarfile

REPO = "Xopoiii/Chipacabra"
PUBLISHER = "Xopoiii"
GUI_PACKAGE_ID = "Xopoiii.Chipacabra"
CLI_PACKAGE_ID = "Xopoiii.Chipacabra.CLI"
WINGET_MANIFEST_VERSION = "1.28.0"
PACKAGING_ARCHIVE = "chipacabra-packaging.tar.gz"

GUI_WINDOWS = "chipacabra-gui-x86_64-pc-windows-msvc-setup.exe"
CLI_WINDOWS = "cpc-x86_64-pc-windows-msvc.zip"
GUI_MAC_ARM = "chipacabra-gui-aarch64-apple-darwin.dmg"
GUI_MAC_INTEL = "chipacabra-gui-x86_64-apple-darwin.dmg"
CLI_MAC_ARM = "cpc-aarch64-apple-darwin.tar.gz"
CLI_MAC_INTEL = "cpc-x86_64-apple-darwin.tar.gz"
CLI_LINUX = "cpc-x86_64-unknown-linux-gnu.tar.gz"
GUI_LINUX_APPIMAGE = "Chipacabra-x86_64.AppImage"

REQUIRED_ASSETS = (
    GUI_WINDOWS,
    CLI_WINDOWS,
    GUI_MAC_ARM,
    GUI_MAC_INTEL,
    CLI_MAC_ARM,
    CLI_MAC_INTEL,
    CLI_LINUX,
    GUI_LINUX_APPIMAGE,
)

SHORT_DESCRIPTION = "Inventory-first software updater for Windows, macOS and Linux"
CASK_SHORT_DESCRIPTION = "Inventory-first software updater"
LONG_DESCRIPTION = (
    "Scans installed applications, checks winget, Homebrew, Mac App Store, Sparkle, "
    "GitHub Releases and other update sources, verifies installers before running them, "
    "and applies updates from CLI, TUI or desktop GUI."
)
CLI_SHORT_DESCRIPTION = "Command-line interface for the Chipacabra software updater"
CLI_LONG_DESCRIPTION = (
    "Scans installed applications and checks winget, Homebrew, Mac App Store, Sparkle, "
    "GitHub Releases and other update sources from the terminal, with verified "
    "installers and an interactive TUI."
)


def release_url(version: str, asset_name: str) -> str:
    return f"https://github.com/{REPO}/releases/download/v{version}/{asset_name}"


def release_tag_url(version: str) -> str:
    return f"https://github.com/{REPO}/releases/tag/v{version}"


def sha256_hex(path: pathlib.Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def yaml_quote(value: str) -> str:
    return json.dumps(value, ensure_ascii=True)


def write_text(path: pathlib.Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8", newline="\n")


def require_assets(dist: pathlib.Path) -> None:
    missing = []
    for name in REQUIRED_ASSETS:
        asset = dist / name
        if not asset.is_file() or asset.stat().st_size == 0:
            missing.append(name)
    if missing:
        raise SystemExit(
            "missing or empty release asset(s) in "
            f"{dist}: {', '.join(sorted(missing))}"
        )


def winget_dir(package_id: str, version: str) -> pathlib.Path:
    parts = package_id.split(".")
    first = parts[0][0].lower()
    return pathlib.Path("winget", "manifests", first, *parts, version)


def winget_version_manifest(package_id: str, version: str) -> str:
    return (
        f"# yaml-language-server: $schema=https://aka.ms/winget-manifest.version."
        f"{WINGET_MANIFEST_VERSION}.schema.json\n\n"
        f"PackageIdentifier: {yaml_quote(package_id)}\n"
        f"PackageVersion: {yaml_quote(version)}\n"
        "DefaultLocale: en-US\n"
        "ManifestType: version\n"
        f"ManifestVersion: {WINGET_MANIFEST_VERSION}\n"
    )


def winget_locale_manifest(
    package_id: str,
    version: str,
    package_name: str,
    short_description: str,
    description: str,
    moniker: str,
    tags: list[str],
) -> str:
    lines = [
        f"# yaml-language-server: $schema=https://aka.ms/winget-manifest.defaultLocale."
        f"{WINGET_MANIFEST_VERSION}.schema.json",
        "",
        f"PackageIdentifier: {yaml_quote(package_id)}",
        f"PackageVersion: {yaml_quote(version)}",
        "PackageLocale: en-US",
        f"Publisher: {yaml_quote(PUBLISHER)}",
        f"PublisherUrl: {yaml_quote(f'https://github.com/{REPO}')}",
        f"PublisherSupportUrl: {yaml_quote(f'https://github.com/{REPO}/issues')}",
        f"Author: {yaml_quote(PUBLISHER)}",
        f"PackageName: {yaml_quote(package_name)}",
        f"PackageUrl: {yaml_quote(f'https://github.com/{REPO}')}",
        'License: "MIT OR Apache-2.0"',
        f"LicenseUrl: {yaml_quote(f'https://github.com/{REPO}#license')}",
        f"Copyright: {yaml_quote(f'Copyright (c) {PUBLISHER}')}",
        f"ShortDescription: {yaml_quote(short_description)}",
        f"Description: {yaml_quote(description)}",
        f"Moniker: {yaml_quote(moniker)}",
        "Tags:",
        *(f"- {yaml_quote(tag)}" for tag in tags),
        f"ReleaseNotesUrl: {yaml_quote(release_tag_url(version))}",
        "ManifestType: defaultLocale",
        f"ManifestVersion: {WINGET_MANIFEST_VERSION}",
    ]
    return "\n".join(lines) + "\n"


def build_winget(dist: pathlib.Path, out: pathlib.Path, version: str, date: str) -> None:
    gui_installer_sha = sha256_hex(dist / GUI_WINDOWS).upper()
    cli_archive_sha = sha256_hex(dist / CLI_WINDOWS).upper()

    gui_dir = out / winget_dir(GUI_PACKAGE_ID, version)
    write_text(
        gui_dir / f"{GUI_PACKAGE_ID}.yaml",
        winget_version_manifest(GUI_PACKAGE_ID, version),
    )
    write_text(
        gui_dir / f"{GUI_PACKAGE_ID}.locale.en-US.yaml",
        winget_locale_manifest(
            GUI_PACKAGE_ID,
            version,
            "Chipacabra",
            SHORT_DESCRIPTION,
            LONG_DESCRIPTION,
            "chipacabra",
            [
                "software-updater",
                "updater",
                "package-manager",
                "winget",
                "homebrew",
                "cli",
                "gui",
            ],
        ),
    )
    gui_installer = "\n".join(
        [
            f"# yaml-language-server: $schema=https://aka.ms/winget-manifest.installer."
            f"{WINGET_MANIFEST_VERSION}.schema.json",
            "",
            f"PackageIdentifier: {yaml_quote(GUI_PACKAGE_ID)}",
            f"PackageVersion: {yaml_quote(version)}",
            f"ReleaseDate: {date}",
            "Scope: user",
            "InstallModes:",
            "- interactive",
            "- silent",
            "- silentWithProgress",
            "UpgradeBehavior: install",
            "Installers:",
            "- Architecture: x64",
            "  InstallerType: nullsoft",
            f"  InstallerUrl: {yaml_quote(release_url(version, GUI_WINDOWS))}",
            f"  InstallerSha256: {gui_installer_sha}",
            "  InstallerSwitches:",
            '    Silent: "/S"',
            '    SilentWithProgress: "/S"',
            '    InstallLocation: "/D=<INSTALLPATH>"',
            "ManifestType: installer",
            f"ManifestVersion: {WINGET_MANIFEST_VERSION}",
            "",
        ]
    )
    write_text(gui_dir / f"{GUI_PACKAGE_ID}.installer.yaml", gui_installer)

    cli_dir = out / winget_dir(CLI_PACKAGE_ID, version)
    write_text(
        cli_dir / f"{CLI_PACKAGE_ID}.yaml",
        winget_version_manifest(CLI_PACKAGE_ID, version),
    )
    write_text(
        cli_dir / f"{CLI_PACKAGE_ID}.locale.en-US.yaml",
        winget_locale_manifest(
            CLI_PACKAGE_ID,
            version,
            "Chipacabra CLI",
            CLI_SHORT_DESCRIPTION,
            CLI_LONG_DESCRIPTION,
            "chipacabra-cpc",
            ["software-updater", "updater", "package-manager", "winget", "homebrew", "cli"],
        ),
    )
    cli_installer = "\n".join(
        [
            f"# yaml-language-server: $schema=https://aka.ms/winget-manifest.installer."
            f"{WINGET_MANIFEST_VERSION}.schema.json",
            "",
            f"PackageIdentifier: {yaml_quote(CLI_PACKAGE_ID)}",
            f"PackageVersion: {yaml_quote(version)}",
            f"ReleaseDate: {date}",
            "Installers:",
            "- Architecture: x64",
            "  InstallerType: zip",
            "  NestedInstallerType: portable",
            "  NestedInstallerFiles:",
            '  - RelativeFilePath: "cpc.exe"',
            '    PortableCommandAlias: "cpc"',
            f"  InstallerUrl: {yaml_quote(release_url(version, CLI_WINDOWS))}",
            f"  InstallerSha256: {cli_archive_sha}",
            "ManifestType: installer",
            f"ManifestVersion: {WINGET_MANIFEST_VERSION}",
            "",
        ]
    )
    write_text(cli_dir / f"{CLI_PACKAGE_ID}.installer.yaml", cli_installer)


def build_homebrew(dist: pathlib.Path, out: pathlib.Path, version: str) -> None:
    gui_arm_sha = sha256_hex(dist / GUI_MAC_ARM)
    gui_intel_sha = sha256_hex(dist / GUI_MAC_INTEL)
    cli_arm_sha = sha256_hex(dist / CLI_MAC_ARM)
    cli_intel_sha = sha256_hex(dist / CLI_MAC_INTEL)
    cli_linux_sha = sha256_hex(dist / CLI_LINUX)

    cask = "\n".join(
        [
            "# typed: strict",
            "# frozen_string_literal: true",
            "",
            'cask "chipacabra" do',
            '  arch arm: "aarch64", intel: "x86_64"',
            "",
            f'  version "{version}"',
            f'  sha256 arm:   "{gui_arm_sha}",',
            f'         intel: "{gui_intel_sha}"',
            "",
            '  url "https://github.com/'
            + REPO
            + '/releases/download/v#{version}/chipacabra-gui-#{arch}-apple-darwin.dmg"',
            '  name "Chipacabra"',
            f'  desc "{CASK_SHORT_DESCRIPTION}"',
            f'  homepage "https://github.com/{REPO}"',
            "",
            "  livecheck do",
            "    url :url",
            "    strategy :github_latest",
            "  end",
            "",
            "  depends_on :macos",
            "",
            '  app "Chipacabra.app"',
            "end",
            "",
        ]
    )
    write_text(out / "homebrew" / "Casks" / "chipacabra.rb", cask)

    formula = "\n".join(
        [
            "# frozen_string_literal: true",
            "",
            "class Cpc < Formula",
            f'  desc "{CLI_SHORT_DESCRIPTION}"',
            f'  homepage "https://github.com/{REPO}"',
            f'  version "{version}"',
            '  license any_of: ["MIT", "Apache-2.0"]',
            "",
            "  on_macos do",
            "    on_arm do",
            f'      url "{release_url(version, CLI_MAC_ARM)}"',
            f'      sha256 "{cli_arm_sha}"',
            "    end",
            "",
            "    on_intel do",
            f'      url "{release_url(version, CLI_MAC_INTEL)}"',
            f'      sha256 "{cli_intel_sha}"',
            "    end",
            "  end",
            "",
            "  on_linux do",
            "    on_intel do",
            f'      url "{release_url(version, CLI_LINUX)}"',
            f'      sha256 "{cli_linux_sha}"',
            "    end",
            "  end",
            "",
            "  def install",
            '    bin.install "cpc"',
            "  end",
            "",
            "  test do",
            '    assert_match version.to_s, shell_output("#{bin}/cpc --version")',
            "  end",
            "end",
            "",
        ]
    )
    write_text(out / "homebrew" / "Formula" / "cpc.rb", formula)


def build_scoop(dist: pathlib.Path, out: pathlib.Path, version: str) -> None:
    manifest = {
        "version": version,
        "description": CLI_SHORT_DESCRIPTION,
        "homepage": f"https://github.com/{REPO}",
        "license": "MIT OR Apache-2.0",
        "architecture": {
            "64bit": {
                "url": release_url(version, CLI_WINDOWS),
                "hash": sha256_hex(dist / CLI_WINDOWS),
                "bin": "cpc.exe",
            }
        },
        "checkver": {"github": f"https://github.com/{REPO}"},
        "autoupdate": {
            "architecture": {
                "64bit": {"url": release_url("$version", CLI_WINDOWS)}
            }
        },
    }
    write_text(
        out / "scoop" / "cpc.json",
        json.dumps(manifest, indent=2) + "\n",
    )


def build_aur(
    dist: pathlib.Path, out: pathlib.Path, version: str, icon_path: pathlib.Path
) -> None:
    if not icon_path.is_file():
        raise SystemExit(f"missing icon for AUR package: {icon_path}")

    aur_dir = out / "aur" / "chipacabra-bin"
    desktop = "\n".join(
        [
            "[Desktop Entry]",
            "Type=Application",
            "Name=Chipacabra",
            f"Comment={SHORT_DESCRIPTION}",
            "Exec=/opt/chipacabra/chipacabra-gui.AppImage %U",
            "Icon=chipacabra",
            "Terminal=false",
            "Categories=Utility;",
            "MimeType=x-scheme-handler/chipacabra;",
            "",
        ]
    )
    desktop_bytes = desktop.encode("utf-8")
    icon_bytes = icon_path.read_bytes()
    appimage_sha = sha256_hex(dist / GUI_LINUX_APPIMAGE)
    cli_sha = sha256_hex(dist / CLI_LINUX)
    desktop_sha = sha256_bytes(desktop_bytes)
    icon_sha = sha256_bytes(icon_bytes)

    write_text(aur_dir / "chipacabra.desktop", desktop)
    (aur_dir / "chipacabra.png").write_bytes(icon_bytes)

    appimage_url = release_url(version, GUI_LINUX_APPIMAGE)
    cli_url = release_url(version, CLI_LINUX)
    pkgbuild = "\n".join(
        [
            f"# Maintainer: {PUBLISHER} <https://github.com/{PUBLISHER}>",
            "pkgname=chipacabra-bin",
            f"pkgver={version}",
            "pkgrel=1",
            f'pkgdesc="{SHORT_DESCRIPTION}"',
            "arch=('x86_64')",
            f'url="https://github.com/{REPO}"',
            "license=('MIT' 'Apache-2.0')",
            "depends=('glibc')",
            "optdepends=('fuse2: mount AppImages')",
            "provides=('chipacabra' 'cpc')",
            "conflicts=('chipacabra' 'cpc')",
            "options=('!strip')",
            'noextract=("chipacabra-gui-${pkgver}.AppImage")',
            "source=(",
            f'  "chipacabra-gui-${{pkgver}}.AppImage::{appimage_url}"',
            f'  "cpc-${{pkgver}}.tar.gz::{cli_url}"',
            '  "chipacabra.desktop"',
            '  "chipacabra.png"',
            ")",
            "sha256sums=(",
            f"  '{appimage_sha}'",
            f"  '{cli_sha}'",
            f"  '{desktop_sha}'",
            f"  '{icon_sha}'",
            ")",
            "package() {",
            '  install -Dm755 "${srcdir}/chipacabra-gui-${pkgver}.AppImage" "${pkgdir}/opt/chipacabra/chipacabra-gui.AppImage"',
            '  install -Dm755 "${srcdir}/cpc" "${pkgdir}/usr/bin/cpc"',
            '  ln -s /opt/chipacabra/chipacabra-gui.AppImage "${pkgdir}/usr/bin/chipacabra"',
            '  install -Dm644 "${srcdir}/chipacabra.desktop" "${pkgdir}/usr/share/applications/chipacabra.desktop"',
            '  install -Dm644 "${srcdir}/chipacabra.png" "${pkgdir}/usr/share/icons/hicolor/128x128/apps/chipacabra.png"',
            "}",
            "",
        ]
    )
    write_text(aur_dir / "PKGBUILD", pkgbuild)

    srcinfo = "\n".join(
        [
            "pkgbase = chipacabra-bin",
            f"\tpkgdesc = {SHORT_DESCRIPTION}",
            f"\tpkgver = {version}",
            "\tpkgrel = 1",
            f"\turl = https://github.com/{REPO}",
            "\tarch = x86_64",
            "\tlicense = MIT",
            "\tlicense = Apache-2.0",
            "\tdepends = glibc",
            "\toptdepends = fuse2: mount AppImages",
            "\tprovides = chipacabra",
            "\tprovides = cpc",
            "\tconflicts = chipacabra",
            "\tconflicts = cpc",
            f"\tnoextract = chipacabra-gui-{version}.AppImage",
            "\toptions = !strip",
            f"\tsource = chipacabra-gui-{version}.AppImage::{appimage_url}",
            f"\tsource = cpc-{version}.tar.gz::{cli_url}",
            "\tsource = chipacabra.desktop",
            "\tsource = chipacabra.png",
            f"\tsha256sums = {appimage_sha}",
            f"\tsha256sums = {cli_sha}",
            f"\tsha256sums = {desktop_sha}",
            f"\tsha256sums = {icon_sha}",
            "",
            "pkgname = chipacabra-bin",
            "",
        ]
    )
    write_text(aur_dir / ".SRCINFO", srcinfo)


def build_archive(out: pathlib.Path, archive_path: pathlib.Path) -> None:
    files = sorted(
        (path for path in out.rglob("*") if path.is_file()),
        key=lambda path: path.relative_to(out).as_posix(),
    )
    if not files:
        raise SystemExit(f"no packaging files were generated in {out}")
    buffer = io.BytesIO()
    with gzip.GzipFile(fileobj=buffer, mode="wb", filename="", mtime=0) as gz:
        with tarfile.open(fileobj=gz, mode="w", format=tarfile.GNU_FORMAT) as tar:
            for path in files:
                data = path.read_bytes()
                rel = path.relative_to(out).as_posix()
                info = tarfile.TarInfo(name=f"chipacabra-packaging/{rel}")
                info.size = len(data)
                info.mtime = 0
                info.mode = 0o644
                info.uid = 0
                info.gid = 0
                info.uname = ""
                info.gname = ""
                tar.addfile(info, io.BytesIO(data))
    archive_path.parent.mkdir(parents=True, exist_ok=True)
    archive_path.write_bytes(buffer.getvalue())


def build(
    dist: pathlib.Path,
    out: pathlib.Path,
    version: str,
    date: str,
    repo_root: pathlib.Path,
) -> pathlib.Path:
    version = version.strip().removeprefix("v")
    if not version:
        raise SystemExit("version must not be empty")
    require_assets(dist)

    for generated in ("winget", "homebrew", "scoop", "aur"):
        target = out / generated
        if target.exists():
            shutil.rmtree(target)
    out.mkdir(parents=True, exist_ok=True)

    build_winget(dist, out, version, date)
    build_homebrew(dist, out, version)
    build_scoop(dist, out, version)
    build_aur(
        dist,
        out,
        version,
        repo_root / "crates" / "chipacabra-gui" / "icons" / "128x128.png",
    )

    archive_path = dist / PACKAGING_ARCHIVE
    build_archive(out, archive_path)
    return archive_path


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True)
    parser.add_argument("--dist", default="dist")
    parser.add_argument("--out", default="target/packaging")
    parser.add_argument(
        "--date",
        default=datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d"),
    )
    args = parser.parse_args(argv)
    repo_root = pathlib.Path(__file__).resolve().parents[1]
    archive = build(
        pathlib.Path(args.dist),
        pathlib.Path(args.out),
        args.version,
        args.date,
        repo_root,
    )
    print(f"wrote package manager manifests and {archive}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
