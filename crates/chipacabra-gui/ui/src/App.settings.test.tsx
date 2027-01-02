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
  inputText,
  invokeMap,
  mountApp,
  setupAppHarness,
  teardownAppHarness,
} from "./test/appHarness";
import { t } from "./i18n";

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);
function configureGithubSettingsMocks() {
  invokeMap.github_status = () => ({
    authenticated: false,
    error: null,
  });
  invokeMap.github_sync_info = () => ({ gistId: null, lastSync: null });
  invokeMap.github_login_start = () => ({
    userCode: "ABCD-1234",
    verificationUri: "https://github.com/login/device",
    expiresIn: 900,
    interval: 5,
  });
  invokeMap.github_open_browser = vi.fn().mockResolvedValue(undefined);
  invokeMap.github_login_poll = () => ({
    authenticated: true,
    login: "chipato",
    source: "Keychain",
    rateLimit: 5000,
    remaining: 4990,
    resetAt: 1700003600,
  });
  invokeMap.github_login_token = () => ({
    authenticated: true,
    login: "pat-user",
    source: "Keychain",
  });
  invokeMap.github_logout = () => ({ authenticated: false });
  invokeMap.github_sync_enable = () => ({
    gistId: "abc123",
    report: {
      gistId: "abc123",
      created: true,
      added: 2,
      updated: 1,
      removed: 0,
      rules: 3,
    },
  });
  invokeMap.github_sync_now = () => ({
    gistId: "abc123",
    report: {
      gistId: "abc123",
      created: false,
      added: 0,
      updated: 0,
      removed: 0,
      rules: 3,
    },
  });
  invokeMap.github_sync_delete = () => ({ gistId: null, lastSync: null });
  invokeMap.github_sync_disconnect = () => ({ gistId: null, lastSync: null });
  invokeMap.github_sync_link = () => ({
    gistId: "linked99",
    report: {
      gistId: "linked99",
      created: false,
      added: 1,
      updated: 0,
      removed: 0,
      rules: 1,
    },
  });
}

it("handles Settings dialog: theme switching, GitHub auth and Gist sync", async () => {
  configureGithubSettingsMocks();

  mountApp();
  await flush();

  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();

  // Switch themes: Dark -> Light -> System
  click(byText(host, 'button[role="radio"]', "Dark"));
  expect(document.documentElement.dataset.theme).toBe("dark");
  click(byText(host, 'button[role="radio"]', "Light"));
  expect(document.documentElement.dataset.theme).toBe("light");
  click(byText(host, 'button[role="radio"]', "System"));
  expect(document.documentElement.dataset.theme).toBeUndefined();

  // Switch text size presets
  const largeTextBtn = byText(host, 'button[role="radio"]', "Large");
  click(largeTextBtn);
  await flush();
  expect(document.documentElement.dataset.textSize).toBe("large");
  expect(localStorage.getItem("chipacabra.textSize")).toBe("large");
  expect(largeTextBtn?.getAttribute("aria-checked")).toBe("true");
  const extraLargeTextBtn = byText(host, 'button[role="radio"]', "Extra large");
  click(extraLargeTextBtn);
  await flush();
  expect(document.documentElement.dataset.textSize).toBe("extra-large");
  click(byText(host, 'button[role="radio"]', "Standard"));
  await flush();
  expect(document.documentElement.dataset.textSize).toBeUndefined();

  // Switch mascot icon color presets
  const coralBtn = byText(host, 'button[role="radio"]', "Coral");
  click(coralBtn);
  await flush();
  expect(coralBtn?.getAttribute("aria-checked")).toBe("true");
  expect(host.querySelector('.brand-mark svg rect[fill="#e06c58"]')).not.toBeNull();
  const autoBtn = byText(host, 'button[role="radio"]', "Auto");
  click(autoBtn);
  await flush();
  expect(autoBtn?.getAttribute("aria-checked")).toBe("true");
  expect(host.querySelector('.brand-mark svg rect[fill="currentColor"]')).not.toBeNull();

  // Device login
  click(byText(host, "button", "Sign in with GitHub"));
  await flush();
  await flush();
  expect(host.textContent).toContain("@chipato");

  // PAT token
  click(byText(host, "button", "Use personal access token"));
  await flush();
  inputText(host.querySelector('input[type="password"]'), "ghp_testtoken");
  await flush();
  click(byText(host, "button", "Save token"));
  await flush();
  expect(host.textContent).toContain("@pat-user");

  // Enable Gist sync, sync now, delete flow
  click(byText(host, "button", "Enable GitHub sync"));
  await flush();
  expect(host.textContent).toContain("abc123");
  click(byText(host, "button", "Sync now"));
  await flush();
  click(byText(host, "button", "Delete Gist"));
  await flush();
  click(byText(host, "button", "Cancel"));
  await flush();
  click(byText(host, "button", "Delete Gist"));
  await flush();
  click(byText(host, "button", "Confirm delete"));
  await flush();

  // Link existing Gist & disconnect
  inputText(host.querySelector('input[placeholder="Existing Gist ID or URL"]'), "linked99");
  await flush();
  click(byText(host, "button", "Link existing Gist"));
  await flush();
  click(byText(host, "button", "Disconnect"));
  await flush();

  // Logout & switch away from Settings page via sidebar tab
  click(byText(host, "button", "Sign out"));
  await flush();
  expect(host.querySelector(".window")?.classList.contains("no-inspector")).toBe(true);
  expect(host.querySelector(".settings-page")).toBeTruthy();
  click(byText(host, "button.nav-item", "Updates"));
  await flush();
  expect(host.querySelector(".settings-page")).toBeNull();
  expect(host.querySelector(".window")?.classList.contains("no-inspector")).toBe(false);
});

it("resolves Gist sync conflicts per rule and keeps earlier choices", async () => {
  invokeMap.github_status = () => ({ authenticated: true, login: "chipato" });
  invokeMap.github_sync_info = () => ({ gistId: "abc123", lastSync: null });
  invokeMap.github_sync_list_gists = () => [];
  const krita = {
    name: "Krita",
    provider: "winget",
    distro: null,
    detail: "Krita (winget): removed on one side and edited on the other",
  };
  const amnezia = {
    name: "AmneziaVPN",
    provider: "github",
    distro: "Ubuntu",
    detail: 'AmneziaVPN (github, Ubuntu): pin differs (local "1.0", remote "2.0")',
  };
  invokeMap.github_sync_now = () => ({ gistId: "abc123", conflicts: [krita, amnezia] });
  const resolveSync = vi.fn((args): Record<string, unknown> => {
    const resolutions = (args?.resolutions as Array<{ name: string }>) ?? [];
    if (resolutions.length === 1) {
      return { gistId: "abc123", conflicts: [amnezia] };
    }
    return {
      gistId: "abc123",
      report: {
        gistId: "abc123",
        created: false,
        added: 1,
        updated: 0,
        removed: 0,
        rules: 2,
      },
    };
  });
  invokeMap.github_sync_resolve = resolveSync;

  mountApp();
  await flush();
  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  click(byText(host, "button", "Sync now"));
  await flush();

  expect(host.textContent).toContain("Resolve profile sync conflicts");
  expect(host.textContent).toContain("Krita (winget): removed on one side and edited on the other");
  expect(byText(host, "button", "Keep all local")).toBeTruthy();
  expect(byText(host, "button", "Take all from Gist")).toBeTruthy();

  resolveSync.mockImplementationOnce(() => ({
    gistId: "abc123",
    conflicts: [krita, amnezia],
  }));
  click(byText(host, "button", "Keep all local"));
  await flush();
  expect(invokeMap.github_sync_resolve).toHaveBeenLastCalledWith({
    profilePath: null,
    resolutions: [
      { name: "Krita", provider: "winget", distro: null, side: "local" },
      { name: "AmneziaVPN", provider: "github", distro: "Ubuntu", side: "local" },
    ],
  });

  resolveSync.mockImplementationOnce(() => ({
    gistId: "abc123",
    conflicts: [krita, amnezia],
  }));
  click(byText(host, "button", "Take all from Gist"));
  await flush();
  expect(invokeMap.github_sync_resolve).toHaveBeenLastCalledWith({
    profilePath: null,
    resolutions: [
      { name: "Krita", provider: "winget", distro: null, side: "remote" },
      { name: "AmneziaVPN", provider: "github", distro: "Ubuntu", side: "remote" },
    ],
  });

  click(byText(host, "button", "Sync now"));
  await flush();
  click(byText(host, "button", "Keep local"));
  await flush();
  expect(invokeMap.github_sync_resolve).toHaveBeenLastCalledWith({
    profilePath: null,
    resolutions: [{ name: "Krita", provider: "winget", distro: null, side: "local" }],
  });
  // Only the remaining conflict is listed; the first choice is remembered.
  expect(host.textContent).not.toContain("Krita (winget):");
  expect(host.textContent).toContain("AmneziaVPN (github, Ubuntu)");

  click(byText(host, "button", "Take from Gist"));
  await flush();
  expect(invokeMap.github_sync_resolve).toHaveBeenLastCalledWith({
    profilePath: null,
    resolutions: expect.arrayContaining([
      { name: "Krita", provider: "winget", distro: null, side: "local" },
      { name: "AmneziaVPN", provider: "github", distro: "Ubuntu", side: "remote" },
    ]),
  });
  expect(host.textContent).not.toContain("Resolve profile sync conflicts");
  expect(host.textContent).toContain("1 added, 0 updated, 0 removed, 2 rules");
});

it("keeps or takes all sync conflicts at once", async () => {
  invokeMap.github_status = () => ({ authenticated: true, login: "chipato" });
  invokeMap.github_sync_info = () => ({ gistId: "abc123", lastSync: null });
  invokeMap.github_sync_list_gists = () => [];
  const conflict = {
    name: "Krita",
    provider: "winget",
    distro: null,
    detail: "Krita (winget): conflict",
  };
  invokeMap.github_sync_now = () => ({ gistId: "abc123", conflicts: [conflict] });
  invokeMap.github_sync_resolve = vi.fn(() => ({
    gistId: "abc123",
    report: { gistId: "abc123", created: false, added: 0, updated: 0, removed: 0, rules: 1 },
  }));

  mountApp();
  await flush();
  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  click(byText(host, "button", "Sync now"));
  await flush();
  click(byText(host, "button", "Keep all local"));
  await flush();
  expect(invokeMap.github_sync_resolve).toHaveBeenLastCalledWith({
    profilePath: null,
    resolutions: [{ name: "Krita", provider: "winget", distro: null, side: "local" }],
  });
  click(byText(host, "button", "Sync now"));
  await flush();
  click(byText(host, "button", "Take all from Gist"));
  await flush();
  expect(invokeMap.github_sync_resolve).toHaveBeenLastCalledWith({
    profilePath: null,
    resolutions: [{ name: "Krita", provider: "winget", distro: null, side: "remote" }],
  });
});

it("lists profile Gists and switches the connected Gist", async () => {
  let listCall = 0;
  invokeMap.github_status = () => ({ authenticated: true, login: "chipato" });
  invokeMap.github_sync_info = () => ({ gistId: "abc123", lastSync: null });
  invokeMap.github_sync_link = vi.fn(() => ({
    gistId: "mac456",
    report: {
      gistId: "mac456",
      created: false,
      added: 1,
      updated: 0,
      removed: 0,
      rules: 2,
    },
  }));
  invokeMap.github_sync_list_gists = () => {
    listCall += 1;
    if (listCall === 1) return [];
    return [
      {
        id: "abc123",
        description: "chipacabra profile",
        updatedAt: "2026-12-21T10:00:00Z",
      },
      { id: "mac456", description: null, updatedAt: null },
    ];
  };

  mountApp();
  await flush();
  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  await flush();
  expect(host.textContent).toContain("No profile Gists found yet");
  click(byText(host, "button", "Refresh"));
  await flush();
  const rows = [...host.querySelectorAll<HTMLElement>(".gist-row")];
  expect(rows).toHaveLength(2);
  expect(rows[0]?.textContent).toContain("abc123");
  expect(rows[0]?.textContent).toContain("chipacabra profile");
  expect(rows[1]?.textContent).toContain("mac456");
  expect(rows[1]?.textContent).toContain(t("settings.gistDefaultDescription"));
  expect(rows[0]?.querySelector<HTMLButtonElement>("button")?.disabled).toBe(true);
  expect(rows[0]?.querySelector("button")?.textContent).toBe("Connected");
  click(rows[1]?.querySelector("button"));
  await flush();
  expect(invokeMap.github_sync_link).toHaveBeenCalledWith({
    profilePath: null,
    gistId: "mac456",
  });
  const updatedRows = [...host.querySelectorAll<HTMLElement>(".gist-row")];
  expect(updatedRows[1]?.querySelector<HTMLButtonElement>("button")?.disabled).toBe(true);
});

it("configures Touch ID for administrator prompts in Settings", async () => {
  let enableCalls = 0;
  invokeMap.touch_id_status = () => ({ available: true, enabled: false });
  invokeMap.enable_touch_id = () => {
    enableCalls += 1;
    if (enableCalls === 1) return Promise.reject(new Error("Touch ID cancelled"));
    return { available: true, enabled: true };
  };

  mountApp();
  await flush();
  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  await flush();
  expect(host.textContent).toContain("Enable Touch ID");
  click(byText(host, "button", "Enable Touch ID"));
  await flush();
  await flush();
  expect(host.textContent).toContain("Touch ID cancelled");
  click(byText(host, "button", "Enable Touch ID"));
  await flush();
  await flush();
  expect(host.textContent).toContain(
    "Touch ID is enabled for administrator prompts and App Store updates.",
  );

  // Reload failure hides the card instead of breaking Settings.
  invokeMap.touch_id_status = () => Promise.reject(new Error("status unavailable"));
  click(byText(host, "button.nav-item", "Updates"));
  await flush();
  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  await flush();
  expect(host.textContent).not.toContain("Enable Touch ID");
  expect(host.textContent).not.toContain("Touch ID is enabled");
});

it("opens Full Disk Access settings and places Touch ID first when available", async () => {
  const writeText = vi.fn().mockResolvedValue(undefined);
  Object.defineProperty(navigator, "clipboard", {
    value: { writeText },
    configurable: true,
  });
  invokeMap.touch_id_status = () => ({
    available: true,
    enabled: false,
    hasFullDiskAccess: false,
    terminalCommand: "sudo sh -c 'echo pam_tid.so'",
  });
  invokeMap.enable_touch_id = () => Promise.reject(new Error("full disk access required"));
  invokeMap.open_full_disk_access_settings = vi.fn().mockResolvedValue(undefined);
  mountApp();
  await flush();
  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  await flush();
  const cards = [...host.querySelectorAll(".settings-page .settings-card")];
  expect(cards[0]?.textContent).toContain("Touch ID");
  expect(host.textContent).toContain("Copy Terminal command");

  // Exercise Settings category filter tabs.
  click(byText(host, '.settings-nav-bar button[role="tab"]', "General"));
  await flush();
  expect(host.textContent).toContain("Touch ID");
  expect(host.textContent).not.toContain("Ignored sources");
  click(byText(host, '.settings-nav-bar button[role="tab"]', "Account & Sync"));
  await flush();
  expect(host.textContent).not.toContain("Touch ID");
  click(byText(host, '.settings-nav-bar button[role="tab"]', "Updates & Sources"));
  await flush();
  expect(host.textContent).toContain("Ignored sources");
  click(byText(host, '.settings-nav-bar button[role="tab"]', "All"));
  await flush();

  // Copy the Terminal command.
  click(byText(host, "button", "Copy Terminal command"));
  await flush();
  expect(writeText).toHaveBeenCalledWith("sudo sh -c 'echo pam_tid.so'");
  expect(host.textContent).toContain("Copied");

  click(byText(host, "button", "Enable Touch ID"));
  await flush();
  await flush();
  expect(host.textContent).toContain("Full Disk Access");
  click(byText(host, "button", "Open Full Disk Access settings"));
  await flush();
  expect(invokeMap.open_full_disk_access_settings).toHaveBeenCalled();

  // Refreshing status after enabling via Terminal clears the stale FDA error.
  invokeMap.touch_id_status = () => ({
    available: true,
    enabled: true,
    hasFullDiskAccess: false,
    terminalCommand: "sudo sh -c 'echo pam_tid.so'",
  });
  click(byText(host, "button", "Check status"));
  await flush();
  await flush();
  expect(host.textContent).toContain("Touch ID is enabled");
  expect(host.textContent).not.toContain("Full Disk Access");
});
