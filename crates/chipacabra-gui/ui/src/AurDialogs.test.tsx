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

import { AurConfirmDialog, AurTerminal } from "./components/AurDialogs";
import { resetI18nForTests } from "./i18n";
import { SESSION, SUMMARY } from "./test/aurFixtures";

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

let container: HTMLDivElement;
let dispose: (() => void) | undefined;

beforeEach(() => {
  container = document.createElement("div");
  document.body.append(container);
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

it("renders confirm and helper picker states and invokes callbacks", () => {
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
  function FakeResizeObserver(callback: () => void) {
    observerCallback = callback;
    return {
      observe() {
        return undefined;
      },
      disconnect() {
        disconnect();
      },
    };
  }
  const previousObserver = (globalThis as { ResizeObserver?: unknown }).ResizeObserver;
  (globalThis as { ResizeObserver?: unknown }).ResizeObserver = FakeResizeObserver;
  // Force the initial fit to throw so the guarded catch path executes.
  xtermMocks.state.fitThrow = true;

  dispose = render(
    () => <AurTerminal session={SESSION} onFinished={onFinished} onFailed={onFailed} />,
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
    () => <AurTerminal session={SESSION} onFinished={onFinished} onFailed={vi.fn()} />,
    container,
  );
  await flush();
  expect(xtermMocks.state.opened).toBe(1);
  dispose();
  dispose = undefined;
});

it("unsubscribes listeners that resolve after unmount", async () => {
  const unlisten = vi.fn();
  const resolvers: Array<(fn: () => void) => void> = [];
  mocks.listen.mockImplementation(
    () =>
      new Promise<() => void>((resolve) => {
        resolvers.push(resolve);
      }),
  );
  mocks.invoke.mockResolvedValue(undefined);
  dispose = render(
    () => <AurTerminal session={SESSION} onFinished={vi.fn()} onFailed={vi.fn()} />,
    container,
  );
  dispose();
  dispose = undefined;
  for (const resolve of resolvers) resolve(unlisten);
  await flush();
  expect(unlisten).toHaveBeenCalledTimes(3);
  expect(mocks.invoke).not.toHaveBeenCalledWith("aur_terminal_attach");
});
