import { afterEach, beforeEach, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  listen: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: mocks.listen }));

import {
  byText,
  click,
  flush,
  host,
  invokeMap,
  listeners,
  mountApp,
  setupAppHarness,
  teardownAppHarness,
  unmountApp,
} from "./test/appHarness";

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);

function brandUpdateButton(): Element | null {
  return host.querySelector(".brand-update-btn");
}

function selfUpdateDialog(): Element | null {
  return host.querySelector(".self-update-modal");
}

function selfUpdateModalText(): string {
  return selfUpdateDialog()?.textContent ?? "";
}

it("checks, shows and installs desktop self-updates from Settings", async () => {
  const check = vi.fn().mockResolvedValue({
    currentVersion: "0.17.3",
    version: "0.18.0",
    notes: "Signed updater",
    date: "2026-12-24T00:00:00Z",
  });
  const install = vi.fn().mockResolvedValue(undefined);
  invokeMap.self_update_check = check;
  invokeMap.self_update_install = install;
  mountApp();
  await flush();
  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  click(byText(host, "button", "Check for updates"));
  await flush();
  expect(check).toHaveBeenCalled();
  expect(host.textContent).toContain("v0.18.0");
  expect(host.textContent).toContain("Signed updater");
  click(byText(host, "button", "Install update"));
  await flush();
  expect(install).toHaveBeenCalled();
  expect(host.textContent).toContain("Update installed; restart the app to use it");
});

it("reports up-to-date and errors from the self-update dialog", async () => {
  invokeMap.self_update_check = vi.fn().mockResolvedValue(null);
  mountApp();
  await flush();
  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  click(byText(host, "button", "Check for updates"));
  await flush();
  expect(host.textContent).toContain("Chipacabra is up to date");
  invokeMap.self_update_check = vi.fn().mockRejectedValue(new Error("offline"));
  click(byText(host, "button", "Check for updates"));
  await flush();
  expect(host.textContent).toContain("offline");
  invokeMap.self_update_check = vi.fn().mockResolvedValue({
    currentVersion: "0.17.3",
    version: "0.18.1",
    notes: null,
    date: null,
  });
  click(byText(host, "button", "Check for updates"));
  await flush();
  expect(host.textContent).toContain("v0.18.1");
  invokeMap.self_update_install = vi.fn().mockRejectedValue(new Error("bad signature"));
  click(byText(host, "button", "Install update"));
  await flush();
  expect(host.textContent).toContain("bad signature");
});

it("auto-checks app and CLI updates, shows a header update icon and runs full update with progress", async () => {
  const desktopCheck = vi.fn().mockResolvedValue({
    currentVersion: "0.19.1",
    version: "0.20.0",
    notes: "Big release",
    date: "2026-12-26T00:00:00Z",
  });
  let resolveFullInstall:
    | ((value: { cliUpdated: boolean; guiUpdated: boolean; restarted: boolean }) => void)
    | undefined;
  const fullInstall = vi.fn(
    () =>
      new Promise<{ cliUpdated: boolean; guiUpdated: boolean; restarted: boolean }>((resolve) => {
        resolveFullInstall = resolve;
      }),
  );
  const cliCheck = vi.fn().mockResolvedValue({
    currentVersion: "0.19.1",
    version: "0.20.0",
    path: "/usr/local/bin/cpc",
  });
  invokeMap.self_update_check = desktopCheck;
  invokeMap.full_update_install = fullInstall;
  invokeMap.cli_update_check = cliCheck;

  mountApp();
  await flush();
  await flush();
  expect(desktopCheck).toHaveBeenCalled();
  expect(cliCheck).toHaveBeenCalled();

  expect(brandUpdateButton()).not.toBeNull();
  expect(host.querySelector(".brand-sub")?.textContent).toMatch(/^v\d+\.\d+\.\d+/u);
  expect(host.querySelector(".self-update-banner")).toBeNull();

  click(brandUpdateButton());
  await flush();
  expect(selfUpdateModalText()).toContain("Update to v0.20.0");
  expect(selfUpdateModalText()).toContain("Chipacabra desktop app");
  expect(selfUpdateModalText()).toContain("cpc CLI / TUI");
  expect(selfUpdateModalText()).toContain("/usr/local/bin/cpc");
  expect(selfUpdateModalText()).toContain("Big release");

  click(byText(host, ".self-update-modal button", "Install and restart"));
  await flush();
  expect(fullInstall).toHaveBeenCalled();
  expect(selfUpdateModalText()).toContain("Updating");

  listeners.get("self-update-progress")?.({
    payload: { downloaded: 256, total: 512, source: "cli", stage: "downloading" },
  });
  await flush();
  expect(selfUpdateModalText()).toContain("Updating cpc CLI");
  expect(selfUpdateModalText()).toContain("50%");

  listeners.get("self-update-progress")?.({
    payload: { downloaded: 512, total: 1024, source: "app", stage: "downloading" },
  });
  await flush();
  expect(selfUpdateModalText()).toContain("Updating Chipacabra");
  expect(selfUpdateModalText()).toContain("512 B");

  listeners.get("self-update-progress")?.({
    payload: { downloaded: 768, total: null, source: "app", stage: "downloading" },
  });
  await flush();
  expect(selfUpdateModalText()).toContain("768 B");

  listeners.get("self-update-progress")?.({
    payload: { downloaded: 1024, total: 1024, source: "app", stage: "installing" },
  });
  await flush();
  expect(selfUpdateModalText()).toContain("Installing verified package");

  resolveFullInstall?.({ cliUpdated: true, guiUpdated: true, restarted: true });
  await flush();
  expect(brandUpdateButton()).toBeNull();
  click(byText(host, ".self-update-modal button", "Close"));
  await flush();
  expect(selfUpdateDialog()).toBeNull();
});

it("periodically re-checks Chipacabra and CLI without rescanning apps and skips while busy", async () => {
  const checkUpdates = vi.fn(() => ({
    updates: [],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    syncError: null,
    checkId: 1,
    wslPending: false,
  }));
  const desktopCheck = vi.fn().mockResolvedValue({
    currentVersion: "0.24.6",
    version: "0.25.0",
    notes: null,
    date: null,
  });
  const cliCheck = vi.fn().mockResolvedValue({
    currentVersion: "0.24.6",
    version: "0.25.0",
    path: "/usr/local/bin/cpc",
  });
  const notify = vi.fn().mockResolvedValue(true);
  invokeMap.check_updates = checkUpdates;
  invokeMap.self_update_check = desktopCheck;
  invokeMap.cli_update_check = cliCheck;
  invokeMap.notify_self_update = notify;

  mountApp();
  await flush();
  await flush();
  expect(checkUpdates).toHaveBeenCalledTimes(1);
  expect(desktopCheck).toHaveBeenCalledTimes(1);
  expect(cliCheck).toHaveBeenCalledTimes(1);
  expect(notify).toHaveBeenCalledWith({
    component: "app",
    version: "0.25.0",
    title: "Chipacabra",
    body: "Update available: v0.25.0. Open Chipacabra to install it.",
  });
  expect(notify).toHaveBeenCalledWith({
    component: "cli",
    version: "0.25.0",
    title: "Chipacabra",
    body: "cpc CLI update available: v0.25.0.",
  });
  expect(host.querySelector(".brand-update-btn")).not.toBeNull();

  desktopCheck.mockClear();
  cliCheck.mockClear();
  notify.mockClear();
  listeners.get("operations-changed")?.({
    payload: [
      {
        id: "op-1",
        kind: "install",
        label: "Installing",
        keys: [],
        identities: [],
        paths: [],
        providers: [],
        global: true,
      },
    ],
  });
  await flush();
  listeners.get("self-update-check-due")?.({ payload: null });
  await flush();
  expect(desktopCheck).not.toHaveBeenCalled();
  expect(cliCheck).not.toHaveBeenCalled();

  listeners.get("operations-changed")?.({ payload: [] });
  await flush();
  listeners.get("self-update-check-due")?.({ payload: null });
  await flush();
  await flush();
  expect(desktopCheck).toHaveBeenCalledTimes(1);
  expect(cliCheck).toHaveBeenCalledTimes(1);
  expect(checkUpdates).toHaveBeenCalledTimes(1);
  expect(notify).toHaveBeenCalledTimes(2);
});

it("handles full update errors, release note links, Escape dismissal and Settings CLI install", async () => {
  invokeMap.self_update_check = vi.fn().mockResolvedValue({
    currentVersion: "0.19.1",
    version: "0.20.2",
    notes: "See [release](https://github.com/Xopoiii/Chipacabra/releases)",
    date: "2026-12-27T00:00:00Z",
  });
  invokeMap.cli_update_check = vi.fn().mockResolvedValue({
    currentVersion: "0.19.1",
    version: "0.20.2",
    path: "/usr/local/bin/cpc",
  });
  const openUrlMock = vi.fn().mockResolvedValue(undefined);
  invokeMap.open_url = openUrlMock;
  invokeMap.full_update_install = vi.fn().mockRejectedValue(new Error("network timeout"));
  invokeMap.cli_update_install = vi.fn().mockResolvedValue(undefined);

  mountApp();
  await flush();
  await flush();

  click(host.querySelector(".brand-update-btn"));
  await flush();
  click(host.querySelector(".self-update-notes .notes-link"));
  await flush();
  expect(openUrlMock).toHaveBeenCalledWith({
    url: "https://github.com/Xopoiii/Chipacabra/releases",
  });

  click(byText(host, ".self-update-modal button", "Install and restart"));
  await flush();
  expect(host.querySelector(".self-update-modal")?.textContent).toContain("network timeout");
  expect(host.querySelector(".self-update-modal")?.textContent).toContain("Try again");

  // Backdrop click closes when not busy.
  const backdrop = host.querySelector('.modal-backdrop[aria-label="Chipacabra update"]');
  backdrop?.dispatchEvent(new MouseEvent("click", { bubbles: true }));
  await flush();
  expect(host.querySelector(".self-update-modal")).toBeNull();

  // Reopen and close via Escape.
  click(host.querySelector(".brand-update-btn"));
  await flush();
  expect(host.querySelector(".self-update-modal")).not.toBeNull();
  document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
  await flush();
  expect(host.querySelector(".self-update-modal")).toBeNull();

  // Settings still supports direct CLI update install.
  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  click(byText(host, "button", "Install CLI update"));
  await flush();
  expect(host.textContent).toContain("cpc CLI updated");
});

it("shows header update icon for CLI-only updates and keeps automatic self-update failures quiet", async () => {
  invokeMap.self_update_check = vi.fn().mockResolvedValue(null);
  invokeMap.cli_update_check = vi.fn().mockResolvedValue({
    currentVersion: "0.19.1",
    version: "0.20.1",
    path: "/usr/local/bin/cpc",
  });
  invokeMap.full_update_install = vi.fn().mockResolvedValue({
    cliUpdated: true,
    guiUpdated: false,
    restarted: false,
  });
  mountApp();
  await flush();
  await flush();
  expect(host.querySelector(".brand-update-btn")).not.toBeNull();
  click(host.querySelector(".brand-update-btn"));
  await flush();
  click(byText(host, ".self-update-modal button", "Install update"));
  await flush();
  expect(host.querySelector(".self-update-modal")).toBeNull();
  expect(host.querySelector(".brand-update-btn")).toBeNull();

  unmountApp();
  host.innerHTML = "";
  listeners.clear();

  const desktopError = vi.fn().mockRejectedValue(new Error("offline app"));
  const cliError = vi.fn().mockRejectedValue(new Error("offline cli"));
  invokeMap.self_update_check = desktopError;
  invokeMap.cli_update_check = cliError;
  mountApp();
  await flush();
  await flush();
  expect(desktopError).toHaveBeenCalled();
  expect(cliError).toHaveBeenCalled();
  expect(host.querySelector(".brand-update-btn")).toBeNull();
  expect(host.querySelector(".notice.error")).toBeNull();
  expect(host.textContent).not.toContain("offline app");
  expect(host.textContent).not.toContain("offline cli");

  invokeMap.cli_update_check = vi.fn().mockResolvedValue(null);
  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  click(byText(host, "button", "Check for updates"));
  await flush();
  expect(host.textContent).toContain("offline app");
  click(byText(host, "button", "Check CLI"));
  await flush();
  expect(host.textContent).toContain("cpc CLI is up to date");
});

it("hides header update icon while checking silently or when versions match", async () => {
  let resolveApp: ((value: unknown) => void) | undefined;
  let resolveCli: ((value: unknown) => void) | undefined;
  invokeMap.self_update_check = vi.fn(
    () =>
      new Promise((resolve) => {
        resolveApp = resolve;
      }),
  );
  invokeMap.cli_update_check = vi.fn(
    () =>
      new Promise((resolve) => {
        resolveCli = resolve;
      }),
  );

  mountApp();
  await flush();
  expect(host.querySelector(".brand-update-btn")).toBeNull();

  resolveApp?.({
    currentVersion: "0.24.1",
    version: "0.24.1",
    notes: "",
    date: null,
  });
  resolveCli?.({
    currentVersion: "0.24.1",
    version: "0.24.1",
    path: "/usr/local/bin/cpc",
  });
  await flush();
  await flush();
  expect(host.querySelector(".brand-update-btn")).toBeNull();
});

it("shows Settings self-update and CLI update progress and CLI install errors", async () => {
  invokeMap.self_update_check = vi.fn().mockResolvedValue({
    currentVersion: "0.19.1",
    version: "0.20.0",
    notes: "Settings notes",
    date: "2026-12-26T00:00:00Z",
  });
  invokeMap.cli_update_check = vi.fn().mockResolvedValue({
    currentVersion: "0.19.1",
    version: "0.20.0",
    path: "/usr/local/bin/cpc",
  });
  let rejectApp: ((error: Error) => void) | undefined;
  invokeMap.self_update_install = vi.fn(
    () =>
      new Promise<void>((_resolve, reject) => {
        rejectApp = reject;
      }),
  );
  let rejectCli: ((error: Error) => void) | undefined;
  invokeMap.cli_update_install = vi.fn(
    () =>
      new Promise<void>((_resolve, reject) => {
        rejectCli = reject;
      }),
  );

  mountApp();
  await flush();
  await flush();
  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  expect(host.textContent).toContain("Settings notes");

  click(byText(host, ".settings-actions button", "Install update"));
  await flush();
  listeners.get("self-update-progress")?.({
    payload: { downloaded: 256, total: 512, source: "app" },
  });
  await flush();
  expect(host.textContent).toContain("50%");
  rejectApp?.(new Error("app boom"));
  await flush();
  expect(host.textContent).toContain("app boom");

  click(byText(host, ".settings-actions button", "Install CLI update"));
  await flush();
  listeners.get("self-update-progress")?.({
    payload: { downloaded: 300, total: null, source: "cli" },
  });
  await flush();
  expect(host.textContent).toContain("300 B");
  rejectCli?.(new Error("cli boom"));
  await flush();
  expect(host.textContent).toContain("cli boom");
});
