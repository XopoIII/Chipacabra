import { t } from "../i18n";
import type { StartupEntry } from "../types";

export type StartupCategory = "apps" | "tasks" | "services" | "extensions";
export type StartupSubTab = "all" | StartupCategory;

export const STARTUP_CATEGORIES: readonly StartupCategory[] = [
  "apps",
  "tasks",
  "services",
  "extensions",
];

const SCRIPT_EXTENSIONS = [
  ".bat",
  ".cmd",
  ".ps1",
  ".vbs",
  ".vbe",
  ".js",
  ".jse",
  ".wsf",
  ".sh",
  ".bash",
  ".zsh",
  ".py",
  ".pyw",
];

const SERVICE_SOURCES = new Set(["service", "driver", "launchDaemon", "systemExtension"]);
const TASK_SOURCES = new Set(["scheduledTask", "cron", "shellProfile"]);
const EXTENSION_SOURCES = new Set([
  "winlogon",
  "activeSetup",
  "wmiSubscription",
  "imageHijack",
  "appInit",
  "shellExtension",
  "other",
]);

function isScriptProgram(entry: StartupEntry): boolean {
  const target = (entry.program || entry.command).trim().toLowerCase();
  if (!target) return false;
  return SCRIPT_EXTENSIONS.some((ext) => target.endsWith(ext));
}

export function startupCategoryOf(entry: StartupEntry): StartupCategory {
  if (EXTENSION_SOURCES.has(entry.source)) return "extensions";
  if (SERVICE_SOURCES.has(entry.source)) return "services";
  if (entry.source === "systemdUnit") {
    return entry.trigger === "periodic" ? "tasks" : "services";
  }
  if (TASK_SOURCES.has(entry.source) || isScriptProgram(entry)) return "tasks";
  return "apps";
}

export function startupSourceChipClass(entry: StartupEntry): string {
  if (entry.source === "driver") return "chip fam-driver";
  const category = startupCategoryOf(entry);
  if (category === "apps") return "chip accent";
  if (category === "tasks") return "chip fam-ecosystem";
  if (category === "services") return "chip fam-system";
  return "chip warn";
}

const SOURCE_KEYS: Record<string, string> = {
  registryRun: "startup.source.registryRun",
  registryRunOnce: "startup.source.registryRunOnce",
  startupFolder: "startup.source.startupFolder",
  scheduledTask: "startup.source.scheduledTask",
  service: "startup.source.service",
  driver: "startup.source.driver",
  winlogon: "startup.source.winlogon",
  activeSetup: "startup.source.activeSetup",
  wmiSubscription: "startup.source.wmiSubscription",
  imageHijack: "startup.source.imageHijack",
  appInit: "startup.source.appInit",
  shellExtension: "startup.source.shellExtension",
  launchAgent: "startup.source.launchAgent",
  launchDaemon: "startup.source.launchDaemon",
  loginItem: "startup.source.loginItem",
  systemExtension: "startup.source.systemExtension",
  systemdUnit: "startup.source.systemdUnit",
  xdgAutostart: "startup.source.xdgAutostart",
  cron: "startup.source.cron",
  shellProfile: "startup.source.shellProfile",
  other: "startup.source.other",
};

const STATE_KEYS: Record<string, string> = {
  enabled: "startup.state.enabled",
  disabled: "startup.state.disabled",
  unknown: "startup.state.unknown",
};

const TRIGGER_KEYS: Record<string, string> = {
  boot: "startup.trigger.boot",
  login: "startup.trigger.login",
  shell: "startup.trigger.shell",
  periodic: "startup.trigger.periodic",
  onDemand: "startup.trigger.onDemand",
  unknown: "startup.trigger.unknown",
};

const SCOPE_KEYS: Record<string, string> = {
  user: "startup.scope.user",
  machine: "startup.scope.machine",
};

export function startupSourceLabel(source: string): string {
  const key = SOURCE_KEYS[source];
  return key ? t(key as "startup.source.other") : source;
}

export function startupStateLabel(state: string): string {
  const key = STATE_KEYS[state];
  return key ? t(key as "startup.state.unknown") : state;
}

export function startupTriggerLabel(trigger: string): string {
  const key = TRIGGER_KEYS[trigger];
  return key ? t(key as "startup.trigger.unknown") : trigger;
}

export function startupScopeLabel(scope: string): string {
  const key = SCOPE_KEYS[scope];
  return key ? t(key as "startup.scope.user") : scope;
}

export function startupCategoryLabel(category: StartupSubTab): string {
  return t(`startup.tab.${category}` as "startup.tab.all");
}
