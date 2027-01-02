import { invoke } from "@tauri-apps/api/core";
import { message as uiMessage, t, plural as tPlural } from "../i18n";
import type {
  ActiveInstallSnapshot,
  ActiveOperation,
  Activity,
  CheckView,
  HistoryEntry,
  QuarantineEntry,
  UndoReport,
  UpdateView,
} from "../types";
import { isPendingReboot, isSystemUpdate, keyOf, mergeBy, upToDateEntry } from "../utils";
import type { AppContext } from "./context";

const ACTIVITY_LIMIT = 200;

export interface CheckApi {
  pushActivity: (item: Omit<Activity, "id">) => void;
  removeUpdates: (shouldRemove: (update: UpdateView) => boolean) => void;
  applyInstalledUpdate: (update: UpdateView) => void;
  runCheck: (clearActionErrors?: boolean, background?: boolean) => Promise<void>;
  hydrateCheckViews: (keepPhase?: boolean) => Promise<boolean>;
  takePendingTrayCheck: () => Promise<boolean>;
  loadActiveOperations: () => Promise<void>;
  loadHistory: () => Promise<void>;
  resumeActiveInstall: () => Promise<boolean>;
  loadQuarantine: () => Promise<void>;
  undoLast: () => Promise<void>;
}

function pushActivityImpl(ctx: AppContext, item: Omit<Activity, "id">): void {
  ctx.activity[1]((previous) =>
    [{ id: ctx.refs.nextActivityId++, ...item }, ...previous].slice(0, ACTIVITY_LIMIT),
  );
}

function removeUpdatesImpl(ctx: AppContext, shouldRemove: (update: UpdateView) => boolean): void {
  const remaining = ctx.updates[0]().filter((update) => !shouldRemove(update));
  ctx.updates[1](remaining);
}

function applyInstalledUpdateImpl(ctx: AppContext, update: UpdateView): void {
  const key = keyOf(update);
  if (!update.wslDistro && !isSystemUpdate(update)) {
    const incoming = upToDateEntry(update);
    const names = new Set([update.name, incoming.name]);
    ctx.upToDate[1]((previous) => [...previous.filter((app) => !names.has(app.name)), incoming]);
  }
  removeUpdatesImpl(ctx, (candidate) => keyOf(candidate) === key);
  ctx.selected[1](
    (previous) => new Set([...previous].filter((selectedKey) => selectedKey !== key)),
  );
  ctx.inspectorTarget[1]((previous) =>
    previous?.kind === "update" && previous.key === key ? null : previous,
  );
}

async function loadWslCheckImpl(ctx: AppContext, checkId: number, token: number): Promise<void> {
  ctx.wslCheckId[1](checkId);
  ctx.wslProgress[1]({
    label: "Initializing WSL2",
    percent: 0,
    message: uiMessage("progress.initializingWsl"),
  });
  ctx.wslStages[1]([]);
  ctx.wslError[1](null);
  let failed = false;
  try {
    const result = await invoke<CheckView>("check_wsl_updates", {
      profilePath: null,
      checkId,
    });
    if (token === ctx.refs.activeCheck) {
      ctx.updates[1]((previous) => mergeBy(previous, result.updates, keyOf));
      ctx.skipped[1]((previous) => mergeBy(previous, result.skipped ?? [], keyOf));
      ctx.upToDate[1]((previous) => mergeBy(previous, result.upToDate ?? [], (item) => item.name));
      ctx.wslApps[1]((previous) => mergeBy(previous, result.wslApps ?? [], (app) => app.key));
      ctx.leftovers[1]((previous) => mergeBy(previous, result.leftovers ?? [], (item) => item.id));
      ctx.unmanaged[1]((previous) =>
        mergeBy(previous, result.unmanaged ?? [], (item) => item.name),
      );
      if (result.errors.length > 0) {
        ctx.appErrors[1]((previous) => [...previous, ...result.errors]);
        ctx.errors[1]((previous) => [...previous, ...result.errors]);
      }
    }
  } catch (error) {
    if (token !== ctx.refs.activeCheck) return;
    failed = true;
    const message = String(error);
    ctx.wslError[1](message);
    ctx.wslProgress[1]({
      label: "WSL2 check failed",
      percent: 100,
      message: uiMessage("progress.wslFailed"),
    });
    const wslError = uiMessage("activity.checkWslFailed", { error: message });
    ctx.appErrors[1]((previous) => [...previous, wslError]);
    ctx.errors[1]((previous) => [...previous, wslError]);
  } finally {
    if (token === ctx.refs.activeCheck) {
      ctx.wslCheckId[1](null);
      ctx.wslChecking[1](false);
      if (!failed) {
        ctx.wslProgress[1]({
          label: "WSL2 check finished",
          percent: 100,
          message: uiMessage("progress.wslFinished"),
        });
      }
    }
  }
}

function clearActionErrorsState(ctx: AppContext): void {
  ctx.installError[1](null);
  ctx.uninstallError[1](null);
  ctx.leftoverError[1](null);
  ctx.installFailures[1]([]);
}

function resetCheckUi(ctx: AppContext): void {
  ctx.phase[1]("checking");
  ctx.updatesStatus[1]("loading");
  ctx.systemStatus[1]("loading");
  ctx.checkFromCacheStale[1](false);
  ctx.appErrors[1]([]);
  ctx.systemErrors[1]([]);
  ctx.checkProgress[1]({
    label: "Preparing check",
    percent: 0,
    message: uiMessage("progress.preparingCheck"),
  });
  ctx.checkStages[1]([]);
  ctx.systemProgress[1]({
    label: "Checking system updates",
    percent: 0,
    message: uiMessage("progress.preparingCheck"),
  });
  ctx.systemStages[1]([]);
  ctx.wslChecking[1](false);
  ctx.wslCheckId[1](null);
  ctx.wslProgress[1]({
    label: "Preparing WSL2 check",
    percent: 0,
    message: uiMessage("progress.preparingWsl"),
  });
  ctx.wslStages[1]([]);
  ctx.wslDetailsOpen[1](false);
  ctx.wslError[1](null);
  ctx.checkError[1](null);
  ctx.progress[1](null);
  ctx.confirmLeftover[1](null);
  ctx.blocked[1]([]);
  ctx.closeUninstallPlan();
}

function applyCheckView(ctx: AppContext, result: CheckView): void {
  // The app scan owns non-system updates; keep previously loaded system
  // updates unless the incoming view already carries them (older backends/tests).
  const incomingKeys = new Set(result.updates.map((update) => keyOf(update)));
  const systemUpdates = ctx.updates[0]().filter(
    (update) => isSystemUpdate(update) && !incomingKeys.has(keyOf(update)),
  );
  ctx.updates[1]([...result.updates, ...systemUpdates]);
  const incomingSkipped = new Set((result.skipped ?? []).map((update) => keyOf(update)));
  const systemSkipped = ctx.skipped[0]().filter(
    (update) => isSystemUpdate(update) && !incomingSkipped.has(keyOf(update)),
  );
  ctx.skipped[1]([...(result.skipped ?? []), ...systemSkipped]);
  ctx.upToDate[1](result.upToDate ?? []);
  ctx.wslApps[1](result.wslApps ?? []);
  const appErrors = result.errors ?? [];
  ctx.appErrors[1](appErrors);
  ctx.errors[1]([...appErrors, ...ctx.systemErrors[0]()]);
  ctx.leftovers[1](result.leftovers ?? []);
  ctx.unmanaged[1](result.unmanaged ?? []);
  ctx.syncError[1](result.syncError ?? null);
  ctx.updatesStatus[1]("ready");
}

function applySystemView(ctx: AppContext, result: CheckView): void {
  const appUpdates = ctx.updates[0]().filter((update) => !isSystemUpdate(update));
  ctx.updates[1]([...appUpdates, ...(result.updates ?? [])]);
  const appSkipped = ctx.skipped[0]().filter((update) => !isSystemUpdate(update));
  ctx.skipped[1]([...appSkipped, ...(result.skipped ?? [])]);
  const systemErrors = result.errors ?? [];
  ctx.systemErrors[1](systemErrors);
  ctx.errors[1]([...ctx.appErrors[0](), ...systemErrors]);
  ctx.systemStatus[1]("ready");
}

function applyHydratedView(ctx: AppContext, view: CheckView): void {
  ctx.updates[1](view.updates ?? []);
  ctx.skipped[1](view.skipped ?? []);
  ctx.upToDate[1](view.upToDate ?? []);
  ctx.wslApps[1](view.wslApps ?? []);
  const viewErrors = view.errors ?? [];
  ctx.appErrors[1](viewErrors);
  ctx.errors[1]([...viewErrors, ...ctx.systemErrors[0]()]);
  ctx.leftovers[1](view.leftovers ?? []);
  ctx.unmanaged[1](view.unmanaged ?? []);
  ctx.syncError[1](view.syncError ?? null);
}

function handleCheckSuccess(ctx: AppContext, result: CheckView, token: number): void {
  if (token !== ctx.refs.activeCheck) return;
  applyCheckView(ctx, result);
  const available = new Set(
    ctx.updates[0]()
      .filter((update) => !isPendingReboot(update) && !ctx.providerIsIgnored(update.provider))
      .map((update) => keyOf(update)),
  );
  ctx.selected[1]((previous) => new Set([...previous].filter((key) => available.has(key))));
  if (result.wslPending && typeof result.checkId === "number") {
    ctx.wslChecking[1](true);
    void loadWslCheckImpl(ctx, result.checkId, token);
  }
}

function handleSystemSuccess(ctx: AppContext, result: CheckView, token: number): void {
  if (token !== ctx.refs.activeCheck) return;
  applySystemView(ctx, result);
}

async function runSystemCheckImpl(ctx: AppContext, token: number): Promise<void> {
  try {
    const result = await invoke<CheckView | null>("check_system_updates", {
      profilePath: null,
    });
    if (token !== ctx.refs.activeCheck) return;
    if (result) handleSystemSuccess(ctx, result, token);
    else ctx.systemStatus[1]("ready");
  } catch (error) {
    if (token !== ctx.refs.activeCheck) return;
    const message = String(error);
    ctx.systemErrors[1]([message]);
    ctx.errors[1]([...ctx.appErrors[0](), message]);
    ctx.systemStatus[1]("ready");
    pushActivityImpl(ctx, {
      name: t("nav.system"),
      ok: false,
      detail: String(error),
      tooltip: String(error),
    });
  }
}

function clearCheckData(ctx: AppContext, message: string): void {
  ctx.updates[1](ctx.updates[0]().filter((update) => isSystemUpdate(update)));
  ctx.skipped[1](ctx.skipped[0]().filter((update) => isSystemUpdate(update)));
  ctx.upToDate[1]([]);
  ctx.wslApps[1]([]);
  ctx.appErrors[1]([]);
  ctx.errors[1]([...ctx.systemErrors[0]()]);
  ctx.leftovers[1]([]);
  ctx.unmanaged[1]([]);
  ctx.syncError[1](null);
  ctx.wslChecking[1](false);
  ctx.checkError[1](message);
  ctx.updatesStatus[1]("ready");
}

function handleCheckFailure(
  ctx: AppContext,
  error: unknown,
  background: boolean,
  token: number,
): void {
  if (token !== ctx.refs.activeCheck) return;
  if (background) {
    ctx.updatesStatus[1]("ready");
    pushActivityImpl(ctx, {
      name: t("nav.updates"),
      ok: false,
      detail: String(error),
      tooltip: String(error),
    });
    return;
  }
  clearCheckData(ctx, String(error));
}

async function runCheckImpl(
  ctx: AppContext,
  clearActionErrors: boolean,
  background: boolean,
): Promise<void> {
  const token = ++ctx.refs.activeCheck;
  if (clearActionErrors) clearActionErrorsState(ctx);
  if (background) {
    ctx.updatesStatus[1]("loading");
    ctx.systemStatus[1]("loading");
  } else {
    resetCheckUi(ctx);
  }
  const systemTask = runSystemCheckImpl(ctx, token);
  try {
    const result = await invoke<CheckView>("check_updates", { profilePath: null });
    handleCheckSuccess(ctx, result, token);
  } catch (error) {
    handleCheckFailure(ctx, error, background, token);
  } finally {
    if (!background && token === ctx.refs.activeCheck) {
      ctx.phase[1]("ready");
      startInitialStartupScan(ctx);
    }
  }
  void systemTask;
}

function startInitialStartupScan(ctx: AppContext): void {
  if (ctx.startupReport[0]() === null && !ctx.startupLoading[0]()) {
    void ctx.scanStartup(false);
  }
}

function mergeCachedView(ctx: AppContext, extra: CheckView): void {
  ctx.updates[1]((previous) => mergeBy(previous, extra.updates ?? [], keyOf));
  ctx.skipped[1]((previous) => mergeBy(previous, extra.skipped ?? [], keyOf));
  ctx.upToDate[1]((previous) => mergeBy(previous, extra.upToDate ?? [], (item) => item.name));
  ctx.wslApps[1]((previous) => mergeBy(previous, extra.wslApps ?? [], (app) => app.key));
  ctx.leftovers[1]((previous) => mergeBy(previous, extra.leftovers ?? [], (item) => item.id));
  ctx.unmanaged[1]((previous) => mergeBy(previous, extra.unmanaged ?? [], (item) => item.name));
  const extraErrors = extra.errors ?? [];
  if (extraErrors.length > 0) {
    const next = [...ctx.appErrors[0](), ...extraErrors];
    ctx.appErrors[1](next);
    ctx.errors[1]([...next, ...ctx.systemErrors[0]()]);
  }
}

/**
 * Restores the last check views from the Rust process cache when a recreated
 * webview attaches after closing or minimizing to the tray.
 */
async function hydrateCheckViewsImpl(ctx: AppContext, keepPhase: boolean): Promise<boolean> {
  let cached: CheckView[] | null;
  try {
    cached = await invoke<CheckView[] | null>("cached_check_views");
  } catch {
    return false;
  }
  if (!Array.isArray(cached) || cached.length === 0) return false;
  const stale = cached.some((view) => view?.stale === true);
  ctx.checkFromCacheStale[1](stale);
  const systemViews = cached.filter((view) => view?.section === "system");
  const mainViews = cached.filter((view) => view?.section !== "system");
  const first = mainViews[0];
  if (!first) {
    // Only the system section was cached; show it and let bootstrap run the app scan.
    for (const view of systemViews) applySystemView(ctx, view);
    ctx.systemStatus[1]("ready");
    return false;
  }
  const token = ++ctx.refs.activeCheck;
  applyHydratedView(ctx, first);
  for (const extra of mainViews.slice(1)) mergeCachedView(ctx, extra);
  ctx.updatesStatus[1]("ready");
  if (!keepPhase) ctx.phase[1]("ready");
  for (const view of systemViews) applySystemView(ctx, view);
  if (systemViews.length === 0) {
    // Older caches embedded system rows in the main view.
    ctx.systemStatus[1]("ready");
  }
  if (first.wslPending && typeof first.checkId === "number") {
    ctx.wslChecking[1](true);
    void loadWslCheckImpl(ctx, first.checkId, token);
  }
  startInitialStartupScan(ctx);
  return true;
}

async function takePendingTrayCheck(): Promise<boolean> {
  try {
    return Boolean(await invoke<boolean>("take_pending_tray_check"));
  } catch {
    return false;
  }
}

async function loadActiveOperationsImpl(ctx: AppContext): Promise<void> {
  try {
    const loaded = await invoke<ActiveOperation[] | null>("active_operations");
    ctx.activeOperations[1](Array.isArray(loaded) ? loaded : []);
  } catch {
    // The active operation list is advisory; backend claims remain authoritative.
  }
}

async function loadHistoryImpl(ctx: AppContext): Promise<void> {
  try {
    const entries = await invoke<HistoryEntry[]>("operation_history");
    if (entries.length === 0) return;
    const items: Activity[] = entries
      .slice()
      .toReversed()
      .slice(0, ACTIVITY_LIMIT)
      .map((entry) => ({
        id: ctx.refs.nextActivityId++,
        name: entry.name,
        ok: entry.ok,
        detail: entry.detail,
        tooltip: entry.detail,
        timestamp: entry.timestamp,
        history: entry,
      }));
    ctx.activity[1]((previous) => (previous.length > 0 ? previous : items));
  } catch {
    // History is optional.
  }
}

async function resumeActiveInstallImpl(ctx: AppContext): Promise<boolean> {
  try {
    const snapshot = await invoke<ActiveInstallSnapshot | null>("resume_active_install");
    if (!snapshot) return false;
    ctx.phase[1]("installing");
    ctx.progress[1](snapshot.progress);
    ctx.installStage[1](snapshot.stage);
    ctx.refs.lastStageMarker = snapshot.stage
      ? `${snapshot.stage.key}:${snapshot.stage.stage}`
      : null;
    const now = Date.now();
    ctx.stageStartedAt[1](now);
    ctx.clockTick[1](now);
    if (snapshot.logPath) ctx.logPath[1](snapshot.logPath);
    return true;
  } catch {
    return false;
  }
}

async function loadQuarantineImpl(ctx: AppContext): Promise<void> {
  try {
    ctx.quarantine[1](await invoke<QuarantineEntry[]>("quarantine_list"));
  } catch {
    // Quarantine undo is optional.
  }
}

async function undoLastImpl(ctx: AppContext): Promise<void> {
  const entries = ctx.quarantine[0]();
  const latest = entries.at(-1);
  if (!latest || ctx.busy()) return;
  try {
    const report = await invoke<UndoReport>("undo_quarantine", { id: null });
    pushActivityImpl(ctx, {
      name: latest.label,
      ok: true,
      detail: tPlural(report.restoredPaths.length, "activity.restoredPaths"),
      tooltip:
        [
          ...report.restoredPaths.map((path) => t("activity.restoredLine", { path })),
          ...report.warnings.map((warning) => t("activity.warningLine", { warning })),
        ].join("\n") || t("activity.restoredFromQuarantine"),
    });
    void loadQuarantineImpl(ctx);
    void runCheckImpl(ctx, true, true);
    const currentStartup = ctx.startupReport[0]();
    if (currentStartup !== null) void ctx.scanStartup(currentStartup.detailed);
  } catch (error) {
    const message = String(error);
    pushActivityImpl(ctx, { name: latest.label, ok: false, detail: message, tooltip: message });
  }
}

export function createCheckActions(ctx: AppContext): CheckApi {
  return {
    pushActivity: (item) => pushActivityImpl(ctx, item),
    removeUpdates: (shouldRemove) => removeUpdatesImpl(ctx, shouldRemove),
    applyInstalledUpdate: (update) => applyInstalledUpdateImpl(ctx, update),
    runCheck: (clearActionErrors = false, background = false) =>
      runCheckImpl(ctx, clearActionErrors, background),
    hydrateCheckViews: (keepPhase = false) => hydrateCheckViewsImpl(ctx, keepPhase),
    takePendingTrayCheck,
    loadActiveOperations: () => loadActiveOperationsImpl(ctx),
    loadHistory: () => loadHistoryImpl(ctx),
    resumeActiveInstall: () => resumeActiveInstallImpl(ctx),
    loadQuarantine: () => loadQuarantineImpl(ctx),
    undoLast: () => undoLastImpl(ctx),
  };
}
