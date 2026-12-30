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
  listeners,
  mountApp,
  setupAppHarness,
  teardownAppHarness,
} from "./test/appHarness";
import type { CheckView, DeepLink, UpdateView } from "./types";

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);
it("opens check and specific update deep links", async () => {
  let pending: DeepLink | null = null;
  let futureChecked = false;
  let checks = 0;
  invokeMap.take_deep_link = vi.fn(() => pending);
  invokeMap.check_updates = (): CheckView => {
    checks += 1;
    const future: UpdateView = {
      ...SAMPLE_UPDATES[0]!,
      package: "Future.App",
      provider: "winget",
      name: "FutureApp",
      available: "9.0.0",
    };
    return {
      updates: futureChecked ? [...SAMPLE_UPDATES, future] : SAMPLE_UPDATES,
      skipped: [
        {
          package: "Skipped.App",
          provider: "winget",
          name: "SkippedApp",
          version: "1.0.0",
          available: "1.1.0",
          currentReleased: null,
          availableReleased: null,
        },
      ],
      upToDate: [],
      errors: [],
      leftovers: [],
      unmanaged: [],
      checkId: 31,
      wslPending: false,
    };
  };
  mountApp();
  await flush();
  await flush();
  const initialChecks = checks;

  // Event without a pending link is ignored; malformed invocations do not crash.
  listeners.get("deep-link")?.({ payload: null });
  await flush();
  expect(checks).toBe(initialChecks);
  invokeMap.take_deep_link = () => Promise.reject(new Error("deep link failed"));
  listeners.get("deep-link")?.({ payload: null });
  await flush();
  invokeMap.take_deep_link = vi.fn(() => pending);

  // Open a specific offered update in the Inspector.
  pending = { action: "update", provider: "npm", package: "typescript" };
  listeners.get("deep-link")?.({ payload: null });
  await flush();
  expect(host.querySelector(".inspector-kicker")?.textContent).toBe("Update details");
  expect(host.textContent).toContain("No inline notes published for this release.");

  // Open a skipped update.
  pending = { action: "update", provider: "winget", package: "skipped.app" };
  listeners.get("deep-link")?.({ payload: null });
  await flush();
  expect(host.querySelector(".inspector-kicker")?.textContent).toBe("Skipped update");

  // Wait for a check when the update is not in the current results yet.
  pending = { action: "update", provider: "winget", package: "Future.App" };
  futureChecked = true;
  listeners.get("deep-link")?.({ payload: null });
  await flush();
  await flush();
  expect(checks).toBe(initialChecks + 1);
  expect(host.querySelector(".inspector-kicker")?.textContent).toBe("Update details");
  expect(host.textContent).toContain("FutureApp");

  // Check deep link runs a fresh check on the updates tab.
  pending = { action: "check" };
  click(byText(host, "button.nav-item", "Apps"));
  await flush();
  listeners.get("deep-link")?.({ payload: null });
  await flush();
  await flush();
  expect(checks).toBe(initialChecks + 2);
  expect(host.querySelector(".toolbar-title")?.textContent).toBe("Updates");
});

it("shows preflight blockers in Inspector, closes and retries, and handles errors", async () => {
  invokeMap.detect_blockers = vi.fn().mockResolvedValue([{ name: "zed.exe", pid: 5150 }]);
  invokeMap.close_blockers = vi.fn().mockResolvedValue(undefined);
  invokeMap.install_updates = vi.fn().mockResolvedValue({ succeeded: 1, failed: 0, logPath: null });

  mountApp();
  await flush();
  await flush();
  click(byText(host, "button.row-body", "Zed"));
  await flush();
  await flush();
  expect(host.textContent).toContain("Blocking processes");
  expect(host.textContent).toContain("zed.exe (pid 5150)");
  click(byText(host, ".blocker-card button", "Close & retry"));
  await flush();
  await flush();
  expect(invokeMap.close_blockers).toHaveBeenCalledWith({
    key: "winget:ZedIndustries.Zed",
  });
  expect(invokeMap.install_updates).toHaveBeenCalled();
  expect(host.textContent).not.toContain("Blocking processes");

  // Detection failures leave the Inspector without a blocker card.
  invokeMap.detect_blockers = vi.fn().mockRejectedValue(new Error("detect failed"));
  click(byText(host, "button.row-body", "typescript"));
  await flush();
  await flush();
  expect(host.textContent).not.toContain("Blocking processes");

  // Close failures surface through the install error banner.
  invokeMap.detect_blockers = vi.fn().mockResolvedValue([{ name: "zed.exe", pid: 5150 }]);
  invokeMap.close_blockers = vi.fn().mockRejectedValue(new Error("cannot kill"));
  click(byText(host, "button.row-body", "Zed"));
  await flush();
  await flush();
  expect(host.textContent).toContain("zed.exe (pid 5150)");
  click(byText(host, ".blocker-card button", "Close & retry"));
  await flush();
  await flush();
  expect(host.textContent).toContain("cannot kill");
});
