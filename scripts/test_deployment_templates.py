#!/usr/bin/env python3
"""Validation tests for deployment templates in configs/deployment/.

Run with ``python3 scripts/test_deployment_templates.py``.
No network access or platform-specific tools are required.
"""

from __future__ import annotations

import pathlib
import unittest
import xml.etree.ElementTree as ET

ROOT = pathlib.Path(__file__).resolve().parents[1]
DEPLOYMENT = ROOT / "configs" / "deployment"
TASK_NS = {"task": "http://schemas.microsoft.com/windows/2004/02/mit/task"}


def read(path: pathlib.Path) -> str:
    return path.read_text(encoding="utf-8")


class DeploymentTemplateTests(unittest.TestCase):
    def test_windows_task_runs_unattended_auto_as_system(self) -> None:
        task = ET.parse(DEPLOYMENT / "windows-task.xml").getroot()
        principal = task.find("task:Principals/task:Principal", TASK_NS)
        self.assertIsNotNone(principal)
        assert principal is not None
        self.assertEqual(principal.findtext("task:UserId", namespaces=TASK_NS), "S-1-5-18")
        self.assertEqual(
            principal.findtext("task:LogonType", namespaces=TASK_NS),
            "ServiceAccount",
        )
        self.assertEqual(
            principal.findtext("task:RunLevel", namespaces=TASK_NS),
            "HighestAvailable",
        )

        trigger = task.find("task:Triggers/task:CalendarTrigger", TASK_NS)
        self.assertIsNotNone(trigger)
        assert trigger is not None
        self.assertEqual(
            trigger.findtext(
                "task:ScheduleByDay/task:DaysInterval",
                namespaces=TASK_NS,
            ),
            "1",
        )

        action = task.find("task:Actions/task:Exec", TASK_NS)
        self.assertIsNotNone(action)
        assert action is not None
        command = action.findtext("task:Command", namespaces=TASK_NS) or ""
        arguments = action.findtext("task:Arguments", namespaces=TASK_NS) or ""
        self.assertTrue(command.endswith("cpc.exe"), command)
        for flag in (
            "--profile",
            "auto",
            "--mode auto",
            "--silent",
            "--log",
            "auto.log",
        ):
            self.assertIn(flag, arguments)
        self.assertIn("apps.toml", arguments)

    def test_intune_scripts_invoke_silent_auto_and_map_exit_codes(self) -> None:
        remediate = read(DEPLOYMENT / "intune-remediate.ps1")
        detect = read(DEPLOYMENT / "intune-detect.ps1")
        for expected in (
            "auto --mode auto --silent --log",
            "--profile $ProfilePath",
            "$LASTEXITCODE",
            "exit 0",
            "exit 1",
        ):
            self.assertIn(expected, remediate)
        self.assertIn("$env:ProgramFiles\\Chipacabra\\cpc.exe", remediate)
        self.assertIn("$env:ProgramData\\Chipacabra\\auto.log", remediate)
        self.assertIn("Test-Path", detect)
        self.assertIn("exit 0", detect)
        self.assertIn("exit 1", detect)

    def test_templates_are_plain_utf8(self) -> None:
        for path in sorted(DEPLOYMENT.iterdir()):
            data = path.read_bytes()
            self.assertFalse(data.startswith(b"\xff\xfe"), path.name)
            data.decode("utf-8")


if __name__ == "__main__":
    unittest.main()
