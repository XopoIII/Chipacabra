export type AurHelpersView = {
  installed: string[];
  saved: string | null;
  selected: string | null;
};

export type AurSessionStart = {
  operationId: string;
  helper: string;
  display: string;
  packages: string[];
  all: boolean;
};

export type AurOutcomeKind = "updated" | "pending" | "failed" | "cancelled";

export type AurOutcome = {
  package: string;
  name: string;
  from: string | null;
  to: string;
  kind: AurOutcomeKind;
};

export type AurSessionSummary = {
  helper: string;
  all: boolean;
  outcomes: AurOutcome[];
  logPath: string | null;
};
