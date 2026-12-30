import { invoke } from "@tauri-apps/api/core";
import { message as uiMessage, t } from "../i18n";
import type {
  LeftoverBatchResult,
  LeftoverBatchSummary,
  LeftoverSummary,
  LeftoverView,
} from "../types";
import { formatLeftoverTooltip, formatWarningDetail } from "../utils";
import type { AppContext } from "./context";

export interface CleanupApi {
  cleanLeftover: (item: LeftoverView) => Promise<void>;
  cleanLeftoverMany: (items: LeftoverView[]) => Promise<void>;
  stopCleanup: () => Promise<void>;
}

function applyLeftoverBatchResult(ctx: AppContext, result: LeftoverBatchResult): boolean {
  if (result.ok && result.summary) {
    const detail = result.summary;
    if (detail.logPath) ctx.logPath[1](detail.logPath);
    ctx.pushActivity({
      name: detail.name,
      ok: true,
      detail: formatWarningDetail(t("activity.cleanedUp"), detail.warnings),
      tooltip: formatLeftoverTooltip(detail.removed, detail.notes, detail.warnings),
    });
    ctx.leftovers[1]((previous) => previous.filter((entry) => entry.id !== result.id));
    return true;
  }
  const message = result.error ?? "cleanup failed";
  if (message.includes("leftover was not found")) {
    ctx.leftovers[1]((previous) => previous.filter((entry) => entry.id !== result.id));
    ctx.pushActivity({
      name: result.name,
      ok: true,
      detail: uiMessage("activity.alreadyRemoved"),
      tooltip: message,
    });
  } else {
    ctx.leftoverError[1](message);
    ctx.pushActivity({
      name: result.name,
      ok: false,
      detail: message,
      tooltip: message,
    });
  }
  return false;
}

async function cleanLeftoverImpl(ctx: AppContext, item: LeftoverView): Promise<void> {
  if (ctx.cleanupBusy() || ctx.leftoverOperationBlocked(item)) return;
  ctx.cleaningLeftover[1](item.id);
  ctx.leftoverError[1](null);
  ctx.cleanupProgress[1]({
    kind: "leftovers",
    label: item.name,
    current: item.name,
    done: 0,
    total: 1,
    cancellable: true,
  });
  try {
    const summary = await invoke<LeftoverSummary>("clean_leftover", { id: item.id });
    if (summary.logPath) ctx.logPath[1](summary.logPath);
    ctx.pushActivity({
      name: summary.name,
      ok: true,
      detail: formatWarningDetail(t("activity.cleanedUp"), summary.warnings),
      tooltip: formatLeftoverTooltip(summary.removed, summary.notes, summary.warnings),
    });
    ctx.leftovers[1]((previous) => previous.filter((entry) => entry.id !== item.id));
    void ctx.loadQuarantine();
    ctx.confirmLeftover[1](null);
  } catch (error) {
    const message = String(error);
    if (message.includes("leftover was not found")) {
      ctx.leftovers[1]((previous) => previous.filter((entry) => entry.id !== item.id));
      ctx.confirmLeftover[1](null);
      ctx.pushActivity({
        name: item.name,
        ok: true,
        detail: uiMessage("activity.alreadyRemoved"),
        tooltip: message,
      });
      return;
    }
    ctx.leftoverError[1](message);
    ctx.pushActivity({ name: item.name, ok: false, detail: message, tooltip: message });
  } finally {
    ctx.cleaningLeftover[1](null);
    ctx.cleanupProgress[1](null);
    ctx.stoppingCleanup[1](false);
  }
}

async function cleanLeftoverManyImpl(ctx: AppContext, items: LeftoverView[]): Promise<void> {
  const allowed = items.filter((item) => !ctx.leftoverOperationBlocked(item));
  if (allowed.length === 0 || ctx.cleanupBusy()) return;
  ctx.confirmLeftover[1](null);
  ctx.leftoverError[1](null);
  ctx.cleanupProgress[1]({
    kind: "leftovers",
    label: t("cleanup.deleteAll"),
    current: allowed[0]?.name ?? null,
    done: 0,
    total: allowed.length,
    cancellable: true,
  });
  try {
    const summary = await invoke<LeftoverBatchSummary>("clean_leftovers", {
      items: allowed.map((item) => ({ id: item.id, name: item.name })),
    });
    let cleaned = 0;
    for (const result of summary?.results ?? []) {
      if (applyLeftoverBatchResult(ctx, result)) cleaned += 1;
    }
    if (cleaned > 0) void ctx.loadQuarantine();
    if (summary?.cancelled) {
      ctx.pushActivity({
        name: t("cleanup.deleteAll"),
        ok: true,
        detail: uiMessage("activity.cleanupStopped"),
        tooltip: uiMessage("activity.cleanupStopped"),
      });
    }
  } catch (error) {
    const message = String(error);
    ctx.leftoverError[1](message);
    ctx.pushActivity({
      name: t("cleanup.deleteAll"),
      ok: false,
      detail: message,
      tooltip: message,
    });
  } finally {
    ctx.cleanupProgress[1](null);
    ctx.stoppingCleanup[1](false);
  }
}

async function stopCleanupImpl(ctx: AppContext): Promise<void> {
  if (ctx.stoppingCleanup[0]()) return;
  ctx.stoppingCleanup[1](true);
  try {
    const operation = ctx.activeOperations[0]().find(
      (item) => item.kind === "leftover" || item.kind === "maintenance",
    );
    if (operation) await invoke("cancel_operation", { id: operation.id });
    else await invoke("cancel_cleanup");
  } catch {
    ctx.stoppingCleanup[1](false);
  }
}

export function createCleanupActions(ctx: AppContext): CleanupApi {
  return {
    cleanLeftover: (item) => cleanLeftoverImpl(ctx, item),
    cleanLeftoverMany: (items) => cleanLeftoverManyImpl(ctx, items),
    stopCleanup: () => stopCleanupImpl(ctx),
  };
}
