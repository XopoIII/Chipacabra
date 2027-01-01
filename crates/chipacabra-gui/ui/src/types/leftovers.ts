import type { TextMessage } from "./common";

export type LeftoverKind =
  | "orphanedApp"
  | "brokenShortcut"
  | "wslResidualConfig"
  | "wslOrphanedPackage"
  | "linuxResidualConfig"
  | "linuxOrphanedPackage"
  | "orphanedAutostart"
  | "orphanedData"
  | "orphanedAssociation";

export type LeftoverView = {
  id: string;
  kind: LeftoverKind;
  name: string;
  detail: string;
  path?: string | null;
  reason?: string | null;
  sizeBytes?: number | null;
  risk?: string | null;
  detailMessage?: TextMessage;
  reasonMessage?: TextMessage;
};

export type MaintenancePath = {
  path: string;
  sizeBytes: number;
};

export type MaintenanceAction = {
  id: string;
  provider: string;
  target?: string | null;
  kind: string;
  titleKey: string;
  descriptionKey: string;
  command: string | null;
  paths: string[];
  pathDetails?: MaintenancePath[];
  sizeBytes: number | null;
  requiresAdmin: boolean;
};

export type MaintenanceOutcome = {
  provider: string;
  actionId: string;
  removedItems: number;
  freedBytes: number | null;
  output: string | null;
  warnings: string[];
  cancelled?: boolean;
};

export type CleanupProgress = {
  kind: "maintenance" | "leftovers" | string;
  label: string;
  provider?: string | null;
  actionId?: string | null;
  current?: string | null;
  done: number;
  total: number | null;
  bytes?: number | null;
  cancellable: boolean;
};

export type LeftoverBatchResult = {
  id: string;
  name: string;
  ok: boolean;
  summary?: LeftoverSummary | null;
  error?: string | null;
};

export type LeftoverBatchSummary = {
  results: LeftoverBatchResult[];
  cancelled: boolean;
};

export type QuarantineEntry = {
  id: string;
  createdAt: number;
  label: string;
  items: unknown[];
};

export type UndoReport = {
  id: string;
  restoredPaths: string[];
  restoredRegistryKeys: string[];
  warnings: string[];
};

export type LeftoverSummary = {
  name: string;
  removed: string[];
  notes?: string[];
  warnings: string[];
  logPath?: string | null;
};

export type UnmanagedView = {
  key?: string;
  name: string;
  reason: string;
  reasonMessage?: TextMessage;
  version?: string | null;
  publisher?: string | null;
  installPath?: string | null;
  bundleId?: string | null;
  uninstallable?: boolean;
  icon?: string | null;
};

export type LeftoverItem = {
  id: string;
  path: string | null;
  kind: string;
  label: string;
  labelMessage?: TextMessage;
  size: number;
  risky: boolean;
  enabled: boolean;
  requiresAdmin: boolean;
  note: string | null;
  noteMessage?: TextMessage;
};

export type UninstallPlan = {
  name: string;
  bundleId: string | null;
  bundlePath: string | null;
  method: string;
  methodMessage?: TextMessage;
  command: string | null;
  items: LeftoverItem[];
  adminRequired: boolean;
  notes: string[];
  noteMessages?: TextMessage[];
  autoCleanup?: boolean;
};

export type UninstallSummary = {
  key: string;
  name: string;
  command: string | null;
  removedPaths: string[];
  removedRegistryKeys: string[];
  forgottenReceipts?: string[];
  stoppedServices?: string[];
  resetPermissions?: boolean;
  keptPaths: string[];
  warnings: string[];
  logPath?: string | null;
};
