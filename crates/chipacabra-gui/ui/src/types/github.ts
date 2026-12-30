export type GithubStatus = {
  authenticated: boolean;
  login?: string | null;
  source?: string | null;
  rateLimit?: number | null;
  remaining?: number | null;
  resetAt?: number | null;
  error?: string | null;
};

export type DeviceLogin = {
  userCode: string;
  verificationUri: string;
  expiresIn: number;
  interval: number;
};

export type SyncInfo = {
  gistId?: string | null;
  lastSync?: {
    at: number;
    added: number;
    updated: number;
    removed: number;
    rules: number;
  } | null;
};

export type GistSyncReport = {
  gistId: string;
  created: boolean;
  added: number;
  updated: number;
  removed: number;
  rules: number;
};

export type SyncConflict = {
  name: string;
  provider: string;
  distro?: string | null;
  detail: string;
};

export type ConflictSide = "local" | "remote";

export type ConflictResolution = {
  name: string;
  provider: string;
  distro?: string | null;
  side: ConflictSide;
};

export type SyncOutcome = {
  gistId?: string | null;
  report?: GistSyncReport;
  conflicts?: SyncConflict[];
};

export type ConflictPick = {
  conflict: SyncConflict;
  side: ConflictSide;
};

export type GistSummary = {
  id: string;
  description?: string | null;
  updatedAt?: string | null;
};
