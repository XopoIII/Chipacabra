import type { TextMessage } from "./common";

export type StartupEntry = {
  id: string;
  name: string;
  source: string;
  scope: "user" | "machine";
  trigger: string;
  state: "enabled" | "disabled" | "unknown";
  advanced: boolean;
  system: boolean;
  hidden: boolean;
  orphaned: boolean;
  program: string | null;
  command: string;
  detail: string;
  location: string;
  publisher: string | null;
  live: string | null;
  running: boolean | null;
  canToggle: boolean;
  canStop: boolean;
  canStart: boolean;
  canDelete: boolean;
};

export type StartupReport = {
  entries: StartupEntry[];
  warnings: string[];
  warningMessages?: TextMessage[];
  detailed: boolean;
};

export type LinkedStartupApp = {
  kind: "upToDate" | "unmanaged";
  key: string;
  name: string;
  installPath: string | null;
};

export type StartupDeleteDialogState = {
  entry: StartupEntry;
  linkedApp: LinkedStartupApp | null;
};
