import { invoke } from "@tauri-apps/api/core";
import type { Setter } from "solid-js";
import { t } from "../i18n";
import type {
  BatchPlanItem,
  BatchUninstallSelection,
  UninstallBatchSummary,
  UninstallPlan,
  UninstallSummary,
  UpToDateView,
  UpdateView,
  WslAppView,
  WslGroup,
} from "../types";
import {
  formatUninstallTooltip,
  formatWarningDetail,
  isDependencyOnly,
  isPendingReboot,
  isSystemUpdate,
  keyOf,
  upToDateKeyOf,
} from "../utils";
import type { AppContext } from "./context";

export interface UninstallApi {
  closeUninstallPlan: () => void;
  closeBatchUninstall: () => void;
  toggleBatchPlanItem: (key: string, id: string) => void;
  toggleAllBatchPlanItems: (key: string, plan: UninstallPlan) => void;
  toggleAppSelection: (app: UpToDateView) => void;
  toggleWslAppSelection: (app: WslAppView) => void;
  toggleAllWslApps: () => void;
  toggleAllApps: () => void;
  uninstallSelectedUpdates: () => void;
  uninstallSelectedApps: () => void;
  uninstallWslGroup: (group: WslGroup) => void;
  confirmBatchUninstall: () => Promise<void>;
  openUninstallPlan: (key: string, name: string) => Promise<void>;
  togglePlanItem: (id: string) => void;
  toggleAllPlanItems: (current: UninstallPlan) => void;
  confirmUninstall: (current: UninstallPlan, key: string) => Promise<void>;
  toggleCheck: (update: UpdateView) => void;
  toggleAllVisible: () => void;
  installWslGroup: (group: WslGroup) => void;
  retryFailedUninstall: () => void;
}

function closeUninstallPlanImpl(ctx: AppContext): void {
  ctx.pendingPlan[1](null);
  ctx.planSelected[1](new Set<string>());
}

function closeBatchUninstallImpl(ctx: AppContext): void {
  ctx.pendingBatchPlan[1](null);
  ctx.batchPlanSelections[1]({});
}

async function openBatchUninstallImpl(ctx: AppContext, keys: string[]): Promise<void> {
  if (keys.length === 0 || ctx.hardBusy()) return;
  ctx.planLoading[1](true);
  ctx.pendingBatchPlan[1](null);
  ctx.batchPlanSelections[1]({});
  ctx.uninstallError[1](null);
  try {
    const plans = await invoke<BatchPlanItem[]>("plan_uninstall_batch", { keys });
    const selections: Record<string, string[]> = {};
    for (const entry of plans) {
      selections[entry.key] = entry.plan.items
        .filter((item) => item.enabled)
        .map((item) => item.id);
    }
    ctx.batchPlanSelections[1](selections);
    ctx.pendingBatchPlan[1](plans);
  } catch (error) {
    const message = String(error);
    ctx.uninstallError[1](message);
    ctx.pushActivity({
      name: t("action.uninstallSelected"),
      ok: false,
      detail: message,
      tooltip: message,
    });
  } finally {
    ctx.planLoading[1](false);
  }
}

function toggleBatchPlanItemImpl(ctx: AppContext, key: string, id: string): void {
  ctx.batchPlanSelections[1]((previous) => {
    const current = previous[key] ?? [];
    return {
      ...previous,
      [key]: current.includes(id) ? current.filter((value) => value !== id) : [...current, id],
    };
  });
}

function toggleAllBatchPlanItemsImpl(ctx: AppContext, key: string, plan: UninstallPlan): void {
  ctx.batchPlanSelections[1]((previous) => {
    const current = previous[key] ?? [];
    const allSelected = plan.items.every((item) => current.includes(item.id));
    return {
      ...previous,
      [key]: allSelected ? [] : plan.items.map((item) => item.id),
    };
  });
}

function toggleSetValue(setter: Setter<Set<string>>, value: string): void {
  setter((previous) => {
    const next = new Set(previous);
    if (next.has(value)) next.delete(value);
    else next.add(value);
    return next;
  });
}

function toggleAppSelectionImpl(ctx: AppContext, app: UpToDateView): void {
  toggleSetValue(ctx.uninstallSelection[1], upToDateKeyOf(app));
}

function toggleWslAppSelectionImpl(ctx: AppContext, app: WslAppView): void {
  toggleSetValue(ctx.uninstallSelection[1], app.key);
}

function toggleAllWslAppsImpl(ctx: AppContext): void {
  const visible = ctx.filteredWslApps();
  ctx.uninstallSelection[1]((previous) => {
    const next = new Set(previous);
    if (ctx.allWslSelected()) {
      for (const app of visible) next.delete(app.key);
    } else {
      for (const app of visible) next.add(app.key);
    }
    return next;
  });
}

function toggleAllAppsImpl(ctx: AppContext): void {
  const visible = ctx.filteredUpToDate();
  ctx.uninstallSelection[1]((previous) => {
    const next = new Set(previous);
    if (ctx.allAppsSelected()) {
      for (const app of visible) next.delete(upToDateKeyOf(app));
    } else {
      for (const app of visible) next.add(upToDateKeyOf(app));
    }
    return next;
  });
}

function uninstallSelectedUpdatesImpl(ctx: AppContext): void {
  const keys = ctx
    .applicationUpdates()
    .filter((update) => ctx.selected[0]().has(keyOf(update)))
    .map((update) => keyOf(update));
  void openBatchUninstallImpl(ctx, keys);
}

function uninstallSelectedAppsImpl(ctx: AppContext): void {
  void openBatchUninstallImpl(ctx, ctx.selectedAppKeys());
}

function uninstallWslGroupImpl(ctx: AppContext, group: WslGroup): void {
  const chosen = group.updates.filter((update) => ctx.selected[0]().has(keyOf(update)));
  const keys = (chosen.length > 0 ? chosen : group.updates).map((update) => keyOf(update));
  void openBatchUninstallImpl(ctx, keys);
}

async function confirmBatchUninstallImpl(ctx: AppContext): Promise<void> {
  const pending = ctx.pendingBatchPlan[0]();
  if (!pending || pending.length === 0) return;
  if (ctx.hardBusy() || pending.some((entry) => ctx.keyOperationBlocked(entry.key))) return;
  const first = pending[0];
  if (!first) return;
  const selections: BatchUninstallSelection[] = pending.map((entry) => ({
    key: entry.key,
    selected: ctx.batchPlanSelections[0]()[entry.key] ?? [],
  }));
  const keys = pending.map((entry) => entry.key);
  closeBatchUninstallImpl(ctx);
  ctx.uninstallingBatch[1]({
    done: 0,
    total: pending.length,
    key: first.key,
    name: first.plan.name,
    package: "",
  });
  ctx.uninstallFailures[1]([]);
  ctx.uninstallError[1](null);
  try {
    const summary = await invoke<UninstallBatchSummary>("uninstall_apps", {
      keys,
      selections,
      elevateMode: "auto",
    });
    if (summary.logPath) ctx.logPath[1](summary.logPath);
  } catch (error) {
    ctx.uninstallError[1](String(error));
  } finally {
    ctx.uninstallingBatch[1](null);
    void ctx.loadQuarantine();
    void ctx.scanStartup(false);
  }
}

async function openUninstallPlanImpl(ctx: AppContext, key: string, name: string): Promise<void> {
  const target = ctx.updates[0]().find((update) => keyOf(update) === key);
  if (target && isSystemUpdate(target)) return;
  ctx.planLoading[1](true);
  ctx.pendingPlan[1](null);
  ctx.planSelected[1](new Set<string>());
  ctx.uninstallError[1](null);
  try {
    const result = await invoke<UninstallPlan>("plan_uninstall", { key });
    ctx.pendingPlan[1]({ key, plan: result });
    ctx.planSelected[1](
      new Set(result.items.filter((item) => item.enabled).map((item) => item.id)),
    );
  } catch (error) {
    const message = String(error);
    ctx.uninstallError[1](message);
    ctx.pushActivity({ name, ok: false, detail: message, tooltip: message });
  } finally {
    ctx.planLoading[1](false);
  }
}

function togglePlanItemImpl(ctx: AppContext, id: string): void {
  toggleSetValue(ctx.planSelected[1], id);
}

function toggleAllPlanItemsImpl(ctx: AppContext, current: UninstallPlan): void {
  const allSelected = current.items.every((item) => ctx.planSelected[0]().has(item.id));
  ctx.planSelected[1](
    allSelected ? new Set<string>() : new Set(current.items.map((item) => item.id)),
  );
}

async function confirmUninstallImpl(
  ctx: AppContext,
  current: UninstallPlan,
  key: string,
): Promise<void> {
  if (ctx.hardBusy() || ctx.keyOperationBlocked(key)) return;
  const selectedIds = current.items
    .filter((item) => ctx.planSelected[0]().has(item.id))
    .map((item) => item.id);
  closeUninstallPlanImpl(ctx);
  ctx.uninstalling[1]({ key, name: current.name });
  ctx.uninstallError[1](null);
  try {
    const summary = await invoke<UninstallSummary>("uninstall_app", {
      key,
      selected: selectedIds,
    });
    if (summary.logPath) ctx.logPath[1](summary.logPath);
    const count =
      summary.removedPaths.length +
      summary.removedRegistryKeys.length +
      (summary.forgottenReceipts?.length ?? 0) +
      (summary.stoppedServices?.length ?? 0) +
      Number(Boolean(summary.resetPermissions));
    ctx.pushActivity({
      name: summary.name,
      ok: true,
      detail: formatWarningDetail(t("activity.uninstalled"), summary.warnings),
      tooltip: formatUninstallTooltip(count, summary.command, summary.warnings),
    });
    ctx.removeUpdates((update) => keyOf(update) === key);
    ctx.skipped[1]((previous) => previous.filter((update) => keyOf(update) !== key));
    ctx.upToDate[1]((previous) => previous.filter((app) => upToDateKeyOf(app) !== key));
    ctx.wslApps[1]((previous) => previous.filter((app) => app.key !== key));
    ctx.unmanaged[1]((previous) => previous.filter((app) => app.key !== key));
    ctx.selected[1](
      (previous) => new Set([...previous].filter((selectedKey) => selectedKey !== key)),
    );
    ctx.uninstallSelection[1](
      (previous) => new Set([...previous].filter((selectedKey) => selectedKey !== key)),
    );
    void ctx.loadQuarantine();
    void ctx.scanStartup(false);
  } catch (error) {
    const message = String(error);
    ctx.uninstallError[1](message);
    ctx.pushActivity({ name: current.name, ok: false, detail: message, tooltip: message });
  } finally {
    ctx.uninstalling[1](null);
  }
}

function toggleCheckImpl(ctx: AppContext, update: UpdateView): void {
  toggleSetValue(ctx.selected[1], keyOf(update));
}

function toggleAllVisibleImpl(ctx: AppContext): void {
  const visible = ctx
    .hostFiltered()
    .filter((update) => !isPendingReboot(update) && !isDependencyOnly(update));
  ctx.selected[1]((previous) => {
    const next = new Set(previous);
    if (ctx.allVisibleSelected()) {
      for (const update of visible) next.delete(keyOf(update));
    } else {
      for (const update of visible) next.add(keyOf(update));
    }
    return next;
  });
}

function installWslGroupImpl(ctx: AppContext, group: WslGroup): void {
  const chosen = group.updates.filter((update) => ctx.selected[0]().has(keyOf(update)));
  const keys = (chosen.length > 0 ? chosen : group.updates).map((update) => keyOf(update));
  void ctx.installKeys(keys);
}

function retryFailedUninstallImpl(ctx: AppContext): void {
  const keys = ctx.uninstallFailures[0]().map((item) => item.key);
  if (keys.length > 0) void openBatchUninstallImpl(ctx, keys);
}

export function createUninstallActions(ctx: AppContext): UninstallApi {
  return {
    closeUninstallPlan: () => closeUninstallPlanImpl(ctx),
    closeBatchUninstall: () => closeBatchUninstallImpl(ctx),
    toggleBatchPlanItem: (key, id) => toggleBatchPlanItemImpl(ctx, key, id),
    toggleAllBatchPlanItems: (key, plan) => toggleAllBatchPlanItemsImpl(ctx, key, plan),
    toggleAppSelection: (app) => toggleAppSelectionImpl(ctx, app),
    toggleWslAppSelection: (app) => toggleWslAppSelectionImpl(ctx, app),
    toggleAllWslApps: () => toggleAllWslAppsImpl(ctx),
    toggleAllApps: () => toggleAllAppsImpl(ctx),
    uninstallSelectedUpdates: () => uninstallSelectedUpdatesImpl(ctx),
    uninstallSelectedApps: () => uninstallSelectedAppsImpl(ctx),
    uninstallWslGroup: (group) => uninstallWslGroupImpl(ctx, group),
    confirmBatchUninstall: () => confirmBatchUninstallImpl(ctx),
    openUninstallPlan: (key, name) => openUninstallPlanImpl(ctx, key, name),
    togglePlanItem: (id) => togglePlanItemImpl(ctx, id),
    toggleAllPlanItems: (current) => toggleAllPlanItemsImpl(ctx, current),
    confirmUninstall: (current, key) => confirmUninstallImpl(ctx, current, key),
    toggleCheck: (update) => toggleCheckImpl(ctx, update),
    toggleAllVisible: () => toggleAllVisibleImpl(ctx),
    installWslGroup: (group) => installWslGroupImpl(ctx, group),
    retryFailedUninstall: () => retryFailedUninstallImpl(ctx),
  };
}
