export type SelfUpdateInfo = {
  currentVersion: string;
  version: string;
  notes: string | null;
  date: string | null;
};

export type SelfUpdateSource = "app" | "cli";

export type SelfUpdateStage = "downloading" | "installing";

export type SelfUpdateProgress = {
  downloaded: number;
  total: number | null;
  source?: SelfUpdateSource;
  stage?: SelfUpdateStage;
};

export type FullUpdateOutcome = {
  cliUpdated: boolean;
  guiUpdated: boolean;
  restarted: boolean;
};

export type CliUpdateInfo = {
  currentVersion: string;
  version: string;
  path: string;
};
