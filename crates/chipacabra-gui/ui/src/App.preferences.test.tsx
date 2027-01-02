import { afterEach, beforeEach, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  listen: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: mocks.listen }));

import {
  SAMPLE_UPDATES,
  byText,
  click,
  flush,
  host,
  invokeMap,
  mountApp,
  setupAppHarness,
  teardownAppHarness,
  unmountApp,
} from "./test/appHarness";
import { localeNativeName, resetI18nForTests, t } from "./i18n";
import type { CheckView, UpdateView } from "./types";

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);
it("uses the system language by default and changes it from Settings", async () => {
  invokeMap.github_status = () => ({ authenticated: false, error: null });
  invokeMap.github_sync_info = () => ({ gistId: null, lastSync: null });
  resetI18nForTests("ru-RU");

  mountApp();
  await flush();
  expect(host.textContent).toContain(t("nav.updates"));
  expect(host.textContent).toContain(t("nav.settings"));
  expect(document.documentElement.lang).toBe("ru");

  click(host.querySelector(`button[aria-label="${t("nav.settings")}"]`));
  await flush();
  const select = host.querySelector<HTMLSelectElement>(
    `select[aria-label="${t("settings.languageAria")}"]`,
  );
  expect(select).toBeTruthy();
  expect(host.textContent).toContain(
    t("settings.systemLanguage", { language: localeNativeName("ru") }),
  );
  select!.value = "en";
  select!.dispatchEvent(new Event("change", { bubbles: true }));
  await flush();
  expect(host.textContent).toContain("Settings");
  expect(host.textContent).toContain("Appearance");
  expect(localStorage.getItem("chipacabra.language")).toBe("en");
  expect(document.documentElement.lang).toBe("en");

  const englishSelect = host.querySelector<HTMLSelectElement>(
    'select[aria-label="Interface language"]',
  );
  englishSelect!.value = "zh";
  englishSelect!.dispatchEvent(new Event("change", { bubbles: true }));
  await flush();
  expect(document.documentElement.lang).toBe("zh-CN");
  expect(host.textContent).toContain(t("nav.settings"));
  expect(host.textContent).toContain(t("settings.appearance"));
  expect(localStorage.getItem("chipacabra.language")).toBe("zh");

  // The explicit preference survives a remount instead of reverting to Russian.
  unmountApp();
  host.innerHTML = "";
  mountApp();
  await flush();
  expect(host.textContent).toContain(t("nav.updates"));
  expect(host.textContent).not.toContain("Updates");
});

it("loads persisted view settings and keeps ignored sources out of Select all", async () => {
  const gemUpdate: UpdateView = {
    package: "rake",
    provider: "gem",
    name: "rake",
    version: "13.0.6",
    available: "13.2.1",
    currentReleased: null,
    availableReleased: null,
    category: "ecosystem",
  };
  invokeMap.load_view_settings = () => ({
    groupMode: "provider",
    providerFilter: [],
    collapsedProviders: [],
    ignoredProviders: ["gem"],
  });
  invokeMap.save_view_settings = (args?: Record<string, unknown>) => args?.view;
  invokeMap.check_updates = (): CheckView => ({
    updates: [SAMPLE_UPDATES[0]!, SAMPLE_UPDATES[1]!, gemUpdate],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    syncError: null,
    checkId: 30,
    wslPending: false,
  });
  invokeMap.install_updates = () => ({ succeeded: 2, failed: 0, logPath: null });

  mountApp();
  await flush();

  // Persisted grouping mode renders provider group cards.
  expect(host.querySelectorAll(".group-card").length).toBeGreaterThanOrEqual(2);
  // Ignored gem update is listed under Ignored sources, not in the normal groups.
  expect(host.textContent).toContain("Ignored sources");
  expect(host.querySelectorAll(".group-card").length).toBe(3);
  const ignoredCard = [...host.querySelectorAll<HTMLElement>(".group-card")].find((card) =>
    card.textContent?.includes("Ignored sources"),
  );
  click(ignoredCard?.querySelector(".group-toggle"));
  await flush();
  click(ignoredCard?.querySelector(".group-toggle"));
  await flush();
  click(byText(host, "button", "Select all"));
  await flush();
  click(byText(host, "button.install-button", "Update 2"));
  await flush();
  const installCall = mocks.invoke.mock.calls.find(([cmd]) => cmd === "install_updates");
  const keys = installCall?.[1]?.keys as string[];
  expect(keys).toContain("winget:ZedIndustries.Zed");
  expect(keys).toContain("npm:typescript@v22.0.0");
  expect(keys).not.toContain("gem:rake");

  // Unchecking the ignored source in Settings restores it and persists new view settings.
  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  const gemCheckbox = [
    ...host.querySelectorAll<HTMLInputElement>(".ignored-source-row input"),
  ].find((input) => input.closest(".ignored-source-row")?.textContent?.includes("gem"));
  expect(gemCheckbox?.checked).toBe(true);
  click(gemCheckbox);
  await flush();
  const saveCall = mocks.invoke.mock.calls.findLast(([cmd]) => cmd === "save_view_settings");
  const savedView = saveCall?.[1]?.view as { ignoredProviders: string[] };
  expect(savedView.ignoredProviders).toEqual([]);

  // Adding another ignored source also persists the new list.
  const wingetCheckbox = [
    ...host.querySelectorAll<HTMLInputElement>(".ignored-source-row input"),
  ].find((input) => input.closest(".ignored-source-row")?.textContent?.includes("winget"));
  expect(wingetCheckbox?.checked).toBe(false);
  click(wingetCheckbox);
  await flush();
  const addedView = mocks.invoke.mock.calls.findLast(([cmd]) => cmd === "save_view_settings")?.[1]
    ?.view as { ignoredProviders: string[] };
  expect(addedView.ignoredProviders).toEqual(["winget"]);
});

it("annotates dependency gems and keeps them out of Select all", async () => {
  const rack: UpdateView = {
    package: "rack",
    provider: "gem",
    name: "rack",
    version: "3.0.0",
    available: "3.2.9",
    currentReleased: null,
    availableReleased: null,
    category: "ecosystem",
    requiredBy: ["sinatra", "rack-protection"],
  };
  invokeMap.check_updates = (): CheckView => ({
    updates: [SAMPLE_UPDATES[0]!, SAMPLE_UPDATES[1]!, rack],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    syncError: null,
    checkId: 31,
    wslPending: false,
  });

  mountApp();
  await flush();

  click(byText(host, "button", "Select all"));
  await flush();
  expect(byText(host, "button", "Update 2")).toBeTruthy();

  const rackRow = [...host.querySelectorAll<HTMLElement>(".item-row")].find((row) =>
    row.textContent?.includes("rack"),
  );
  click(rackRow?.querySelector(".row-body"));
  await flush();
  expect(host.textContent).toContain("Dependency of sinatra, rack-protection");

  click(host.querySelector('button[aria-label="Select rack"]'));
  await flush();
  expect(byText(host, "button", "Update 3")).toBeTruthy();

  // Clearing the visible selection leaves the explicitly selected dependency gem.
  click(byText(host, "button", "Clear selection"));
  await flush();
  expect(byText(host, "button", "Update 1")).toBeTruthy();
  expect(host.querySelector('button[aria-label="Select rack"]')?.className).toContain("checked");
});

it("drops a selected update when its source is ignored and persists the change", async () => {
  const gemUpdate: UpdateView = {
    package: "rake",
    provider: "gem",
    name: "rake",
    version: "13.0.6",
    available: "13.2.1",
    currentReleased: null,
    availableReleased: null,
    category: "ecosystem",
  };
  invokeMap.load_view_settings = () => ({
    groupMode: "flat",
    providerFilter: [],
    collapsedProviders: [],
    ignoredProviders: [],
  });
  invokeMap.save_view_settings = (args?: Record<string, unknown>) => args?.view;
  invokeMap.check_updates = (): CheckView => ({
    updates: [SAMPLE_UPDATES[0]!, gemUpdate],
    skipped: [],
    upToDate: [],
    errors: [],
    leftovers: [],
    unmanaged: [],
    syncError: null,
    checkId: 32,
    wslPending: false,
  });

  mountApp();
  await flush();

  click(byText(host, "button", "Select all"));
  await flush();
  expect(byText(host, "button", "Update 2")).toBeTruthy();

  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();
  const gemCheckbox = [
    ...host.querySelectorAll<HTMLInputElement>(".ignored-source-row input"),
  ].find((input) => input.closest(".ignored-source-row")?.textContent?.includes("gem"));
  click(gemCheckbox);
  await flush();
  const savedView = mocks.invoke.mock.calls.findLast(([cmd]) => cmd === "save_view_settings")?.[1]
    ?.view as { ignoredProviders: string[] };
  expect(savedView.ignoredProviders).toEqual(["gem"]);
  click(byText(host, "button.nav-item", "Updates"));
  await flush();
  expect(byText(host, "button", "Update 1")).toBeTruthy();
});

it("applies a persisted provider filter across tabs and persists clearing it", async () => {
  invokeMap.load_view_settings = () => ({
    groupMode: "flat",
    providerFilter: ["npm"],
    collapsedProviders: [],
    ignoredProviders: [],
  });
  invokeMap.save_view_settings = (args?: Record<string, unknown>) => args?.view;

  mountApp();
  await flush();

  expect(host.textContent).toContain("typescript");
  expect(host.querySelectorAll(".item-row").length).toBe(1);
  expect(host.textContent).toContain("1/2 shown");
  expect(host.querySelector('button[aria-label="Filter by provider"]')?.className).toContain(
    "active",
  );

  // Switching tabs keeps the saved filter active.
  click(byText(host, "button.nav-item", "System"));
  await flush();
  expect(host.textContent).toContain("No items match the current filter");
  click(byText(host, "button.nav-item", "Updates"));
  await flush();
  expect(host.querySelectorAll(".item-row").length).toBe(1);

  // Clearing persists the empty filter.
  click(host.querySelector('button[aria-label="Filter by provider"]'));
  await flush();
  click(byText(host, ".filter-option", "All providers"));
  await flush();
  expect(host.textContent).toContain("Zed");
  const saveCall = mocks.invoke.mock.calls.findLast(([cmd]) => cmd === "save_view_settings");
  const savedView = saveCall?.[1]?.view as { providerFilter: string[] };
  expect(savedView.providerFilter).toEqual([]);
});

it("saves close-to-tray and minimize-to-tray preferences from Settings", async () => {
  invokeMap.get_window_settings = () => ({ closeToTray: false, minimizeToTray: false });
  const saveWindowSettings = vi.fn((args?: Record<string, unknown>) => args?.settings);
  invokeMap.save_window_settings = saveWindowSettings;

  mountApp();
  await flush();
  click(host.querySelector('button[aria-label="Settings"]'));
  await flush();

  const closeToggle = byText(host, "label", "Close to tray")?.querySelector("input");
  const minimizeToggle = byText(host, "label", "Minimize to tray")?.querySelector("input");
  expect(closeToggle).toBeTruthy();
  expect(minimizeToggle).toBeTruthy();
  expect((closeToggle as HTMLInputElement).checked).toBe(false);

  click(closeToggle);
  await flush();
  expect(saveWindowSettings).toHaveBeenLastCalledWith(
    expect.objectContaining({ settings: { closeToTray: true, minimizeToTray: false } }),
  );

  click(minimizeToggle);
  await flush();
  expect(saveWindowSettings).toHaveBeenLastCalledWith(
    expect.objectContaining({ settings: { closeToTray: true, minimizeToTray: true } }),
  );
  expect((minimizeToggle as HTMLInputElement).checked).toBe(true);
});
