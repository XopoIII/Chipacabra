import type { LocalizedText, TextMessage } from "./common";

export type HistoryEntry = {
  timestamp: number;
  action: string;
  name: string;
  package?: string | null;
  ok: boolean;
  detail: string;
  detailMessage?: TextMessage;
};

export type Activity = {
  id: number;
  name: string;
  ok: boolean;
  detail: LocalizedText;
  tooltip: LocalizedText;
  timestamp?: number;
  /** Original history row used to re-render its text when the language changes. */
  history?: HistoryEntry;
};

export type DoctorCheck = {
  id: string;
  label: string;
  labelMessage?: TextMessage;
  status: string;
  detail: string;
  detailMessage?: TextMessage;
};

export type DoctorFixReport = {
  fixed: string[];
  fixedMessages?: TextMessage[];
  manual: string[];
  manualMessages?: TextMessage[];
  failed: string[];
  failedMessages?: TextMessage[];
  shouldRecheck: boolean;
  openSettings: boolean;
  checks: DoctorCheck[];
};
