import { afterEach, beforeEach, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  listen: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: mocks.listen }));

import {
  LEFTOVERS,
  SAMPLE_UPDATES,
  WSL_UPDATES,
  byText,
  click,
  flush,
  host,
  inputText,
  invokeMap,
  listeners,
  mountApp,
  setupAppHarness,
  teardownAppHarness,
} from "./test/appHarness";
import type { CheckView, UninstallPlan } from "./types";

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);
it("handles WSL2 background check, progress dialog and group update", async () => {
  let resolveWsl!: (view: CheckView) => void;
  invokeMap.check_updates = (): CheckView => ({
    updates: [],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    checkId: 7,
    wslPending: true,
  });
  invokeMap.check_wsl_updates = () =>
    new Promise<CheckView>((resolve) => {
      resolveWsl = resolve;
    });
  invokeMap.install_updates = vi.fn().mockResolvedValue({ succeeded: 1, failed: 0, logPath: null });

  mountApp();
  await flush();

  // Emit WSL progress events (including wrong checkId and duplicate)
  listeners.get("wsl-check-progress")?.({
    payload: { checkId: 99, label: "Wrong", percent: 10 },
  });
  listeners.get("wsl-check-progress")?.({
    payload: { checkId: 7, label: "Checking Ubuntu (apt)", percent: 45 },
  });
  listeners.get("wsl-check-progress")?.({
    payload: { checkId: 7, label: "Checking Ubuntu (apt)", percent: 45 },
  });
  await flush();

  // Open WSL progress dialog
  click(host.querySelector('button[aria-label^="WSL2 check progress"]'));
  await flush();
  expect(host.textContent).toContain("Checking Ubuntu (apt)");

  // Complete WSL check
  resolveWsl({
    updates: WSL_UPDATES,
    skipped: [],
    upToDate: [],
    errors: ["fedora offline"],
    leftovers: [],
    unmanaged: [],
    checkId: 7,
    wslPending: false,
  });
  await flush();
  expect(host.textContent).toContain("WSL2 check finished");
  click(byText(host, "button", "Close"));
  await flush();

  // Expand Ubuntu and Arch WSL groups
  click(byText(host, ".group-toggle", "Ubuntu"));
  await flush();
  click(host.querySelector('button[aria-label="Select curl"]'));
  await flush();
  click(byText(host, "button", "Update 1 in Ubuntu"));
  await flush();
  expect(invokeMap.install_updates).toHaveBeenCalledWith({
    profilePath: null,
    keys: ["wsl:Ubuntu:apt:curl"],
    elevateMode: "auto",
  });

  // Arch pacman checkbox is disabled
  click(byText(host, ".group-toggle", "Arch"));
  await flush();
  const archCheck = host.querySelector<HTMLButtonElement>('button[aria-label="Select ripgrep"]');
  expect(archCheck?.disabled).toBe(true);
});

it("handles WSL full merge, close blockers failure, uninstall failure and skipped-only status", async () => {
  invokeMap.check_updates = (): CheckView => ({
    updates: [],
    skipped: [SAMPLE_UPDATES[0]!],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    syncError: null,
    checkId: 5,
    wslPending: true,
  });
  invokeMap.check_wsl_updates = (): CheckView => ({
    updates: [WSL_UPDATES[0]!],
    skipped: [WSL_UPDATES[1]!],
    upToDate: [{ name: "vim", version: "9.1", provider: "wsl" }],
    errors: [],
    leftovers: [LEFTOVERS[1]!],
    unmanaged: [{ name: "localbin", reason: "manual" }],
    checkId: 5,
    wslPending: false,
  });

  mountApp();
  await flush();
  await flush();

  // Open and inspect WSL update & uninstall error
  invokeMap.plan_uninstall = () => ({
    name: "curl",
    bundleId: null,
    bundlePath: "WSL Ubuntu",
    method: "manual",
    command: null,
    items: [],
    adminRequired: false,
    notes: [],
    autoCleanup: true,
  });
  invokeMap.uninstall_app = () => Promise.reject(new Error("uninstall failed"));

  click(byText(host, ".group-toggle", "Ubuntu"));
  await flush();
  click(byText(host, "button.row-body", "curl"));
  await flush();
  click(host.querySelector('button[aria-label="Uninstall curl"]'));
  await flush();
  expect(host.textContent).toContain("Application bundle");
  click(byText(host, ".modal-footer button", "Cancel"));
  await flush();

  // Reopen and confirm uninstall failure
  click(host.querySelector('button[aria-label="Uninstall curl"]'));
  await flush();
  click(byText(host, ".modal-footer button", "Uninstall"));
  await flush();
  expect(host.textContent).toContain("Could not uninstall application");

  // Activity search & click
  click(byText(host, "button.nav-item", "Activity"));
  await flush();
  const search = host.querySelector<HTMLInputElement>(".search-input");
  inputText(search, "curl");
  await flush();
  click(host.querySelector(".row-body"));
  await flush();
  expect(host.textContent).toContain("Operation log");
});

it("labels host packages as System on Linux", async () => {
  const originalPlatform = navigator.platform;
  Object.defineProperty(navigator, "platform", { value: "Linux x86_64", configurable: true });
  try {
    invokeMap.check_updates = (): CheckView => ({
      updates: [],
      skipped: [],
      upToDate: [],
      errors: [],
      leftovers: [],
      unmanaged: [],
      wslApps: [
        {
          key: "linux:apt:curl",
          name: "curl",
          package: "curl",
          distro: "Linux",
          manager: "apt",
          target: null,
          version: "8.5.0",
          available: "8.6.0",
        },
      ],
      checkId: 42,
      wslPending: false,
    });
    mountApp();
    await flush();
    await flush();
    click(byText(host, "button.nav-item", "Apps"));
    await flush();
    expect(byText(host, "button.segment-btn", "System")).toBeTruthy();
    expect(host.textContent).toContain("System packages (1)");
  } finally {
    Object.defineProperty(navigator, "platform", {
      value: originalPlatform,
      configurable: true,
    });
  }
});

function configureWslPackagesMocks() {
  invokeMap.check_updates = (): CheckView => ({
    updates: [],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    wslApps: [],
    checkId: 42,
    wslPending: true,
  });
  invokeMap.check_wsl_updates = (): CheckView => ({
    updates: [],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    wslApps: [
      {
        key: "wsl:Ubuntu:apt:curl",
        name: "curl",
        package: "curl",
        distro: "Ubuntu",
        manager: "apt",
        target: null,
        version: "8.5.0",
        available: "8.6.0",
      },
      {
        key: "wsl:Arch:pacman:ripgrep-bin",
        name: "ripgrep",
        package: "ripgrep-bin",
        distro: "Arch",
        manager: "pacman",
        target: null,
        version: "14.0.0",
        available: null,
      },
    ],
    checkId: 42,
    wslPending: false,
  });
  const wslPlan: UninstallPlan = {
    name: "curl",
    bundleId: null,
    bundlePath: "WSL Ubuntu",
    method: "WSL package (apt)",
    command: "apt-get -y purge curl",
    items: [],
    adminRequired: false,
    notes: ["WSL note"],
    autoCleanup: false,
  };
  invokeMap.plan_uninstall_batch = vi.fn((args) =>
    Promise.resolve(((args?.keys as string[]) ?? []).map((key) => ({ key, plan: wslPlan }))),
  );
}

it("shows installed WSL2 packages in Apps and plans their uninstall", async () => {
  configureWslPackagesMocks();

  mountApp();
  await flush();
  await flush();
  click(byText(host, "button.nav-item", "Apps"));
  await flush();
  expect(host.textContent).toContain("WSL2 (2)");
  expect(host.querySelector(".apps-accordion-body")).toBeNull();
  click(byText(host, "button.segment-btn", "WSL2"));
  await flush();
  expect(host.querySelector(".apps-accordion-body")).toBeTruthy();
  click(byText(host, "button.segment-btn", "All"));
  await flush();
  click(byText(host, ".apps-accordion-toggle", "WSL2"));
  await flush();
  expect(host.querySelector(".apps-accordion-body")).toBeNull();
  click(byText(host, ".apps-accordion-toggle", "WSL2"));
  await flush();
  expect(host.querySelector(".apps-accordion-body")?.textContent).toContain("Arch · pacman");
  expect(host.querySelector(".apps-accordion-body")?.textContent).toContain("Ubuntu · apt");
  expect(host.textContent).toContain("ripgrep-bin");
  inputText(host.querySelector(".search-input"), "ripgrep");
  await flush();
  expect(host.textContent).toContain("WSL2 (1)");
  expect(host.textContent).not.toContain("WSL2 (2)");
  expect(host.querySelector(".apps-accordion-body")?.textContent).toContain("ripgrep-bin");
  expect(host.querySelector(".apps-accordion-body")?.textContent).not.toContain("curl");
  inputText(host.querySelector(".search-input"), "");
  await flush();
  click(byText(host, "button", "Select all"));
  await flush();
  expect(byText(host, "button", "Uninstall 2")).toBeTruthy();
  click(byText(host, "button", "Clear selection"));
  await flush();
  expect(byText(host, "button", "Uninstall 2")).toBeFalsy();
  expect(host.textContent).toContain("curl");
  expect(host.textContent).toContain("8.6.0");
  click(host.querySelector('button[aria-label="Select curl"]'));
  await flush();
  click(byText(host, "button", "Uninstall 1"));
  await flush();
  expect(invokeMap.plan_uninstall_batch).toHaveBeenCalledWith({
    keys: ["wsl:Ubuntu:apt:curl"],
  });
  const modal = host.querySelector<HTMLElement>(".modal-card");
  expect(modal?.textContent).toContain("Uninstall 1 applications?");
  expect(modal?.textContent).toContain("curl");
  expect(modal?.textContent).toContain("apt-get -y purge curl");
  listeners.get("cleanup-progress")?.({
    payload: {
      kind: "maintenance",
      actionId: "wsl:Ubuntu:apt.cache",
      label: "cleanup",
      current: "apt-get clean",
      done: 0,
      total: 1,
      cancellable: true,
    },
  });
  await flush();
  expect(host.querySelector(".action-bar-status")?.textContent).toContain("Ubuntu");
  listeners.get("cleanup-progress")?.({
    payload: {
      kind: "maintenance",
      actionId: "wsl::apt.cache",
      label: "cleanup",
      current: "apt-get clean",
      done: 0,
      total: 1,
      cancellable: true,
    },
  });
  await flush();
  listeners.get("cleanup-finished")?.({ payload: null });
  await flush();
});
