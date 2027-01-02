import { afterEach, beforeEach, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke }));

import type { LinkedStartupApp, StartupEntry, StartupReport } from "../types";
import { createStartupActions } from "./startup";

function createSignal<T>(initial: T): [() => T, (next: T | ((value: T) => T)) => void] {
  let value = initial;
  return [
    () => value,
    (next) => {
      value = typeof next === "function" ? (next as (value: T) => T)(value) : next;
    },
  ];
}

function entry(overrides: Partial<StartupEntry> = {}): StartupEntry {
  return {
    id: "run:hkcu:demo",
    name: "Demo",
    source: "run",
    scope: "user",
    trigger: "login",
    state: "enabled",
    advanced: false,
    system: false,
    hidden: false,
    orphaned: false,
    program: "/Applications/Demo.app/Contents/MacOS/demo",
    command: "/Applications/Demo.app/Contents/MacOS/demo",
    detail: "",
    location: "HKCU\\Run\\Demo",
    publisher: null,
    live: null,
    running: null,
    canToggle: true,
    canStop: true,
    canStart: true,
    canDelete: true,
    ...overrides,
  };
}

function report(entries: StartupEntry[] = []): StartupReport {
  return { entries, warnings: [], detailed: false };
}

function fakeContext() {
  const startupLoading = createSignal(false);
  const startupReport = createSignal<StartupReport | null>(null);
  const startupError = createSignal<string | null>(null);
  const startupAdvanced = createSignal(false);
  const startupBusyId = createSignal<string | null>(null);
  const startupDeleteDialog = createSignal<{
    entry: StartupEntry;
    linkedApp: LinkedStartupApp | null;
  } | null>(null);
  const upToDate = createSignal<Array<Record<string, unknown>>>([]);
  const unmanaged = createSignal<Array<Record<string, unknown>>>([]);
  const appsSubTab = createSignal("all");
  const providerFilter = createSignal(new Set<string>(["winget"]));
  const inspectorTarget = createSignal<unknown>(null);
  const inspectorMobileOpen = createSignal(false);
  const loadQuarantine = vi.fn().mockResolvedValue(undefined);
  const pushActivity = vi.fn();
  const openUninstallPlan = vi.fn().mockResolvedValue(undefined);
  const selectTab = vi.fn();
  const ctx = {
    startupLoading,
    startupReport,
    startupError,
    startupAdvanced,
    startupBusyId,
    startupDeleteDialog,
    upToDate,
    unmanaged,
    appsSubTab,
    providerFilter,
    inspectorTarget,
    inspectorMobileOpen,
    loadQuarantine,
    pushActivity,
    openUninstallPlan,
    selectTab,
  };
  return { ctx, ...ctx };
}

beforeEach(() => {
  mocks.invoke.mockReset();
});
afterEach(() => {
  vi.restoreAllMocks();
});

it("scans, guards loading, reports errors and toggles advanced", async () => {
  const f = fakeContext();
  const api = createStartupActions(f.ctx as never);
  f.startupLoading[1](true);
  await api.scanStartup(false);
  expect(mocks.invoke).not.toHaveBeenCalled();
  f.startupLoading[1](false);

  mocks.invoke.mockResolvedValueOnce(report([entry()]));
  await api.scanStartup(true);
  expect(mocks.invoke).toHaveBeenCalledWith("autostart_scan", { detailed: true });
  expect(f.startupReport[0]()?.entries).toHaveLength(1);
  expect(f.startupLoading[0]()).toBe(false);

  mocks.invoke.mockRejectedValueOnce(new Error("boom"));
  await api.scanStartup(false);
  expect(f.startupError[0]()).toContain("boom");
  expect(f.startupLoading[0]()).toBe(false);

  api.toggleStartupAdvanced();
  expect(f.startupAdvanced[0]()).toBe(true);
  api.toggleStartupAdvanced();
  expect(f.startupAdvanced[0]()).toBe(false);
});

it("loads once only when no report exists or a scan is already running", async () => {
  const f = fakeContext();
  const api = createStartupActions(f.ctx as never);
  mocks.invoke.mockResolvedValue(report([]));
  await api.ensureStartupLoaded();
  expect(mocks.invoke).toHaveBeenCalledTimes(1);
  await api.ensureStartupLoaded();
  expect(mocks.invoke).toHaveBeenCalledTimes(1);

  const g = fakeContext();
  const api2 = createStartupActions(g.ctx as never);
  g.startupLoading[1](true);
  await api2.ensureStartupLoaded();
  expect(mocks.invoke).toHaveBeenCalledTimes(1);
});

it("matches applications by path, executable, bundle id and normalized name", () => {
  const f = fakeContext();
  const api = createStartupActions(f.ctx as never);
  const detect = (value: StartupEntry) => api.linkedStartupApp(value);

  f.upToDate[1]([
    {
      key: "uptodate:brew:demo",
      provider: "brew",
      name: "Demo App",
      installPath: "/Applications/DemoApp.app/",
      executablePath: "/Applications/DemoApp.app/Contents/MacOS/demoapp",
      bundleId: "com.example.demoapp",
    },
  ]);
  expect(detect(entry({ program: "/Applications/DemoApp.app" }))?.key).toBe("uptodate:brew:demo");
  expect(detect(entry({ program: "/Applications/DemoApp.app/Contents/MacOS/other" }))?.key).toBe(
    "uptodate:brew:demo",
  );
  expect(detect(entry({ program: "/Applications/DemoApp.app/Contents/MacOS/demoapp" }))?.key).toBe(
    "uptodate:brew:demo",
  );
  expect(detect(entry({ name: "com.example.demoapp.helper", program: null }))?.key).toBe(
    "uptodate:brew:demo",
  );
  expect(detect(entry({ name: "com.example.demoapp-helper", program: null }))?.key).toBe(
    "uptodate:brew:demo",
  );
  expect(detect(entry({ name: "com.other.helper", program: null }))).toBeNull();
  expect(detect(entry({ name: "DemoApp Service", program: null }))?.kind).toBe("upToDate");
  expect(detect(entry({ name: "DemoAppService", program: null }))?.kind).toBe("upToDate");
  expect(detect(entry({ name: "Other", program: null }))).toBeNull();
  expect(detect(entry({ name: "com.example.demoapp;", program: null }))).toBeNull();

  f.upToDate[1]([]);
  f.unmanaged[1]([
    {
      key: "unmanaged:adguard",
      name: "AdGuard VPN",
      installPath: "/Applications/AdGuard VPN.app",
      bundleId: "com.adguard.mac.vpn",
    },
    { name: "No Key App", installPath: null, bundleId: null },
  ]);
  expect(detect(entry({ name: "com.adguard.mac.vpn.helper", program: null }))?.key).toBe(
    "unmanaged:adguard",
  );
  expect(detect(entry({ name: "Nokeyapp", program: null }))?.key).toBe("unmanaged:No Key App");
  expect(detect(entry({ name: "Zed", program: "/opt/zed" }))).toBeNull();
  expect(detect(entry({ name: "ad guard app", program: null }))).toBeNull();
});

it("performs stop/start/disable/enable actions and handles failures", async () => {
  const f = fakeContext();
  const api = createStartupActions(f.ctx as never);
  const target = entry();

  f.startupBusyId[1]("busy");
  await api.startupAction(target, "stop");
  expect(mocks.invoke).not.toHaveBeenCalled();
  f.startupBusyId[1](null);

  f.startupReport[1]({ entries: [target], warnings: [], detailed: true });
  mocks.invoke.mockImplementation((command: string) => {
    if (command === "startup_action") return {};
    return { ...report([]), detailed: true };
  });
  await api.startupAction(target, "disable");
  expect(mocks.invoke).toHaveBeenCalledWith("startup_action", {
    id: target.id,
    action: "disable",
    cleanRelated: false,
  });
  expect(mocks.invoke).toHaveBeenCalledWith("autostart_scan", { detailed: true });
  expect(f.startupBusyId[0]()).toBeNull();
  expect(f.pushActivity).toHaveBeenCalledWith(expect.objectContaining({ name: "Demo", ok: true }));
  expect(f.loadQuarantine).toHaveBeenCalled();

  f.pushActivity.mockClear();
  mocks.invoke.mockImplementation((command: string) => {
    if (command === "startup_action") throw new Error("denied");
    return report([]);
  });
  await api.startupAction(target, "start");
  expect(f.startupError[0]()).toContain("denied");
  expect(f.pushActivity).toHaveBeenCalledWith(
    expect.objectContaining({ ok: false, detail: "Error: denied" }),
  );
  expect(f.startupBusyId[0]()).toBeNull();
});

it("opens and closes the delete dialog with busy guard", () => {
  const f = fakeContext();
  const api = createStartupActions(f.ctx as never);
  const target = entry();
  api.openStartupDeleteDialog(target);
  expect(f.startupDeleteDialog[0]()?.entry.id).toBe(target.id);
  f.startupBusyId[1]("busy");
  api.closeStartupDeleteDialog();
  expect(f.startupDeleteDialog[0]()).not.toBeNull();
  f.startupBusyId[1](null);
  api.closeStartupDeleteDialog();
  expect(f.startupDeleteDialog[0]()).toBeNull();
});

it("confirms deletion with optional leftovers, warnings and uninstall", async () => {
  const f = fakeContext();
  const api = createStartupActions(f.ctx as never);
  const target = entry();
  await api.confirmStartupDelete(true, false);
  expect(mocks.invoke).not.toHaveBeenCalled();

  f.startupDeleteDialog[1]({ entry: target, linkedApp: null });
  f.startupBusyId[1]("busy");
  await api.confirmStartupDelete(true, false);
  expect(mocks.invoke).not.toHaveBeenCalled();
  f.startupBusyId[1](null);

  mocks.invoke.mockImplementation((command: string) => {
    if (command === "startup_action") return { removedPaths: [], warnings: ["w1", "w2"] };
    return report([]);
  });
  await api.confirmStartupDelete(true, false);
  expect(mocks.invoke).toHaveBeenCalledWith("startup_action", {
    id: target.id,
    action: "delete",
    cleanRelated: true,
  });
  expect(f.startupDeleteDialog[0]()).toBeNull();
  expect(f.pushActivity).toHaveBeenCalledWith(
    expect.objectContaining({ detail: "deleted", tooltip: "w1\nw2" }),
  );
  expect(f.openUninstallPlan).not.toHaveBeenCalled();

  const linked: LinkedStartupApp = {
    kind: "unmanaged",
    key: "unmanaged:adguard",
    name: "AdGuard VPN",
    installPath: "/Applications/AdGuard VPN.app",
  };
  f.startupDeleteDialog[1]({ entry: target, linkedApp: linked });
  mocks.invoke.mockImplementation((command: string) => {
    if (command === "startup_action") return { removedPaths: [], warnings: [] };
    return report([]);
  });
  await api.confirmStartupDelete(false, true);
  expect(f.openUninstallPlan).toHaveBeenCalledWith(linked.key, linked.name);
  expect(f.pushActivity).toHaveBeenLastCalledWith(expect.objectContaining({ tooltip: "deleted" }));

  f.pushActivity.mockClear();
  f.startupDeleteDialog[1]({ entry: target, linkedApp: null });
  mocks.invoke.mockImplementation((command: string) => {
    if (command === "startup_action") throw new Error("failed");
    return report([]);
  });
  await api.confirmStartupDelete(true, true);
  expect(f.startupError[0]()).toContain("failed");
  expect(f.pushActivity).toHaveBeenCalledWith(
    expect.objectContaining({ ok: false, detail: "Error: failed" }),
  );
  expect(f.openUninstallPlan).toHaveBeenCalledTimes(1);
});

it("opens a linked application in Apps for managed and unmanaged apps", () => {
  const f = fakeContext();
  const api = createStartupActions(f.ctx as never);
  api.openStartupApp({
    kind: "upToDate",
    key: "uptodate:brew:ghostty",
    name: "Ghostty",
    installPath: "/Applications/Ghostty.app",
  });
  expect(f.selectTab).toHaveBeenCalledWith("apps");
  expect(f.appsSubTab[0]()).toBe("upToDate");
  expect(f.providerFilter[0]().size).toBe(0);
  expect(f.inspectorTarget[0]()).toEqual({ kind: "upToDate", key: "uptodate:brew:ghostty" });
  expect(f.inspectorMobileOpen[0]()).toBe(true);

  api.openStartupApp({
    kind: "unmanaged",
    key: "unmanaged:adguard",
    name: "AdGuard VPN",
    installPath: "/Applications/AdGuard VPN.app",
  });
  expect(f.appsSubTab[0]()).toBe("unmanaged");
  expect(f.inspectorTarget[0]()).toEqual({ kind: "unmanaged", name: "AdGuard VPN" });
});

it("ignores user-cancelled elevation prompts without surfacing an error", async () => {
  const f = fakeContext();
  const api = createStartupActions(f.ctx as never);
  const target = entry({ id: "launchd:/Library/LaunchDaemons/com.example.plist" });
  f.startupDeleteDialog[1]({ entry: target, linkedApp: null });
  mocks.invoke.mockRejectedValueOnce(new Error("elevation cancelled"));

  await api.confirmStartupDelete(false, false);

  expect(f.startupError[0]()).toBeNull();
  expect(f.pushActivity).not.toHaveBeenCalled();
  expect(f.startupDeleteDialog[0]()).not.toBeNull();
  expect(f.startupBusyId[0]()).toBeNull();
});
