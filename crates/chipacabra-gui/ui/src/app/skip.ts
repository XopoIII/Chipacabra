import { invoke } from "@tauri-apps/api/core";
import { message as uiMessage } from "../i18n";
import type { UpdateView } from "../types";
import { displayVersion, isSystemUpdate, keyOf, mergeBy } from "../utils";
import type { AppContext } from "./context";

export interface SkipApi {
  requestSkip: (update: UpdateView) => void;
  skipUpdate: (update: UpdateView, days?: number | null) => Promise<void>;
  restoreSkipped: (update: UpdateView) => Promise<void>;
}

function requestSkipImpl(ctx: AppContext, update: UpdateView): void {
  if (isSystemUpdate(update) || ctx.busy()) return;
  ctx.skipDialogTarget[1](update);
}

function skipActivityText(update: UpdateView, days: number | null) {
  const count = days === null ? "" : String(days);
  return {
    detail: uiMessage(days === null ? "activity.skippedDetail" : "activity.skippedTimedDetail", {
      version: displayVersion(update.available),
      count,
    }),
    tooltip: uiMessage(days === null ? "activity.skippedTooltip" : "activity.skippedTimedTooltip", {
      name: update.name,
      available: update.available,
      count,
    }),
  };
}

async function skipUpdateImpl(
  ctx: AppContext,
  update: UpdateView,
  days: number | null = null,
): Promise<void> {
  if (isSystemUpdate(update)) return;
  const key = keyOf(update);
  ctx.skipDialogTarget[1](null);
  ctx.skippingKey[1](key);
  try {
    await invoke("skip_update", { profilePath: null, key, days });
    ctx.removeUpdates((candidate) => keyOf(candidate) === key);
    ctx.skipped[1]((previous) => [
      ...previous.filter((candidate) => keyOf(candidate) !== key),
      update,
    ]);
    ctx.selected[1]((previous) => {
      const next = new Set(previous);
      next.delete(key);
      return next;
    });
    const text = skipActivityText(update, days);
    ctx.pushActivity({
      name: update.name,
      ok: true,
      detail: text.detail,
      tooltip: text.tooltip,
    });
  } catch (error) {
    const message = String(error);
    ctx.pushActivity({ name: update.name, ok: false, detail: message, tooltip: message });
  } finally {
    ctx.skippingKey[1](null);
  }
}

async function restoreSkippedImpl(ctx: AppContext, update: UpdateView): Promise<void> {
  const key = keyOf(update);
  ctx.restoringKey[1](key);
  try {
    const restored = await invoke<UpdateView>("unskip_update", {
      profilePath: null,
      key,
      version: update.available,
    });
    ctx.skipped[1]((previous) =>
      previous.filter(
        (candidate) => !(keyOf(candidate) === key && candidate.available === update.available),
      ),
    );
    ctx.updates[1]((previous) => mergeBy(previous, [restored], keyOf));
    ctx.inspectorTarget[1]({ kind: "update", key: keyOf(restored) });
    ctx.pushActivity({
      name: update.name,
      ok: true,
      detail: uiMessage("activity.restoredDetail", {
        version: displayVersion(restored.available),
      }),
      tooltip: uiMessage("activity.restoredTooltip", {
        name: update.name,
        version: restored.available,
      }),
    });
  } catch (error) {
    const message = String(error);
    ctx.pushActivity({ name: update.name, ok: false, detail: message, tooltip: message });
  } finally {
    ctx.restoringKey[1](null);
  }
}

export function createSkipActions(ctx: AppContext): SkipApi {
  return {
    requestSkip: (update) => requestSkipImpl(ctx, update),
    skipUpdate: (update, days = null) => skipUpdateImpl(ctx, update, days),
    restoreSkipped: (update) => restoreSkippedImpl(ctx, update),
  };
}
