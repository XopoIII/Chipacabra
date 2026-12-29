#!/usr/bin/env python3
"""Tests for scripts/build-package-manifests.py.

Run with ``python3 scripts/test_package_manifests.py`` (or with any Python 3.10+).
Uses only temporary directories and synthetic release assets; no network access.
"""

from __future__ import annotations

import hashlib
import importlib.util
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts" / "build-package-manifests.py"


def load_generator():
    spec = importlib.util.spec_from_file_location("build_package_manifests", SCRIPT)
    if spec is None or spec.loader is None:
        raise RuntimeError("cannot load build-package-manifests.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


GENERATOR = load_generator()


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def make_dist(root: pathlib.Path) -> dict[str, bytes]:
    dist = root / "dist"
    dist.mkdir(parents=True)
    assets = {}
    for index, name in enumerate(GENERATOR.REQUIRED_ASSETS):
        data = f"asset-{index}-{name}\n".encode()
        (dist / name).write_bytes(data)
        assets[name] = data
    return assets


def run_generator(
    dist: pathlib.Path, out: pathlib.Path, version: str = "v0.25.1", date: str = "2026-12-28"
) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [
            sys.executable,
            str(SCRIPT),
            "--version",
            version,
            "--dist",
            str(dist),
            "--out",
            str(out),
            "--date",
            date,
        ],
        capture_output=True,
        text=True,
    )


class PackageManifestTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.temp.name)
        self.assets = make_dist(self.root)
        self.out = self.root / "out"
        result = run_generator(self.root / "dist", self.out)
        self.assertEqual(result.returncode, 0, result.stderr)

    def tearDown(self) -> None:
        self.temp.cleanup()

    def test_winget_gui_and_cli_manifests(self) -> None:
        version = "0.25.1"
        gui_dir = self.out / "winget/manifests/x/Xopoiii/Chipacabra" / version
        cli_dir = self.out / "winget/manifests/x/Xopoiii/Chipacabra/CLI" / version

        gui_version = (gui_dir / "Xopoiii.Chipacabra.yaml").read_text(encoding="utf-8")
        self.assertIn('PackageIdentifier: "Xopoiii.Chipacabra"', gui_version)
        self.assertIn('PackageVersion: "0.25.1"', gui_version)
        self.assertIn("ManifestVersion: 1.28.0", gui_version)
        self.assertIn("ManifestType: version", gui_version)

        gui_locale = (gui_dir / "Xopoiii.Chipacabra.locale.en-US.yaml").read_text(
            encoding="utf-8"
        )
        for required in (
            "PackageLocale: en-US",
            'Publisher: "Xopoiii"',
            "License: \"MIT OR Apache-2.0\"",
            "ShortDescription:",
            "ManifestType: defaultLocale",
        ):
            self.assertIn(required, gui_locale)

        gui_installer = (gui_dir / "Xopoiii.Chipacabra.installer.yaml").read_text(
            encoding="utf-8"
        )
        expected_url = (
            "https://github.com/Xopoiii/Chipacabra/releases/download/v0.25.1/"
            + GENERATOR.GUI_WINDOWS
        )
        self.assertIn(f'InstallerUrl: "{expected_url}"', gui_installer)
        self.assertIn(
            f"InstallerSha256: {sha256(self.assets[GENERATOR.GUI_WINDOWS]).upper()}",
            gui_installer,
        )
        self.assertIn("InstallerType: nullsoft", gui_installer)
        self.assertIn("Architecture: x64", gui_installer)
        self.assertIn("ReleaseDate: 2026-12-28", gui_installer)

        cli_installer = (cli_dir / "Xopoiii.Chipacabra.CLI.installer.yaml").read_text(
            encoding="utf-8"
        )
        self.assertIn('PackageIdentifier: "Xopoiii.Chipacabra.CLI"', cli_installer)
        self.assertIn("InstallerType: zip", cli_installer)
        self.assertIn("NestedInstallerType: portable", cli_installer)
        self.assertIn('PortableCommandAlias: "cpc"', cli_installer)
        self.assertIn(
            f"InstallerSha256: {sha256(self.assets[GENERATOR.CLI_WINDOWS]).upper()}",
            cli_installer,
        )
        self.assertIn(
            "https://github.com/Xopoiii/Chipacabra/releases/download/v0.25.1/"
            + GENERATOR.CLI_WINDOWS,
            cli_installer,
        )

    def test_homebrew_cask_and_formula(self) -> None:
        cask = (self.out / "homebrew/Casks/chipacabra.rb").read_text(encoding="utf-8")
        self.assertIn('cask "chipacabra" do', cask)
        self.assertIn('arch arm: "aarch64", intel: "x86_64"', cask)
        self.assertIn('version "0.25.1"', cask)
        self.assertIn(
            f'arm:   "{sha256(self.assets[GENERATOR.GUI_MAC_ARM])}"', cask
        )
        self.assertIn(
            f'intel: "{sha256(self.assets[GENERATOR.GUI_MAC_INTEL])}"', cask
        )
        self.assertIn(
            "releases/download/v#{version}/chipacabra-gui-#{arch}-apple-darwin.dmg",
            cask,
        )
        self.assertNotIn("verified:", cask)
        self.assertNotIn("macOS", cask)
        self.assertIn("depends_on :macos", cask)
        self.assertIn('app "Chipacabra.app"', cask)

        formula = (self.out / "homebrew/Formula/cpc.rb").read_text(encoding="utf-8")
        self.assertIn("# frozen_string_literal: true", formula)
        self.assertIn("class Cpc < Formula", formula)
        self.assertIn('version "0.25.1"', formula)
        self.assertIn(
            f'url "https://github.com/Xopoiii/Chipacabra/releases/download/v0.25.1/'
            f'{GENERATOR.CLI_MAC_ARM}"',
            formula,
        )
        self.assertIn(f'sha256 "{sha256(self.assets[GENERATOR.CLI_MAC_ARM])}"', formula)
        self.assertIn(
            f'sha256 "{sha256(self.assets[GENERATOR.CLI_MAC_INTEL])}"', formula
        )
        self.assertIn(
            f'sha256 "{sha256(self.assets[GENERATOR.CLI_LINUX])}"', formula
        )
        self.assertIn('bin.install "cpc"', formula)

    def test_scoop_manifest(self) -> None:
        manifest = json.loads(
            (self.out / "scoop/cpc.json").read_text(encoding="utf-8")
        )
        self.assertEqual(manifest["version"], "0.25.1")
        self.assertEqual(manifest["license"], "MIT OR Apache-2.0")
        entry = manifest["architecture"]["64bit"]
        self.assertEqual(
            entry["url"],
            "https://github.com/Xopoiii/Chipacabra/releases/download/v0.25.1/"
            + GENERATOR.CLI_WINDOWS,
        )
        self.assertEqual(entry["hash"], sha256(self.assets[GENERATOR.CLI_WINDOWS]))
        self.assertEqual(entry["bin"], "cpc.exe")
        self.assertEqual(
            manifest["autoupdate"]["architecture"]["64bit"]["url"],
            "https://github.com/Xopoiii/Chipacabra/releases/download/v$version/"
            + GENERATOR.CLI_WINDOWS,
        )

    def test_aur_package(self) -> None:
        aur = self.out / "aur/chipacabra-bin"
        pkgbuild = (aur / "PKGBUILD").read_text(encoding="utf-8")
        srcinfo = (aur / ".SRCINFO").read_text(encoding="utf-8")
        desktop = (aur / "chipacabra.desktop").read_text(encoding="utf-8")
        icon = (aur / "chipacabra.png").read_bytes()

        self.assertIn("pkgname=chipacabra-bin", pkgbuild)
        self.assertIn("pkgver=0.25.1", pkgbuild)
        self.assertIn("options=('!strip')", pkgbuild)
        self.assertIn('noextract=("chipacabra-gui-${pkgver}.AppImage")', pkgbuild)
        self.assertIn("chipacabra-gui-${pkgver}.AppImage::", pkgbuild)
        self.assertIn("cpc-${pkgver}.tar.gz::", pkgbuild)
        self.assertLess(
            pkgbuild.index('install -Dm755 "${srcdir}/cpc" "${pkgdir}/usr/bin/cpc"'),
            pkgbuild.index('ln -s /opt/chipacabra/chipacabra-gui.AppImage "${pkgdir}/usr/bin/chipacabra"'),
        )
        self.assertIn(f"'{sha256(self.assets[GENERATOR.GUI_LINUX_APPIMAGE])}'", pkgbuild)
        self.assertIn(f"'{sha256(self.assets[GENERATOR.CLI_LINUX])}'", pkgbuild)
        self.assertIn(f"'{sha256(desktop.encode())}'", pkgbuild)
        self.assertIn(f"'{sha256(icon)}'", pkgbuild)
        self.assertIn("pkgbase = chipacabra-bin", srcinfo)
        self.assertIn("\tpkgver = 0.25.1", srcinfo)
        self.assertIn("\tnoextract = chipacabra-gui-0.25.1.AppImage", srcinfo)
        self.assertIn("\toptions = !strip", srcinfo)
        self.assertIn("\tsource = chipacabra-gui-0.25.1.AppImage::", srcinfo)
        self.assertIn("\tsource = cpc-0.25.1.tar.gz::", srcinfo)
        self.assertIn("Exec=/opt/chipacabra/chipacabra-gui.AppImage %U", desktop)
        self.assertIn("MimeType=x-scheme-handler/chipacabra;", desktop)
        source_icon = (
            ROOT / "crates/chipacabra-gui/icons/128x128.png"
        ).read_bytes()
        self.assertEqual(icon, source_icon)
        if sys.platform.startswith("linux") and shutil.which("bash"):
            srcdir = self.root / "aur-src"
            pkgdir = self.root / "aur-pkg"
            srcdir.mkdir()
            pkgdir.mkdir()
            (srcdir / "chipacabra-gui-0.25.1.AppImage").write_bytes(b"appimage")
            (srcdir / "cpc").write_bytes(b"cpc")
            (srcdir / "chipacabra.desktop").write_text(desktop, encoding="utf-8")
            (srcdir / "chipacabra.png").write_bytes(icon)
            run_pkg = subprocess.run(
                [
                    "bash",
                    "-euo",
                    "pipefail",
                    "-c",
                    'source "$1"; srcdir="$2"; pkgdir="$3"; package',
                    "aur-test",
                    str(aur / "PKGBUILD"),
                    str(srcdir),
                    str(pkgdir),
                ],
                capture_output=True,
                text=True,
            )
            self.assertEqual(run_pkg.returncode, 0, run_pkg.stderr)
            self.assertTrue((pkgdir / "opt/chipacabra/chipacabra-gui.AppImage").is_file())
            self.assertTrue((pkgdir / "usr/bin/cpc").is_file())
            self.assertTrue((pkgdir / "usr/bin/chipacabra").is_symlink())
            self.assertEqual(
                os.readlink(pkgdir / "usr/bin/chipacabra"),
                "/opt/chipacabra/chipacabra-gui.AppImage",
            )

    def test_archive_is_deterministic_and_complete(self) -> None:
        archive_path = self.root / "dist" / GENERATOR.PACKAGING_ARCHIVE
        self.assertTrue(archive_path.is_file())
        first_bytes = archive_path.read_bytes()

        other = self.root / "second"
        make_dist(other)
        other_out = other / "out"
        result = run_generator(other / "dist", other_out)
        self.assertEqual(result.returncode, 0, result.stderr)
        second_bytes = (other / "dist" / GENERATOR.PACKAGING_ARCHIVE).read_bytes()
        self.assertEqual(first_bytes, second_bytes)
        for path in sorted(self.out.rglob("*")):
            if path.is_file():
                rel = path.relative_to(self.out)
                self.assertEqual(path.read_bytes(), (other_out / rel).read_bytes())

        with tarfile.open(archive_path, mode="r:gz") as tar:
            names = tar.getnames()
            self.assertEqual(names, sorted(names))
            self.assertTrue(names)
            self.assertTrue(all(name.startswith("chipacabra-packaging/") for name in names))
            for member in tar.getmembers():
                self.assertEqual(member.mtime, 0)
                self.assertEqual(member.uid, 0)
                self.assertEqual(member.gid, 0)
            self.assertIn(
                "chipacabra-packaging/winget/manifests/x/Xopoiii/Chipacabra/0.25.1/"
                "Xopoiii.Chipacabra.installer.yaml",
                names,
            )

    def test_missing_asset_fails(self) -> None:
        broken = self.root / "broken"
        make_dist(broken)
        (broken / "dist" / GENERATOR.GUI_MAC_ARM).unlink()
        result = run_generator(broken / "dist", broken / "out")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(GENERATOR.GUI_MAC_ARM, result.stderr)
        self.assertFalse((broken / "dist" / GENERATOR.PACKAGING_ARCHIVE).exists())


if __name__ == "__main__":
    unittest.main()
