import type { TextMessage } from "../i18n";

export type { TextMessage } from "../i18n";

/** A plain string or a structured backend message translated by the UI. */
export type LocalizedText = string | TextMessage;

export type ThemeMode = "system" | "dark" | "light";

export type TextSize = "standard" | "large" | "extra-large";

export type IconColor = "auto" | "mint" | "coral" | "blue";

export type NavTab =
  | "updates"
  | "system"
  | "apps"
  | "startup"
  | "cleanup"
  | "activity"
  | "settings";

/** Whether an update targets an application or the operating system. */
export type UpdateOrigin = "application" | "system";

export type AppsSubTab = "all" | "upToDate" | "wsl" | "unmanaged";

export type GroupMode = "flat" | "provider";

export type UpdateCategory = "application" | "ecosystem" | "system";

export type ViewSettings = {
  groupMode: GroupMode;
  providerFilter: string[];
  collapsedProviders: string[];
  ignoredProviders: string[];
  activeTab: NavTab;
};

export type WindowSettings = {
  closeToTray: boolean;
  minimizeToTray: boolean;
};

export type Phase = "checking" | "ready" | "installing";

export type DeepLink =
  | { action: "check" }
  | { action: "update"; provider: string; package: string };

export type ActiveOperation = {
  id: string;
  kind: string;
  label: string;
  keys: string[];
  identities: string[];
  paths: string[];
  providers: string[];
  global: boolean;
};
