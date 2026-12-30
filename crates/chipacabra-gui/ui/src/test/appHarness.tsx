import { expect, vi } from "vitest";
import { render } from "@solidjs/web";

import App from "../App";
import { resetI18nForTests } from "../i18n";
import type { CheckView, LeftoverView, UpdateView } from "../types";

export type EventHandler = (event: { payload: unknown }) => void;

export type InvokeMap = Record<string, (args?: Record<string, unknown>) => unknown>;

export interface AppMocks {
  invoke: ReturnType<typeof vi.fn>;
  listen: ReturnType<typeof vi.fn>;
}

export const SAMPLE_UPDATES: UpdateView[] = [
  {
    package: "ZedIndustries.Zed",
    provider: "winget",
    source: "winget",
    name: "Zed",
    publisher: "Zed Industries",
    version: "1.32.0+build.4",
    available: "2.0.0",
    currentReleased: "2026-12-01",
    availableReleased: "2026-12-16",
    releaseNotes: "Major release with new theme engine.",
    releaseUrl: "https://github.com/zed-industries/zed/releases/tag/v2.0.0",
    icon: "data:image/png;base64,iVBORw0KGgo=",
    installPath: "/Applications/Zed.app",
    bundleId: "dev.zed.Zed",
    installSource: "Homebrew Cask",
    versionEvidence: {
      installedVersion: "1.32.0+build.4",
      installedSource: "bundle",
      offeredVersion: "2.0.0",
      offeredSource: "winget-list",
    },
  },
  {
    package: "typescript",
    provider: "npm",
    name: "typescript",
    version: "5.8.0",
    available: "5.9.1",
    currentReleased: null,
    availableReleased: "2026-12-12",
    target: "v22.0.0",
    releaseNotes: null,
    releaseUrl: "https://github.com/microsoft/TypeScript/releases",
  },
];

export const WSL_UPDATES: UpdateView[] = [
  {
    package: "curl",
    provider: "wsl",
    wslDistro: "Ubuntu",
    manager: "apt",
    name: "curl",
    version: "8.5.0",
    available: "8.6.0",
    currentReleased: null,
    availableReleased: null,
  },
  {
    package: "ripgrep",
    provider: "wsl",
    wslDistro: "Arch",
    manager: "pacman",
    name: "ripgrep",
    version: "14.0.0",
    available: "14.1.0",
    currentReleased: null,
    availableReleased: null,
  },
];

export const LEFTOVERS: LeftoverView[] = [
  {
    id: "orphan:app",
    kind: "orphanedApp",
    name: "OldApp",
    detail: "Stale uninstall entry",
    path: "/Library/Application Support/OldApp",
    reason: "Application bundle missing",
    sizeBytes: 12 * 1024 * 1024,
    risk: "review",
  },
  {
    id: "orphan:link",
    kind: "brokenShortcut",
    name: "BrokenLink",
    detail: "Missing target",
    path: null,
    reason: null,
    sizeBytes: 0,
    risk: "safe",
  },
];

export function flush(): Promise<void> {
  return new Promise((resolve) => {
    setTimeout(resolve, 0);
  });
}

export function click(el: Element | null | undefined): void {
  expect(el, "expected clickable element").toBeTruthy();
  (el as HTMLElement).click();
}

export function inputText(el: Element | null | undefined, value: string): void {
  expect(el, "expected input element").toBeTruthy();
  const input = el as HTMLInputElement;
  input.value = value;
  input.dispatchEvent(new Event("input", { bubbles: true }));
}

export function byText(root: ParentNode, selector: string, text: string): HTMLElement | undefined {
  return [...root.querySelectorAll<HTMLElement>(selector)].find((node) =>
    node.textContent?.includes(text),
  );
}

export let host: HTMLDivElement;
export let listeners: Map<string, EventHandler>;
export let invokeMap: InvokeMap;

let dispose: (() => void) | undefined;

export function mountApp(): void {
  dispose = render(() => <App />, host);
}

export function unmountApp(): void {
  dispose?.();
  dispose = undefined;
}

function defaultInvokeMap(): InvokeMap {
  return {
    operation_history: () => [
      {
        timestamp: 1700000000,
        action: "update",
        name: "Git",
        package: "Git.Git",
        ok: true,
        detail: "2.46 -> 2.47",
      },
      {
        timestamp: 1700000100,
        action: "uninstall",
        name: "Broken",
        package: null,
        ok: false,
        detail: "permission denied",
      },
    ],
    doctor_checks: () => [
      { id: "brew", label: "Homebrew", status: "ok", detail: "brew 4.4" },
      { id: "github", label: "GitHub token", status: "warn", detail: "unauthenticated" },
    ],
    quarantine_list: () => [],
    check_updates: (): CheckView => ({
      updates: SAMPLE_UPDATES,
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
      upToDate: [
        {
          key: "uptodate:brew:ghostty",
          name: "Ghostty",
          publisher: "Mitchell Hashimoto",
          version: "1.2.0",
          provider: "brew",
          source: "ghostty",
          icon: "data:image/png;base64,AA==",
          installPath: "/Applications/Ghostty.app",
          bundleId: "com.mitchellh.ghostty",
          installSource: "Homebrew Cask",
          versionSource: "manager-json",
        },
      ],
      errors: [],
      leftovers: LEFTOVERS,
      unmanaged: [
        {
          key: "unmanaged:appx:amnezia",
          name: "AmneziaVPN",
          reason: "Not managed by any provider",
          version: "4.8.0",
          publisher: "Amnezia",
          installPath: "/Applications/AmneziaVPN.app",
          uninstallable: true,
        },
      ],
      syncError: null,
      checkId: 1,
      wslPending: false,
    }),
  };
}

export function setupAppHarness(mocks: AppMocks): void {
  Object.defineProperty(navigator, "platform", { value: "Win32", configurable: true });
  host = document.createElement("div");
  document.body.append(host);
  localStorage.clear();
  resetI18nForTests("en-US");
  delete document.documentElement.dataset.theme;

  listeners = new Map();
  mocks.listen.mockImplementation((event: string, handler: EventHandler) => {
    listeners.set(event, handler);
    return Promise.resolve(() => {
      listeners.delete(event);
    });
  });

  invokeMap = defaultInvokeMap();

  mocks.invoke.mockImplementation((cmd: string, args?: Record<string, unknown>) => {
    const fn = invokeMap[cmd];
    if (!fn) return Promise.resolve(null);
    try {
      return Promise.resolve(fn(args));
    } catch (err) {
      return Promise.reject(err);
    }
  });
}

export function teardownAppHarness(): void {
  dispose?.();
  dispose = undefined;
  host.remove();
  vi.restoreAllMocks();
}
