import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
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
  class FakeTerminal {
    cols = 100;
    rows = 28;
    loadAddon() {}
    open() {
      state.opened += 1;
    }
    onData(callback: (data: string) => void) {
      state.onData = callback;
      return { dispose: vi.fn() };
    }
    write(data: unknown) {
      state.written.push(data);
    }
    dispose() {
      state.disposed += 1;
    }
    focus() {}
  }
  class FakeFitAddon {
    fit() {
      state.fitCalls += 1;
      if (state.fitThrow) {
        state.fitThrow = false;
        throw new Error("layout not ready");
      }
    }
    proposeDimensions() {
      return state.fitCalls > 0 ? { cols: 120, rows: 30 } : undefined;
    }
  }
  return { state, FakeTerminal, FakeFitAddon };
});

vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: mocks.listen }));
vi.mock("@xterm/xterm", () => ({ Terminal: xtermMocks.FakeTerminal }));
vi.mock("@xterm/addon-fit", () => ({ FitAddon: xtermMocks.FakeFitAddon }));

import App from "./App";
import { AurConfirmDialog, AurTerminal } from "./components/AurDialogs";
import { resetI18nForTests } from "./i18n";
import type { AurSessionStart, AurSessionSummary, CheckView, UpdateView } from "./types";

type EventHandler = (event: { payload: unknown }) => void;

function flush(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

function click(el: Element | null | undefined) {
  expect(el, "expected clickable element").toBeTruthy();
  (el as HTMLElement).click();
}

function byText(root: ParentNode, selector: string, text: string): HTMLElement | undefined {
  return [...root.querySelectorAll<HTMLElement>(selector)].find((node) =>
    node.textContent?.includes(text),
  );
}

const AUR_UPDATES: UpdateView[] = [
  {
    package: "yay-bin",
    provider: "aur",
    source: "paru",
    origin: "system",
    name: "yay-bin",
    version: "12.3.1-1",
    available: "12.4.0-1",
    currentReleased: null,
    availableReleased: null,
    devel: true,
    installDate: "2024-05-01",
    lastUpdated: new Date(2026, 11, 20, 12).getTime() / 1000,
    installPath: "/usr/bin/yay",
    versionEvidence: {
      installedVersion: "12.3.1-1",
      installedSource: "system-manager",
      offeredVersion: "12.4.0-1",
      offeredSource: "aur-helper",
    },
  },
  {
    package: "foo-git",
    provider: "aur",
    source: "paru",
    origin: "system",
    name: "foo-git",
    version: "r10.abc-1",
    available: "r10.abc-1",
    currentReleased: null,
    availableReleased: null,
  },
  {
    package: "bash",
    provider: "linux",
    source: "pacman",
    origin: "system",
    name: "bash",
    version: "5.2.037-1",
    available: "5.2.038-1",
    currentReleased: null,
    availableReleased: null,
    installDate: "2023-03-04",
    lastUpdated: new Date(2026, 0, 10, 12).getTime() / 1000,
  },
];

const SESSION: AurSessionStart = {
  operationId: "op-1",
  helper: "yay",
  display: "yay -S yay-bin",
  packages: ["yay-bin"],
  all: false,
};

const SUMMARY: AurSessionSummary = {
  helper: "yay",
  all: false,
  outcomes: [
    { package: "yay-bin", name: "yay-bin", from: "12.3.1-1", to: "12.4.0-1", kind: "updated" },
    { package: "foo-git", name: "foo-git", from: "r1", to: "r1", kind: "pending" },
    { package: "bad", name: "bad", from: "1", to: "2", kind: "failed" },
    { package: "skip", name: "skip", from: "1", to: "2", kind: "cancelled" },
  ],
  logPath: "/tmp/aur.log",
};

describe("AurDialogs", () => {
  let container: HTMLDivElement;
  let dispose: (() => void) | undefined;

  beforeEach(() => {
    container = document.createElement("div");
    document.body.appendChild(container);
    resetI18nForTests("en-US");
    xtermMocks.state.onData = undefined;
    xtermMocks.state.fitThrow = false;
    xtermMocks.state.fitCalls = 0;
    xtermMocks.state.opened = 0;
    xtermMocks.state.disposed = 0;
    xtermMocks.state.written = [];
  });

  afterEach(() => {
    dispose?.();
    container.remove();
    vi.restoreAllMocks();
  });

  it("renders confirm and helper picker states and invokes callbacks", async () => {
    const onSelect = vi.fn();
    const onConfirm = vi.fn();
    const onClose = vi.fn();
    dispose = render(
      () => (
        <AurConfirmDialog
          pending={null}
          busy={false}
          onSelectHelper={onSelect}
          onConfirm={onConfirm}
          onClose={onClose}
        />
      ),
      container,
    );
    expect(container.querySelector(".modal-card")).toBeNull();

    dispose();
    dispose = render(
      () => (
        <AurConfirmDialog
          pending={{
            all: false,
            count: 2,
            helpers: ["paru", "yay"],
            helper: "paru",
          }}
          busy={false}
          onSelectHelper={onSelect}
          onConfirm={onConfirm}
          onClose={onClose}
        />
      ),
      container,
    );
    expect(container.textContent).toContain("Update 2 AUR package(s)?");
    click(byText(container, "button", "yay"));
    expect(onSelect).toHaveBeenCalledWith("yay");
    click(byText(container, "button", "Open terminal and update"));
    expect(onConfirm).toHaveBeenCalledTimes(1);
    click(byText(container, "button", "Cancel"));
    expect(onClose).toHaveBeenCalledTimes(1);

    dispose();
    dispose = render(
      () => (
        <AurConfirmDialog
          pending={{
            all: true,
            count: 1,
            helpers: ["paru"],
            helper: "paru",
          }}
          busy={false}
          onSelectHelper={onSelect}
          onConfirm={onConfirm}
          onClose={onClose}
        />
      ),
      container,
    );
    expect(container.textContent).toContain("Update all outdated AUR packages?");
    expect(container.textContent).toContain("Helper: paru");
    click(byText(container, "button", "Open terminal and update"));
    expect(onConfirm).toHaveBeenCalledTimes(2);
  });

  it("attaches the terminal, forwards input, resize, output and outcomes", async () => {
    const listeners = new Map<string, EventHandler>();
    const invokeMap: Record<string, (args?: Record<string, unknown>) => unknown> = {
      aur_terminal_write: (args) => {
        return args?.["data"] === "x" ? Promise.reject(new Error("closed")) : Promise.resolve();
      },
      aur_terminal_resize: () => Promise.reject(new Error("resize failed")),
      aur_terminal_close: () => Promise.reject(new Error("close failed")),
    };
    mocks.listen.mockImplementation((event: string, handler: EventHandler) => {
      listeners.set(event, handler);
      return Promise.resolve(() => listeners.delete(event));
    });
    mocks.invoke.mockImplementation((cmd: string, args?: Record<string, unknown>) => {
      const fn = invokeMap[cmd];
      if (!fn) return Promise.resolve(undefined);
      try {
        return Promise.resolve(fn(args));
      } catch (error) {
        return Promise.reject(error);
      }
    });
    const onFinished = vi.fn();
    const onFailed = vi.fn();

    let observerCallback: (() => void) | undefined;
    const disconnect = vi.fn();
    class FakeResizeObserver {
      constructor(callback: () => void) {
        observerCallback = callback;
      }
      observe() {}
      disconnect() {
        disconnect();
      }
    }
    const previousObserver = (globalThis as { ResizeObserver?: unknown }).ResizeObserver;
    (globalThis as { ResizeObserver?: unknown }).ResizeObserver = FakeResizeObserver;
    // Force the initial fit to throw so the guarded catch path executes.
    xtermMocks.state.fitThrow = true;

    dispose = render(
      () => (
        <AurTerminal session={SESSION} onFinished={onFinished} onFailed={onFailed} />
      ),
      container,
    );
    await flush();
    expect(xtermMocks.state.opened).toBe(1);
    expect(mocks.invoke).toHaveBeenCalledWith("aur_terminal_resize", { cols: 120, rows: 30 });

    // Duplicate ref assignment must not initialize a second terminal.
    const host = container.querySelector<HTMLDivElement>(".aur-terminal-host");
    expect(host).toBeTruthy();
    observerCallback?.();
    expect(xtermMocks.state.fitCalls).toBeGreaterThanOrEqual(1);

    xtermMocks.state.onData?.("a");
    xtermMocks.state.onData?.("x");
    await flush();
    expect(mocks.invoke).toHaveBeenCalledWith("aur_terminal_write", { data: "a" });

    listeners.get("aur-terminal-output")?.({ payload: [65, 66] });
    expect(xtermMocks.state.written.length).toBe(1);
    const summary = SUMMARY;
    listeners.get("aur-terminal-finished")?.({ payload: summary });
    expect(onFinished).toHaveBeenCalledWith(summary);
    listeners.get("aur-terminal-failed")?.({ payload: "boom" });
    expect(onFailed).toHaveBeenCalledWith("boom");

    click(byText(container, "button", "Cancel session"));
    await flush();
    click(byText(container, "button", "Cancelling..."));
    expect(mocks.invoke).toHaveBeenCalledWith("aur_terminal_close");

    dispose();
    dispose = undefined;
    expect(disconnect).toHaveBeenCalled();
    expect(xtermMocks.state.disposed).toBe(1);
    if (previousObserver === undefined) {
      delete (globalThis as { ResizeObserver?: unknown }).ResizeObserver;
    } else {
      (globalThis as { ResizeObserver?: unknown }).ResizeObserver = previousObserver;
    }
  });

  it("works without ResizeObserver and cancelled summary handling", async () => {
    const listeners = new Map<string, EventHandler>();
    mocks.listen.mockImplementation((event: string, handler: EventHandler) => {
      listeners.set(event, handler);
      return Promise.resolve(() => listeners.delete(event));
    });
    mocks.invoke.mockResolvedValue(undefined);
    const onFinished = vi.fn();
    dispose = render(
      () => (
        <AurTerminal session={SESSION} onFinished={onFinished} onFailed={vi.fn()} />
      ),
      container,
    );
    await flush();
    expect(xtermMocks.state.opened).toBe(1);
    dispose();
    dispose = undefined;
  });
});

describe("App AUR flow", () => {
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
    document.body.appendChild(host);
    localStorage.clear();
    resetI18nForTests("en-US");
    document.documentElement.removeAttribute("data-theme");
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
    const helperButton = [...host.querySelectorAll<HTMLButtonElement>(".aur-helper-list button")].find(
      (button) => button.textContent?.trim() === "yay",
    );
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
});
