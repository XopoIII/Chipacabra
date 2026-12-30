import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { render } from "@solidjs/web";

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  listen: vi.fn(),
}));

const xtermMocks = vi.hoisted(() => {
  const state: {
    onData?: (data: string) => void;
    fitThrow: boolean;
    fitCalls: number;
    opened: number;
    disposed: number;
    written: unknown[];
  } = {
    fitThrow: false,
    fitCalls: 0,
    opened: 0,
    disposed: 0,
    written: [],
  };
  function FakeTerminal() {
    return {
      cols: 100,
      rows: 28,
      loadAddon() {
        return undefined;
      },
      open() {
        state.opened += 1;
      },
      onData(callback: (data: string) => void) {
        state.onData = callback;
        return { dispose: vi.fn() };
      },
      write(data: unknown) {
        state.written.push(data);
      },
      dispose() {
        state.disposed += 1;
      },
      focus() {
        return undefined;
      },
    };
  }
  function FakeFitAddon() {
    return {
      fit() {
        state.fitCalls += 1;
        if (state.fitThrow) {
          state.fitThrow = false;
          throw new Error("layout not ready");
        }
      },
      proposeDimensions() {
        return state.fitCalls > 0 ? { cols: 120, rows: 30 } : undefined;
      },
    };
  }
  return { state, FakeTerminal, FakeFitAddon };
});

vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: mocks.listen }));
vi.mock("@xterm/xterm", () => ({ Terminal: xtermMocks.FakeTerminal }));
vi.mock("@xterm/addon-fit", () => ({ FitAddon: xtermMocks.FakeFitAddon }));

import App from "./App";
import { resetI18nForTests } from "./i18n";
import { AUR_UPDATES, SUMMARY } from "./test/aurFixtures";
import type { CheckView } from "./types";

type EventHandler = (event: { payload: unknown }) => void;

function flush(): Promise<void> {
  return new Promise((resolve) => {
    setTimeout(resolve, 0);
  });
}

function click(el: Element | null | undefined): void {
  expect(el, "expected clickable element").toBeTruthy();
  (el as HTMLElement).click();
}

function byText(root: ParentNode, selector: string, text: string): HTMLElement | undefined {
  return [...root.querySelectorAll<HTMLElement>(selector)].find((node) =>
    node.textContent?.includes(text),
  );
}

let host: HTMLDivElement;
let dispose: (() => void) | undefined;
let listeners: Map<string, EventHandler>;
let invokeMap: Record<string, (args?: Record<string, unknown>) => unknown>;

function mountApp() {
  dispose = render(() => <App />, host);
}

beforeEach(() => {
  Object.defineProperty(navigator, "platform", { value: "Linux", configurable: true });
  host = document.createElement("div");
  document.body.append(host);
  localStorage.clear();
  resetI18nForTests("en-US");
  delete document.documentElement.dataset.theme;
  xtermMocks.state.onData = undefined;
  xtermMocks.state.fitThrow = false;
  xtermMocks.state.fitCalls = 0;
  xtermMocks.state.opened = 0;
  xtermMocks.state.disposed = 0;
  xtermMocks.state.written = [];

  listeners = new Map();
  mocks.listen.mockImplementation((event: string, handler: EventHandler) => {
    listeners.set(event, handler);
    return Promise.resolve(() => listeners.delete(event));
  });

  invokeMap = {
    operation_history: () => [],
    doctor_checks: () => [],
    quarantine_list: () => [],
    check_updates: (): CheckView => ({
      updates: AUR_UPDATES,
      skipped: [],
      upToDate: [],
      errors: [],
      leftovers: [],
      unmanaged: [],
      syncError: null,
      checkId: 1,
      wslPending: false,
    }),
    aur_helpers: () => ({ installed: ["paru", "yay"], saved: null, selected: "paru" }),
    aur_set_helper: vi.fn().mockResolvedValue(undefined),
    aur_session_start: vi.fn((args?: Record<string, unknown>) => ({
      operationId: "op-1",
      helper: args?.["helper"],
      display: `${String(args?.["helper"])} -S yay-bin`,
      packages: ["yay-bin"],
      all: Boolean(args?.["all"]),
    })),
  };

  mocks.invoke.mockImplementation((cmd: string, args?: Record<string, unknown>) => {
    const fn = invokeMap[cmd];
    if (!fn) return Promise.resolve(null);
    try {
      return Promise.resolve(fn(args));
    } catch (error) {
      return Promise.reject(error);
    }
  });
});

afterEach(() => {
  dispose?.();
  host.remove();
  vi.restoreAllMocks();
});

async function openSystemTab() {
  mountApp();
  await flush();
  document.dispatchEvent(new KeyboardEvent("keydown", { key: "2" }));
  await flush();
}

it("confirms, picks a helper, opens the terminal and applies outcomes", async () => {
  const writeText = vi.fn().mockResolvedValue(undefined);
  Object.defineProperty(navigator, "clipboard", {
    value: { writeText },
    configurable: true,
  });
  await openSystemTab();
  // AUR rows show the helper source and the devel marker; metadata chips
  // render source, install date and last-updated date when present.
  expect(host.textContent).toContain("AUR · paru");
  expect(host.textContent).toContain("new commit");
  expect(host.textContent).toContain("source: pacman");
  expect(host.textContent).toContain("installed 2024-05-01");
  expect(host.textContent).toContain("updated 2026-12-20");

  // Change sort order via the selector and verify the selected option updates.
  const sortSelect = host.querySelector<HTMLSelectElement>(
    'select[aria-label="Change update sort order"]',
  );
  expect(sortSelect).toBeTruthy();
  expect(sortSelect?.value).toBe("default");
  if (sortSelect) {
    sortSelect.value = "name";
    sortSelect.dispatchEvent(new Event("change", { bubbles: true }));
  }
  await flush();
  expect(sortSelect?.value).toBe("name");
  expect(sortSelect?.selectedOptions[0]?.textContent).toBe("Sort: name");

  // Inspector shows release notes before actions and copies metadata.
  click(byText(host, "button.row-body", "yay-bin"));
  await flush();
  expect(host.textContent).toContain("Installed on");
  expect(host.textContent).toContain("Last updated");
  expect(host.textContent).toContain("Version evidence");
  expect(host.textContent).toContain("system-manager -> aur-helper");
  click(host.querySelector('button[aria-label="Copy install location"]'));
  await flush();
  expect(writeText).toHaveBeenCalledWith("/usr/bin/yay");
  click(host.querySelector('button[aria-label="Copy version evidence"]'));
  await flush();
  expect(writeText).toHaveBeenCalledWith("system-manager -> aur-helper");

  click(host.querySelector('button[aria-label="Update yay-bin"]'));
  await flush();
  expect(host.textContent).toContain("Update 1 AUR package(s)?");
  // Escape closes the confirm dialog.
  document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
  await flush();
  expect(host.textContent).not.toContain("Open terminal and update");

  click(host.querySelector('button[aria-label="Update yay-bin"]'));
  await flush();
  const helperButton = [
    ...host.querySelectorAll<HTMLButtonElement>(".aur-helper-list button"),
  ].find((button) => button.textContent?.trim() === "yay");
  click(helperButton);
  await flush();
  click(byText(host, "button", "Open terminal and update"));
  await flush();
  expect(invokeMap.aur_set_helper).toHaveBeenCalledWith({ helper: "yay" });
  expect(invokeMap.aur_session_start).toHaveBeenCalledWith({
    profilePath: null,
    keys: ["aur:yay-bin"],
    all: false,
    helper: "yay",
    cols: 100,
    rows: 28,
  });
  expect(host.querySelector(".aur-terminal-card")).toBeTruthy();
  // Keyboard shortcuts are ignored while the terminal is open.
  document.dispatchEvent(new KeyboardEvent("keydown", { key: "3" }));
  await flush();
  expect(host.querySelector(".toolbar-title")?.textContent).toBe("System");

  listeners.get("aur-terminal-finished")?.({ payload: SUMMARY });
  await flush();
  expect(host.querySelector(".aur-terminal-card")).toBeNull();
  document.dispatchEvent(new KeyboardEvent("keydown", { key: "5" }));
  await flush();
  expect(host.textContent).toContain("AUR helper session finished");
});

it("runs repository updates first and skips AUR when they fail", async () => {
  let installArgs: Record<string, unknown> | undefined;
  invokeMap.install_updates = (args) => {
    installArgs = args;
    return { succeeded: 0, failed: 1, cancelled: false, logPath: "/tmp/repo.log" };
  };
  await openSystemTab();
  click(host.querySelector('button[aria-label="Select yay-bin"]'));
  click(host.querySelector('button[aria-label="Select bash"]'));
  await flush();
  click(byText(host, "button", "Update 2"));
  await flush();
  expect(host.textContent).toContain("Update 1 AUR package(s)?");
  click(byText(host, "button", "Open terminal and update"));
  await flush();
  expect(installArgs?.["keys"]).toEqual(["linux:bash"]);
  expect(invokeMap.aur_session_start).not.toHaveBeenCalled();
  document.dispatchEvent(new KeyboardEvent("keydown", { key: "5" }));
  await flush();
  expect(host.textContent).toContain("AUR updates skipped");
});

it("passes regular companions first and starts the AUR session on success", async () => {
  invokeMap.install_updates = () => ({
    succeeded: 1,
    failed: 0,
    cancelled: false,
    logPath: "/tmp/repo.log",
  });
  await openSystemTab();
  click(host.querySelector('button[aria-label="Select yay-bin"]'));
  click(host.querySelector('button[aria-label="Select bash"]'));
  await flush();
  click(byText(host, "button", "Update 2"));
  await flush();
  click(byText(host, "button", "Open terminal and update"));
  await flush();
  expect(invokeMap.aur_session_start).toHaveBeenCalled();
  expect(host.querySelector(".aur-terminal-card")).toBeTruthy();
  listeners.get("aur-terminal-failed")?.({ payload: "helper crashed" });
  await flush();
  expect(host.querySelector(".aur-terminal-card")).toBeNull();
  expect(host.textContent).toContain("helper crashed");
});

it("supports update-all, cancelling, empty helpers and failures", async () => {
  await openSystemTab();
  click(byText(host, "button", "Update all AUR"));
  await flush();
  expect(host.textContent).toContain("Update all outdated AUR packages?");
  click(byText(host, "button", "Cancel"));
  await flush();
  expect(host.textContent).not.toContain("Open terminal and update");

  invokeMap.aur_helpers = () => ({ installed: [], saved: null, selected: null });
  click(byText(host, "button", "Update all AUR"));
  await flush();
  expect(host.textContent).toContain("No AUR helper is installed");

  invokeMap.aur_helpers = () => {
    throw new Error("helper probe failed");
  };
  click(byText(host, "button", "Update all AUR"));
  await flush();
  expect(host.textContent).toContain("helper probe failed");

  invokeMap.aur_helpers = () => ({ installed: ["paru"], saved: null, selected: null });
  invokeMap.aur_session_start = () => {
    throw new Error("session rejected");
  };
  click(byText(host, "button", "Update all AUR"));
  await flush();
  click(byText(host, "button", "Open terminal and update"));
  await flush();
  expect(host.textContent).toContain("session rejected");
  expect(invokeMap.aur_set_helper).not.toHaveBeenCalled();

  invokeMap.aur_helpers = () => ({ installed: ["paru", "yay"], saved: "yay", selected: "yay" });
  invokeMap.aur_set_helper = () => {
    throw new Error("settings denied");
  };
  click(byText(host, "button", "Update all AUR"));
  await flush();
  click(byText(host, "button", "Open terminal and update"));
  await flush();
  expect(host.textContent).toContain("settings denied");
});

it("shows an error when the terminal fails without a summary", async () => {
  await openSystemTab();
  click(host.querySelector('button[aria-label="Update yay-bin"]'));
  await flush();
  click(byText(host, "button", "Open terminal and update"));
  await flush();
  // Terminal error event comes through the terminal component listener.
  listeners.get("aur-terminal-failed")?.({ payload: "pty failed" });
  await flush();
  expect(host.textContent).toContain("pty failed");
});
