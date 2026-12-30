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
import type { CheckView, LeftoverSummary } from "./types";

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);

async function runMaintenanceRow(title: string): Promise<void> {
  const row = [...host.querySelectorAll<HTMLElement>(".maintenance-row")].find((item) =>
    item.textContent?.includes(title),
  );
  expect(row, "expected maintenance row").toBeTruthy();
  click(row?.querySelector("button.maintenance-clean"));
  await flush();
  click(row?.querySelector(".maintenance-confirm .btn-danger"));
  await flush();
  await flush();
}

it("handles Cleanup tab leftovers, quarantine Undo, Activity tab and Doctor dialog", async () => {
  let quarantineEntries: unknown[] = [];
  invokeMap.quarantine_list = () => quarantineEntries;
  invokeMap.clean_leftover = (): LeftoverSummary => {
    quarantineEntries = [{ id: "q1", createdAt: 1700000000, label: "OldApp", items: [] }];
    return {
      name: "OldApp",
      removed: ["/Library/Application Support/OldApp"],
      notes: ["Moved to quarantine"],
      warnings: [],
      logPath: "/tmp/clean.log",
    };
  };
  invokeMap.undo_quarantine = vi.fn().mockResolvedValue({
    id: "q1",
    restoredPaths: ["/Library/Application Support/OldApp"],
    restoredRegistryKeys: [],
    warnings: ["kept lockfile"],
  });
  invokeMap.reveal_path = vi.fn().mockResolvedValue(undefined);

  mountApp();
  await flush();

  // Cleanup tab
  click(byText(host, "button.nav-item", "Cleanup"));
  await flush();
  expect(host.textContent).toContain("OldApp");
  expect(host.textContent).toContain("12 MB");

  // Toggle leftover category group collapse/expand
  const cleanupToggle = host.querySelector(".group-toggle");
  click(cleanupToggle);
  await flush();
  click(cleanupToggle);
  await flush();

  // Request delete -> cancel -> request again -> confirm
  click(host.querySelector('button[aria-label="Delete leftover OldApp"]'));
  await flush();
  click(host.querySelector('button[aria-label="Cancel delete"]'));
  await flush();
  click(host.querySelector('button[aria-label="Delete leftover OldApp"]'));
  await flush();
  click(byText(host, ".row-hover-actions button", "Delete"));
  await flush();

  // Undo appears in rail
  click(host.querySelector('button[aria-label="Undo last cleanup"]'));
  await flush();
  expect(invokeMap.undo_quarantine).toHaveBeenCalled();

  // Activity tab + reveal log
  click(byText(host, "button.nav-item", "Activity"));
  await flush();
  expect(host.textContent).toContain("OldApp");
  click(byText(host, "button", "Reveal log"));
  await flush();
  expect(invokeMap.reveal_path).toHaveBeenCalledWith({ path: "/tmp/clean.log" });

  // Doctor dialog with Fix all flow
  invokeMap.doctor_fix = vi.fn().mockResolvedValue({
    fixed: ["Enabled daily notification check"],
    manual: ["GitHub account: sign in in Settings"],
    failed: ["Mac App Store CLI (mas): brew failed"],
    shouldRecheck: true,
    openSettings: true,
    checks: [
      { id: "brew", label: "Homebrew", status: "ok", detail: "brew 4.4" },
      { id: "github-token", label: "GitHub account", status: "warn", detail: "not signed in" },
    ],
  });
  invokeMap.github_status = () => ({ authenticated: false });
  invokeMap.github_sync_info = () => ({ gistId: null, lastSync: null });

  click(host.querySelector('button[aria-label="Environment diagnostics"]'));
  await flush();
  expect(host.textContent).toContain("Homebrew");
  click(byText(host, ".modal-footer button", "Fix all"));
  await flush();
  expect(host.textContent).toContain("Fixed automatically");
  expect(host.textContent).toContain("Manual step needed");
  expect(host.textContent).toContain("Could not fix");

  // Open GitHub settings from doctor manual notice
  click(byText(host, "button", "Open GitHub settings"));
  await flush();
  expect(host.querySelector('.modal-backdrop[aria-label="Settings"]')).toBeTruthy();
  click(byText(host, ".modal-footer button", "Close"));
  await flush();

  // Doctor error path + Check again + Close
  invokeMap.doctor_fix = () => Promise.reject(new Error("fix crashed"));
  click(host.querySelector('button[aria-label="Environment diagnostics"]'));
  await flush();
  click(byText(host, ".modal-footer button", "Fix all"));
  await flush();
  expect(host.textContent).toContain("Could not run auto-fix");
  click(byText(host, ".modal-footer button", "Check again"));
  await flush();
  click(byText(host, ".modal-footer button", "Close"));
  await flush();
});

it("handles WSL errors, leftover errors, skip/restore errors, undo errors and provider errors", async () => {
  invokeMap.check_updates = (): CheckView => ({
    updates: [SAMPLE_UPDATES[0]!],
    skipped: [SAMPLE_UPDATES[1]!],
    upToDate: [
      {
        key: "uptodate:brew:ghostty",
        name: "Ghostty",
        version: "1.2.0",
        provider: "brew",
        source: "ghostty",
      },
    ],
    errors: ["winget failed", "brew failed"],
    leftovers: [LEFTOVERS[0]!, LEFTOVERS[1]!],
    unmanaged: [{ name: "Mystery", reason: "No rule" }],
    syncError: null,
    checkId: 2,
    wslPending: true,
  });
  invokeMap.check_wsl_updates = () => Promise.reject(new Error("wsl crashed"));
  invokeMap.skip_update = () => Promise.reject(new Error("skip failed"));
  invokeMap.unskip_update = () => Promise.reject(new Error("restore failed"));
  invokeMap.install_updates = () => Promise.reject(new Error("install failed"));
  invokeMap.plan_uninstall = () => Promise.reject(new Error("plan failed"));
  invokeMap.clean_leftover = (args) => {
    if (args?.id === "orphan:link") {
      return Promise.reject(new Error("leftover was not found"));
    }
    return Promise.reject(new Error("permission denied"));
  };
  invokeMap.quarantine_list = () => [{ id: "q1", createdAt: 1, label: "OldApp", items: [] }];
  invokeMap.undo_quarantine = () => Promise.reject(new Error("undo failed"));
  invokeMap.reveal_path = () => Promise.reject(new Error("missing file"));
  invokeMap.open_url = () => Promise.reject(new Error("browser failed"));

  mountApp();
  await flush();
  await flush();

  // Multiple provider errors + WSL failure notice
  expect(host.textContent).toContain("3 providers reported errors");

  // Skip error
  click(host.querySelector('button[aria-label^="Skip Zed"]'));
  await flush();
  click(byText(host, ".skip-choice-list button", "Skip this version"));
  await flush();

  // Restore error
  click(byText(host, ".group-toggle", "Skipped updates"));
  await flush();
  click(host.querySelector('button[aria-label^="Restore typescript"]'));
  await flush();

  // Install error
  click(host.querySelector('button[aria-label="Update Zed"]'));
  await flush();
  expect(host.textContent).toContain("Could not install updates");

  // Plan uninstall error
  click(byText(host, "button.row-body", "Zed"));
  await flush();
  click(host.querySelector('button[aria-label="Uninstall Zed"]'));
  await flush();
  expect(host.textContent).toContain("Could not uninstall application");

  // Reveal path & open URL errors
  click(host.querySelector('button[aria-label="Reveal in file manager"]'));
  click(byText(host, "button", "Open release page"));
  await flush();

  // Cleanup leftover errors (permission denied + already removed)
  click(byText(host, "button.nav-item", "Cleanup"));
  await flush();
  click(byText(host, "button.row-body", "OldApp"));
  await flush();
  click(byText(host, "button", "Clean leftover"));
  await flush();
  expect(host.textContent).toContain("Could not clean leftover");

  // Click second leftover (already removed path)
  click(byText(host, "button.row-body", "BrokenLink"));
  await flush();
  click(byText(host, "button", "Clean leftover"));
  await flush();

  // Undo error
  click(host.querySelector('button[aria-label="Undo last cleanup"]'));
  await flush();
});

it("shows loading blocks for source cleanup and deletes all leftovers", async () => {
  let resolvePlan: ((value: unknown[]) => void) | undefined;
  invokeMap.maintenance_plan = () =>
    new Promise((resolve) => {
      resolvePlan = resolve;
    });
  invokeMap.clean_leftovers = vi
    .fn()
    .mockResolvedValueOnce({ results: [], cancelled: false })
    .mockResolvedValueOnce({
      results: [
        {
          id: "orphan:app",
          name: "OldApp",
          ok: true,
          summary: { name: "OldApp", removed: ["/tmp/OldApp"], notes: [], warnings: [] },
        },
        {
          id: "orphan:link",
          name: "BrokenLink",
          ok: true,
          summary: { name: "BrokenLink", removed: ["/tmp/BrokenLink"], notes: [], warnings: [] },
        },
      ],
      cancelled: false,
    });
  invokeMap.cancel_cleanup = vi.fn().mockResolvedValue(undefined);
  mountApp();
  await flush();
  click(byText(host, "button.nav-item", "Cleanup"));
  await flush();
  expect(host.querySelectorAll(".maintenance-loading").length).toBeGreaterThan(0);
  resolvePlan?.([]);
  await flush();
  expect(host.querySelector(".maintenance-loading")).toBeNull();

  // Per-group delete-all confirmation and cancel.
  click(host.querySelector('.group-head button[aria-label^="Delete all leftovers in"]'));
  await flush();
  const groupConfirm = host.querySelector(".group-head .bulk-confirm");
  expect(groupConfirm).toBeTruthy();
  const groupCancel = groupConfirm!.querySelector('button[aria-label="Cancel delete"]');
  const groupConfirmButton = groupConfirm!.querySelector(".btn-danger");
  expect(
    groupCancel!.compareDocumentPosition(groupConfirmButton!) & Node.DOCUMENT_POSITION_FOLLOWING,
  ).toBeTruthy();
  expect(groupConfirmButton!.querySelector(".confirm-label-measure")?.textContent).toBe(
    "Delete all now",
  );
  click(groupCancel);
  await flush();
  expect(host.querySelector(".group-head .bulk-confirm")).toBeNull();
  click(host.querySelector('.group-head button[aria-label^="Delete all leftovers in"]'));
  await flush();
  click(host.querySelector(".group-head .bulk-confirm .btn-danger"));
  await flush();
  expect(invokeMap.clean_leftovers).toHaveBeenLastCalledWith({
    items: [{ id: "orphan:app", name: "OldApp" }],
  });

  click(byText(host, "button", "Delete all"));
  await flush();
  click(byText(host, ".bulk-confirm button", "Delete all now"));
  await flush();
  await flush();
  expect(invokeMap.clean_leftovers).toHaveBeenLastCalledWith({
    items: [
      { id: "orphan:app", name: "OldApp" },
      { id: "orphan:link", name: "BrokenLink" },
    ],
  });
});

it("handles leftover batch failures, cancellation and stop errors", async () => {
  invokeMap.clean_leftovers = vi
    .fn()
    .mockResolvedValueOnce({
      results: [
        {
          id: "orphan:app",
          name: "OldApp",
          ok: false,
          error: "leftover was not found; refresh the list",
        },
        { id: "orphan:link", name: "BrokenLink", ok: false, error: "permission denied" },
        { id: "orphan:other", name: "Other", ok: false, error: null },
      ],
      cancelled: true,
    })
    .mockRejectedValueOnce(new Error("batch exploded"));
  invokeMap.cancel_cleanup = vi.fn().mockRejectedValue(new Error("cancel failed"));
  mountApp();
  await flush();
  click(byText(host, "button.nav-item", "Cleanup"));
  await flush();
  click(byText(host, "button", "Delete all"));
  await flush();
  click(byText(host, ".bulk-confirm button", "Delete all now"));
  await flush();
  await flush();
  expect(host.textContent).toContain("Could not clean leftover");
  expect(host.textContent).toContain("cleanup failed");
  // The not-found leftover is dropped; the failed one stays for retry.
  expect(host.textContent).not.toContain("OldApp");
  expect(host.textContent).toContain("BrokenLink");

  click(byText(host, "button", "Delete all"));
  await flush();
  click(byText(host, ".bulk-confirm button", "Delete all now"));
  await flush();
  await flush();
  expect(host.textContent).toContain("Could not clean leftover");

  listeners.get("cleanup-progress")?.({
    payload: {
      kind: "leftovers",
      label: "OldApp",
      current: "OldApp",
      done: 0,
      total: 2,
      cancellable: true,
    },
  });
  await flush();
  click(byText(host, "button", "Stop"));
  await flush();
  expect(invokeMap.cancel_cleanup).toHaveBeenCalled();
  await flush();
  expect(byText(host, "button", "Stop")).toBeTruthy();
  listeners.get("cleanup-finished")?.({ payload: null });
});

it("handles a cleanup plan failure", async () => {
  invokeMap.maintenance_plan = vi.fn().mockRejectedValue(new Error("plan failed"));
  mountApp();
  await flush();
  click(byText(host, "button.nav-item", "Cleanup"));
  await flush();
  expect(host.querySelector(".maintenance-loading")).toBeNull();
  expect(host.querySelectorAll(".maintenance-card").length).toBe(0);
});

it("handles cleanup action warnings, cancellation and failures", async () => {
  invokeMap.maintenance_plan = vi.fn().mockResolvedValue([
    {
      id: "brew.cleanup",
      provider: "brew",
      kind: "old",
      titleKey: "maintenance.brew.cleanup.title",
      descriptionKey: "maintenance.brew.cleanup.desc",
      command: null,
      paths: ["/tmp/one", "/tmp/two", "/tmp/three"],
      sizeBytes: 0,
      requiresAdmin: false,
    },
    {
      id: "brew.autoremove",
      provider: "brew",
      kind: "old",
      titleKey: "maintenance.brew.autoremove.title",
      descriptionKey: "maintenance.brew.autoremove.desc",
      command: "brew autoremove",
      paths: [],
      sizeBytes: null,
      requiresAdmin: false,
    },
    {
      id: "brew.cache",
      provider: "brew",
      kind: "cache",
      titleKey: "maintenance.brew.cache.title",
      descriptionKey: "maintenance.brew.cache.desc",
      command: "brew cleanup",
      paths: [],
      sizeBytes: null,
      requiresAdmin: false,
    },
  ]);
  invokeMap.run_maintenance = vi.fn().mockImplementation((args) => {
    if (args?.actionId === "brew.cleanup") {
      return {
        provider: "brew",
        actionId: "brew.cleanup",
        removedItems: 2,
        freedBytes: 0,
        output: null,
        warnings: ["Permission denied on root-owned file"],
        cancelled: false,
      };
    }
    if (args?.actionId === "brew.autoremove") {
      return {
        provider: "brew",
        actionId: "brew.autoremove",
        removedItems: 0,
        freedBytes: null,
        output: null,
        warnings: [],
        cancelled: true,
      };
    }
    return Promise.reject(new Error("cleanup exploded"));
  });

  mountApp();
  await flush();
  click(byText(host, "button.nav-item", "Cleanup"));
  await flush();
  expect(host.querySelectorAll(".maintenance-row").length).toBe(3);

  await runMaintenanceRow("Old Homebrew kegs & downloads");
  expect(host.textContent).toContain("Removed 2 item(s)");
  expect(host.textContent).toContain("Permission denied on root-owned file");
  await runMaintenanceRow("Unused dependencies");
  expect(host.textContent).toContain("Cleanup stopped");
  await runMaintenanceRow("Homebrew cache");
  expect(host.textContent).toContain("Cleanup failed: Error: cleanup exploded");
});
