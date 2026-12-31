import { onCleanup } from "solid-js";
import { listen } from "@tauri-apps/api/event";
import { t } from "../i18n";
import type {
  ActiveOperation,
  CheckProgress,
  CleanupProgress,
  InstallBatchFinished,
  InstallProgress,
  InstallResult,
  InstallStageEvent,
  SelfUpdateProgress,
  UninstallBatchProgress,
  UninstallBatchResult,
  WslCheckProgress,
} from "../types";
import {
  formatInstallResultDetail,
  formatUninstallTooltip,
  formatWarningDetail,
  keyOf,
  upToDateKeyOf,
} from "../utils";
import type { AppContext } from "./context";

type ListenerTracker = (promise: Promise<() => void>) => void;

function createListenerRegistry() {
  let disposed = false;
  const unlisteners: Array<() => void> = [];
  const track: ListenerTracker = (promise) => {
    void promise.then((unlisten) => {
      if (disposed) unlisten();
      else unlisteners.push(unlisten);
      return undefined;
    });
  };
  const dispose = (): void => {
    disposed = true;
    for (const unlisten of unlisteners) unlisten();
  };
  return { track, dispose };
}

function appendStage(previous: CheckProgress[], next: CheckProgress): CheckProgress[] {
  const last = previous.at(-1);
  if (last && last.label === next.label && last.percent === next.percent) return previous;
  return [...previous, next];
}

function handleCheckProgress(ctx: AppContext, next: CheckProgress): void {
  ctx.checkProgress[1](next);
  ctx.checkStages[1]((previous) => appendStage(previous, next));
}

function handleSystemCheckProgress(ctx: AppContext, next: CheckProgress): void {
  ctx.systemProgress[1](next);
  ctx.systemStages[1]((previous) => appendStage(previous, next));
}

function handleWslCheckProgress(ctx: AppContext, payload: WslCheckProgress): void {
  if (payload.checkId !== ctx.wslCheckId[0]()) return;
  const next: CheckProgress = {
    label: payload.label,
    percent: payload.percent,
    message: payload.message,
  };
  ctx.wslProgress[1](next);
  ctx.wslStages[1]((previous) => appendStage(previous, next));
}

function handleInstallBatchFinished(ctx: AppContext, payload: InstallBatchFinished): void {
  if (ctx.refs.installInFlight) return;
  ctx.phase[1]("ready");
  ctx.stoppingInstall[1](false);
  ctx.progress[1](null);
  ctx.installStage[1](null);
  ctx.stageStartedAt[1](null);
  if (payload.logPath) ctx.logPath[1](payload.logPath);
  void ctx.runCheck(false, true);
}

function handleInstallProgress(ctx: AppContext, payload: InstallProgress): void {
  ctx.progress[1](payload);
  ctx.installStage[1](null);
  ctx.refs.lastStageMarker = null;
  const now = Date.now();
  ctx.stageStartedAt[1](now);
  ctx.clockTick[1](now);
}

function handleInstallStage(ctx: AppContext, payload: InstallStageEvent): void {
  const marker = `${payload.key}:${payload.stage}`;
  if (ctx.refs.lastStageMarker !== marker) {
    ctx.refs.lastStageMarker = marker;
    const now = Date.now();
    ctx.stageStartedAt[1](now);
    ctx.clockTick[1](now);
  }
  ctx.installStage[1](payload);
}

function uninstallSummaryCount(summary: UninstallBatchResult["summary"]): number {
  if (!summary) return 0;
  return (
    summary.removedPaths.length +
    summary.removedRegistryKeys.length +
    (summary.forgottenReceipts?.length ?? 0) +
    (summary.stoppedServices?.length ?? 0) +
    Number(Boolean(summary.resetPermissions))
  );
}

function applyUninstallSuccess(ctx: AppContext, result: UninstallBatchResult): void {
  const summary = result.summary;
  const count = uninstallSummaryCount(summary);
  ctx.pushActivity({
    name: result.name,
    ok: true,
    detail: formatWarningDetail(t("activity.uninstalled"), summary?.warnings ?? []),
    tooltip: formatUninstallTooltip(count, summary?.command ?? null, summary?.warnings ?? []),
  });
  if (summary?.logPath) ctx.logPath[1](summary.logPath);
  ctx.removeUpdates((update) => keyOf(update) === result.key);
  ctx.skipped[1]((previous) => previous.filter((update) => keyOf(update) !== result.key));
  ctx.upToDate[1]((previous) => previous.filter((app) => upToDateKeyOf(app) !== result.key));
  ctx.wslApps[1]((previous) => previous.filter((app) => app.key !== result.key));
  ctx.selected[1](
    (previous) => new Set([...previous].filter((selectedKey) => selectedKey !== result.key)),
  );
  ctx.uninstallSelection[1](
    (previous) => new Set([...previous].filter((selectedKey) => selectedKey !== result.key)),
  );
}

function applyUninstallFailure(ctx: AppContext, result: UninstallBatchResult): void {
  const message = result.error ?? t("activity.uninstallFailed");
  ctx.uninstallFailures[1]((previous) => [
    ...previous.filter((item) => item.key !== result.key),
    { key: result.key, name: result.name, error: message },
  ]);
  ctx.pushActivity({ name: result.name, ok: false, detail: message, tooltip: message });
}

function handleUninstallResult(ctx: AppContext, result: UninstallBatchResult): void {
  if (result.ok) applyUninstallSuccess(ctx, result);
  else applyUninstallFailure(ctx, result);
}

function applyInstallSuccess(ctx: AppContext, result: InstallResult): void {
  const matched = ctx.updates[0]().find((update) => keyOf(update) === result.key);
  if (matched) ctx.applyInstalledUpdate(matched);
  ctx.blocked[1]((previous) => previous.filter((item) => item.key !== result.key));
  ctx.installFailures[1]((previous) => previous.filter((item) => item.key !== result.key));
}

function applyInstallFailure(ctx: AppContext, result: InstallResult): void {
  const blockers = result.blockers ?? [];
  ctx.blocked[1]((previous) => {
    const rest = previous.filter((item) => item.key !== result.key);
    if (blockers.length === 0) return rest;
    return [...rest, { key: result.key, name: result.name, blockers, closeError: null }];
  });
  ctx.installFailures[1]((previous) => [
    ...previous.filter((item) => item.key !== result.key),
    {
      key: result.key,
      name: result.name,
      error: result.error ?? t("activity.updateFailed"),
    },
  ]);
}

function handleInstallResult(ctx: AppContext, result: InstallResult): void {
  ctx.installStage[1](null);
  if (result.ok) applyInstallSuccess(ctx, result);
  else applyInstallFailure(ctx, result);
  const { detail, tooltip } = formatInstallResultDetail(result.ok, result.error, result.blockers);
  ctx.pushActivity({
    name: result.name,
    ok: result.ok,
    detail,
    tooltip,
  });
}

function setupBasicEvents(ctx: AppContext, track: ListenerTracker): void {
  track(
    listen<ActiveOperation[]>("operations-changed", (event) => {
      ctx.activeOperations[1](Array.isArray(event.payload) ? event.payload : []);
    }),
  );
  track(
    listen<SelfUpdateProgress>("self-update-progress", (event) => {
      const payload = event.payload;
      ctx.selfUpdateProgress[1](payload);
      if (payload.source === "cli") ctx.cliUpdateProgress[1](payload);
    }),
  );
}

function setupCheckEvents(ctx: AppContext, track: ListenerTracker): void {
  track(
    listen<CheckProgress>("check-progress", (event) => {
      handleCheckProgress(ctx, event.payload);
    }),
  );
  track(
    listen<CheckProgress>("system-check-progress", (event) => {
      handleSystemCheckProgress(ctx, event.payload);
    }),
  );
  track(
    listen<WslCheckProgress>("wsl-check-progress", (event) => {
      handleWslCheckProgress(ctx, event.payload);
    }),
  );
  track(
    listen("self-update-check-due", () => {
      if (ctx.busy()) return;
      void ctx.checkSelfUpdate({ manual: false });
      void ctx.checkCliUpdate({ manual: false });
    }),
  );
  track(
    listen("tray-check", () => {
      if (ctx.phase[0]() === "ready" && !ctx.busy()) void ctx.runCheck();
    }),
  );
  track(
    listen("deep-link", () => {
      void ctx.consumeDeepLink();
    }),
  );
}

function setupInstallEvents(ctx: AppContext, track: ListenerTracker): void {
  track(
    listen<InstallBatchFinished>("install-batch-finished", (event) => {
      handleInstallBatchFinished(ctx, event.payload);
    }),
  );
  track(
    listen<InstallProgress>("install-progress", (event) => {
      handleInstallProgress(ctx, event.payload);
    }),
  );
  track(
    listen<InstallStageEvent>("install-stage", (event) => {
      handleInstallStage(ctx, event.payload);
    }),
  );
}

function setupCleanupEvents(ctx: AppContext, track: ListenerTracker): void {
  track(
    listen<CleanupProgress>("cleanup-progress", (event) => {
      ctx.cleanupProgress[1](event.payload);
    }),
  );
  track(
    listen("cleanup-finished", () => {
      ctx.cleanupProgress[1](null);
      ctx.stoppingCleanup[1](false);
    }),
  );
  track(
    listen<UninstallBatchProgress>("uninstall-progress", (event) => {
      ctx.uninstallingBatch[1](event.payload);
    }),
  );
  track(
    listen<UninstallBatchResult>("uninstall-result", (event) => {
      handleUninstallResult(ctx, event.payload);
    }),
  );
  track(
    listen<InstallResult>("install-result", (event) => {
      handleInstallResult(ctx, event.payload);
    }),
  );
}

export function setupEvents(ctx: AppContext): void {
  document.addEventListener("keydown", ctx.handleKeyDown);
  const registry = createListenerRegistry();
  setupBasicEvents(ctx, registry.track);
  setupCheckEvents(ctx, registry.track);
  setupInstallEvents(ctx, registry.track);
  setupCleanupEvents(ctx, registry.track);
  const clockTimer = setInterval(() => {
    if (ctx.phase[0]() === "installing") ctx.clockTick[1](Date.now());
  }, 1000);
  onCleanup(() => {
    clearInterval(clockTimer);
    document.removeEventListener("keydown", ctx.handleKeyDown);
    registry.dispose();
  });
}
