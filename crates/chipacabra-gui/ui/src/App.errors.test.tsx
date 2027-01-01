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
it("handles errors, tray-check, empty states and check progress stages", async () => {
  let resolveCheck!: (val: CheckView) => void;
  invokeMap.check_updates = () =>
    new Promise<CheckView>((resolve) => {
      resolveCheck = resolve;
    });
  invokeMap.doctor_checks = () => [
    { id: "winget", label: "winget", status: "fail", detail: "missing" },
  ];
  invokeMap.operation_history = () => {
    throw new Error("no history");
  };

  mountApp();
  await flush();

  // Check progress events during scan
  listeners.get("check-progress")?.({ payload: { label: "Scanning apps", percent: 25 } });
  listeners.get("check-progress")?.({ payload: { label: "Scanning apps", percent: 25 } });
  listeners.get("check-progress")?.({ payload: { label: "Checking brew", percent: 60 } });
  await flush();
  expect(host.textContent).toContain("Checking brew");

  // Finish check with empty results + provider error + sync error
  resolveCheck({
    updates: [],
    skipped: [],
    upToDate: [],
    errors: ["brew timed out"],
    leftovers: [],
    unmanaged: [],
    syncError: "gist offline",
    checkId: 1,
    wslPending: false,
  });
  await flush();
  expect(host.textContent).not.toContain("Everything is up to date");
  expect(host.textContent).toContain("No updates found — some sources were not checked");
  expect(host.textContent).toContain("1 provider(s) failed during the check");
  expect(host.textContent).toContain("One provider reported an error");
  expect(host.textContent).toContain("brew timed out");
  expect(host.querySelector(".notice-details details")?.hasAttribute("open")).toBe(true);
  expect(host.textContent).toContain("Profile sync failed");

  // Tray check triggers a refresh that fails
  invokeMap.check_updates = () => {
    throw new Error("network down");
  };
  listeners.get("tray-check")?.({ payload: null });
  await flush();
  expect(host.textContent).toContain("Could not check for updates");
  expect(host.textContent).toContain("network down");
});

it("shows the all-clear state when no provider errors occurred and retries from it", async () => {
  let checks = 0;
  invokeMap.check_updates = () => {
    checks += 1;
    return {
      updates: [],
      skipped: [],
      upToDate: [],
      errors: [],
      leftovers: [],
      unmanaged: [],
      syncError: null,
      checkId: checks,
      wslPending: false,
    } satisfies CheckView;
  };
  mountApp();
  await flush();
  await flush();
  const emptyState = host.querySelector(".empty-state");
  expect(emptyState?.textContent).toContain("Everything is up to date");
  expect(emptyState?.textContent).not.toContain("No updates found");
  expect(host.querySelector(".empty-state button")).toBeNull();
});

it("retries a failed provider check from the banner", async () => {
  let checks = 0;
  invokeMap.check_updates = () => {
    checks += 1;
    return {
      updates: [],
      skipped: [],
      upToDate: [],
      errors: ["brew timed out"],
      leftovers: [],
      unmanaged: [],
      syncError: null,
      checkId: checks,
      wslPending: false,
    } satisfies CheckView;
  };
  mountApp();
  await flush();
  await flush();
  expect(host.textContent).toContain("One provider reported an error");
  click(byText(host, "button", "Check again"));
  await flush();
  await flush();
  expect(checks).toBe(2);
  expect(host.textContent).toContain("One provider reported an error");
});

it("copies the GitHub device code and resumes an active install snapshot", async () => {
  const writeText = vi.fn().mockResolvedValue(undefined);
  Object.defineProperty(navigator, "clipboard", {
    value: { writeText },
    configurable: true,
  });
  invokeMap.github_status = () => ({ authenticated: false });
  invokeMap.github_sync_info = () => ({ gistId: null, lastSync: null });
  invokeMap.github_login_start = () => ({
    userCode: "ABCD-1234",
    verificationUri: "https://github.com/login/device",
    expiresIn: 600,
    interval: 5,
  });
  invokeMap.github_login_poll = () =>
    new Promise<void>(() => {
      // The login poll stays pending during this test.
    });
  invokeMap.github_login_cancel = vi.fn().mockResolvedValue(undefined);
  invokeMap.resume_active_install = vi.fn().mockResolvedValue({
    progress: {
      done: 3,
      total: 5,
      name: "VS Build Tools",
      package: "Microsoft.VisualStudio.2022.BuildTools",
      key: "winget:Microsoft.VisualStudio.2022.BuildTools",
    },
    stage: {
      done: 3,
      total: 5,
      name: "VS Build Tools",
      package: "Microsoft.VisualStudio.2022.BuildTools",
      key: "winget:Microsoft.VisualStudio.2022.BuildTools",
      stage: "installing",
      downloaded: null,
      totalBytes: null,
      bytesPerSecond: null,
    },
    logPath: "/tmp/resume.log",
  });
  const checkMock = vi.fn(() => ({
    updates: [],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    syncError: null,
    checkId: 2,
    wslPending: false,
  }));
  invokeMap.check_updates = checkMock;

  vi.useFakeTimers();
  mountApp();
  await vi.advanceTimersByTimeAsync(0);
  await vi.advanceTimersByTimeAsync(0);
  expect(checkMock).not.toHaveBeenCalled();
  expect(host.querySelector(".status-progress")?.textContent).toBe("4/5");
  expect(host.querySelector(".status-name")?.textContent).toBe("VS Build Tools");
  expect(host.querySelector(".status-stage")?.textContent).toBe("Installing · 0:00");
  expect(host.querySelector(".action-bar-status")?.getAttribute("title")).toContain(
    "/tmp/resume.log",
  );
  await vi.advanceTimersByTimeAsync(1000);
  expect(host.querySelector(".status-stage")?.textContent).toBe("Installing · 0:01");

  listeners.get("install-batch-finished")?.({
    payload: { succeeded: 1, failed: 0, logPath: "/tmp/resume.log" },
  });
  await vi.advanceTimersByTimeAsync(0);
  expect(host.querySelector(".status-stage")).toBeNull();
  expect(checkMock).toHaveBeenCalled();
  vi.useRealTimers();

  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  click(byText(host, "button", "Sign in with GitHub"));
  await flush();
  expect(host.textContent).toContain("ABCD-1234");
  vi.useFakeTimers();
  try {
    click(byText(host, "button", "Copy code"));
    await Promise.resolve();
    expect(writeText).toHaveBeenCalledWith("ABCD-1234");
    expect(byText(host, "button", "Copied")).toBeTruthy();
    vi.advanceTimersByTime(1500);
    await Promise.resolve();
    expect(byText(host, "button", "Copy code")).toBeTruthy();
  } finally {
    vi.useRealTimers();
  }
});

it("falls back to a normal check when resuming fails", async () => {
  invokeMap.resume_active_install = vi.fn().mockRejectedValue(new Error("no helper"));
  const checkMock = vi.fn(() => ({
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
  invokeMap.check_updates = checkMock;
  mountApp();
  await flush();
  await flush();
  expect(checkMock).toHaveBeenCalled();
});
