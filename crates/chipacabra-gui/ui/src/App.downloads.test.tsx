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

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);

function statusStageText(): string | null {
  return host.querySelector(".status-stage")?.textContent ?? null;
}

function setupDownloadMocks() {
  invokeMap.operation_history = () =>
    Array.from({ length: 14 }, (_, index) => ({
      timestamp: 1700000000 + index,
      action: "install",
      name: `App ${index}`,
      package: `App.${index}`,
      ok: true,
      detail: "updated",
    }));
  let installCalls = 0;
  let resolveInstall: ((value: unknown) => void) | undefined;
  let cancelCalls = 0;
  invokeMap.cancel_install = vi.fn(() => {
    cancelCalls += 1;
    if (cancelCalls === 1) return Promise.reject(new Error("cancel failed"));
    return Promise.resolve(true);
  });
  const installMock = vi.fn(() => {
    installCalls += 1;
    if (installCalls <= 2) {
      return Promise.reject(
        new Error("elevation cancelled: administrator authorisation was cancelled"),
      );
    }
    return new Promise((resolve) => {
      resolveInstall = resolve;
    });
  });
  invokeMap.install_updates = installMock;
  return {
    installMock,
    completeInstall: (value: unknown) => {
      resolveInstall?.(value);
    },
  };
}

async function emitDownloadProgress(key: string): Promise<void> {
  const base = {
    done: 0,
    total: 2,
    name: "Zed",
    package: "ZedIndustries.Zed",
    key,
    downloaded: null,
    totalBytes: null,
    bytesPerSecond: null,
  };
  listeners.get("install-progress")?.({ payload: base });
  await flush();
  expect(host.querySelector(".status-progress")?.textContent).toBe("1/2");
  expect(host.querySelector(".status-name")?.textContent).toBe("Zed");
  expect(statusStageText()).toBe("Preparing");
  listeners.get("install-stage")?.({ payload: { ...base, stage: "preparing" } });
  await flush();
  listeners.get("install-stage")?.({
    payload: {
      ...base,
      stage: "downloading",
      downloaded: 1048576,
      totalBytes: 2097152,
      bytesPerSecond: 1048576,
    },
  });
  await flush();
  expect(statusStageText()).toContain("Downloading 1.0 MB / 2.0 MB · 1.0 MB/s");
  expect(host.querySelector<HTMLElement>(".progress-fill")?.style.width).toBe("25%");
  listeners.get("install-stage")?.({ payload: { ...base, stage: "verifying" } });
  await flush();
  expect(statusStageText()).toContain("Verifying");
  listeners.get("install-stage")?.({
    payload: { ...base, stage: "downloading", detail: "Network timeout; retrying (2/3)" },
  });
  await flush();
  expect(statusStageText()).toContain("Network timeout; retrying (2/3)");
  listeners.get("install-stage")?.({ payload: { ...base, stage: "installing" } });
  await flush();
  expect(statusStageText()).toContain("Installing · 0:00");
  const stopButton = host.querySelector<HTMLButtonElement>('button[aria-label="Stop"]');
  expect(stopButton).toBeTruthy();
  expect(stopButton?.textContent).toBe("Stop");
  click(stopButton);
  await flush();
  expect(host.querySelector('button[aria-label="Stop"]')?.textContent).toBe("Stop");
  click(host.querySelector<HTMLButtonElement>('button[aria-label="Stop"]'));
  await flush();
  expect(invokeMap.cancel_install).toHaveBeenCalledTimes(2);
  expect(host.querySelector('button[aria-label="Stop"]')?.textContent).toBe("Stopping…");
  expect(host.querySelector<HTMLButtonElement>(".install-stop")?.disabled).toBe(true);
}

it("shows download stages and network speed, handles cancelled elevation and keeps full history", async () => {
  const { installMock, completeInstall } = setupDownloadMocks();

  mountApp();
  await flush();
  click(byText(host, "button", "Select all"));
  await flush();

  click(byText(host, "button", "Update 2"));
  await flush();
  expect(host.textContent).toContain("Administrator rights were not granted");
  click(byText(host, "button", "Dismiss"));
  await flush();
  expect(host.textContent).not.toContain("Administrator rights were not granted");

  click(byText(host, "button", "Update 2"));
  await flush();
  expect(invokeMap.install_updates).toBeDefined();
  expect(installMock.mock.calls.length).toBe(2);
  click(byText(host, "button", "Install without admin"));
  await flush();
  expect(installMock.mock.calls.length).toBe(3);
  expect(installMock).toHaveBeenLastCalledWith({
    profilePath: null,
    keys: ["winget:ZedIndustries.Zed", "npm:typescript@v22.0.0"],
    elevateMode: "never",
  });

  await emitDownloadProgress("winget:ZedIndustries.Zed");
  listeners.get("install-result")?.({
    payload: {
      package: "ZedIndustries.Zed",
      name: "Zed",
      key: "winget:ZedIndustries.Zed",
      ok: true,
      error: null,
      elapsedMs: 1000,
    },
  });
  await flush();
  expect(host.textContent).not.toContain("ZedIndustries.Zed");
  expect(host.querySelector('button[aria-label="Select Zed"]')).toBeNull();
  expect(
    host.querySelector('button[aria-label="Select typescript"]')?.getAttribute("aria-checked"),
  ).toBe("true");
  expect(statusStageText()).toContain("Preparing");
  listeners.get("install-result")?.({
    payload: {
      package: "typescript",
      name: "typescript",
      key: "npm:typescript@v22.0.0",
      ok: true,
      error: null,
      elapsedMs: 1000,
    },
  });
  completeInstall({ succeeded: 2, failed: 0, logPath: "/tmp/install.log", cancelled: false });
  await flush();
  expect(host.querySelector(".install-stop")).toBeNull();

  click(byText(host, "button.nav-item", "Activity"));
  await flush();
  expect(host.textContent).toContain("App 0");
  expect(host.querySelectorAll(".item-row").length).toBeGreaterThan(12);
});
