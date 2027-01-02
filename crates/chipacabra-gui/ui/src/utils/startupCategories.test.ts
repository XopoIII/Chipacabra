import { beforeEach, expect, it } from "vitest";
import { resetI18nForTests } from "../i18n";
import type { StartupEntry } from "../types";
import {
  startupCategoryLabel,
  startupCategoryOf,
  startupScopeLabel,
  startupSourceChipClass,
  startupSourceLabel,
  startupStateLabel,
  startupTriggerLabel,
} from "./startupCategories";

function makeEntry(overrides: Partial<StartupEntry> = {}): StartupEntry {
  return {
    id: "id",
    name: "Demo",
    source: "registryRun",
    scope: "user",
    trigger: "login",
    state: "enabled",
    advanced: false,
    system: false,
    hidden: false,
    orphaned: false,
    program: "C:\\Apps\\demo.exe",
    command: "C:\\Apps\\demo.exe",
    detail: "",
    location: "HKCU\\Run\\Demo",
    publisher: null,
    live: null,
    running: null,
    canToggle: true,
    canStop: false,
    canStart: false,
    canDelete: true,
    ...overrides,
  };
}

beforeEach(() => {
  resetI18nForTests("en-US");
});

it("classifies startup entries into apps, tasks/scripts, services and extensions", () => {
  expect(startupCategoryOf(makeEntry({ source: "registryRun" }))).toBe("apps");
  expect(startupCategoryOf(makeEntry({ source: "startupFolder" }))).toBe("apps");
  expect(startupCategoryOf(makeEntry({ source: "xdgAutostart" }))).toBe("apps");
  expect(startupCategoryOf(makeEntry({ source: "loginItem" }))).toBe("apps");
  expect(startupCategoryOf(makeEntry({ source: "launchAgent", program: null, command: "" }))).toBe(
    "apps",
  );

  expect(startupCategoryOf(makeEntry({ source: "scheduledTask" }))).toBe("tasks");
  expect(startupCategoryOf(makeEntry({ source: "cron" }))).toBe("tasks");
  expect(startupCategoryOf(makeEntry({ source: "shellProfile" }))).toBe("tasks");
  expect(startupCategoryOf(makeEntry({ source: "systemdUnit", trigger: "periodic" }))).toBe(
    "tasks",
  );
  expect(
    startupCategoryOf(makeEntry({ source: "registryRun", program: "C:\\scripts\\boot.ps1" })),
  ).toBe("tasks");
  expect(
    startupCategoryOf(makeEntry({ source: "startupFolder", program: "C:\\scripts\\init.bat" })),
  ).toBe("tasks");

  expect(startupCategoryOf(makeEntry({ source: "service" }))).toBe("services");
  expect(startupCategoryOf(makeEntry({ source: "driver" }))).toBe("services");
  expect(startupCategoryOf(makeEntry({ source: "launchDaemon" }))).toBe("services");
  expect(startupCategoryOf(makeEntry({ source: "systemExtension" }))).toBe("services");
  expect(startupCategoryOf(makeEntry({ source: "systemdUnit", trigger: "boot" }))).toBe("services");

  expect(startupCategoryOf(makeEntry({ source: "winlogon" }))).toBe("extensions");
  expect(startupCategoryOf(makeEntry({ source: "activeSetup" }))).toBe("extensions");
  expect(startupCategoryOf(makeEntry({ source: "wmiSubscription" }))).toBe("extensions");
  expect(startupCategoryOf(makeEntry({ source: "shellExtension" }))).toBe("extensions");
  expect(startupCategoryOf(makeEntry({ source: "other" }))).toBe("extensions");
});

it("assigns source chip classes and localized labels with raw fallbacks", () => {
  expect(startupSourceChipClass(makeEntry({ source: "registryRun" }))).toBe("chip accent");
  expect(startupSourceChipClass(makeEntry({ source: "scheduledTask" }))).toBe("chip fam-ecosystem");
  expect(startupSourceChipClass(makeEntry({ source: "service" }))).toBe("chip fam-system");
  expect(startupSourceChipClass(makeEntry({ source: "driver" }))).toBe("chip fam-driver");
  expect(startupSourceChipClass(makeEntry({ source: "shellExtension" }))).toBe("chip warn");

  expect(startupSourceLabel("registryRun")).toBe("Registry Run");
  expect(startupSourceLabel("customSource")).toBe("customSource");
  expect(startupStateLabel("enabled")).toBe("enabled");
  expect(startupStateLabel("customState")).toBe("customState");
  expect(startupTriggerLabel("periodic")).toBe("scheduled");
  expect(startupTriggerLabel("customTrigger")).toBe("customTrigger");
  expect(startupScopeLabel("machine")).toBe("system");
  expect(startupScopeLabel("customScope")).toBe("customScope");
  expect(startupCategoryLabel("tasks")).toBe("Tasks & scripts");
});
