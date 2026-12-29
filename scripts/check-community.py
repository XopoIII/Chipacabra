#!/usr/bin/env python3
"""Validates GitHub issue templates and contributor entry points.

The GitHub new-issue UI reads `.github/ISSUE_TEMPLATE/config.yml` and the issue forms
in that directory. This stdlib-only check keeps the bug/feature templates and the
security pointer (private GitHub Security Advisories) present and structurally intact,
and verifies that CONTRIBUTING.md points to the development, localization, packaging
and release checklist guides.

Usage: python3 scripts/check-community.py
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
TEMPLATE_DIR = ROOT / ".github" / "ISSUE_TEMPLATE"
TEMPLATE_NAMES = ("config.yml", "bug_report.yml", "feature_request.yml")
ADVISORY_URL = "security/advisories/new"
CONTRIBUTING_URL = "CONTRIBUTING.md"
CONTRIBUTING_POINTERS = (
    "docs/development.md",
    "docs/localization.md",
    "docs/packaging.md",
    "docs/release-checklist.md",
    "SECURITY.md",
    "scripts/release-checklist.sh",
)
CHECKLIST_POINTERS = (
    "scripts/test_package_manifests.py",
    "scripts/test_deployment_templates.py",
    "scripts/check-community.py",
    "scripts/check-release-signing.py",
    "scripts/check-locales.mjs",
    "scripts/check-rtl.mjs",
    "--dry-run",
)

failures: list[str] = []


def fail(message: str) -> None:
    failures.append(message)


def read(relative: str) -> str:
    path = ROOT / relative
    if not path.is_file():
        fail(f"{relative}: missing")
        return ""
    text = path.read_text(encoding="utf-8")
    if not text.strip():
        fail(f"{relative}: empty")
    if "\t" in text:
        fail(f"{relative}: tab characters are not valid YAML indentation")
    return text


def require(condition: bool, message: str) -> None:
    if not condition:
        fail(message)


for name in TEMPLATE_NAMES:
    if not (TEMPLATE_DIR / name).is_file():
        fail(f".github/ISSUE_TEMPLATE/{name}: missing issue template file")

config = read(".github/ISSUE_TEMPLATE/config.yml")
require(
    re.search(r"(?m)^blank_issues_enabled:\s*false\s*$", config) is not None,
    ".github/ISSUE_TEMPLATE/config.yml: blank_issues_enabled must be false so the templates appear",
)
require("contact_links:" in config, ".github/ISSUE_TEMPLATE/config.yml: contact_links missing")
require(
    ADVISORY_URL in config,
    ".github/ISSUE_TEMPLATE/config.yml: security advisory contact link missing",
)
require(
    CONTRIBUTING_URL in config,
    ".github/ISSUE_TEMPLATE/config.yml: contributing guide contact link missing",
)

for name in ("bug_report.yml", "feature_request.yml"):
    relative = f".github/ISSUE_TEMPLATE/{name}"
    body = read(relative)
    for field in ("name:", "description:", "title:", "labels:", "body:"):
        require(
            re.search(rf"(?m)^{re.escape(field)}", body) is not None,
            f"{relative}: top-level field {field} missing",
        )
    for form_type in ("markdown", "textarea", "checkboxes"):
        require(
            f"- type: {form_type}" in body,
            f"{relative}: issue form needs a {form_type} field",
        )
    require(
        "validations:" in body and "required: true" in body,
        f"{relative}: required validation missing",
    )
    require(
        ADVISORY_URL in body or "SECURITY.md" in body,
        f"{relative}: security reporting pointer missing",
    )

contributing = read("CONTRIBUTING.md")
for pointer in CONTRIBUTING_POINTERS:
    require(pointer in contributing, f"CONTRIBUTING.md: missing pointer to {pointer}")

security = read("SECURITY.md")
require(
    ADVISORY_URL in security,
    "SECURITY.md: private GitHub Security Advisory link missing",
)

checklist = read("scripts/release-checklist.sh")
for pointer in CHECKLIST_POINTERS:
    require(
        pointer in checklist,
        f"scripts/release-checklist.sh: missing release validation step {pointer}",
    )

if failures:
    for message in failures:
        print(f"check-community: {message}", file=sys.stderr)
    print(f"\ncheck-community: {len(failures)} community file failure(s).", file=sys.stderr)
    sys.exit(1)

print("check-community: issue templates, security pointer, contributing guide and release checklist are present")
