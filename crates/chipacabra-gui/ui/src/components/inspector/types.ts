import type {
  Activity,
  BlockerView,
  LeftoverView,
  LinkedStartupApp,
  ProfileRule,
  StartupEntry,
  UnmanagedView,
  UpToDateView,
  UpdateView,
} from "../../types";

export type ResolvedInspector =
  | { kind: "update"; item: UpdateView }
  | { kind: "skipped"; item: UpdateView }
  | { kind: "upToDate"; item: UpToDateView }
  | { kind: "unmanaged"; item: UnmanagedView }
  | { kind: "leftover"; item: LeftoverView }
  | { kind: "startup"; item: StartupEntry }
  | { kind: "activity"; item: Activity }
  | null;

export type CopyController = {
  copiedKey: () => string | null;
  copyValue: (id: string, value: string) => void;
};

export type InspectorProps = {
  resolved: ResolvedInspector;
  openMobile: boolean;
  onCloseMobile: () => void;
  busy: boolean;
  blockers: BlockerView[];
  onCloseBlockers: (update: UpdateView) => void;
  uninstallBlocked?: boolean;
  cleanBlocked?: boolean;
  learning: string | null;
  updatesCount: number;
  upToDateCount: number;
  unmanagedCount: number;
  leftoversCount: number;
  leftoverBytes: number;
  providers: Array<[string, number]>;
  onInstallOne: (update: UpdateView) => void;
  onSkip: (update: UpdateView) => void;
  onRestoreSkipped: (update: UpdateView) => void;
  onUninstallKey: (key: string, name: string) => void;
  onFindSource: (name: string) => void;
  onRemoveRule: (rule: ProfileRule) => void;
  onCleanLeftover: (item: LeftoverView) => void;
  startupBusyId?: string | null;
  startupError?: string | null;
  startupLinkedApp?: (entry: StartupEntry) => LinkedStartupApp | null;
  onStartupAction?: (entry: StartupEntry, action: "stop" | "start" | "disable" | "enable") => void;
  onStartupDelete?: (entry: StartupEntry) => void;
  onStartupOpenApp?: (linked: LinkedStartupApp) => void;
  onRevealPath: (path: string) => void;
  onOpenUrl: (url: string) => void;
};
