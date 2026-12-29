#!/usr/bin/env python3
"""Builds the signed-update manifests attached to a GitHub release.

Writes ``chipacabra-release.json`` (CLI self-update) and, when updater
artifacts are present, ``latest.json`` (Tauri updater) into ``dist``.
The CLI manifest is signed separately by the release workflow.
"""

import argparse
import datetime
import hashlib
import json
import pathlib
import sys

# Keep lowercase URLs in release manifests so clients built before the
# repository was renamed to Chipacabra still pass their URL prefix check.
# GitHub redirects the old repository path to the canonical one.
REPO = "Xopoiii/chipacabra"

CLI_ASSETS = {
    "x86_64-pc-windows-msvc": "cpc-x86_64-pc-windows-msvc.zip",
    "aarch64-apple-darwin": "cpc-aarch64-apple-darwin.tar.gz",
    "x86_64-apple-darwin": "cpc-x86_64-apple-darwin.tar.gz",
    "x86_64-unknown-linux-gnu": "cpc-x86_64-unknown-linux-gnu.tar.gz",
}

# Desktop assets inside the signed CLI manifest, used by standalone Linux
# tarball installs (`install.sh`) and by CLI/TUI full self-updates across OSes.
GUI_ASSETS = {
    "darwin-aarch64": "chipacabra-gui-aarch64-apple-darwin.app.tar.gz",
    "darwin-x86_64": "chipacabra-gui-x86_64-apple-darwin.app.tar.gz",
    "windows-x86_64": "chipacabra-gui-x86_64-pc-windows-msvc-setup.exe",
    "linux-x86_64": "chipacabra-gui-x86_64-unknown-linux-gnu.tar.gz",
    "linux-x86_64-deb": "chipacabra-gui-x86_64-unknown-linux-gnu.deb",
    "linux-x86_64-appimage": "Chipacabra-x86_64.AppImage",
}

GUI_PLATFORMS = {
    "darwin-aarch64": "chipacabra-gui-aarch64-apple-darwin.app.tar.gz",
    "darwin-x86_64": "chipacabra-gui-x86_64-apple-darwin.app.tar.gz",
    "windows-x86_64": "chipacabra-gui-x86_64-pc-windows-msvc-setup.exe",
    "linux-x86_64": "Chipacabra-x86_64.AppImage",
    "linux-x86_64-appimage": "Chipacabra-x86_64.AppImage",
    "linux-x86_64-deb": "chipacabra-gui-x86_64-unknown-linux-gnu.deb",
}


def sha256(path: pathlib.Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def release_url(version: str, name: str) -> str:
    return f"https://github.com/{REPO}/releases/download/v{version}/{name}"


def build_cli_manifest(dist: pathlib.Path, version: str, published: str) -> dict:
    assets = {}
    for target, name in CLI_ASSETS.items():
        asset = dist / name
        if not asset.is_file():
            raise SystemExit(f"missing CLI release asset: {asset}")
        assets[target] = {
            "name": name,
            "url": release_url(version, name),
            "sha256": sha256(asset),
            "size": asset.stat().st_size,
        }
    gui_assets = {}
    for platform, name in GUI_ASSETS.items():
        asset = dist / name
        if not asset.is_file():
            continue
        gui_assets[platform] = {
            "name": name,
            "url": release_url(version, name),
            "sha256": sha256(asset),
            "size": asset.stat().st_size,
        }
    manifest = {
        "schema": 1,
        "version": version,
        "publishedAt": published,
        "assets": assets,
    }
    if gui_assets:
        manifest["guiAssets"] = gui_assets
    return manifest


def extract_version_notes(text: str, version: str) -> str:
    """Returns only the `## Chipacabra v<version>` section from a notes file."""
    version = version.lstrip("v")
    heading = f"## Chipacabra v{version}"
    lines = text.splitlines()
    start = None
    for index, line in enumerate(lines):
        if line.strip() == heading:
            start = index
            break
    if start is None:
        return text.strip()
    end = len(lines)
    for index in range(start + 1, len(lines)):
        if lines[index].startswith("## "):
            end = index
            break
    return "\n".join(lines[start:end]).strip()


def read_release_notes(path: pathlib.Path, version: str) -> str:
    if not path.is_file():
        return ""
    return extract_version_notes(path.read_text(encoding="utf-8"), version)


def build_latest_json(dist: pathlib.Path, version: str, published: str) -> dict | None:
    platforms = {}
    for platform, filename in GUI_PLATFORMS.items():
        artifact = dist / filename
        signature = dist / f"{filename}.sig"
        if artifact.is_file() and signature.is_file():
            signature_text = signature.read_text(encoding="utf-8").strip()
            if not signature_text:
                raise SystemExit(f"empty updater signature: {signature}")
            platforms[platform] = {
                "signature": signature_text,
                "url": release_url(version, filename),
            }
    if not platforms:
        return None
    latest = {
        "version": version,
        "notes": read_release_notes(pathlib.Path("RELEASE_NOTES.md"), version),
        "pub_date": published,
        "platforms": platforms,
    }
    localized = {
        "notesRu": pathlib.Path("RELEASE_NOTES.ru.md"),
        "notesZh": pathlib.Path("RELEASE_NOTES.zh.md"),
    }
    for key, path in localized.items():
        text = read_release_notes(path, version)
        if text:
            latest[key] = text
    return latest


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--version", required=True)
    parser.add_argument("--dist", default="dist")
    parser.add_argument("--date", default=None)
    parser.add_argument("--notes-out", default=None)
    args = parser.parse_args()
    version = args.version.lstrip("v")
    published = args.date or datetime.datetime.now(datetime.timezone.utc).strftime(
        "%Y-%m-%dT%H:%M:%SZ"
    )
    dist = pathlib.Path(args.dist)
    cli_manifest = build_cli_manifest(dist, version, published)
    (dist / "chipacabra-release.json").write_text(
        json.dumps(cli_manifest, indent=2) + "\n", encoding="utf-8"
    )
    latest = build_latest_json(dist, version, published)
    if latest is not None:
        (dist / "latest.json").write_text(
            json.dumps(latest, indent=2) + "\n", encoding="utf-8"
        )
    if args.notes_out:
        notes_path = pathlib.Path(args.notes_out)
        notes_path.parent.mkdir(parents=True, exist_ok=True)
        notes_path.write_text(
            read_release_notes(pathlib.Path("RELEASE_NOTES.md"), version) + "\n",
            encoding="utf-8",
        )
    print(f"wrote CLI manifest for {version}")
    if latest is not None:
        print(f"wrote updater latest.json for {len(latest['platforms'])} platform(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
