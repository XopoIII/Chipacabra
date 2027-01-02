import { afterEach, beforeEach, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  listen: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: mocks.listen }));

import {
  SAMPLE_UPDATES,
  byText,
  click,
  flush,
  host,
  invokeMap,
  mountApp,
  setupAppHarness,
  teardownAppHarness,
} from "./test/appHarness";
import type { CheckView, StartupReport } from "./types";

const REPORT: StartupReport = {
  entries: [
    {
      id: "run:hkcu:demo",
      name: "Demo Launcher",
      source: "run",
      scope: "user",
      trigger: "login",
      state: "enabled",
      advanced: false,
      system: false,
      hidden: false,
      orphaned: false,
      program: "C:\\Program Files\\Demo\\demo.exe",
      command: "C:\\Program Files\\Demo\\demo.exe --minimized",
      detail: "",
      location: "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\\Demo",
      publisher: "Demo Corp",
      live: "running (PID 42)",
      running: true,
      canToggle: true,
      canStop: true,
      canStart: true,
      canDelete: true,
    },
    {
      id: "task:demo-system",
      name: "Demo Background Task",
      source: "task",
      scope: "machine",
      trigger: "boot",
      state: "disabled",
      advanced: true,
      system: true,
      hidden: true,
      orphaned: false,
      program: null,
      command: "powershell.exe -File C:\\Demo\\task.ps1",
      detail: "Boot; hidden task",
      location: "C:\\Windows\\System32\\Tasks\\Demo",
      publisher: null,
      live: null,
      running: null,
      canToggle: true,
      canStop: false,
      canStart: false,
      canDelete: true,
    },
  ],
  warnings: ["login items need a detailed scan"],
  detailed: false,
};

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);

it("starts the autostart scan after the main check, filters advanced entries and runs a detailed scan on demand", async () => {
  const scans = vi.fn((args?: Record<string, unknown>): StartupReport => ({
    ...REPORT,
    detailed: args?.detailed === true,
  }));
  invokeMap.autostart_scan = scans;
  const actions = vi.fn().mockResolvedValue({
    id: "run:hkcu:demo",
    name: "Demo Launcher",
    action: "stop",
    removedPaths: [],
    removedRegistryKeys: [],
    quarantineId: null,
    notes: [],
    warnings: [],
  });
  invokeMap.startup_action = actions;
  invokeMap.check_updates = (): CheckView => ({
    updates: SAMPLE_UPDATES,
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    checkId: 3,
    wslPending: false,
  });
  mountApp();
  await flush();
  expect(scans).toHaveBeenCalledTimes(1);
  expect(scans).toHaveBeenCalledWith({ detailed: false });

  click(byText(host, "button.nav-item", "Startup"));
  await flush();
  expect(scans).toHaveBeenCalledTimes(1);
  expect(host.querySelector(".toolbar-title")?.textContent).toBe("Startup");
  expect(host.textContent).toContain("Demo Launcher");
  expect(host.textContent).not.toContain("Demo Background Task");
  expect(host.textContent).toContain("login items need a detailed scan");

  click(host.querySelector<HTMLInputElement>(".startup-toggle input")!);
  await flush();
  expect(host.textContent).toContain("Demo Background Task");

  click(
    [...host.querySelectorAll<HTMLButtonElement>("button")].find((button) =>
      button.textContent?.includes("Detailed scan"),
    )!,
  );
  await flush();
  expect(scans).toHaveBeenCalledWith({ detailed: true });

  click(byText(host, "button.row-body", "Demo Launcher"));
  await flush();
  expect(host.textContent).toContain("C:\\Program Files\\Demo\\demo.exe");
  expect(host.textContent).toContain("Demo Corp");
  expect(byText(host, ".inspector-actions button", "Disable")).toBeTruthy();
  expect(byText(host, ".inspector-actions button", "Delete")).toBeTruthy();

  click(byText(host, ".inspector-actions button", "Stop"));
  await flush();
  expect(actions).toHaveBeenCalledWith({
    id: "run:hkcu:demo",
    action: "stop",
    cleanRelated: false,
  });

  click(byText(host, ".inspector-actions button", "Delete"));
  await flush();
  expect(host.textContent).toContain("Delete Demo Launcher?");
  expect(host.textContent).toContain("Clean related leftovers");
  click(
    host.querySelector(".modal-card button.btn-danger") ??
      byText(host, ".modal-card button", "Delete"),
  );
  await flush();
  expect(actions).toHaveBeenCalledWith({
    id: "run:hkcu:demo",
    action: "delete",
    cleanRelated: true,
  });
});

it("renders localized warningMessages in Startup view", async () => {
  invokeMap.autostart_scan = (): StartupReport => ({
    ...REPORT,
    warnings: [
      "login items and background items from the BTM database need a detailed scan (administrator rights)",
    ],
    warningMessages: [
      {
        key: "startup.warning.btmNeedsDetailed",
        fallback:
          "login items and background items from the BTM database need a detailed scan (administrator rights)",
      },
    ],
    detailed: false,
  });
  invokeMap.check_updates = (): CheckView => ({
    updates: SAMPLE_UPDATES,
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    checkId: 4,
    wslPending: false,
  });
  mountApp();
  await flush();
  click(byText(host, "button.nav-item", "Startup"));
  await flush();
  expect(host.textContent).toContain(
    "Login items and background items from the macOS BTM database require a detailed scan (administrator rights).",
  );
});
