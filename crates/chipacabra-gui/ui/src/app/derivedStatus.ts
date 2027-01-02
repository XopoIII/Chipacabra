import { createMemo, type Accessor } from "solid-js";
import type { ResolvedInspector } from "../components/Inspector";
import { t, plural as tPlural, type TranslationKey } from "../i18n";
import type { CleanupProgress } from "../types";
import { formatElapsed, formatInstallStage, keyOf, upToDateKeyOf } from "../utils";
import type { BlockingApi } from "./blocking";
import type { BusyMemos } from "./busy";
import type { UpdatesDerived } from "./derivedUpdates";
import type { AppState } from "./state";

interface StatusDeps {
  state: AppState;
  blocking: BlockingApi;
  busy: BusyMemos;
  updates: UpdatesDerived;
}

export function cleanupTitle(task: CleanupProgress): string {
  if (task.kind === "maintenance" && task.actionId) {
    if (task.actionId.startsWith("wsl:")) {
      const parts = task.actionId.split(":");
      const distro = parts[1] ?? "";
      const key = parts.slice(2).join(":");
      const title = t(`maintenance.wsl.${key}.title` as TranslationKey);
      return distro ? `${title} · ${distro}` : title;
    }
    return t(`maintenance.${task.actionId}.title` as TranslationKey);
  }
  return task.label;
}

export function cleanupPercent(task: CleanupProgress): number | null {
  if (typeof task.total !== "number" || task.total <= 0) return null;
  const done =
    task.kind === "leftovers"
      ? Math.min(task.done + 1, task.total)
      : Math.min(task.done, task.total);
  return Math.max(0, Math.min(100, Math.round((done / task.total) * 100)));
}

export function hasStatusError(state: AppState): boolean {
  return Boolean(
    state.checkError[0]() ||
    state.installError[0]() ||
    state.uninstallError[0]() ||
    state.leftoverError[0]() ||
    state.installFailures[0]().length > 0 ||
    state.uninstallFailures[0]().length > 0,
  );
}

function statusInstallingText(state: AppState, stageLabel: Accessor<string>): string | null {
  if (state.phase[0]() !== "installing") return null;
  const current = state.progress[0]();
  if (!current) return t("status.preparingInstall");
  return `${current.done + 1}/${current.total} · ${current.name} · ${stageLabel()}`;
}

function statusWorkingText(state: AppState): string | null {
  const cleaning = state.cleanupProgress[0]();
  if (cleaning) {
    return t("status.cleaning", { label: cleanupTitle(cleaning) });
  }
  const batch = state.uninstallingBatch[0]();
  if (batch) {
    return t("status.uninstallingBatch", {
      done: batch.done + 1,
      total: batch.total,
      name: batch.name,
    });
  }
  const removing = state.uninstalling[0]();
  if (removing) return t("status.uninstalling", { name: removing.name });
  return null;
}

function statusEmptyText(state: AppState): string {
  const stale = state.leftovers[0]().length;
  if (stale > 0) return tPlural(stale, "status.leftoversCanClean");
  const skipped = state.skipped[0]().length;
  if (skipped > 0) return tPlural(skipped, "status.skippedCount");
  const failedSources = state.appErrors[0]().length + state.systemErrors[0]().length;
  if (failedSources > 0) {
    return t("status.incompleteCheck", { count: failedSources });
  }
  return t("status.upToDate");
}

function createInspectorDerived(deps: StatusDeps) {
  const { state, blocking, busy, updates } = deps;
  const [updatesSignal] = state.updates;
  const [skipped] = state.skipped;
  const [upToDate] = state.upToDate;
  const [unmanaged] = state.unmanaged;
  const [leftovers] = state.leftovers;
  const [activity] = state.activity;
  const [selected] = state.selected;
  const [inspectorTarget] = state.inspectorTarget;
  const [pendingPlan] = state.pendingPlan;
  const [pendingBatchPlan] = state.pendingBatchPlan;
  const [startupReport] = state.startupReport;

  const resolvedInspector = createMemo<ResolvedInspector>(
    // oxlint-disable-next-line complexity -- resolves every inspector target kind in one switch
    () => {
      const target = inspectorTarget();
      if (!target) return null;
      switch (target.kind) {
        case "update": {
          const found = updatesSignal().find((item) => keyOf(item) === target.key);
          return found ? { kind: "update", item: found } : null;
        }
        case "skipped": {
          const found = skipped().find((item) => keyOf(item) === target.key);
          return found ? { kind: "skipped", item: found } : null;
        }
        case "upToDate": {
          const found = upToDate().find((item) => upToDateKeyOf(item) === target.key);
          return found ? { kind: "upToDate", item: found } : null;
        }
        case "unmanaged": {
          const found = unmanaged().find((item) => item.name === target.name);
          return found ? { kind: "unmanaged", item: found } : null;
        }
        case "leftover": {
          const found = leftovers().find((item) => item.id === target.id);
          return found ? { kind: "leftover", item: found } : null;
        }
        case "startup": {
          const found = startupReport()?.entries.find((entry) => entry.id === target.id);
          return found ? { kind: "startup", item: found } : null;
        }
        case "activity": {
          const found = activity().find((item) => item.id === target.id);
          return found ? { kind: "activity", item: found } : null;
        }
      }
    },
  );

  const selectedAppsUninstallBlocked = createMemo(() => {
    if (busy.hardBusy()) return true;
    return updates.selectedAppKeys().some((key) => blocking.keyOperationBlocked(key));
  });

  const selectedUpdatesUninstallBlocked = createMemo(() => {
    if (busy.hardBusy()) return true;
    const keys = updates
      .applicationUpdates()
      .filter((update) => selected().has(keyOf(update)))
      .map((update) => keyOf(update));
    return keys.some((key) => blocking.keyOperationBlocked(key));
  });

  const pendingUninstallBlocked = createMemo(() => {
    if (busy.hardBusy()) return true;
    const pending = pendingPlan();
    return pending ? blocking.keyOperationBlocked(pending.key) : false;
  });

  const pendingBatchUninstallBlocked = createMemo(() => {
    if (busy.hardBusy()) return true;
    const pending = pendingBatchPlan();
    return pending ? pending.some((entry) => blocking.keyOperationBlocked(entry.key)) : false;
  });

  const inspectorUninstallBlocked = createMemo(() => {
    if (busy.hardBusy()) return true;
    const current = resolvedInspector();
    if (!current) return true;
    switch (current.kind) {
      case "update":
      case "skipped":
        return blocking.updateOperationBlocked(current.item);
      case "upToDate":
        return blocking.upToDateOperationBlocked(current.item);
      default:
        return true;
    }
  });

  const inspectorCleanBlocked = createMemo(() => {
    if (busy.cleanupBusy()) return true;
    const current = resolvedInspector();
    return current?.kind === "leftover" ? blocking.leftoverOperationBlocked(current.item) : true;
  });

  return {
    resolvedInspector,
    selectedAppsUninstallBlocked,
    selectedUpdatesUninstallBlocked,
    pendingUninstallBlocked,
    pendingBatchUninstallBlocked,
    inspectorUninstallBlocked,
    inspectorCleanBlocked,
  };
}

function createStatusMemos(deps: StatusDeps) {
  const { state, updates } = deps;
  const [updatesSignal] = state.updates;
  const [skipped] = state.skipped;
  const [upToDate] = state.upToDate;
  const [unmanaged] = state.unmanaged;
  const [leftovers] = state.leftovers;
  const [activity] = state.activity;
  const [phase] = state.phase;
  const [checkProgress] = state.checkProgress;
  const [installStage] = state.installStage;
  const [stageStartedAt] = state.stageStartedAt;
  const [clockTick] = state.clockTick;
  const [activeTab] = state.activeTab;
  const [wslChecking] = state.wslChecking;
  const [startupReport] = state.startupReport;

  const toolbarInfo = createMemo(() => {
    switch (activeTab()) {
      case "updates": {
        const appUpdates = updates.applicationUpdates();
        const appSkipped = updates.applicationSkipped();
        const wslCount = appUpdates.filter((item) => item.wslDistro).length;
        const parts = [t("toolbar.updatesAvailable", { count: appUpdates.length })];
        if (wslCount > 0) parts.push(t("toolbar.updatesWsl", { count: wslCount }));
        if (appSkipped.length > 0) {
          parts.push(t("toolbar.updatesSkipped", { count: appSkipped.length }));
        }
        return { title: t("tab.updates"), meta: parts.join(" · ") };
      }
      case "system":
        return {
          title: t("tab.system"),
          meta: tPlural(updates.systemUpdates().length, "status.updatesAvailable"),
        };
      case "startup": {
        const report = startupReport();
        const total = report?.entries.length ?? 0;
        const enabled = report?.entries.filter((entry) => entry.state === "enabled").length ?? 0;
        return {
          title: t("tab.startup"),
          meta: report
            ? t("toolbar.startupMeta", { total, enabled })
            : t("toolbar.startupScanning"),
        };
      }
      case "apps":
        return {
          title: t("tab.apps"),
          meta: t("toolbar.appsMeta", {
            upToDate: upToDate().length,
            unmanaged: unmanaged().length,
          }),
        };
      case "cleanup":
        return {
          title: t("tab.cleanup"),
          meta: tPlural(leftovers().length, "cleanup.detected"),
        };
      case "activity":
        return {
          title: t("tab.activity"),
          meta: tPlural(activity().length, "activity.recentCount"),
        };
      case "settings":
        return {
          title: t("settings.title"),
          meta: t("settings.subtitle"),
        };
    }
  });

  const installStageLabel = createMemo(() => {
    const stage = installStage();
    const label = formatInstallStage(stage) || t("status.stage.preparing");
    const started = stageStartedAt();
    if (stage?.stage === "installing" && started !== null) {
      const seconds = Math.max(0, Math.floor((clockTick() - started) / 1000));
      return `${label} · ${formatElapsed(seconds)}`;
    }
    return label;
  });

  const statusText = createMemo(() => {
    if (phase() === "checking") {
      return t("status.checking", { percent: checkProgress().percent });
    }
    const installing = statusInstallingText(state, installStageLabel);
    if (installing !== null) return installing;
    const working = statusWorkingText(state);
    if (working !== null) return working;
    if (hasStatusError(state)) return t("status.error");
    if (wslChecking() && updatesSignal().length === 0 && skipped().length === 0) {
      return t("status.checkingWsl");
    }
    const count = updatesSignal().length;
    if (count === 0) return statusEmptyText(state);
    return tPlural(count, "status.updatesAvailable");
  });

  const hasError = () => hasStatusError(state);

  return { toolbarInfo, installStageLabel, statusText, hasError };
}

export function createStatusDerived(deps: StatusDeps) {
  const inspector = createInspectorDerived(deps);
  const status = createStatusMemos(deps);
  return { ...inspector, ...status };
}

export type StatusDerived = ReturnType<typeof createStatusDerived>;
