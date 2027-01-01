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
  mountApp,
  setupAppHarness,
  teardownAppHarness,
} from "./test/appHarness";
import type { CheckView, UninstallPlan, UninstallSummary } from "./types";

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);
function configureAppsTabMocks() {
  const plan: UninstallPlan = {
    name: "Ghostty",
    bundleId: "com.mitchellh.ghostty",
    bundlePath: "/Applications/Ghostty.app",
    method: "brew",
    command: "brew uninstall --cask ghostty",
    items: [
      {
        id: "cache",
        path: "~/Library/Caches/ghostty",
        kind: "cache",
        label: "Cache",
        size: 4096,
        risky: false,
        enabled: true,
        requiresAdmin: false,
        note: null,
      },
      {
        id: "shared",
        path: "/Library/Shared/ghostty",
        kind: "shared",
        label: "Shared data",
        size: 2048,
        risky: true,
        enabled: false,
        requiresAdmin: true,
        note: "Shared with helpers",
      },
    ],
    adminRequired: true,
    notes: ["Config stays in ~/.config/ghostty"],
  };
  const summary: UninstallSummary = {
    key: "uptodate:brew:ghostty",
    name: "Ghostty",
    command: "brew uninstall --cask ghostty",
    removedPaths: ["~/Library/Caches/ghostty"],
    removedRegistryKeys: [],
    keptPaths: [],
    warnings: ["minor warning"],
    logPath: "/tmp/uninstall.log",
  };

  invokeMap.plan_uninstall = vi.fn().mockResolvedValue(plan);
  invokeMap.uninstall_app = vi.fn().mockResolvedValue(summary);
  invokeMap.search_sources = vi.fn().mockResolvedValue([
    {
      fullName: "amnezia-vpn/amnezia-client",
      description: "Amnezia VPN Client",
      stars: 5000,
      language: "C++",
      pushedAt: "2026-12-10T00:00:00Z",
      archived: false,
      fork: false,
    },
  ]);
  invokeMap.search_package_sources = vi
    .fn()
    .mockResolvedValue([
      { name: "AmneziaVPN", id: "Amnezia.AmneziaVPN", version: "4.8.2", source: "winget" },
    ]);
  invokeMap.preview_source = vi.fn().mockResolvedValue({
    provider: "github",
    id: "amnezia-vpn/amnezia-client",
    existing: false,
    existingRuleId: null,
    confidence: 92,
    confidenceLevel: "high",
    confidenceSource: "heuristic",
    installedVersion: "4.8.1",
    offeredVersion: "v4.8.2",
    repo: {
      fullName: "amnezia-vpn/amnezia-client",
      description: "Client",
      stars: 5000,
      latestTag: "v4.8.2",
      latestReleased: "2026-12-10",
      compatibleAssets: ["AmneziaVPN-macos.dmg"],
      selectedAsset: "AmneziaVPN-macos.dmg",
      warning: "unsigned",
    },
    plan: {
      command: null,
      mechanism: {
        key: "plan.mechanism.directDownload",
        params: { source: "GitHub Releases (amnezia-vpn/amnezia-client)" },
        fallback: "Verified direct download from GitHub Releases (amnezia-vpn/amnezia-client)",
      },
      verification: [
        {
          key: "plan.verify.sha256",
          fallback: "SHA-256 checksum (when published by source)",
        },
      ],
      requiresAdmin: false,
    },
  });
  invokeMap.learn_app = vi.fn().mockResolvedValue({
    repo: "amnezia-vpn/amnezia-client",
    update: null,
    skipped: null,
    upToDate: {
      key: "uptodate:github:amnezia-vpn/amnezia-client",
      name: "AmneziaVPN",
      version: "4.8.2",
      provider: "github",
      source: "amnezia-vpn/amnezia-client",
    },
    checkError: null,
  });
}

function upToDateList(): Element | null {
  return host.querySelector(".list-stack");
}

function appsAccordionBody(): Element | null {
  return host.querySelector(".apps-accordion-body");
}

it("handles Apps tab (up-to-date uninstall & unmanaged Find source dialog)", async () => {
  configureAppsTabMocks();

  mountApp();
  await flush();

  // Navigate to Apps tab
  click(byText(host, "button.nav-item", "Apps"));
  await flush();
  expect(host.textContent).toContain("Ghostty");
  expect(host.textContent).toContain("No update source (1)");
  expect(host.textContent).not.toContain("AmneziaVPN");
  click(byText(host, ".apps-accordion-toggle", "No update source"));
  await flush();
  expect(host.textContent).toContain("AmneziaVPN");
  expect(host.querySelector('button[aria-label="Uninstall AmneziaVPN"]')).toBeTruthy();

  // Uninstall an unmanaged application from the Apps list.
  click(host.querySelector('button[aria-label="Uninstall AmneziaVPN"]'));
  await flush();
  expect(invokeMap.plan_uninstall).toHaveBeenCalledWith({ key: "unmanaged:appx:amnezia" });
  click(byText(host, ".modal-footer button", "Cancel"));
  await flush();

  // The toolbar provider filter includes the no-source group.
  click(host.querySelector('button[aria-label="Filter by provider"]'));
  await flush();
  click(byText(host, ".filter-option", "No source"));
  await flush();
  expect(host.querySelector(".apps-accordion-body")).toBeTruthy();
  expect(host.querySelector(".stage")?.textContent).not.toContain("Ghostty");
  click(byText(host, ".filter-option", "All providers"));
  await flush();

  // Switch sub-tabs
  click(byText(host, "button.segment-btn", "Up to date"));
  await flush();
  click(byText(host, "button.segment-btn", "No source"));
  await flush();
  expect(host.textContent).toContain("AmneziaVPN");
  click(byText(host, "button.segment-btn", "All"));
  await flush();

  // Uninstall up-to-date Ghostty from Inspector
  click(byText(host, "button.row-body", "Ghostty"));
  await flush();
  click(host.querySelector('button[aria-label="Uninstall Ghostty"]'));
  await flush();
  expect(host.textContent).toContain("Uninstall Ghostty?");

  // Toggle checkbox & Select all & confirm uninstall
  const checkboxes = host.querySelectorAll<HTMLInputElement>('.plan-item input[type="checkbox"]');
  checkboxes[1]!.click();
  await flush();
  click(byText(host, ".modal-card button", "Clear"));
  await flush();
  click(byText(host, ".modal-card button", "Select all"));
  await flush();
  click(byText(host, ".modal-footer button", "Uninstall"));
  await flush();
  expect(invokeMap.uninstall_app).toHaveBeenCalled();

  // Test Inspector Reveal path for unmanaged app
  invokeMap.reveal_path = vi.fn().mockResolvedValue(undefined);
  click(byText(host, "button.row-body", "AmneziaVPN"));
  await flush();
  click(host.querySelector('.inspector button[aria-label="Reveal in file manager"]'));
  await flush();
  expect(invokeMap.reveal_path).toHaveBeenCalledWith({ path: "/Applications/AmneziaVPN.app" });

  // Find source for AmneziaVPN
  click(byText(host, "button", "Find update source"));
  await flush();
  expect(host.textContent).toContain("Choose update source for AmneziaVPN");

  // Switch from package candidate to GitHub candidate, pick asset, and add source
  click(byText(host, ".candidate-card", "amnezia-vpn/amnezia-client"));
  await flush();
  const select = host.querySelector<HTMLSelectElement>("select.text-input");
  select!.value = "AmneziaVPN-macos.dmg";
  select!.dispatchEvent(new Event("change", { bubbles: true }));
  click(byText(host, ".modal-footer button", "Add source"));
  await flush();
  expect(invokeMap.learn_app).toHaveBeenCalled();
});

it("pages the WSL2 and up-to-date lists instead of rendering every row", async () => {
  const wslApps = Array.from({ length: 200 }, (_, index) => ({
    key: `wsl:Ubuntu:apt:pkg${index}`,
    name: `pkg${String(index).padStart(3, "0")}`,
    package: `pkg${index}`,
    distro: "Ubuntu",
    manager: "apt",
    target: null,
    version: "1.0.0",
    available: null,
  }));
  const upToDate = Array.from({ length: 165 }, (_, index) => ({
    key: `uptodate:winget:app${index}`,
    name: `App ${index}`,
    publisher: null,
    version: "1.0.0",
    provider: "winget",
    category: "application" as const,
    source: `app${index}`,
    icon: null,
    installPath: null,
    executablePath: null,
    bundleId: null,
    installSource: "Windows Registry",
    versionSource: null,
  }));
  invokeMap.check_updates = (): CheckView => ({
    updates: [],
    skipped: [],
    upToDate,
    errors: [],
    leftovers: [],
    unmanaged: [],
    wslApps,
    checkId: 9,
    wslPending: false,
  });

  mountApp();
  await flush();
  await flush();
  click(byText(host, "button.nav-item", "Apps"));
  await flush();

  expect(upToDateList()?.querySelectorAll(".item-row").length).toBe(80);
  expect(upToDateList()?.textContent).toContain("Showing 80 of 165");
  click(upToDateList()?.querySelector(".apps-list-footer button"));
  await flush();
  expect(upToDateList()?.querySelectorAll(".item-row").length).toBe(160);
  click(upToDateList()?.querySelector(".apps-list-footer button"));
  await flush();
  expect(upToDateList()?.querySelectorAll(".item-row").length).toBe(165);
  expect(upToDateList()?.querySelector(".apps-list-footer")).toBeNull();

  click(byText(host, "button.segment-btn", "WSL2"));
  await flush();
  expect(appsAccordionBody()?.querySelectorAll(".item-row").length).toBe(80);
  expect(appsAccordionBody()?.textContent).toContain("Showing 80 of 200");

  const scrollBox = appsAccordionBody() as HTMLDivElement;
  Object.defineProperty(scrollBox, "scrollHeight", { value: 1000, configurable: true });
  Object.defineProperty(scrollBox, "clientHeight", { value: 200, configurable: true });
  scrollBox.scrollTop = 0;
  scrollBox.dispatchEvent(new Event("scroll", { bubbles: true }));
  await flush();
  expect(appsAccordionBody()?.querySelectorAll(".item-row").length).toBe(80);
  scrollBox.scrollTop = 700;
  scrollBox.dispatchEvent(new Event("scroll", { bubbles: true }));
  await flush();
  expect(appsAccordionBody()?.querySelectorAll(".item-row").length).toBe(160);
  scrollBox.scrollTop = 900;
  scrollBox.dispatchEvent(new Event("scroll", { bubbles: true }));
  await flush();
  expect(appsAccordionBody()?.querySelectorAll(".item-row").length).toBe(200);
  scrollBox.dispatchEvent(new Event("scroll", { bubbles: true }));
  await flush();
  expect(appsAccordionBody()?.querySelectorAll(".item-row").length).toBe(200);
  expect(appsAccordionBody()?.querySelector(".apps-list-footer")).toBeNull();
});

it("marks up-to-date apps whose installed version is newer than the source", async () => {
  invokeMap.check_updates = (): CheckView => ({
    updates: [],
    skipped: [],
    upToDate: [
      {
        key: "uptodate:brew:stremio",
        name: "Stremio",
        version: "5.1.33",
        provider: "brew",
        source: "stremio",
        newerThanSource: "5.1.26",
      },
    ],
    errors: [],
    leftovers: [],
    unmanaged: [],
    checkId: 77,
    wslPending: false,
  });

  mountApp();
  await flush();
  await flush();
  click(byText(host, "button.nav-item", "Apps"));
  await flush();
  expect(host.textContent).toContain("source 5.1.26");
  click(byText(host, "button.row-body", "Stremio"));
  await flush();
  expect(host.textContent).toContain("Source offers");
  expect(host.textContent).toContain("will not offer an update to avoid a downgrade");
});

it("filters Apps by WSL2 and no source from the toolbar provider filter", async () => {
  invokeMap.check_updates = (): CheckView => ({
    updates: [],
    skipped: [],
    upToDate: [
      {
        key: "uptodate:brew:ghostty",
        name: "Ghostty",
        version: "1.2.0",
        provider: "brew",
        source: "ghostty",
      },
    ],
    errors: [],
    leftovers: [],
    unmanaged: [{ name: "ManualApp", reason: "No source" }],
    checkId: 43,
    wslPending: true,
  });
  invokeMap.check_wsl_updates = (): CheckView => ({
    updates: [],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    wslApps: [
      {
        key: "wsl:Ubuntu:apt:curl",
        name: "curl",
        package: "curl",
        distro: "Ubuntu",
        manager: "apt",
        target: null,
        version: "8.5.0",
        available: null,
      },
    ],
    checkId: 43,
    wslPending: false,
  });

  mountApp();
  await flush();
  await flush();
  click(byText(host, "button.nav-item", "Apps"));
  await flush();

  click(host.querySelector('button[aria-label="Filter by provider"]'));
  await flush();
  expect(byText(host, ".filter-option", "WSL2")).toBeTruthy();
  expect(byText(host, ".filter-option", "No source")).toBeTruthy();

  click(byText(host, ".filter-option", "WSL2"));
  await flush();
  expect(host.textContent).toContain("WSL2 (1)");
  expect(host.textContent).not.toContain("No update source (1)");
  expect(host.querySelector(".stage")?.textContent).not.toContain("Ghostty");
  expect(host.querySelector(".apps-accordion-body")?.textContent).toContain("curl");

  click(byText(host, ".filter-option", "No source"));
  await flush();
  expect(host.textContent).toContain("No update source (1)");
  click(byText(host, ".apps-accordion-toggle", "No update source"));
  await flush();
  expect(host.querySelector(".apps-dock")?.textContent).toContain("ManualApp");

  click(byText(host, ".filter-option", "All providers"));
  await flush();
  expect(host.textContent).toContain("WSL2 (1)");
  expect(host.textContent).toContain("No update source (1)");
});
