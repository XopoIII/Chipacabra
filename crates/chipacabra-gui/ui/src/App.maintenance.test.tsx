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
} from "./test/appHarness";

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);
it("shows cleanup progress in the footer and stops a running cleanup", async () => {
  invokeMap.cancel_cleanup = vi.fn().mockResolvedValue(undefined);
  mountApp();
  await flush();
  listeners.get("cleanup-progress")?.({
    payload: {
      kind: "maintenance",
      label: "brew.cache",
      provider: "brew",
      actionId: "brew.cache",
      current: "Removing adb-url",
      done: 3,
      total: 10,
      bytes: 1024,
      cancellable: true,
    },
  });
  await flush();
  expect(host.querySelector(".action-bar-status")?.textContent).toContain("Homebrew cache");
  expect(host.querySelector(".action-bar-status")?.textContent).toContain("Removing adb-url");
  expect(host.querySelector(".progress-fill")).toBeTruthy();
  const stop = byText(host, "footer button", "Stop") ?? byText(host, "button", "Stop");
  expect(stop).toBeTruthy();
  click(stop);
  await flush();
  expect(invokeMap.cancel_cleanup).toHaveBeenCalled();
  listeners.get("cleanup-finished")?.({ payload: null });
  await flush();
  expect(host.querySelector(".action-bar-status")?.textContent).not.toContain("Homebrew cache");
});

it("cleans source caches from the Cleanup tab", async () => {
  invokeMap.maintenance_plan = () => [
    {
      id: "brew.cache",
      provider: "brew",
      kind: "cache",
      titleKey: "maintenance.brew.cache.title",
      descriptionKey: "maintenance.brew.cache.desc",
      command: null,
      paths: ["/Users/me/Library/Caches/Homebrew"],
      sizeBytes: 2048,
      requiresAdmin: true,
    },
  ];
  invokeMap.run_maintenance = vi.fn().mockResolvedValue({
    provider: "brew",
    actionId: "brew.cache",
    removedItems: 3,
    freedBytes: 2048,
    output: null,
    warnings: [],
  });

  mountApp();
  await flush();
  click(byText(host, "button.nav-item", "Cleanup"));
  await flush();
  expect(host.textContent).toContain("Active sources");
  expect(host.textContent).toContain("Homebrew cache");
  expect(host.textContent).toContain("2.0 KB");
  expect(host.textContent).toContain("admin");

  click(host.querySelector("button.maintenance-clean"));
  await flush();
  click(byText(host, ".maintenance-confirm button", "Clean now"));
  await flush();
  expect(invokeMap.run_maintenance).toHaveBeenCalledWith({
    provider: "brew",
    actionId: "brew.cache",
  });
  expect(host.textContent).toContain("Freed 2.0 KB · removed 3 item(s)");
});

it("expands maintenance paths, cleans one path and keeps buttons active during background refresh", async () => {
  let planCalls = 0;
  let resolveRefresh: ((value: unknown[]) => void) | undefined;
  const action = {
    id: "storage.cargo-targets",
    provider: "storage",
    kind: "old",
    titleKey: "maintenance.storage.cargo-targets.title",
    descriptionKey: "maintenance.storage.cargo-targets.desc",
    command: null,
    paths: ["/Users/me/Programming/Alpha/target", "/Users/me/Programming/Beta/target"],
    pathDetails: [
      { path: "/Users/me/Programming/Alpha/target", sizeBytes: 1024 },
      { path: "/Users/me/Programming/Beta/target", sizeBytes: 2048 },
    ],
    sizeBytes: 3072,
    requiresAdmin: false,
  };
  invokeMap.maintenance_plan = (args) => {
    planCalls += 1;
    if (planCalls === 1) return [action];
    expect(args).toEqual({ providers: ["storage"] });
    if (planCalls === 2) {
      return new Promise((resolve) => {
        resolveRefresh = resolve;
      });
    }
    return [action];
  };
  invokeMap.run_maintenance = vi
    .fn()
    .mockResolvedValueOnce({
      provider: "storage",
      actionId: action.id,
      removedItems: 1,
      freedBytes: 1024,
      output: null,
      warnings: [],
    })
    .mockRejectedValueOnce(new Error("path cleanup failed"));

  mountApp();
  await flush();
  click(byText(host, "button.nav-item", "Cleanup"));
  await flush();
  expect(host.textContent).not.toContain("/Users/me/Programming/Alpha/target");

  click(byText(host, ".maintenance-paths-toggle", "Show paths (2)"));
  await flush();
  expect(
    byText(host, ".maintenance-path-value", "/Users/me/Programming/Alpha/target"),
  ).toBeTruthy();
  expect(byText(host, ".maintenance-path-value", "/Users/me/Programming/Beta/target")).toBeTruthy();

  const pathButton = host.querySelector(
    'button[aria-label="Clean path /Users/me/Programming/Alpha/target"]',
  );
  click(pathButton);
  await flush();
  const pathRow = pathButton!.closest(".maintenance-path-row");
  click(pathRow?.querySelector(".btn-danger"));
  await flush();
  await flush();
  expect(invokeMap.run_maintenance).toHaveBeenCalledWith({
    provider: "storage",
    actionId: action.id,
    path: "/Users/me/Programming/Alpha/target",
  });
  expect(host.textContent).toContain("Freed 1.0 KB · removed 1 item(s)");
  expect(planCalls).toBe(2);

  // The background refresh is still pending, but controls are usable again.
  expect(host.querySelector<HTMLButtonElement>("button.maintenance-clean")?.disabled).toBe(false);
  expect(
    host.querySelector<HTMLButtonElement>(
      'button[aria-label="Clean path /Users/me/Programming/Beta/target"]',
    )?.disabled,
  ).toBe(false);

  resolveRefresh?.([action]);
  await flush();

  // A failed per-path cleanup reports the error on that path.
  click(host.querySelector('button[aria-label="Clean path /Users/me/Programming/Beta/target"]'));
  await flush();
  click(host.querySelector(".maintenance-path-row .btn-danger"));
  await flush();
  await flush();
  expect(host.textContent).toContain("Cleanup failed: Error: path cleanup failed");
});

it("keeps the UI ready when a background refresh fails", async () => {
  mountApp();
  await flush();
  invokeMap.check_updates = () => Promise.reject(new Error("refresh boom"));
  listeners.get("install-batch-finished")?.({
    payload: { succeeded: 1, failed: 0, logPath: null },
  });
  await flush();
  await flush();
  expect(host.querySelector(".toolbar-title")?.textContent).toBe("Updates");
  click(byText(host, "button.nav-item", "Activity"));
  await flush();
  expect(host.textContent).toContain("refresh boom");
});
