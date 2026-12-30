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
  unmountApp,
} from "./test/appHarness";

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);

function runSequentially<T>(items: readonly T[], step: (item: T) => Promise<void>): Promise<void> {
  return items.reduce<Promise<void>>(
    (chain, item) => chain.then(() => step(item)),
    Promise.resolve(),
  );
}

it("hydrates cached check views after window recreation without rescanning", async () => {
  const check = vi.fn();
  invokeMap.check_updates = check;
  invokeMap.cached_check_views = () => [
    {
      updates: SAMPLE_UPDATES,
      skipped: [],
      upToDate: [],
      errors: [],
      leftovers: [],
      unmanaged: [],
      syncError: null,
      checkId: 7,
      wslPending: false,
    },
  ];

  mountApp();
  await flush();
  await flush();

  expect(check).not.toHaveBeenCalled();
  expect(host.textContent).toContain("Zed");
});

it("restores the last active section from view settings", async () => {
  const cases: Array<[string, string]> = [
    ["updates", "Updates"],
    ["system", "System"],
    ["apps", "Apps"],
    ["cleanup", "Cleanup"],
    ["activity", "Activity"],
    ["unknown", "Updates"],
  ];
  await runSequentially(cases, async ([activeTab, label]) => {
    unmountApp();
    host.innerHTML = "";
    invokeMap.load_view_settings = () => ({
      groupMode: "flat",
      providerFilter: [],
      collapsedProviders: [],
      ignoredProviders: [],
      activeTab,
    });
    mountApp();
    await flush();
    await flush();
    expect(document.querySelector(".nav-item.active")?.textContent).toContain(label);
  });
});

it("merges extra cached views and tolerates missing hydration fields", async () => {
  const check = vi.fn();
  invokeMap.check_updates = check;
  invokeMap.cached_check_views = () => [
    { checkId: 5, wslPending: false },
    {
      updates: [
        {
          package: "curl",
          provider: "wsl",
          name: "curl",
          version: "1.0",
          available: "2.0",
          wslDistro: "Ubuntu",
          manager: "apt",
        },
      ],
      wslApps: [
        {
          key: "wsl:Ubuntu:apt:curl",
          name: "curl",
          package: "curl",
          distro: "Ubuntu",
          manager: "apt",
          target: null,
          version: "1.0",
          available: "2.0",
        },
      ],
      leftovers: [
        {
          id: "orphan:app",
          kind: "orphanedApp",
          name: "OldApp",
          detail: "Stale",
          path: null,
          reason: null,
          sizeBytes: 0,
          risk: "safe",
        },
      ],
      unmanaged: [
        {
          key: "unmanaged:appx:foo",
          name: "Foo",
          reason: "No source",
          version: "1.0",
          publisher: null,
          installPath: null,
          uninstallable: false,
        },
      ],
      errors: ["provider timeout"],
      checkId: 5,
      wslPending: false,
    },
    { checkId: 5, wslPending: false },
  ];

  mountApp();
  await flush();
  await flush();

  expect(check).not.toHaveBeenCalled();
  expect(host.textContent).toContain("1");
  click(byText(host, "button.nav-item", "Apps"));
  await flush();
  click(byText(host, "button.segment-btn", "WSL2"));
  await flush();
  expect(host.querySelector(".apps-accordion-body")?.textContent).toContain("curl");
});

it("hydrates pending WSL checks and skips the follow-up for non-numeric ids", async () => {
  invokeMap.cached_check_views = () => [{ updates: SAMPLE_UPDATES, checkId: 11, wslPending: true }];
  invokeMap.check_wsl_updates = vi.fn(() => ({
    updates: [],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    wslApps: [],
    syncError: null,
    checkId: 11,
    wslPending: false,
  }));

  mountApp();
  await flush();
  await flush();
  await flush();
  expect(invokeMap.check_wsl_updates).toHaveBeenCalledWith({ profilePath: null, checkId: 11 });

  unmountApp();
  host.innerHTML = "";
  const wslCheck = vi.fn();
  invokeMap.check_wsl_updates = wslCheck;
  invokeMap.cached_check_views = () => [{ updates: [], checkId: "not-a-number", wslPending: true }];
  mountApp();
  await flush();
  await flush();
  expect(wslCheck).not.toHaveBeenCalled();
});

it("falls back to a fresh check when the hydration cache is empty, invalid or fails", async () => {
  const cases: Array<() => unknown> = [
    () => null,
    () => [],
    () => [null],
    () => Promise.reject(new Error("cache failed")),
  ];
  await runSequentially(cases, async (cached) => {
    unmountApp();
    host.innerHTML = "";
    const check = vi.fn(() => ({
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
    invokeMap.check_updates = check;
    invokeMap.cached_check_views = cached;
    mountApp();
    await flush();
    await flush();
    expect(check).toHaveBeenCalled();
  });
});

it("loads pre-checked tray settings and tolerates save and load failures", async () => {
  invokeMap.get_window_settings = () => ({ closeToTray: true, minimizeToTray: true });
  const saveWindowSettings = vi.fn(() => Promise.reject(new Error("save failed")));
  invokeMap.save_window_settings = saveWindowSettings;

  mountApp();
  await flush();
  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  const closeToggle = byText(host, "label", "Close to tray")?.querySelector("input");
  const minimizeToggle = byText(host, "label", "Minimize to tray")?.querySelector("input");
  expect((closeToggle as HTMLInputElement).checked).toBe(true);
  expect((minimizeToggle as HTMLInputElement).checked).toBe(true);
  click(closeToggle);
  await flush();
  expect(saveWindowSettings).toHaveBeenLastCalledWith(
    expect.objectContaining({ settings: { closeToTray: false, minimizeToTray: true } }),
  );
  click(minimizeToggle);
  await flush();
  expect(saveWindowSettings).toHaveBeenLastCalledWith(
    expect.objectContaining({ settings: { closeToTray: false, minimizeToTray: false } }),
  );

  unmountApp();
  host.innerHTML = "";
  invokeMap.get_window_settings = () => Promise.reject(new Error("load failed"));
  mountApp();
  await flush();
  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  const reloadedToggle = byText(host, "label", "Close to tray")?.querySelector<HTMLInputElement>(
    "input",
  );
  expect(reloadedToggle?.checked).toBe(false);
});

it("runs a fresh check instead of hydrating cache when reopened via tray Check for updates", async () => {
  const check = vi.fn(() => ({
    updates: SAMPLE_UPDATES,
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    syncError: null,
    checkId: 8,
    wslPending: false,
  }));
  invokeMap.check_updates = check;
  invokeMap.cached_check_views = () => [
    {
      updates: SAMPLE_UPDATES,
      skipped: [],
      upToDate: [],
      errors: [],
      leftovers: [],
      unmanaged: [],
      syncError: null,
      checkId: 7,
      wslPending: false,
    },
  ];
  invokeMap.take_pending_tray_check = () => true;

  mountApp();
  await flush();
  await flush();

  expect(check).toHaveBeenCalledTimes(1);

  unmountApp();
  host.innerHTML = "";
  check.mockClear();
  invokeMap.take_pending_tray_check = () => Promise.reject(new Error("unavailable"));
  mountApp();
  await flush();
  await flush();
  expect(check).not.toHaveBeenCalled();
});

it("hydrates cached views behind a resumed active install and ignores install-batch-finished while in flight", async () => {
  const check = vi.fn(() => ({
    updates: [],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    syncError: null,
    checkId: 12,
    wslPending: false,
  }));
  invokeMap.check_updates = check;
  invokeMap.cached_check_views = () => [
    {
      updates: SAMPLE_UPDATES,
      skipped: [],
      upToDate: [],
      errors: [],
      leftovers: [],
      unmanaged: [],
      syncError: null,
      checkId: 11,
      wslPending: false,
    },
  ];
  invokeMap.resume_active_install = () => ({
    progress: {
      done: 0,
      total: 1,
      name: "Zed",
      package: "ZedIndustries.Zed",
      key: "winget:ZedIndustries.Zed",
    },
    stage: null,
    logPath: "install.log",
  });

  mountApp();
  await flush();
  await flush();

  expect(host.textContent).toContain("Zed");
  expect(host.textContent).toContain("Installing…");
  expect(check).not.toHaveBeenCalled();

  listeners.get("install-batch-finished")?.({
    payload: { succeeded: 1, failed: 0, logPath: "install.log" },
  });
  await flush();
  expect(check).toHaveBeenCalledTimes(1);

  // Originating window with an in-flight install_updates call ignores install-batch-finished.
  unmountApp();
  host.innerHTML = "";
  check.mockClear();
  invokeMap.resume_active_install = () => null;
  let finishInstall!: (summary: {
    succeeded: number;
    failed: number;
    logPath: string | null;
  }) => void;
  invokeMap.install_updates = () =>
    new Promise((resolve) => {
      finishInstall = resolve;
    });
  mountApp();
  await flush();
  await flush();
  click(host.querySelector('button[aria-label="Update Zed"]'));
  await flush();
  listeners.get("install-batch-finished")?.({
    payload: { succeeded: 1, failed: 0, logPath: "install.log" },
  });
  await flush();
  expect(check).not.toHaveBeenCalled();
  finishInstall({ succeeded: 1, failed: 0, logPath: "install.log" });
  await flush();
});
