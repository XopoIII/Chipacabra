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
import type { CheckView } from "./types";

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);

const SYSTEM_UPDATE = {
  package: "KB5034441",
  provider: "windows-update",
  name: "Security Update",
  version: "1.0",
  available: "2.0",
  currentReleased: null,
  availableReleased: "2026-12-10",
  origin: "system" as const,
};

it("shows application updates while the system scan is still running", async () => {
  let resolveSystem!: (view: CheckView) => void;
  invokeMap.check_updates = (): CheckView => ({
    updates: SAMPLE_UPDATES,
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    checkId: 1,
    wslPending: false,
  });
  invokeMap.check_system_updates = () =>
    new Promise<CheckView>((resolve) => {
      resolveSystem = resolve;
    });

  mountApp();
  await flush();
  await flush();
  expect(host.textContent).toContain("Zed");

  click(byText(host, "button.nav-item", "System"));
  await flush();
  expect(host.textContent).toContain("Scanning installed packages");
  expect(host.textContent).not.toContain("Security Update");

  resolveSystem({
    updates: [SYSTEM_UPDATE],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    checkId: 2,
    wslPending: false,
  });
  await flush();
  await flush();
  expect(host.textContent).toContain("Security Update");
});

it("renders persisted cache immediately and refreshes it in the background", async () => {
  let resolveCheck!: (view: CheckView) => void;
  const check = vi.fn(
    () =>
      new Promise<CheckView>((resolve) => {
        resolveCheck = resolve;
      }),
  );
  invokeMap.check_updates = check;
  invokeMap.check_system_updates = () => new Promise<CheckView>(() => {});
  invokeMap.cached_check_views = () => [
    {
      updates: SAMPLE_UPDATES,
      skipped: [],
      upToDate: [],
      errors: [],
      leftovers: [],
      unmanaged: [],
      checkId: 4,
      wslPending: false,
      stale: true,
    },
  ];

  mountApp();
  await flush();
  await flush();
  expect(check).toHaveBeenCalled();
  expect(host.textContent).toContain("Zed");
  expect(host.textContent).toContain("Scanning installed packages");

  resolveCheck({
    updates: SAMPLE_UPDATES,
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    checkId: 5,
    wslPending: false,
  });
  await flush();
  await flush();
  expect(host.textContent).toContain("Zed");
});

it("shows system scan progress and reports system check failures", async () => {
  let rejectSystem!: (error: Error) => void;
  invokeMap.check_updates = (): CheckView => ({
    updates: [],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    checkId: 1,
    wslPending: false,
  });
  invokeMap.check_system_updates = () =>
    new Promise<CheckView>((_resolve, reject) => {
      rejectSystem = reject;
    });

  mountApp();
  await flush();
  await flush();
  click(byText(host, "button.nav-item", "System"));
  await flush();
  listeners.get("system-check-progress")?.({
    payload: { label: "Checking system updates", percent: 20 },
  });
  await flush();
  expect(host.textContent).toContain("Checking system updates");

  rejectSystem(new Error("system scan failed"));
  await flush();
  await flush();
  expect(host.textContent).toContain("system scan failed");
});
