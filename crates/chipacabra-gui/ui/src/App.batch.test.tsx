import { afterEach, beforeEach, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  listen: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: mocks.listen }));

import {
  SAMPLE_UPDATES,
  WSL_UPDATES,
  byText,
  click,
  flush,
  host,
  invokeMap,
  listeners,
  mountApp,
  setupAppHarness,
  teardownAppHarness,
} from "./test/appHarness";
import type { CheckView, UninstallPlan } from "./types";

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);
function setupBatchUninstallMocks() {
  const ghosttyPlan: UninstallPlan = {
    name: "Ghostty",
    bundleId: "com.mitchellh.ghostty",
    bundlePath: "/Applications/Ghostty.app",
    method: "brew",
    command: "brew uninstall --cask ghostty",
    items: [
      {
        id: "cache",
        path: "~/Library/Caches/ghostty",
        kind: "cache",
        label: "Cache",
        size: 4096,
        risky: false,
        enabled: true,
        requiresAdmin: false,
        note: null,
      },
      {
        id: "shared",
        path: "/Library/Shared/ghostty",
        kind: "shared",
        label: "Shared data",
        size: 2048,
        risky: true,
        enabled: false,
        requiresAdmin: true,
        note: "Shared with helpers",
      },
    ],
    adminRequired: true,
    notes: ["Config stays in ~/.config/ghostty"],
  };
  const wslPlan: UninstallPlan = {
    name: "Alacritty",
    bundleId: null,
    bundlePath: "WSL Ubuntu",
    method: "WSL package (apt)",
    methodMessage: {
      key: "uninstall.method.wslPackage",
      params: { manager: "apt" },
      fallback: "WSL package (apt)",
    },
    command: "apt-get -y purge alacritty",
    items: [],
    adminRequired: false,
    notes: ["WSL note"],
    noteMessages: [
      {
        key: "uninstall.note.wslPackage",
        params: { distro: "Ubuntu" },
        fallback: "WSL note",
      },
    ],
    autoCleanup: false,
  };
  const plans = [
    { key: "uptodate:brew:ghostty", plan: ghosttyPlan },
    { key: "uptodate:brew:alacritty", plan: wslPlan },
  ];
  invokeMap.check_updates = (): CheckView => ({
    updates: [],
    skipped: [],
    upToDate: [
      {
        key: "uptodate:brew:ghostty",
        name: "Ghostty",
        version: "1.2.0",
        provider: "brew",
        source: "ghostty",
      },
      {
        key: "uptodate:brew:alacritty",
        name: "Alacritty",
        version: "0.15.0",
        provider: "brew",
        source: "alacritty",
      },
    ],
    errors: [],
    leftovers: [],
    unmanaged: [],
    syncError: null,
    checkId: 20,
    wslPending: false,
  });
  invokeMap.plan_uninstall_batch = vi.fn((args) => {
    const keys = (args?.keys as string[] | undefined) ?? [];
    return Promise.resolve(plans.filter((entry) => keys.includes(entry.key)));
  });
  let resolveBatch: ((value: unknown) => void) | undefined;
  const uninstallBatchMock = vi.fn(() => {
    const promise = new Promise((resolve) => {
      resolveBatch = resolve;
    });
    listeners.get("uninstall-progress")?.({
      payload: {
        done: 0,
        total: 2,
        key: "uptodate:brew:ghostty",
        name: "Ghostty",
        package: "ghostty",
      },
    });
    return promise;
  });
  invokeMap.uninstall_apps = uninstallBatchMock;
  return {
    uninstallBatchMock,
    resolveBatch: (value: unknown) => {
      resolveBatch?.(value);
    },
  };
}

async function runBatchPreviewSelection(): Promise<void> {
  mountApp();
  await flush();
  click(byText(host, "button.nav-item", "Apps"));
  await flush();

  click(host.querySelector('button[aria-label="Select Ghostty"]'));
  await flush();
  expect(byText(host, "button", "Uninstall 1")).toBeTruthy();
  click(host.querySelector('button[aria-label="Select Ghostty"]'));
  await flush();
  expect(byText(host, "button", "Uninstall 1")).toBeFalsy();
  click(byText(host, "button", "Select all"));
  await flush();
  click(byText(host, "button", "Clear selection"));
  await flush();
  click(byText(host, "button", "Select all"));
  await flush();
  click(byText(host, "button", "Uninstall 2"));
  await flush();

  expect(invokeMap.plan_uninstall_batch).toHaveBeenCalledWith({
    keys: ["uptodate:brew:ghostty", "uptodate:brew:alacritty"],
  });
  let modal = host.querySelector<HTMLElement>(".modal-card");
  expect(modal?.textContent).toContain("Uninstall 2 applications?");
  expect(modal?.textContent).toContain("Config stays in ~/.config/ghostty");
  expect(modal?.textContent).toContain("The package is removed inside the Ubuntu distribution.");
  const items = modal!.querySelectorAll<HTMLInputElement>('.plan-item input[type="checkbox"]');
  items[0]!.click();
  await flush();
  click(byText(modal!, "button", "Select all"));
  await flush();
  click(byText(modal!, "button", "Clear"));
  await flush();
  click(byText(modal!, "button", "Select all"));
  await flush();
  click(byText(modal!, ".modal-footer button", "Cancel"));
  await flush();
  expect(host.querySelector(".modal-card")).toBeNull();

  click(byText(host, "button", "Uninstall 2"));
  await flush();
  document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
  await flush();
  expect(host.querySelector(".modal-card")).toBeNull();

  click(byText(host, "button", "Uninstall 2"));
  await flush();
  click(host.querySelector('.modal-backdrop[aria-label="Batch uninstall preview"]'));
  await flush();
  expect(host.querySelector(".modal-card")).toBeNull();
}

it("batch uninstalls selected Apps with preview, progress, failure retry and backdrop closes", async () => {
  const { uninstallBatchMock, resolveBatch } = setupBatchUninstallMocks();

  await runBatchPreviewSelection();

  click(byText(host, "button", "Uninstall 2"));
  await flush();
  let modal = host.querySelector<HTMLElement>(".modal-card");
  click(byText(modal!, ".modal-footer button", "Uninstall 2"));
  await flush();
  expect(uninstallBatchMock).toHaveBeenCalledWith({
    keys: ["uptodate:brew:ghostty", "uptodate:brew:alacritty"],
    selections: [
      { key: "uptodate:brew:ghostty", selected: ["cache"] },
      { key: "uptodate:brew:alacritty", selected: [] },
    ],
    elevateMode: "auto",
  });
  expect(host.querySelector(".status-text")?.textContent).toContain(
    "Uninstalling 1 of 2 · Ghostty",
  );
  listeners.get("uninstall-result")?.({
    payload: {
      key: "uptodate:brew:ghostty",
      name: "Ghostty",
      ok: true,
      error: null,
      summary: {
        key: "uptodate:brew:ghostty",
        name: "Ghostty",
        command: "brew uninstall --cask ghostty",
        removedPaths: ["~/Library/Caches/ghostty"],
        removedRegistryKeys: [],
        forgottenReceipts: ["com.mitchellh.ghostty"],
        stoppedServices: ["service"],
        resetPermissions: true,
        keptPaths: [],
        warnings: ["minor warning"],
        logPath: "/tmp/batch.log",
      },
    },
  });
  const failedAlacritty = {
    payload: {
      key: "uptodate:brew:alacritty",
      name: "Alacritty",
      ok: false,
      error: "denied",
      summary: null,
    },
  };
  listeners.get("uninstall-result")?.(failedAlacritty);
  listeners.get("uninstall-result")?.(failedAlacritty);
  resolveBatch({ succeeded: 1, failed: 1, logPath: "/tmp/batch.log" });
  await flush();
  expect(host.textContent).toContain("Could not uninstall 1 application(s)");
  expect(host.textContent).toContain("Alacritty — denied");
  expect(host.textContent).not.toContain("Ghostty");

  click(byText(host, "button", "Retry failed"));
  await flush();
  expect(invokeMap.plan_uninstall_batch).toHaveBeenLastCalledWith({
    keys: ["uptodate:brew:alacritty"],
  });
  const retryModal = host.querySelector<HTMLElement>(".modal-card");
  expect(retryModal?.textContent).toContain("Uninstall 1 applications?");
  click(byText(retryModal!, ".modal-footer button", "Cancel"));
  await flush();
});

it("batch uninstalls WSL and update selections and reports plan and confirmation failures", async () => {
  invokeMap.check_updates = (): CheckView => ({
    updates: SAMPLE_UPDATES,
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    checkId: 31,
    wslPending: true,
  });
  invokeMap.check_wsl_updates = (args): CheckView => ({
    updates: WSL_UPDATES,
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    checkId: (args?.checkId as number) ?? 31,
    wslPending: false,
  });
  const simplePlan: UninstallPlan = {
    name: "Item",
    bundleId: null,
    bundlePath: null,
    method: "manual",
    command: null,
    items: [],
    adminRequired: false,
    notes: [],
  };
  const planBatch = vi
    .fn()
    .mockRejectedValueOnce(new Error("plan failed"))
    .mockImplementation((args) =>
      Promise.resolve(((args?.keys as string[]) ?? []).map((key) => ({ key, plan: simplePlan }))),
    );
  invokeMap.plan_uninstall_batch = planBatch;
  invokeMap.uninstall_apps = vi.fn().mockRejectedValue(new Error("batch failed"));

  mountApp();
  await flush();
  await flush();

  click(byText(host, ".group-toggle", "Ubuntu"));
  await flush();
  click(host.querySelector('button[aria-label="Select curl"]'));
  await flush();
  click(byText(host, "button", "Select all"));
  await flush();
  click(byText(host, "button", "Uninstall 3"));
  await flush();
  expect(host.textContent).toContain("Could not uninstall application");
  expect(planBatch).toHaveBeenLastCalledWith({
    keys: ["winget:ZedIndustries.Zed", "npm:typescript@v22.0.0", "wsl:Ubuntu:apt:curl"],
  });

  click(byText(host, "button", "Uninstall 3"));
  await flush();
  const modal = host.querySelector<HTMLElement>(".modal-card");
  expect(modal).toBeTruthy();
  click(byText(modal!, ".modal-footer button", "Uninstall 3"));
  await flush();
  expect(host.textContent).toContain("batch failed");

  click(byText(host, "button", "Uninstall 1 in Ubuntu"));
  await flush();
  let groupModal = host.querySelector<HTMLElement>(".modal-card");
  expect(groupModal).toBeTruthy();
  click(byText(groupModal!, ".modal-footer button", "Cancel"));
  await flush();

  click(host.querySelector('button[aria-label="Select curl"]'));
  await flush();
  click(byText(host, "button", "Uninstall all in Ubuntu"));
  await flush();
  groupModal = host.querySelector<HTMLElement>(".modal-card");
  expect(groupModal).toBeTruthy();
  click(byText(groupModal!, ".modal-footer button", "Cancel"));
  await flush();

  click(byText(host, "button", "Uninstall all in Arch"));
  await flush();
  groupModal = host.querySelector<HTMLElement>(".modal-card");
  expect(groupModal).toBeTruthy();
  click(byText(groupModal!, ".modal-footer button", "Cancel"));
  await flush();
});
