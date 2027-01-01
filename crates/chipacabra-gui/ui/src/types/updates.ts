import type { LocalizedText, TextMessage, UpdateCategory, UpdateOrigin } from "./common";
import type { LeftoverView, UnmanagedView } from "./leftovers";

export type UpgradePlanView = {
  command?: string | null;
  mechanism: TextMessage;
  verification: TextMessage[];
  requiresAdmin: boolean;
};

export type VersionEvidence = {
  installedVersion: string | null;
  installedSource: string | null;
  offeredVersion: string;
  offeredSource: string;
};

export type ProfileRule = {
  name: string;
  provider: string;
  id: string;
  distro?: string | null;
};

export type UpdateView = {
  package: string;
  provider: string;
  source?: string | null;
  name: string;
  publisher?: string | null;
  version: string | null;
  available: string;
  currentReleased: string | null;
  availableReleased: string | null;
  releaseNotes?: string | null;
  releaseUrl?: string | null;
  requiredBy?: string[];
  icon?: string | null;
  wslDistro?: string | null;
  manager?: string | null;
  target?: string | null;
  installPath?: string | null;
  executablePath?: string | null;
  bundleId?: string | null;
  installSource?: string | null;
  installerVersion?: string | null;
  executableVersion?: string | null;
  versionEvidence?: VersionEvidence;
  origin?: UpdateOrigin;
  category?: UpdateCategory;
  devel?: boolean;
  installDate?: string | null;
  lastUpdated?: number | null;
  plan?: UpgradePlanView;
  profileRule?: ProfileRule | null;
};

export type UpdateSortMode =
  | "default"
  | "name"
  | "installed"
  | "available"
  | "provider"
  | "installDate"
  | "lastUpdated";

export type UpToDateView = {
  key?: string;
  name: string;
  publisher?: string | null;
  version: string | null;
  provider: string;
  category?: UpdateCategory;
  source?: string | null;
  icon?: string | null;
  installPath?: string | null;
  executablePath?: string | null;
  bundleId?: string | null;
  installSource?: string | null;
  versionSource?: string | null;
  newerThanSource?: string | null;
  profileRule?: ProfileRule | null;
};

export type WslAppView = {
  key: string;
  name: string;
  package: string;
  distro: string;
  manager: string;
  category?: UpdateCategory;
  target?: string | null;
  version: string | null;
  available?: string | null;
};

export type WslGroup = {
  distro: string;
  updates: UpdateView[];
};

export type ProviderGroup = {
  provider: string;
  updates: UpdateView[];
};

export type CheckView = {
  updates: UpdateView[];
  skipped?: UpdateView[];
  upToDate?: UpToDateView[];
  errors: LocalizedText[];
  leftovers?: LeftoverView[];
  unmanaged?: UnmanagedView[];
  wslApps?: WslAppView[];
  syncError?: string | TextMessage | null;
  checkId?: number;
  wslPending?: boolean;
  /** Marks an independently cached system-update view when hydrating. */
  section?: "system";
  /** Marks views restored from disk that are being refreshed in the background. */
  stale?: boolean;
};

export type SectionStatus = "loading" | "ready";

export type CheckProgress = {
  label: string;
  percent: number;
  message?: TextMessage;
};

export type WslCheckProgress = CheckProgress & {
  checkId: number;
};

export type InspectorTarget =
  | { kind: "update"; key: string }
  | { kind: "skipped"; key: string }
  | { kind: "upToDate"; key: string }
  | { kind: "unmanaged"; name: string }
  | { kind: "leftover"; id: string }
  | { kind: "startup"; id: string }
  | { kind: "activity"; id: number };
