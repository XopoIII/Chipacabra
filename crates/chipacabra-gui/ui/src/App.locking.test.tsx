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
import type { CheckView } from "./types";

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);
it("allows unrelated app work during an active update and locks claimed targets", async () => {
  invokeMap.active_operations = () => [
    {
      id: "op-1",
      kind: "install",
      label: "updating 1 update(s)",
      keys: ["winget:ZedIndustries.Zed"],
      identities: ["entry:entry:zed", "bundle:dev.zed.zed"],
      paths: ["/applications/zed.app"],
      providers: ["winget"],
      global: false,
    },
  ];
  invokeMap.plan_uninstall = vi.fn().mockResolvedValue({
    name: "Ghostty",
    bundleId: "com.mitchellh.ghostty",
    bundlePath: "/Applications/Ghostty.app",
    method: "brew",
    command: "brew uninstall --cask ghostty",
    items: [],
    adminRequired: false,
    notes: [],
  });
  invokeMap.uninstall_app = vi.fn().mockResolvedValue({
    key: "uptodate:brew:ghostty",
    name: "Ghostty",
    command: "brew uninstall --cask ghostty",
    removedPaths: [],
    removedRegistryKeys: [],
    keptPaths: [],
    warnings: [],
    logPath: null,
  });

  mountApp();
  await flush();

  // A queued update cannot be uninstalled from its Inspector row.
  click(byText(host, "button.row-body", "Zed"));
  await flush();
  expect(
    host.querySelector<HTMLButtonElement>('button[aria-label="Uninstall Zed"]')?.disabled,
  ).toBe(true);

  // Read-only selection stays available and an unrelated app can be removed.
  click(byText(host, "button.nav-item", "Apps"));
  await flush();
  const selector = host.querySelector<HTMLButtonElement>('button[aria-label="Select Ghostty"]');
  expect(selector?.disabled).toBe(false);
  click(byText(host, "button.row-body", "Ghostty"));
  await flush();
  const uninstall = host.querySelector<HTMLButtonElement>('button[aria-label="Uninstall Ghostty"]');
  expect(uninstall?.disabled).toBe(false);
  click(uninstall);
  await flush();
  expect(invokeMap.plan_uninstall).toHaveBeenCalledWith({ key: "uptodate:brew:ghostty" });
});

it("blocks claimed leftovers and provider maintenance while keeping unrelated cleanup active", async () => {
  invokeMap.maintenance_plan = vi.fn().mockResolvedValue([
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
  invokeMap.cancel_operation = vi.fn().mockResolvedValue(true);
  mountApp();
  await flush();
  listeners.get("operations-changed")?.({
    payload: [
      {
        id: "op-2",
        kind: "uninstall",
        label: "removing Something",
        keys: [],
        identities: ["leftover:orphan:link"],
        paths: [],
        providers: ["brew"],
        global: false,
      },
    ],
  });
  await flush();
  click(byText(host, "button.nav-item", "Cleanup"));
  await flush();

  const blockedDelete = host.querySelector<HTMLButtonElement>(
    'button[aria-label="Delete leftover BrokenLink"]',
  );
  const freeDelete = host.querySelector<HTMLButtonElement>(
    'button[aria-label="Delete leftover OldApp"]',
  );
  expect(blockedDelete?.disabled).toBe(true);
  expect(freeDelete?.disabled).toBe(false);
  expect(host.querySelector<HTMLButtonElement>("button.maintenance-clean")?.disabled).toBe(true);

  listeners.get("cleanup-progress")?.({
    payload: {
      kind: "maintenance",
      label: "brew",
      provider: "brew",
      actionId: "brew.cache",
      current: "Cleaning",
      done: 0,
      total: 1,
      bytes: 0,
      cancellable: true,
    },
  });
  listeners.get("operations-changed")?.({
    payload: [
      {
        id: "op-3",
        kind: "maintenance",
        label: "cleaning brew/brew.cache",
        keys: [],
        identities: [],
        paths: [],
        providers: ["brew"],
        global: false,
      },
    ],
  });
  await flush();
  click(byText(host, "button", "Stop"));
  await flush();
  expect(invokeMap.cancel_operation).toHaveBeenCalledWith({ id: "op-3" });
});

it("marks staged pending-reboot system updates and excludes them from selection and install", async () => {
  const install = vi.fn().mockResolvedValue({ succeeded: 1, failed: 0, logPath: null });
  invokeMap.install_updates = install;
  invokeMap.check_updates = (): CheckView => ({
    updates: [
      {
        package: "macOS 27.3.1-26C91",
        provider: "macos-update",
        source: "reboot-pending",
        name: "macOS 27.3.1",
        version: "26.6.2",
        available: "27.3.1",
        currentReleased: null,
        availableReleased: null,
        origin: "system",
      },
      {
        package: "macOS Tahoe 26.7.5-25G450",
        provider: "macos-update",
        source: "reboot",
        name: "macOS Tahoe 26.7.5",
        version: "26.6.2",
        available: "26.7.5",
        currentReleased: null,
        availableReleased: null,
        origin: "system",
      },
    ],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    checkId: 9,
    wslPending: false,
  });
  mountApp();
  await flush();

  click(byText(host, "button.nav-item", "System"));
  await flush();

  expect(host.textContent).toContain("Restart pending");
  expect(host.textContent).toContain("Restart after install");

  const stagedCheck = host.querySelector<HTMLButtonElement>(
    'button[aria-label="Select macOS 27.3.1"]',
  );
  const availableCheck = host.querySelector<HTMLButtonElement>(
    'button[aria-label="Select macOS Tahoe 26.7.5"]',
  );
  expect(stagedCheck?.disabled).toBe(true);
  expect(availableCheck?.disabled).toBe(false);
  expect(host.querySelector('button[aria-label="Update macOS 27.3.1"]')).toBeNull();
  expect(host.querySelector('button[aria-label="Update macOS Tahoe 26.7.5"]')).not.toBeNull();

  click(byText(host, "button", "Select all"));
  await flush();
  expect(byText(host, "button.install-button", "Update 1")).toBeTruthy();

  click(byText(host, "button.row-body", "macOS 27.3.1"));
  await flush();
  expect(host.textContent).toContain("This update is already installed and staged.");
  const inspectorBtn = host.querySelector<HTMLButtonElement>(
    ".inspector-actions button.btn-primary",
  );
  expect(inspectorBtn?.disabled).toBe(true);
  expect(inspectorBtn?.textContent).toBe("Restart pending");

  click(byText(host, "button.row-body", "macOS Tahoe 26.7.5"));
  await flush();
  expect(host.textContent).toContain("A restart will be required after installation.");
  const regularBtn = host.querySelector<HTMLButtonElement>(".inspector-actions button.btn-primary");
  expect(regularBtn?.disabled).toBe(false);
  expect(regularBtn?.textContent).toBe("Update now");

  click(byText(host, "button.install-button", "Update 1"));
  await flush();
  expect(install).toHaveBeenCalledWith({
    profilePath: null,
    keys: ["macos-update:macOS Tahoe 26.7.5-25G450"],
    elevateMode: "auto",
  });
});

it("renders execution and verification plans in the Inspector for delegated and direct updates", async () => {
  invokeMap.check_updates = (): CheckView => ({
    updates: [
      {
        package: "7zip.7zip",
        provider: "winget",
        source: "winget",
        name: "7-Zip",
        version: "24.09",
        available: "26.02",
        currentReleased: null,
        availableReleased: null,
        plan: {
          command: "winget upgrade --id 7zip.7zip --exact --source winget --silent",
          mechanism: {
            key: "plan.mechanism.delegated",
            params: { tool: "winget" },
            fallback: "Delegated to winget",
          },
          verification: [
            {
              key: "plan.verify.managerTrust",
              params: { tool: "winget" },
              fallback: "Delegated to winget package verification",
            },
          ],
          requiresAdmin: false,
        },
      },
      {
        package: "BurntSushi/ripgrep",
        provider: "github",
        name: "ripgrep",
        version: "14.1.0",
        available: "14.1.1",
        currentReleased: null,
        availableReleased: null,
        plan: {
          command: null,
          mechanism: {
            key: "plan.mechanism.directDownload",
            params: { source: "GitHub Releases (BurntSushi/ripgrep)" },
            fallback: "Verified direct download from GitHub Releases (BurntSushi/ripgrep)",
          },
          verification: [
            {
              key: "plan.verify.sha256",
              fallback: "SHA-256 checksum (when published by source)",
            },
            {
              key: "plan.verify.publisherContinuity",
              fallback: "Publisher continuity check (trust.json)",
            },
          ],
          requiresAdmin: true,
        },
      },
    ],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    checkId: 10,
    wslPending: false,
  });
  mountApp();
  await flush();

  click(byText(host, "button.row-body", "7-Zip"));
  await flush();
  expect(host.textContent).toContain("Execution & verification");
  expect(host.textContent).toContain(
    "winget upgrade --id 7zip.7zip --exact --source winget --silent",
  );
  expect(host.textContent).toContain("Delegated to winget package verification");
  const copyUnderlying = host.querySelector<HTMLButtonElement>(
    'button[aria-label="Copy underlying command"]',
  );
  expect(copyUnderlying).not.toBeNull();
  click(copyUnderlying!);
  await flush();
  expect(copyUnderlying?.textContent).toContain("Copied");

  click(byText(host, "button.row-body", "ripgrep"));
  await flush();
  expect(host.textContent).toContain(
    "Verified direct download from GitHub Releases (BurntSushi/ripgrep)",
  );
  expect(host.textContent).toContain("Admin required");
  expect(host.textContent).toContain("Publisher continuity check (trust.json)");
});
