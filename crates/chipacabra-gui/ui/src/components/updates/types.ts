import type {
  CheckProgress,
  GroupMode,
  InspectorTarget,
  Phase,
  ProviderGroup,
  Uninstalling,
  UpdateSortMode,
  UpdateView,
  WslGroup,
} from "../../types";

export type UpdatesViewProps = {
  phase: Phase;
  loading: boolean;
  checkProgress: CheckProgress;
  checkStages: CheckProgress[];
  wslChecking: boolean;
  updates: UpdateView[];
  systemMode?: boolean;
  hostFiltered: UpdateView[];
  ignoredUpdates: UpdateView[];
  ignoredOpen: boolean;
  onToggleIgnored: () => void;
  providerFilterActive: boolean;
  onClearProviderFilter: () => void;
  providerGroups: ProviderGroup[];
  groupMode: GroupMode;
  collapsedProviders: Set<string>;
  onToggleProviderGroup: (provider: string) => void;
  wslGroups: WslGroup[];
  expandedDistros: Set<string>;
  onToggleDistro: (distro: string) => void;
  onInstallWslGroup: (group: WslGroup) => void;
  onUninstallWslGroup: (group: WslGroup) => void;
  skipped: UpdateView[];
  skippedOpen: boolean;
  onToggleSkipped: () => void;
  selected: Set<string>;
  inspectorTarget: InspectorTarget | null;
  uninstalling: Uninstalling | null;
  skippingKey: string | null;
  restoringKey: string | null;
  busy: boolean;
  allVisibleSelected: boolean;
  query: string;
  checkError: string | null;
  providerErrorCount: number;
  onRetryCheck: () => void;
  onToggleCheck: (update: UpdateView) => void;
  onToggleAllVisible: () => void;
  onFocusUpdate: (update: UpdateView) => void;
  onFocusSkipped: (update: UpdateView) => void;
  onQuickUpdate: (update: UpdateView) => void;
  onSkip: (update: UpdateView) => void;
  onRestoreSkipped: (update: UpdateView) => void;
  onInstallAllAur?: () => void;
  sortMode: UpdateSortMode;
  onSortChange: (mode: UpdateSortMode) => void;
};
