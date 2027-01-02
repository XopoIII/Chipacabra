import type { UninstallPlan, UninstallSummary } from "./leftovers";

export type InstallProgress = {
  done: number;
  total: number;
  name: string;
  package: string;
  key: string;
};

export type InstallStageEvent = {
  done: number;
  total: number;
  name: string;
  package: string;
  key: string;
  stage: string;
  downloaded: number | null;
  totalBytes: number | null;
  bytesPerSecond: number | null;
  detail?: string | null;
};

export type BlockerView = {
  name: string;
  pid: number;
};

export type InstallResult = {
  package: string;
  name: string;
  key: string;
  ok: boolean;
  error: string | null;
  blockers?: BlockerView[];
  elapsedMs?: number;
};

export type BatchPlanItem = {
  key: string;
  plan: UninstallPlan;
};

export type BatchUninstallSelection = {
  key: string;
  selected: string[];
};

export type UninstallBatchProgress = {
  done: number;
  total: number;
  key: string;
  name: string;
  package: string;
};

export type UninstallBatchResult = {
  key: string;
  name: string;
  ok: boolean;
  error: string | null;
  summary: UninstallSummary | null;
};

export type UninstallBatchSummary = {
  succeeded: number;
  failed: number;
  logPath: string | null;
};

export type BlockedUpdate = {
  key: string;
  name: string;
  blockers: BlockerView[];
  closeError: string | null;
};

export type FailedUpdate = {
  key: string;
  name: string;
  error: string;
};

export type TouchIdStatus = {
  available: boolean;
  enabled: boolean;
  hasFullDiskAccess?: boolean;
  terminalCommand?: string | null;
};

export type InstallSummary = {
  succeeded: number;
  failed: number;
  logPath: string | null;
  cancelled?: boolean;
};

export type ActiveInstallSnapshot = {
  progress: InstallProgress;
  stage: InstallStageEvent | null;
  logPath: string | null;
};

export type InstallBatchFinished = {
  succeeded: number;
  failed: number;
  logPath: string | null;
};

export type Uninstalling = { key: string; name: string };
