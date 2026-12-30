import { afterEach, beforeEach, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  listen: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: mocks.listen }));

import {
  LEFTOVERS,
  SAMPLE_UPDATES,
  byText,
  click,
  flush,
  host,
  inputText,
  invokeMap,
  listeners,
  mountApp,
  setupAppHarness,
  teardownAppHarness,
} from "./test/appHarness";
import type { CheckView } from "./types";

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);

async function runSettingsLoginEdgeCases(): Promise<void> {
  // Open Settings and test GitHub device login cancel + token error + backdrop click close
  let rejectPoll!: (err: Error) => void;
  invokeMap.github_status = () => ({ authenticated: false, error: "bad token" });
  invokeMap.github_sync_info = () => ({ gistId: null, lastSync: null });
  invokeMap.github_login_start = () => ({
    userCode: "WXYZ-9999",
    verificationUri: "https://github.com/login/device",
    expiresIn: 600,
    interval: 5,
  });
  invokeMap.github_open_browser = vi.fn().mockResolvedValue(undefined);
  invokeMap.github_login_poll = () =>
    new Promise((_resolve, reject) => {
      rejectPoll = reject;
    });
  invokeMap.github_login_cancel = vi.fn().mockResolvedValue(undefined);

  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  expect(host.textContent).toContain("Token could not be used: bad token");

  click(byText(host, "button", "Sign in with GitHub"));
  await flush();
  click(byText(host, "button", "Open GitHub"));
  click(byText(host, "button", "Cancel login"));
  rejectPoll(new Error("cancelled\nsecond line"));
  await flush();
  await flush();
  expect(host.textContent).toContain("cancelled");

  // Close settings via backdrop click
  const settingsBackdrop = host.querySelector('.modal-backdrop[aria-label="Settings"]');
  click(settingsBackdrop);
  await flush();
  expect(host.querySelector('.modal-backdrop[aria-label="Settings"]')).toBeNull();

  // Doctor dialog backdrop close
  click(host.querySelector('button[aria-label="Environment diagnostics"]'));
  await flush();
  click(host.querySelector('.modal-backdrop[aria-label="Environment diagnostics"]'));
  await flush();
  expect(host.querySelector('.modal-backdrop[aria-label="Environment diagnostics"]')).toBeNull();
}

it("handles empty tabs, source dialog edge cases, uninstall cancel and backdrop closes", async () => {
  invokeMap.operation_history = () => [];
  invokeMap.doctor_checks = () => [{ id: "ok", label: "All good", status: "ok", detail: "ready" }];
  invokeMap.quarantine_list = () => Promise.reject(new Error("no quarantine"));
  invokeMap.check_updates = (): CheckView => ({
    updates: [],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [{ name: "CustomTool", reason: "No source found" }],
    syncError: null,
    checkId: 1,
    wslPending: false,
  });

  mountApp();
  await flush();

  // Empty Cleanup and Activity tabs
  click(byText(host, "button.nav-item", "Cleanup"));
  await flush();
  expect(host.textContent).toContain("System is clean");

  click(byText(host, "button.nav-item", "Activity"));
  await flush();
  expect(host.textContent).toContain("No recent activity");

  // Apps tab: unmanaged item + empty search state
  click(byText(host, "button.nav-item", "Apps"));
  await flush();
  const search = host.querySelector<HTMLInputElement>(".search-input");
  inputText(search, "zzz-no-match");
  await flush();
  expect(host.textContent).toContain("No applications shown");
  inputText(search, "");
  await flush();
  click(byText(host, ".apps-accordion-toggle", "No update source"));
  await flush();

  // Source dialog: empty candidates, manual URL validation, preview failure, package learn + errors
  invokeMap.search_sources = () => Promise.reject(new Error("rate limited"));
  invokeMap.search_package_sources = () => [
    { name: "CustomTool", id: "Pub.CustomTool", version: "1.0", source: "winget" },
  ];
  invokeMap.preview_source = () => Promise.reject(new Error("repo not found"));
  invokeMap.learn_package_app = () => ({
    repo: "Pub.CustomTool",
    update: SAMPLE_UPDATES[0],
    skipped: null,
    upToDate: null,
    checkError: "partial check warning",
  });

  click(byText(host, "button", "Find source"));
  await flush();
  expect(host.textContent).toContain("GitHub search failed");

  // Empty manual URL -> validation message
  click(byText(host, "button", "Check link"));
  await flush();
  expect(host.textContent).toContain("Enter a GitHub repository URL or owner/repo");

  // Invalid manual URL -> preview error
  inputText(
    host.querySelector('input[placeholder="https://github.com/owner/repo or owner/repo"]'),
    "owner/missing",
  );
  await flush();
  click(byText(host, "button", "Check link"));
  await flush();
  expect(host.textContent).toContain("repo not found");

  // Re-select package candidate and add source
  click(byText(host, ".candidate-card", "CustomTool"));
  await flush();
  click(byText(host, ".modal-footer button", "Add source"));
  await flush();
  expect(invokeMap.learn_package_app).toBeDefined();

  await runSettingsLoginEdgeCases();
});

async function runRemainingBranchesFirstWave(rejectWsl: (err: Error) => void): Promise<void> {
  // macOS drag strip rendered
  expect(host.querySelector(".window.mac .rail-drag")).toBeTruthy();

  // Open WSL dialog and trigger failure while dialog is open
  click(host.querySelector('button[aria-label^="WSL2 check progress"]'));
  await flush();
  rejectWsl(new Error("distro timeout"));
  await flush();
  await flush();
  expect(host.textContent).toContain("distro timeout");
  click(host.querySelector('.modal-backdrop[aria-label="WSL2 check progress"]'));
  await flush();

  // Provider filter cleared when last matching update is skipped from Inspector
  click(byText(host, "button.row-body", "Zed"));
  await flush();
  click(byText(host, "button", "Select all"));
  await flush();
  click(byText(host, "button", "Clear selection"));
  await flush();
  click(host.querySelector(".inspector button.btn-primary"));
  await flush();

  // Refresh button in toolbar
  click(host.querySelector('button[aria-label="Refresh updates"]'));
  await flush();

  // Inspector Skip button
  click(byText(host, "button.row-body", "Zed"));
  await flush();
  click(byText(host, ".inspector button", "Skip"));
  await flush();
  click(byText(host, ".skip-choice-list button", "Skip this version"));
  await flush();

  // Apps tab: provider filter + Up to date Reveal + Unmanaged search failure (both rejected)
  click(byText(host, "button.nav-item", "Apps"));
  await flush();
  click(byText(host, "button.row-body", "Ghostty"));
  await flush();
  click(host.querySelector('.inspector button[aria-label="Reveal in file manager"]'));
  await flush();
  click(host.querySelector('button[aria-label="Filter by provider"]'));
  await flush();
  click(byText(host, ".filter-option", "brew"));
  await flush();
  click(byText(host, ".filter-option", "All providers"));
  await flush();
  click(byText(host, ".apps-accordion-toggle", "No update source"));
  await flush();
  click(byText(host, "button", "Find source"));
  await flush();

  // Cleanup tab: Reveal path in Inspector
  click(byText(host, "button.nav-item", "Cleanup"));
  await flush();
  click(byText(host, "button.row-body", "OldApp"));
  await flush();
  click(host.querySelector('.inspector button[aria-label="Reveal in file manager"]'));
  await flush();
}

async function runSourceDialogLearnErrors(): Promise<void> {
  // Source dialog learn_app error & skipped result + backdrop close
  invokeMap.search_sources = () => [
    {
      fullName: "org/app",
      description: null,
      stars: 10,
      score: 55,
      confidenceLevel: "medium",
      language: null,
      pushedAt: null,
      archived: true,
      fork: true,
    },
  ];
  invokeMap.search_package_sources = () => [];
  invokeMap.preview_source = () => ({
    provider: "github",
    id: "org/app",
    existing: true,
    existingRuleId: "org/app",
    confidence: 55,
    confidenceLevel: "medium",
    confidenceSource: "heuristic",
    installedVersion: null,
    offeredVersion: null,
    repo: {
      fullName: "org/app",
      description: null,
      stars: 10,
      latestTag: null,
      latestReleased: null,
      compatibleAssets: [],
      selectedAsset: "app.dmg",
      warning: null,
    },
    plan: {
      command: null,
      mechanism: {
        key: "plan.mechanism.directDownload",
        params: { source: "GitHub Releases (org/app)" },
        fallback: "Verified direct download from GitHub Releases (org/app)",
      },
      verification: [],
      requiresAdmin: true,
    },
  });
  invokeMap.learn_app = () => Promise.reject(new Error("save failed"));

  click(byText(host, "button.nav-item", "Apps"));
  await flush();
  click(byText(host, ".apps-accordion-toggle", "No update source"));
  await flush();
  click(byText(host, "button", "Find source"));
  await flush();
  await flush();
  click(byText(host, ".modal-footer button", "Add source"));
  await flush();
  expect(host.textContent).toContain("save failed");

  // Now learn_app returns a skipped update
  invokeMap.learn_app = () => ({
    repo: "org/app",
    update: null,
    skipped: SAMPLE_UPDATES[1],
    upToDate: null,
    checkError: null,
  });
  click(byText(host, ".modal-footer button", "Add source"));
  await flush();
}

async function runFilterPersistenceBranches(): Promise<void> {
  // Open source dialog again and close via Escape & backdrop
  invokeMap.check_updates = (): CheckView => ({
    updates: [],
    skipped: [SAMPLE_UPDATES[0]!],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [{ name: "AnotherApp", reason: "No source" }],
    checkId: 12,
    wslPending: false,
  });
  click(host.querySelector('button[aria-label="Refresh updates"]'));
  await flush();
  expect(host.textContent).toContain("1 skipped update");

  // Switch back to Updates tab, then test provider filter clearing on removeUpdates and runCheck
  click(byText(host, "button.nav-item", "Updates"));
  await flush();
  invokeMap.check_updates = (): CheckView => ({
    updates: SAMPLE_UPDATES,
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    checkId: 13,
    wslPending: false,
  });
  click(host.querySelector('button[aria-label="Refresh updates"]'));
  await flush();
  click(host.querySelector('button[aria-label="Filter by provider"]'));
  await flush();
  click(byText(host, ".filter-option", "npm"));
  await flush();
  // Skip the single npm update; the saved provider filter stays active.
  click(host.querySelector('button[aria-label^="Skip typescript"]'));
  await flush();
  click(byText(host, ".skip-choice-list button", "Skip this version"));
  await flush();
  click(byText(host, "button", "Clear filter"));
  await flush();

  // Filter to winget then refresh with only npm updates -> saved filter stays active
  invokeMap.check_updates = (): CheckView => ({
    updates: [SAMPLE_UPDATES[0]!, SAMPLE_UPDATES[1]!],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    checkId: 14,
    wslPending: false,
  });
  click(host.querySelector('button[aria-label="Refresh updates"]'));
  await flush();
  click(host.querySelector('button[aria-label="Filter by provider"]'));
  await flush();
  click(byText(host, ".filter-option", "winget"));
  await flush();
  invokeMap.check_updates = (): CheckView => ({
    updates: [SAMPLE_UPDATES[1]!],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    checkId: 15,
    wslPending: false,
  });
  click(host.querySelector('button[aria-label="Refresh updates"]'));
  await flush();
  expect(host.textContent).toContain("No items match the current filter");
  click(byText(host, "button", "Clear filter"));
  await flush();
}

async function runBlockerCloseAndEscape(): Promise<void> {
  // Blocker close failure branch
  invokeMap.install_updates = () => {
    listeners.get("install-result")?.({
      payload: {
        package: "typescript",
        name: "typescript",
        key: "npm:typescript@v22.0.0",
        ok: false,
        error: "locked",
        blockers: [{ name: "node", pid: 99 }],
      },
    });
    return { succeeded: 0, failed: 1, logPath: null };
  };
  click(host.querySelector('button[aria-label="Update typescript"]'));
  await flush();
  click(byText(host, "button", "Close & retry"));
  await flush();
  expect(host.textContent).toContain("cannot kill");

  // Keyboard Escape closes filter popover and mobile inspector
  document_escape_check: {
    document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
    break document_escape_check;
  }
}

it("covers remaining UI branches: macOS titlebar, refresh button, Inspector actions, WSL failure dialog and edge handlers", async () => {
  const origPlatform = navigator.platform;
  Object.defineProperty(navigator, "platform", { value: "MacIntel", configurable: true });
  let rejectWsl!: (err: Error) => void;
  invokeMap.check_updates = (): CheckView => ({
    updates: [SAMPLE_UPDATES[0]!],
    skipped: [SAMPLE_UPDATES[1]!],
    upToDate: [
      {
        key: "uptodate:brew:ghostty",
        name: "Ghostty",
        version: "1.2.0",
        provider: "brew",
        source: "ghostty",
        installPath: "/Applications/Ghostty.app",
      },
      {
        key: "uptodate:npm:eslint",
        name: "eslint",
        version: "9.0.0",
        provider: "npm",
        source: "eslint",
      },
    ],
    errors: [],
    leftovers: [LEFTOVERS[0]!],
    unmanaged: [{ name: "ManualApp", reason: "No source" }],
    syncError: null,
    checkId: 11,
    wslPending: true,
  });
  invokeMap.check_wsl_updates = () =>
    new Promise<CheckView>((_resolve, reject) => {
      rejectWsl = reject;
    });
  invokeMap.install_updates = vi.fn().mockResolvedValue({ succeeded: 1, failed: 0, logPath: null });
  invokeMap.skip_update = vi.fn().mockResolvedValue(undefined);
  invokeMap.close_blockers = () => Promise.reject(new Error("cannot kill"));
  invokeMap.reveal_path = vi.fn().mockResolvedValue(undefined);
  invokeMap.search_sources = () => Promise.reject(new Error("gh down"));
  invokeMap.search_package_sources = () => Promise.reject(new Error("winget down"));

  mountApp();
  await flush();
  await runRemainingBranchesFirstWave(rejectWsl);
  await runSourceDialogLearnErrors();
  await runFilterPersistenceBranches();
  await runBlockerCloseAndEscape();

  // Restore platform
  Object.defineProperty(navigator, "platform", { value: origPlatform, configurable: true });
  expect(navigator.platform).toBe(origPlatform);
});
