import { createSignal } from "solid-js";
import type { AurConfirmState } from "../components/AurDialogs";
import { message as uiMessage } from "../i18n";
import type {
  ActiveOperation,
  Activity,
  AppsSubTab,
  AurSessionStart,
  BatchPlanItem,
  BlockerView,
  BlockedUpdate,
  CheckProgress,
  CleanupProgress,
  CliUpdateInfo,
  DeepLink,
  DeviceLogin,
  DoctorCheck,
  DoctorFixReport,
  FailedUpdate,
  GistSummary,
  GithubStatus,
  GroupMode,
  InspectorTarget,
  InstallProgress,
  InstallStageEvent,
  LocalizedText,
  NavTab,
  Phase,
  QuarantineEntry,
  SelfUpdateInfo,
  StartupDeleteDialogState,
  StartupReport,
  SelfUpdateProgress,
  SourceDialogState,
  SyncConflict,
  SyncInfo,
  TextSize,
  ThemeMode,
  IconColor,
  TouchIdStatus,
  UninstallBatchProgress,
  UninstallPlan,
  Uninstalling,
  UnmanagedView,
  UpToDateView,
  UpdateSortMode,
  UpdateView,
  ConflictResolution,
  LeftoverView,
  WslAppView,
} from "../types";
import {
  CLOSED_SOURCE_DIALOG,
  applyTextSize,
  applyTheme,
  readStoredIconColor,
  readStoredTextSize,
  readStoredTheme,
} from "../utils";

export type AurConfirmPending = AurConfirmState & {
  keys: string[];
  regularKeys: string[];
};

export type AppRefs = {
  activeCheck: number;
  nextActivityId: number;
  lastStageMarker: string | null;
  installInFlight: boolean;
  blockerRequest: number;
};

/** Non-reactive mutable bookkeeping for long-lived async operations. */
function createRefs(): AppRefs {
  return {
    activeCheck: 0,
    nextActivityId: 1,
    lastStageMarker: null,
    installInFlight: false,
    blockerRequest: 0,
  };
}

function createShellSignals() {
  const initialTheme = readStoredTheme();
  const theme = createSignal<ThemeMode>(initialTheme);
  applyTheme(initialTheme);
  const initialTextSize = readStoredTextSize();
  const textSize = createSignal<TextSize>(initialTextSize);
  applyTextSize(initialTextSize);
  return {
    theme,
    textSize,
    iconColor: createSignal<IconColor>(readStoredIconColor()),
    activeTab: createSignal<NavTab>("updates"),
    appsSubTab: createSignal<AppsSubTab>("all"),
    groupMode: createSignal<GroupMode>("flat"),
    collapsedProviders: createSignal<Set<string>>(new Set()),
    providerFilter: createSignal<Set<string>>(new Set()),
    ignoredProviders: createSignal<Set<string>>(new Set()),
    closeToTray: createSignal(false),
    minimizeToTray: createSignal(false),
    updates: createSignal<UpdateView[]>([]),
    skipped: createSignal<UpdateView[]>([]),
    upToDate: createSignal<UpToDateView[]>([]),
    unmanaged: createSignal<UnmanagedView[]>([]),
    wslApps: createSignal<WslAppView[]>([]),
    leftovers: createSignal<LeftoverView[]>([]),
    errors: createSignal<LocalizedText[]>([]),
    appErrors: createSignal<LocalizedText[]>([]),
    systemErrors: createSignal<LocalizedText[]>([]),
    selected: createSignal<Set<string>>(new Set()),
    inspectorTarget: createSignal<InspectorTarget | null>(null),
    inspectorMobileOpen: createSignal(false),
    query: createSignal(""),
    filterOpen: createSignal(false),
    sortMode: createSignal<UpdateSortMode>("default"),
  };
}

function createOperationSignals() {
  return {
    activeOperations: createSignal<ActiveOperation[]>([]),
    phase: createSignal<Phase>("checking"),
    updatesStatus: createSignal<"loading" | "ready">("loading"),
    systemStatus: createSignal<"loading" | "ready">("loading"),
    checkFromCacheStale: createSignal(false),
    checkProgress: createSignal<CheckProgress>({
      label: "Preparing check",
      percent: 0,
      message: uiMessage("progress.preparingCheck"),
    }),
    checkStages: createSignal<CheckProgress[]>([]),
    systemProgress: createSignal<CheckProgress>({
      label: "Checking system updates",
      percent: 0,
      message: uiMessage("progress.preparingCheck"),
    }),
    systemStages: createSignal<CheckProgress[]>([]),
    wslChecking: createSignal(false),
    wslCheckId: createSignal<number | null>(null),
    wslProgress: createSignal<CheckProgress>({
      label: "Preparing WSL2 check",
      percent: 0,
      message: uiMessage("progress.preparingWsl"),
    }),
    wslStages: createSignal<CheckProgress[]>([]),
    wslDetailsOpen: createSignal(false),
    wslError: createSignal<string | null>(null),
    progress: createSignal<InstallProgress | null>(null),
    installStage: createSignal<InstallStageEvent | null>(null),
    stageStartedAt: createSignal<number | null>(null),
    clockTick: createSignal(Date.now()),
    activity: createSignal<Activity[]>([]),
    checkError: createSignal<string | null>(null),
    installError: createSignal<string | null>(null),
    elevationCancelled: createSignal<string[] | null>(null),
    uninstallError: createSignal<string | null>(null),
    leftoverError: createSignal<string | null>(null),
    syncError: createSignal<LocalizedText | null>(null),
    blocked: createSignal<BlockedUpdate[]>([]),
    inspectorBlockers: createSignal<BlockerView[]>([]),
    installFailures: createSignal<FailedUpdate[]>([]),
    uninstallFailures: createSignal<FailedUpdate[]>([]),
    uninstallSelection: createSignal<Set<string>>(new Set()),
    pendingBatchPlan: createSignal<BatchPlanItem[] | null>(null),
    batchPlanSelections: createSignal<Record<string, string[]>>({}),
    uninstallingBatch: createSignal<UninstallBatchProgress | null>(null),
    skippingKey: createSignal<string | null>(null),
    skipDialogTarget: createSignal<UpdateView | null>(null),
    restoringKey: createSignal<string | null>(null),
    confirmLeftover: createSignal<string | null>(null),
    aurConfirm: createSignal<AurConfirmPending | null>(null),
    aurSession: createSignal<AurSessionStart | null>(null),
    cleaningLeftover: createSignal<string | null>(null),
    cleanupProgress: createSignal<CleanupProgress | null>(null),
    stoppingCleanup: createSignal(false),
    logPath: createSignal<string | null>(null),
  };
}

function createSessionSignals() {
  return {
    expandedDistros: createSignal<Set<string>>(new Set()),
    skippedOpen: createSignal(false),
    pendingPlan: createSignal<{ key: string; plan: UninstallPlan } | null>(null),
    planLoading: createSignal(false),
    planSelected: createSignal<Set<string>>(new Set()),
    uninstalling: createSignal<Uninstalling | null>(null),
    learning: createSignal<string | null>(null),
  };
}

function createDialogSignals() {
  return {
    doctorChecks: createSignal<DoctorCheck[]>([]),
    doctorOpen: createSignal(false),
    doctorFixing: createSignal(false),
    doctorFixReport: createSignal<DoctorFixReport | null>(null),
    doctorFixError: createSignal<string | null>(null),
    settingsOpen: createSignal(false),
    updateDialogOpen: createSignal(false),
    selfUpdate: createSignal<SelfUpdateInfo | null>(null),
    selfUpdateBusy: createSignal(false),
    selfUpdateInstalling: createSignal(false),
    selfUpdateMessage: createSignal<string | null>(null),
    selfUpdateError: createSignal<string | null>(null),
    selfUpdateProgress: createSignal<SelfUpdateProgress | null>(null),
    cliUpdate: createSignal<CliUpdateInfo | null>(null),
    cliUpdateBusy: createSignal(false),
    cliUpdateMessage: createSignal<string | null>(null),
    cliUpdateError: createSignal<string | null>(null),
    cliUpdateProgress: createSignal<SelfUpdateProgress | null>(null),
    githubStatus: createSignal<GithubStatus | null>(null),
    githubError: createSignal<string | null>(null),
    githubBusy: createSignal(false),
    githubLogin: createSignal<DeviceLogin | null>(null),
    githubTokenInput: createSignal(""),
    githubTokenOpen: createSignal(false),
    syncInfo: createSignal<SyncInfo | null>(null),
    syncBusy: createSignal(false),
    syncMessage: createSignal<string | null>(null),
    syncConflicts: createSignal<SyncConflict[]>([]),
    syncResolutions: createSignal<Record<string, ConflictResolution>>({}),
    touchIdStatus: createSignal<TouchIdStatus | null>(null),
    touchIdBusy: createSignal(false),
    touchIdError: createSignal<string | null>(null),
    syncConfirmDelete: createSignal(false),
    gistInput: createSignal(""),
    gists: createSignal<GistSummary[]>([]),
    stoppingInstall: createSignal(false),
    quarantine: createSignal<QuarantineEntry[]>([]),
    startupReport: createSignal<StartupReport | null>(null),
    startupLoading: createSignal(false),
    startupError: createSignal<string | null>(null),
    startupAdvanced: createSignal(false),
    startupBusyId: createSignal<string | null>(null),
    startupDeleteDialog: createSignal<StartupDeleteDialogState | null>(null),
    sourceDialog: createSignal<SourceDialogState>(CLOSED_SOURCE_DIALOG),
    pendingDeepLink: createSignal<Extract<DeepLink, { action: "update" }> | null>(null),
    sourcePreviewLoading: createSignal(false),
    sourceAdding: createSignal(false),
  };
}

export function createState() {
  return {
    refs: createRefs(),
    ...createShellSignals(),
    ...createOperationSignals(),
    ...createSessionSignals(),
    ...createDialogSignals(),
  };
}

export type AppState = ReturnType<typeof createState>;
