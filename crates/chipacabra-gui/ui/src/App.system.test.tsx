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
import type { CheckView } from "./types";

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);
it("shows system-origin updates in the System section only", async () => {
  const install = vi.fn().mockResolvedValue({ succeeded: 1, failed: 0, logPath: null });
  invokeMap.install_updates = install;
  invokeMap.skip_update = vi.fn().mockResolvedValue(undefined);
  invokeMap.plan_uninstall = vi.fn();
  invokeMap.check_updates = (): CheckView => ({
    updates: [
      ...SAMPLE_UPDATES,
      {
        package: "KB5034441",
        provider: "windows-update",
        name: "Security Update",
        version: "1.0",
        available: "2.0",
        currentReleased: null,
        availableReleased: "2026-12-10",
        origin: "system",
      },
      {
        package: "nvidia-display",
        provider: "drivers",
        name: "NVIDIA Driver",
        version: "560.1",
        available: "566.0",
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
    checkId: 7,
    wslPending: false,
  });
  mountApp();
  await flush();

  const navItems = [...host.querySelectorAll<HTMLElement>("button.nav-item")];
  expect(navItems.map((item) => item.querySelector(".nav-label")?.textContent)).toEqual([
    "Updates",
    "System",
    "Apps",
    "Startup",
    "Cleanup",
    "Activity",
  ]);
  expect(navItems[0]?.querySelector(".nav-badge")?.textContent).toBe("2");
  expect(navItems[1]?.querySelector(".nav-badge")?.textContent).toBe("2");

  // Application updates stay in Updates and do not appear in System.
  expect(host.querySelector(".toolbar-title")?.textContent).toBe("Updates");
  expect(host.textContent).toContain("Zed");
  expect(host.querySelectorAll(".item-row").length).toBe(2);
  expect(host.textContent).not.toContain("Security Update");
  expect(host.textContent).not.toContain("NVIDIA Driver");

  click(byText(host, "button.nav-item", "System"));
  await flush();
  expect(host.querySelector(".toolbar-title")?.textContent).toBe("System");
  expect(host.textContent).toContain("Security Update");
  expect(host.textContent).toContain("NVIDIA Driver");
  expect(host.querySelectorAll(".item-row").length).toBe(2);
  expect(host.textContent).not.toContain("Zed");
  expect(host.querySelector('button[aria-label^="Skip"]')).toBeNull();

  // Provider filter lists only providers present in the active section.
  click(host.querySelector('button[aria-label="Filter by provider"]'));
  await flush();
  const options = [...host.querySelectorAll(".filter-option")].map(
    (option) => option.textContent ?? "",
  );
  expect(options.some((text) => text.includes("Windows Update"))).toBe(true);
  expect(options.some((text) => text.includes("Drivers"))).toBe(true);
  expect(options.some((text) => text.includes("winget"))).toBe(false);
  click(byText(host, ".filter-option", "Drivers"));
  await flush();
  expect(host.querySelectorAll(".item-row").length).toBe(1);
  expect(host.textContent).toContain("NVIDIA Driver");

  // The Inspector exposes updates but no skip or uninstall for system rows.
  click(byText(host, "button.row-body", "NVIDIA Driver"));
  await flush();
  expect(host.textContent).toContain("Update now");
  expect(host.querySelector('button[aria-label^="Uninstall"]')).toBeNull();
  expect(byText(host, ".inspector-actions button", "Skip")).toBeUndefined();

  // Selecting and installing works; uninstall stays hidden.
  click(byText(host, "button", "Select all"));
  await flush();
  expect(byText(host, "button", "Uninstall 1")).toBeUndefined();
  click(byText(host, "button.install-button", "Update 1"));
  await flush();
  expect(install).toHaveBeenCalledWith({
    profilePath: null,
    keys: ["drivers:nvidia-display"],
    elevateMode: "auto",
  });

  document.dispatchEvent(new KeyboardEvent("keydown", { key: "1" }));
  await flush();
  expect(host.querySelector(".toolbar-title")?.textContent).toBe("Updates");
  // The source filter is shared across sections; clear it to see all updates.
  click(byText(host, "button", "Clear filter"));
  await flush();
  expect(host.textContent).toContain("Zed");
  document.dispatchEvent(new KeyboardEvent("keydown", { key: "2" }));
  await flush();
  expect(host.querySelector(".toolbar-title")?.textContent).toBe("System");
});

it("shows the System empty state when only application updates exist", async () => {
  mountApp();
  await flush();
  click(byText(host, "button.nav-item", "System"));
  await flush();
  expect(host.querySelector(".toolbar-title")?.textContent).toBe("System");
  expect(host.textContent).toContain("System is up to date");
  expect(host.querySelectorAll(".item-row").length).toBe(0);
  expect(host.textContent).not.toContain("Zed");
});
