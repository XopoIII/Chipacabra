import type {
  AppsSubTab,
  InspectorTarget,
  UnmanagedView,
  UpToDateView,
  WslAppView,
} from "../../types";

export const APP_LIST_PAGE_SIZE = 80;

export type AppsViewProps = {
  loading?: boolean;
  subTab: AppsSubTab;
  onSubTabChange: (tab: AppsSubTab) => void;
  upToDate: UpToDateView[];
  unmanaged: UnmanagedView[];
  wslApps: WslAppView[];
  totalUpToDate: number;
  totalWsl: number;
  totalUnmanaged: number;
  inspectorTarget: InspectorTarget | null;
  selectedKeys: Set<string>;
  allSelected: boolean;
  onToggleAppCheck: (app: UpToDateView) => void;
  onToggleAllApps: () => void;
  onFocusUpToDate: (app: UpToDateView) => void;
};

export type AppsDockProps = {
  subTab: AppsSubTab;
  providerFilter: Set<string>;
  query: string;
  wslApps: WslAppView[];
  unmanaged: UnmanagedView[];
  inspectorTarget: InspectorTarget | null;
  learning: string | null;
  busy: boolean;
  selectedKeys: Set<string>;
  allWslSelected: boolean;
  onToggleWslApp: (app: WslAppView) => void;
  onToggleAllWslApps: () => void;
  onFocusUnmanaged: (app: UnmanagedView) => void;
  onFindSource: (name: string) => void;
  onUninstallUnmanaged: (app: UnmanagedView) => void;
};

export type DockState = {
  subTab: AppsSubTab;
  needle: string;
  wslVisible: boolean;
  unmanagedVisible: boolean;
};
