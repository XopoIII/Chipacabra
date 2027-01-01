import type { UpdateView, UpToDateView, UpgradePlanView } from "./updates";

export type SourceCandidate = {
  fullName: string;
  description?: string | null;
  stars: number;
  score?: number | null;
  confidenceLevel?: string | null;
  language?: string | null;
  pushedAt?: string | null;
  archived: boolean;
  fork: boolean;
  htmlUrl?: string | null;
};

export type RepoPreview = {
  fullName: string;
  description?: string | null;
  stars: number;
  htmlUrl?: string | null;
  language?: string | null;
  pushedAt?: string | null;
  archived: boolean;
  fork: boolean;
  latestTag?: string | null;
  latestReleased?: string | null;
  compatibleAssets: string[];
  selectedAsset?: string | null;
  warning?: string | null;
};

export type LearnAppResult = {
  repo: string;
  update: UpdateView | null;
  skipped?: UpdateView | null;
  upToDate?: UpToDateView | null;
  checkError?: string | null;
};

export type PackageCandidate = {
  name: string;
  id: string;
  version?: string | null;
  source: string;
};

export type SourcePreview = {
  provider: string;
  id: string;
  existing: boolean;
  existingRuleId?: string | null;
  confidence?: number | null;
  confidenceLevel?: string | null;
  confidenceSource: string;
  installedVersion?: string | null;
  offeredVersion?: string | null;
  installedNewerThanOffered?: boolean;
  repo?: RepoPreview | null;
  plan: UpgradePlanView;
};

export type SourceDialogState = {
  open: boolean;
  name: string;
  candidates: SourceCandidate[];
  packages: PackageCandidate[];
  selected: string | null;
  selectedPackage: string | null;
  manualUrl: string;
  asset: string;
  preview: SourcePreview | null;
  error: string | null;
};
