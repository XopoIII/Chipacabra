#!/usr/bin/env sh
# Release checklist: local version, packaging, community and documentation validation.
#
# Usage: sh scripts/release-checklist.sh [--dry-run]
#
# The script always runs the checks (version consistency across project files,
# packaging manifest tests, deployment template tests, community file validation and
# static documentation/localization/RTL checks). With --dry-run it only prints the tag
# and push commands. Without --dry-run it creates the annotated local tag vX.Y.Z when
# the work tree is clean and the tag does not exist; pushing the tag is always manual.
set -eu

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

dry_run=0
case "${1:-}" in
  --dry-run) dry_run=1 ;;
  "") ;;
  -h|--help)
    echo "Usage: sh scripts/release-checklist.sh [--dry-run]"
    exit 0
    ;;
  *)
    echo "release-checklist: unknown argument: $1" >&2
    echo "Usage: sh scripts/release-checklist.sh [--dry-run]" >&2
    exit 2
    ;;
esac
if [ "$#" -gt 1 ]; then
  echo "release-checklist: too many arguments" >&2
  echo "Usage: sh scripts/release-checklist.sh [--dry-run]" >&2
  exit 2
fi

PYTHON=""
for candidate in python3 python; do
  if command -v "$candidate" >/dev/null 2>&1 && "$candidate" -c "import sys" >/dev/null 2>&1; then
    PYTHON="$candidate"
    break
  fi
done
if [ -z "$PYTHON" ]; then
  echo "release-checklist: python3 or python is required" >&2
  exit 1
fi

if ! command -v node >/dev/null 2>&1; then
  echo "release-checklist: node is required for localization and RTL checks" >&2
  exit 1
fi

version=$(
  "$PYTHON" - <<'PY'
import json
import pathlib
import re
import tomllib

with open("Cargo.toml", "rb") as manifest:
    workspace = tomllib.load(manifest)["workspace"]
version = workspace["package"]["version"]
core_version = workspace["dependencies"]["chipacabra-core"]["version"]
app_version = workspace["dependencies"]["chipacabra-app"]["version"]
with open("crates/chipacabra-gui/Cargo.toml", "rb") as manifest:
    gui_version = tomllib.load(manifest)["package"]["version"]
tauri_version = json.loads(
    pathlib.Path("crates/chipacabra-gui/tauri.conf.json").read_text(encoding="utf-8")
)["version"]
ui_package = json.loads(
    pathlib.Path("crates/chipacabra-gui/ui/package.json").read_text(encoding="utf-8")
)["version"]
ui_lock = json.loads(
    pathlib.Path("crates/chipacabra-gui/ui/package-lock.json").read_text(encoding="utf-8")
)
sidebar = pathlib.Path(
    "crates/chipacabra-gui/ui/src/components/Sidebar.tsx"
).read_text(encoding="utf-8")
match = re.search(r'class="brand-sub">v([^<]+)<', sidebar)
if match is None:
    raise SystemExit("could not find the GUI version in Sidebar.tsx")
versions = {
    "crates/chipacabra-core dependency": core_version,
    "crates/chipacabra-app dependency": app_version,
    "crates/chipacabra-gui/Cargo.toml": gui_version,
    "crates/chipacabra-gui/tauri.conf.json": tauri_version,
    "crates/chipacabra-gui/ui/package.json": ui_package,
    "crates/chipacabra-gui/ui/package-lock.json": ui_lock["version"],
    "crates/chipacabra-gui/ui/package-lock.json packages": ui_lock["packages"][""]["version"],
    "crates/chipacabra-gui/ui/src/components/Sidebar.tsx": match.group(1),
}
mismatched = {name: value for name, value in versions.items() if value != version}
if mismatched:
    raise SystemExit(f"version mismatch against {version}: {mismatched}")
print(version)
PY
)

echo "release-checklist: version $version"
echo "release-checklist: packaging validation"
"$PYTHON" scripts/test_package_manifests.py
"$PYTHON" scripts/test_deployment_templates.py
echo "release-checklist: community files"
"$PYTHON" scripts/check-community.py
echo "release-checklist: release signing hooks"
"$PYTHON" scripts/check-release-signing.py
echo "release-checklist: static checks"
sh scripts/check-file-size.sh
sh scripts/check-english.sh
sh scripts/check-docs.sh
sh scripts/check-links.sh
sh scripts/check-actions.sh
node scripts/check-locales.mjs
node scripts/check-rtl.mjs

if [ "$dry_run" -eq 1 ]; then
  echo "release-checklist: dry run passed for v$version; no tag created"
  echo "  git tag -a v$version -m \"chipacabra v$version\""
  echo "  git push origin v$version"
  echo "  then verify the GitHub Release assets, SHA256SUMS, chipacabra-packaging.tar.gz and provenance"
  exit 0
fi

if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  echo "release-checklist: not inside a git work tree; use --dry-run outside a checkout" >&2
  exit 1
fi
if [ -n "$(git status --porcelain)" ]; then
  echo "release-checklist: work tree is not clean; commit first or use --dry-run" >&2
  exit 1
fi
tag="v$version"
if git rev-parse -q --verify "refs/tags/$tag" >/dev/null 2>&1; then
  echo "release-checklist: tag $tag already exists" >&2
  exit 1
fi
git tag -a "$tag" -m "chipacabra $tag"
echo "release-checklist: created annotated tag $tag"
echo "release-checklist: push it with: git push origin $tag"
