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
  inputText,
  invokeMap,
  listeners,
  mountApp,
  setupAppHarness,
  teardownAppHarness,
} from "./test/appHarness";

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);
it("renders updates, inspects details, copies CLI/ID, reveals path and opens release URL", async () => {
  const writeText = vi.fn().mockResolvedValue(undefined);
  Object.defineProperty(navigator, "clipboard", {
    value: { writeText },
    configurable: true,
  });
  invokeMap.reveal_path = vi.fn().mockResolvedValue(undefined);
  invokeMap.open_url = vi.fn().mockResolvedValue(undefined);

  mountApp();
  await flush();

  // The Inspector starts on the overview instead of auto-selecting the first row.
  expect(host.querySelector(".inspector-kicker")?.textContent).toBe("Overview");
  expect(host.textContent).toContain("Pending updates");
  expect(host.textContent).not.toContain("Major release with new theme engine.");

  // Selecting a row opens its details in the Inspector.
  click(byText(host, "button.row-body", "Zed"));
  await flush();
  expect(host.textContent).toContain("Zed");
  expect(host.textContent).toContain("Zed Industries");
  expect(host.textContent).toContain("Major release with new theme engine.");
  expect(host.textContent).toContain('cpc update "ZedIndustries.Zed"');
  expect(host.textContent).toContain("dev.zed.Zed");

  // Copy package ID and CLI command (separate clicks so both copied icons render)
  vi.useFakeTimers();
  click(host.querySelector('button[aria-label="Copy package ID"]'));
  await Promise.resolve();
  expect(writeText).toHaveBeenCalledWith("ZedIndustries.Zed");
  vi.advanceTimersByTime(1500);
  click(host.querySelector('button[aria-label="Copy CLI command"]'));
  await Promise.resolve();
  expect(writeText).toHaveBeenCalledWith('cpc update "ZedIndustries.Zed"');
  vi.advanceTimersByTime(1500);
  vi.useRealTimers();

  // Reveal path and open URL
  click(host.querySelector('button[aria-label="Reveal in file manager"]'));
  click(byText(host, "button", "Open release page"));
  await flush();
  expect(invokeMap.reveal_path).toHaveBeenCalledWith({ path: "/Applications/Zed.app" });
  expect(invokeMap.open_url).toHaveBeenCalledWith({
    url: "https://github.com/zed-industries/zed/releases/tag/v2.0.0",
  });

  // Switch to second update (has releaseUrl without inline notes)
  click(byText(host, "button.row-body", "typescript"));
  await flush();
  expect(host.textContent).toContain("No inline notes published for this release.");

  // Close mobile inspector button
  click(host.querySelector('button[aria-label="Close inspector"]'));
});

it("supports provider grouping, provider filtering, search and keyboard shortcuts", async () => {
  mountApp();
  await flush();

  // Group by provider
  click(host.querySelector('button[aria-label="Group by provider"]'));
  await flush();
  expect(host.querySelectorAll(".group-card").length).toBeGreaterThanOrEqual(2);

  // Collapse & expand one provider group
  const groupToggle = host.querySelector(".group-toggle");
  click(groupToggle);
  await flush();
  click(groupToggle);
  await flush();

  // Provider filter popover
  click(host.querySelector('button[aria-label="Filter by provider"]'));
  await flush();
  click(byText(host, ".filter-option", "npm"));
  await flush();
  expect(host.querySelectorAll(".item-row").length).toBe(1);

  // Clear provider filter (the popover stays open for multi-select)
  click(byText(host, ".filter-option", "All providers"));
  await flush();

  // Category shortcut selects the whole category and toggles it back off.
  click(host.querySelector('button[aria-label="Filter by provider"]'));
  await flush();
  click(byText(host, ".filter-category", "Language ecosystems"));
  await flush();
  expect(host.querySelectorAll(".item-row").length).toBe(1);
  click(byText(host, ".filter-category", "Language ecosystems"));
  await flush();
  expect(host.querySelectorAll(".item-row").length).toBe(2);

  // Adding a second provider with a non-empty filter keeps multi-select active.
  click(host.querySelector('button[aria-label="Filter by provider"]'));
  await flush();
  click(byText(host, ".filter-option", "winget"));
  await flush();
  click(byText(host, ".filter-option", "npm"));
  await flush();
  expect(host.querySelectorAll(".item-row").length).toBe(2);
  click(byText(host, ".filter-option", "All providers"));
  await flush();

  // Search with no matches & clear button & Escape
  const search = host.querySelector<HTMLInputElement>(".search-input");
  inputText(search, "nonexistent-xyz");
  await flush();
  expect(host.textContent).toContain("No matching updates");
  search!.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
  await flush();
  expect(search!.value).toBe("");

  inputText(search, "winget");
  await flush();
  expect(host.textContent).toContain("No matching updates");

  inputText(search, "2.0.0");
  await flush();
  expect(host.textContent).toContain("No matching updates");

  inputText(search, "ZedIndustries.Zed");
  await flush();
  expect(host.querySelectorAll(".item-row").length).toBe(1);

  inputText(search, "Zed");
  await flush();
  click(host.querySelector('button[aria-label="Clear search"]'));
  await flush();
  expect(search!.value).toBe("");

  // Keyboard shortcuts: /, Cmd+K, 2, 3, 4, 5, 1, Cmd+R, Escape
  document.dispatchEvent(new KeyboardEvent("keydown", { key: "/" }));
  document.dispatchEvent(new KeyboardEvent("keydown", { key: "k", metaKey: true }));
  document.dispatchEvent(new KeyboardEvent("keydown", { key: "2" }));
  await flush();
  expect(host.querySelector(".toolbar-title")?.textContent).toBe("System");
  expect(host.querySelector(".inspector-kicker")?.textContent).toBe("Overview");
  document.dispatchEvent(new KeyboardEvent("keydown", { key: "3" }));
  await flush();
  expect(host.querySelector(".toolbar-title")?.textContent).toBe("Applications");
  expect(host.querySelector(".inspector-kicker")?.textContent).toBe("Overview");
  document.dispatchEvent(new KeyboardEvent("keydown", { key: "5" }));
  await flush();
  expect(host.querySelector(".toolbar-title")?.textContent).toBe("Cleanup");
  expect(host.querySelector(".inspector-kicker")?.textContent).toBe("Overview");
  document.dispatchEvent(new KeyboardEvent("keydown", { key: "6" }));
  await flush();
  expect(host.querySelector(".toolbar-title")?.textContent).toBe("Activity");
  expect(host.querySelector(".inspector-kicker")?.textContent).toBe("Overview");
  document.dispatchEvent(new KeyboardEvent("keydown", { key: "1" }));
  await flush();
  expect(host.querySelector(".toolbar-title")?.textContent).toBe("Updates");
  expect(host.querySelector(".inspector-kicker")?.textContent).toBe("Overview");

  document.dispatchEvent(new KeyboardEvent("keydown", { key: "r", ctrlKey: true }));
  await flush();
  expect(mocks.invoke).toHaveBeenCalledWith("check_updates", { profilePath: null });
});

it("installs selected updates, handles blockers and quick-update/skip/restore flows", async () => {
  let installCall = 0;
  invokeMap.install_updates = (args) => {
    installCall += 1;
    const keys = (args?.keys as string[]) ?? [];
    if (installCall === 1) {
      listeners.get("install-progress")?.({
        payload: { done: 0, total: 1, name: "Zed", package: "ZedIndustries.Zed", key: keys[0] },
      });
      listeners.get("install-result")?.({
        payload: {
          package: "ZedIndustries.Zed",
          name: "Zed",
          key: keys[0],
          ok: false,
          error: "file in use",
          blockers: [{ name: "zed.exe", pid: 4242 }],
        },
      });
      return { succeeded: 0, failed: 1, logPath: "/tmp/install.log" };
    }
    for (const key of keys) {
      listeners.get("install-result")?.({
        payload: { package: "ZedIndustries.Zed", name: "Zed", key, ok: true, error: null },
      });
    }
    return { succeeded: keys.length, failed: 0, logPath: "/tmp/install.log" };
  };
  invokeMap.close_blockers = vi.fn().mockResolvedValue(undefined);
  invokeMap.skip_update = vi.fn().mockResolvedValue(undefined);
  invokeMap.unskip_update = vi.fn().mockResolvedValue(SAMPLE_UPDATES[1]);

  mountApp();
  await flush();

  // Select all, then toggle one off and back on
  click(byText(host, "button", "Select all"));
  await flush();
  expect(byText(host, "button", "Update 2")).toBeTruthy();
  click(host.querySelector('button[aria-label="Select typescript"]'));
  await flush();
  expect(byText(host, "button", "Update 1")).toBeTruthy();

  // Trigger install -> hits blocker
  click(byText(host, "button", "Update 1"));
  await flush();
  expect(host.textContent).toContain("A running app is blocking an update");
  expect(host.textContent).toContain("zed.exe (pid 4242)");

  // Close & retry succeeds
  click(byText(host, "button", "Close & retry"));
  await flush();
  expect(invokeMap.close_blockers).toHaveBeenCalledWith({ key: "winget:ZedIndustries.Zed" });
  expect(host.textContent).not.toContain("zed.exe (pid 4242)");

  // Skip remaining update: cancel, backdrop and Escape keep the dialog open
  // until a duration is chosen.
  click(host.querySelector('button[aria-label^="Skip typescript"]'));
  await flush();
  expect(host.querySelector('.modal-backdrop[aria-label="Skip update"]')).toBeTruthy();
  click(byText(host, ".modal-footer button", "Cancel"));
  await flush();
  expect(host.querySelector('.modal-backdrop[aria-label="Skip update"]')).toBeNull();
  click(host.querySelector('button[aria-label^="Skip typescript"]'));
  await flush();
  click(host.querySelector('.modal-backdrop[aria-label="Skip update"]'));
  await flush();
  expect(host.querySelector('.modal-backdrop[aria-label="Skip update"]')).toBeNull();
  click(host.querySelector('button[aria-label^="Skip typescript"]'));
  await flush();
  document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
  await flush();
  expect(host.querySelector('.modal-backdrop[aria-label="Skip update"]')).toBeNull();
  click(host.querySelector('button[aria-label^="Skip typescript"]'));
  await flush();
  expect(host.textContent).toContain("Skip typescript 5.9.1");
  click(byText(host, ".skip-choice-list button", "Skip for 7 days"));
  await flush();
  expect(invokeMap.skip_update).toHaveBeenCalledWith({
    profilePath: null,
    key: "npm:typescript@v22.0.0",
    days: 7,
  });

  // Open Skipped group, focus skipped item, restore it
  click(byText(host, ".group-toggle", "Skipped updates"));
  await flush();
  click(byText(host, "button.row-body", "typescript"));
  await flush();
  click(byText(host, "button", "Restore update"));
  await flush();
  expect(invokeMap.unskip_update).toHaveBeenCalled();

  // Quick update single row
  click(host.querySelector('button[aria-label="Update typescript"]'));
  await flush();
});

it("shows failed update details and supports retry and activity actions", async () => {
  const installCalls: string[][] = [];
  invokeMap.install_updates = (args) => {
    const keys = (args?.keys as string[]) ?? [];
    installCalls.push(keys);
    if (installCalls.length === 1) {
      listeners.get("install-progress")?.({
        payload: {
          done: 0,
          total: 2,
          name: "Zed",
          package: "ZedIndustries.Zed",
          key: "winget:ZedIndustries.Zed",
        },
      });
      listeners.get("install-result")?.({
        payload: {
          package: "ZedIndustries.Zed",
          name: "Zed",
          key: "winget:ZedIndustries.Zed",
          ok: false,
          error: null,
        },
      });
      listeners.get("install-result")?.({
        payload: {
          package: "typescript",
          name: "typescript",
          key: "npm:typescript@v22.0.0",
          ok: false,
          error: "disk full",
        },
      });
      return { succeeded: 0, failed: 2, logPath: null };
    }
    for (const key of keys) {
      listeners.get("install-result")?.({
        payload: {
          package: key.includes("Zed") ? "ZedIndustries.Zed" : "typescript",
          name: key.includes("Zed") ? "Zed" : "typescript",
          key,
          ok: true,
          error: null,
        },
      });
    }
    return { succeeded: keys.length, failed: 0, logPath: null };
  };

  mountApp();
  await flush();
  click(byText(host, "button", "Select all"));
  await flush();
  click(byText(host, "button", "Update 2"));
  await flush();
  expect(host.textContent).toContain("Could not update 2 app(s)");
  expect(host.textContent).toContain("Zed — Update failed");
  expect(host.textContent).toContain("typescript — disk full");

  click(byText(host, "button", "Open Activity"));
  await flush();
  expect(host.querySelector(".toolbar-title")?.textContent).toBe("Activity");

  click(byText(host, "button", "Retry failed"));
  await flush();
  expect(installCalls).toEqual([
    ["winget:ZedIndustries.Zed", "npm:typescript@v22.0.0"],
    ["winget:ZedIndustries.Zed", "npm:typescript@v22.0.0"],
  ]);
  expect(host.textContent).not.toContain("Could not update 2 app(s)");
});
