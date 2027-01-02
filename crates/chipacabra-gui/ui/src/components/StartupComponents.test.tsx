import { flush } from "solid-js";
import { render } from "@solidjs/web";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

import { resetI18nForTests } from "../i18n";
import type { InspectorProps } from "./inspector/types";
import { StartupInspector } from "./inspector/StartupInspector";
import { StartupDeleteDialog } from "./dialogs/StartupDeleteDialog";
import { StartupView } from "./StartupView";
import type { StartupEntry, StartupReport } from "../types";

function entry(overrides: Partial<StartupEntry> = {}): StartupEntry {
  return {
    id: "entry-1",
    name: "Demo Entry",
    source: "launchAgent",
    scope: "user",
    trigger: "login",
    state: "enabled",
    advanced: false,
    system: false,
    hidden: false,
    orphaned: false,
    program: "/bin/demo",
    command: "/bin/demo --run",
    detail: "RunAtLoad",
    location: "/Users/me/Library/LaunchAgents/demo.plist",
    publisher: null,
    live: "running (PID 10)",
    running: true,
    canToggle: true,
    canStop: true,
    canStart: true,
    canDelete: true,
    ...overrides,
  };
}

function report(entries: StartupEntry[], warnings: string[] = []): StartupReport {
  return { entries, warnings, detailed: false };
}

let host: HTMLDivElement;
let dispose: (() => void) | undefined;

beforeEach(() => {
  host = document.createElement("div");
  document.body.append(host);
  resetI18nForTests("en-US");
});

afterEach(() => {
  dispose?.();
  dispose = undefined;
  host.remove();
  vi.restoreAllMocks();
});

function props(overrides: Partial<Parameters<typeof StartupView>[0]> = {}) {
  return {
    report: report([]),
    loading: false,
    error: null as string | null,
    query: "",
    advanced: false,
    focusedId: null as string | null,
    onFocus: vi.fn(),
    onToggleAdvanced: vi.fn(),
    onDetailedScan: vi.fn(),
    onRetry: vi.fn(),
    ...overrides,
  };
}

it("shows scanning, empty, error and loading states", () => {
  const p = props({ report: null, loading: true });
  dispose = render(() => <StartupView {...p} />, host);
  expect(host.textContent).toContain("Scanning autostart entries");
  expect(host.querySelector(".scan-card")).not.toBeNull();
  expect(host.querySelector(".empty-state")).toBeNull();
  expect(host.querySelector(".startup-summary")).toBeNull();
  dispose?.();

  const emptyProps = props({ report: null, loading: false, error: "scan broke" });
  dispose = render(() => <StartupView {...emptyProps} />, host);
  expect(host.textContent).toContain("scan broke");
  expect(host.querySelector(".startup-error")).not.toBeNull();
  expect(host.querySelector(".empty-state")).not.toBeNull();
  const buttons = [...host.querySelectorAll("button")];
  buttons.find((b) => b.textContent?.includes("Retry"))?.click();
  buttons.find((b) => b.textContent?.includes("Detailed scan"))?.click();
  host.querySelector<HTMLInputElement>(".startup-toggle input")?.click();
  expect(emptyProps.onRetry).toHaveBeenCalledTimes(1);
  expect(emptyProps.onDetailedScan).toHaveBeenCalledTimes(1);
  expect(emptyProps.onToggleAdvanced).toHaveBeenCalledTimes(1);
});

it("filters entries by advanced, query and renders badges/flags", () => {
  const running = entry({
    id: "a",
    name: "Demo Running",
    hidden: true,
    orphaned: true,
    program: null,
    command: "",
    location: "/loc/a",
  });
  const stopped = entry({
    id: "b",
    name: "Other Stopped",
    running: false,
    publisher: "Example Corp",
    program: "",
    command: "cmd-b",
  });
  const advanced = entry({ id: "c", name: "Advanced Entry", advanced: true, running: null });
  const system = entry({ id: "d", name: "System Entry", system: true, running: null });
  const p = props({
    report: report([running, stopped, advanced, system], ["warn-1"]),
    query: "example corp",
    focusedId: "b",
  });
  dispose = render(() => <StartupView {...p} />, host);
  expect(host.querySelectorAll(".item-row")).toHaveLength(1);
  expect(host.textContent).toContain("Other Stopped");
  expect(host.textContent).toContain("stopped");
  expect(host.textContent).toContain("1 scan warning(s)");
  expect(host.textContent).toContain("warn-1");
  expect(host.querySelector(".item-row.focused")).not.toBeNull();
  host.querySelector<HTMLButtonElement>("button.row-body")?.click();
  expect(p.onFocus).toHaveBeenCalledWith(stopped);
  dispose?.();

  const all = props({ report: report([running, advanced, system]), advanced: true, query: "a" });
  dispose = render(() => <StartupView {...all} />, host);
  expect(host.querySelectorAll(".item-row").length).toBeGreaterThan(1);
  expect(host.textContent).toContain("Advanced Entry");
  expect(host.textContent).toContain("hidden");
  expect(host.textContent).toContain("missing");
  expect(host.textContent).toContain("/loc/a");
  dispose?.();

  const loadingWithReport = props({ report: report([], []), loading: true, query: "zzz" });
  dispose = render(() => <StartupView {...loadingWithReport} />, host);
  expect(host.textContent).toContain("Scanning...");
  expect(host.querySelector(".empty-state")).not.toBeNull();
  expect(host.querySelector<HTMLButtonElement>(".startup-controls button")?.disabled).toBe(true);
});

it("splits entries across category tabs and groups them on All", () => {
  const appEntry = entry({ id: "app-1", name: "Discord", source: "registryRun" });
  const taskEntry = entry({
    id: "task-1",
    name: "Nightly Backup",
    source: "scheduledTask",
    trigger: "periodic",
  });
  const serviceEntry = entry({ id: "svc-1", name: "OpenVPN", source: "service", trigger: "boot" });
  const extEntry = entry({
    id: "ext-1",
    name: "Shell Overlay",
    source: "shellExtension",
    advanced: true,
  });

  let advanced = true;
  const p = props({
    report: report([appEntry, taskEntry, serviceEntry, extEntry]),
    advanced,
  });
  dispose = render(() => <StartupView {...p} />, host);

  const tabs = () => [...host.querySelectorAll<HTMLButtonElement>('.startup-tabs [role="tab"]')];
  expect(tabs().map((tab) => tab.textContent?.trim())).toEqual([
    "All4",
    "Apps1",
    "Tasks & scripts1",
    "Services1",
    "Extensions1",
  ]);
  expect(host.querySelectorAll(".startup-group")).toHaveLength(4);

  tabs()[1]?.click();
  flush();
  expect(host.querySelectorAll(".item-row")).toHaveLength(1);
  expect(host.textContent).toContain("Discord");
  expect(host.textContent).not.toContain("OpenVPN");

  tabs()[2]?.click();
  flush();
  expect(host.textContent).toContain("Nightly Backup");
  expect(host.textContent).not.toContain("Discord");

  tabs()[3]?.click();
  flush();
  expect(host.textContent).toContain("OpenVPN");

  tabs()[4]?.click();
  flush();
  expect(host.textContent).toContain("Shell Overlay");

  tabs()[0]?.click();
  flush();
  expect(host.querySelectorAll(".item-row")).toHaveLength(4);
  dispose?.();

  // When advanced is off and there are no visible extensions, the Extensions tab stays hidden.
  advanced = false;
  const basicProps = props({
    report: report([appEntry, taskEntry, serviceEntry, extEntry]),
    advanced,
  });
  dispose = render(() => <StartupView {...basicProps} />, host);
  expect(tabs().map((tab) => tab.textContent?.trim())).toEqual([
    "All3",
    "Apps1",
    "Tasks & scripts1",
    "Services1",
  ]);
});

it("renders delete dialog variants and checkbox interactions", () => {
  let dialog: Parameters<typeof StartupDeleteDialog>[0]["dialog"] = null;
  const onConfirm = vi.fn();
  const onClose = vi.fn();
  const busy = false;
  dispose = render(
    () => (
      <StartupDeleteDialog dialog={dialog} busy={busy} onConfirm={onConfirm} onClose={onClose} />
    ),
    host,
  );
  expect(host.querySelector(".modal-card")).toBeNull();

  dispose?.();
  const service = entry({ id: "svc", name: "Demo Service", source: "service" });
  dispose = render(
    () => (
      <StartupDeleteDialog
        dialog={{ entry: service, linkedApp: null }}
        busy={busy}
        onConfirm={onConfirm}
        onClose={onClose}
      />
    ),
    host,
  );
  expect(host.textContent).toContain("Windows service or driver");
  expect(host.textContent).toContain("No installed application");
  let checks = [...host.querySelectorAll<HTMLInputElement>('.modal-card input[type="checkbox"]')];
  expect(checks).toHaveLength(2);
  expect(checks[0]?.checked).toBe(true);
  expect(checks[0]?.disabled).toBe(true);
  expect(checks[1]?.checked).toBe(true);
  checks[1]?.click();
  flush();
  expect(checks[1]?.checked).toBe(false);
  host.querySelectorAll<HTMLButtonElement>(".modal-footer button")[0]?.click();
  expect(onClose).toHaveBeenCalledTimes(1);
  host.querySelectorAll<HTMLButtonElement>(".modal-footer button")[1]?.click();
  expect(onConfirm).toHaveBeenCalledWith(false, false);
  dispose?.();
});

it("renders linked and busy delete dialog variants", () => {
  const onConfirm = vi.fn();
  const onClose = vi.fn();
  const linkedApp = {
    kind: "unmanaged" as const,
    key: "unmanaged:adguard",
    name: "AdGuard VPN",
    installPath: "/Applications/AdGuard VPN.app",
  };
  dispose = render(
    () => (
      <StartupDeleteDialog
        dialog={{ entry: entry({ id: "app", name: "Demo App" }), linkedApp }}
        busy={false}
        onConfirm={onConfirm}
        onClose={onClose}
      />
    ),
    host,
  );
  let checks = [...host.querySelectorAll<HTMLInputElement>('.modal-card input[type="checkbox"]')];
  expect(checks).toHaveLength(3);
  expect(checks[2]?.checked).toBe(false);
  checks[2]?.click();
  flush();
  expect(checks[2]?.checked).toBe(true);
  host.querySelectorAll<HTMLButtonElement>(".modal-footer button")[1]?.click();
  expect(onConfirm).toHaveBeenCalledWith(true, true);
  dispose?.();

  dispose = render(
    () => (
      <StartupDeleteDialog
        dialog={{ entry: entry({ id: "busy" }), linkedApp }}
        busy={true}
        onConfirm={onConfirm}
        onClose={onClose}
      />
    ),
    host,
  );
  checks = [...host.querySelectorAll<HTMLInputElement>('.modal-card input[type="checkbox"]')];
  expect(checks.every((check) => check.disabled)).toBe(true);
  expect(
    [...host.querySelectorAll<HTMLButtonElement>(".modal-footer button")].every((b) => b.disabled),
  ).toBe(true);
  host.querySelector<HTMLElement>(".modal-backdrop")?.click();
  expect(onClose).toHaveBeenCalledTimes(1);
});

function inspectorView(overrides: Partial<InspectorProps> = {}): InspectorProps {
  return {
    resolved: null,
    openMobile: false,
    onCloseMobile: vi.fn(),
    busy: false,
    blockers: [],
    onCloseBlockers: vi.fn(),
    learning: null,
    updatesCount: 0,
    upToDateCount: 0,
    unmanagedCount: 0,
    leftoversCount: 0,
    leftoverBytes: 0,
    providers: [],
    onInstallOne: vi.fn(),
    onSkip: vi.fn(),
    onRestoreSkipped: vi.fn(),
    onUninstallKey: vi.fn(),
    onFindSource: vi.fn(),
    onRemoveRule: vi.fn(),
    onCleanLeftover: vi.fn(),
    onRevealPath: vi.fn(),
    onOpenUrl: vi.fn(),
    startupBusyId: null,
    startupError: null,
    startupLinkedApp: vi.fn().mockReturnValue(null),
    onStartupAction: vi.fn(),
    onStartupDelete: vi.fn(),
    onStartupOpenApp: vi.fn(),
    ...overrides,
  };
}

it("renders inspector actions for running, stopped, disabled, linked and busy entries", () => {
  const view = inspectorView();
  const linked = {
    kind: "unmanaged" as const,
    key: "unmanaged:adguard",
    name: "AdGuard VPN",
    installPath: "/Applications/AdGuard VPN.app",
  };
  view.startupLinkedApp = vi.fn().mockReturnValue(linked);
  const active = entry({
    id: "active",
    hidden: true,
    orphaned: true,
    publisher: "Pub",
    state: "enabled",
    running: true,
  });
  dispose = render(() => <StartupInspector view={view} entry={active} />, host);
  const labels = [...host.querySelectorAll(".inspector-actions button")].map((b) =>
    b.textContent?.trim(),
  );
  expect(labels).toEqual(["Stop", "Disable", "Application", "Delete"]);
  for (const button of host.querySelectorAll<HTMLButtonElement>(".inspector-actions button"))
    button.click();
  expect(view.onStartupAction).toHaveBeenCalledWith(active, "stop");
  expect(view.onStartupAction).toHaveBeenCalledWith(active, "disable");
  expect(view.onStartupOpenApp).toHaveBeenCalledWith(linked);
  expect(view.onStartupDelete).toHaveBeenCalledWith(active);
  expect(host.textContent).toContain("hidden");
  expect(host.textContent).toContain("missing");
  expect(host.textContent).toContain("Pub");
  dispose?.();

  const stoppedView = inspectorView({
    startupBusyId: "disabled-entry",
    startupError: "action failed",
    startupLinkedApp: vi.fn().mockReturnValue(null),
  });
  dispose?.();
  const disabled = entry({
    id: "disabled-entry",
    state: "disabled",
    running: false,
    canStop: false,
    canStart: false,
    canToggle: false,
    publisher: null,
    program: null,
    command: "",
    detail: "",
    location: "",
    live: null,
  });
  dispose = render(() => <StartupInspector view={stoppedView} entry={disabled} />, host);
  expect(host.textContent).toContain("action failed");
  expect(host.querySelector<HTMLButtonElement>(".inspector-actions button")?.disabled).toBe(true);
  const disabledButtons = [
    ...host.querySelectorAll<HTMLButtonElement>(".inspector-actions button"),
  ];
  expect(disabledButtons.map((b) => b.textContent?.trim())).toEqual(["Start", "Enable", "Delete"]);
  expect(disabledButtons.every((b) => b.disabled)).toBe(true);
  expect(host.textContent).not.toContain("Program");
  dispose?.();

  const plainView = inspectorView({ startupLinkedApp: vi.fn().mockReturnValue(null) });
  const plain = entry({
    id: "plain",
    running: null,
    canStop: false,
    canStart: false,
    canToggle: false,
    canDelete: false,
  });
  dispose = render(() => <StartupInspector view={plainView} entry={plain} />, host);
  const plainButtons = [...host.querySelectorAll<HTMLButtonElement>(".inspector-actions button")];
  expect(plainButtons.map((b) => b.textContent?.trim())).toEqual(["Disable", "Delete"]);
  expect(plainButtons[1]?.disabled).toBe(true);
});
