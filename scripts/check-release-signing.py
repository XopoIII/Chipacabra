#!/usr/bin/env python3
"""Validates the conditional release code-signing configuration.

The release workflow must keep Authenticode and Developer ID/notarization hooks
enabled only by repository secrets, verify signed artifacts before upload, label
the unsigned path in SIGNING.txt and keep the documentation in sync. This check
uses only repository text and requires no certificates, secrets or network access.

Usage: python3 scripts/check-release-signing.py
"""

from __future__ import annotations

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
WORKFLOW = ROOT / ".github" / "workflows" / "release.yml"

failures: list[str] = []


def fail(message: str) -> None:
    failures.append(message)


def require(condition: bool, message: str) -> None:
    if not condition:
        fail(message)


def read(path: pathlib.Path) -> str:
    if not path.is_file():
        fail(f"{path.relative_to(ROOT)}: missing")
        return ""
    text = path.read_text(encoding="utf-8")
    if not text.strip():
        fail(f"{path.relative_to(ROOT)}: empty")
    return text


workflow = read(WORKFLOW)

for secret in (
    "secrets.WINDOWS_CERTIFICATE",
    "secrets.WINDOWS_CERTIFICATE_PASSWORD",
    "secrets.MACOS_CERTIFICATE",
    "secrets.MACOS_CERTIFICATE_PASSWORD",
    "secrets.MACOS_SIGNING_IDENTITY",
    "secrets.MACOS_NOTARY_KEY",
    "secrets.MACOS_NOTARY_KEY_ID",
    "secrets.MACOS_NOTARY_ISSUER",
    "secrets.MACOS_NOTARY_APPLE_ID",
    "secrets.MACOS_NOTARY_PASSWORD",
    "secrets.MACOS_NOTARY_TEAM_ID",
):
    require(secret in workflow, f"release.yml: missing conditional signing secret {secret}")

for snippet in (
    "Prepare Windows signing (optional)",
    "steps.windows_signing.outputs.configured == 'true'",
    "Import-PfxCertificate",
    "signtool",
    "Get-AuthenticodeSignature",
    "certificateThumbprint",
    "Prepare macOS signing (optional)",
    "signing=false",
    "--options runtime",
    "codesign --verify --deep --strict",
    "codesign -dv --verbose=4",
    "xcrun notarytool submit",
    "xcrun stapler staple",
    "xcrun stapler validate",
    "spctl --assess --type execute",
    "spctl --assess --type open",
    "Clean up macOS signing materials",
    "Label signing status",
    "signing-windows.txt",
    "signing-macos.txt",
    "signing-linux.txt",
    "SIGNING.txt",
):
    require(snippet in workflow, f"release.yml: missing release signing hook or verification: {snippet}")

require(
    "SIGNING.txt" in workflow.split("sha256sum", 1)[-1].split("\n", 1)[0],
    "release.yml: SHA256SUMS must include SIGNING.txt",
)

for relative in (
    "docs/packaging.md",
    "docs/ru/packaging.md",
    "docs/zh/packaging.md",
):
    text = read(ROOT / relative)
    for snippet in (
        "SIGNING.txt",
        "WINDOWS_CERTIFICATE",
        "WINDOWS_CERTIFICATE_PASSWORD",
        "MACOS_CERTIFICATE",
        "MACOS_CERTIFICATE_PASSWORD",
        "MACOS_SIGNING_IDENTITY",
        "MACOS_NOTARY_KEY",
        "MACOS_NOTARY_KEY_ID",
        "MACOS_NOTARY_ISSUER",
        "MACOS_NOTARY_APPLE_ID",
        "MACOS_NOTARY_PASSWORD",
        "MACOS_NOTARY_TEAM_ID",
        "Get-AuthenticodeSignature",
        "xcrun stapler validate",
        "SmartScreen",
        "Gatekeeper",
    ):
        require(snippet in text, f"{relative}: missing signing documentation: {snippet}")

for relative in ("README.md", "README.ru.md", "README.zh.md"):
    text = read(ROOT / relative)
    require("SIGNING.txt" in text, f"{relative}: missing SIGNING.txt verification note")

for relative in (
    "docs/release-checklist.md",
    "docs/ru/release-checklist.md",
    "docs/zh/release-checklist.md",
):
    text = read(ROOT / relative)
    for snippet in ("check-release-signing.py", "SIGNING.txt"):
        require(snippet in text, f"{relative}: missing release signing checklist pointer: {snippet}")

for relative in (
    "docs/development.md",
    "docs/ru/development.md",
    "docs/zh/development.md",
):
    text = read(ROOT / relative)
    require(
        "MACOS_SIGNING_IDENTITY" in text,
        f"{relative}: missing release signing secrets note",
    )

tauri_conf = read(ROOT / "crates/chipacabra-gui/tauri.conf.json")
require(
    '"hardenedRuntime": true' in tauri_conf,
    "tauri.conf.json: macOS hardenedRuntime must be enabled explicitly",
)

if failures:
    for message in failures:
        print(f"check-release-signing: {message}", file=sys.stderr)
    print(f"\ncheck-release-signing: {len(failures)} failure(s).", file=sys.stderr)
    sys.exit(1)

print("check-release-signing: conditional Windows/macOS signing hooks, verification and SIGNING.txt labels are configured")
