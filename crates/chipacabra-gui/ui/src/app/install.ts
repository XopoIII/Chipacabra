import { invoke } from "@tauri-apps/api/core";
import { t } from "../i18n";
import type {
  AurHelpersView,
  AurSessionStart,
  AurSessionSummary,
  BlockedUpdate,
  InstallSummary,
} from "../types";
import { isElevationCancelled, isPendingReboot, keyOf } from "../utils";
import type { AppContext } from "./context";

export interface InstallApi {
  installSelected: () => Promise<void>;
  installKeys: (keys: string[], elevateMode?: "auto" | "never") => Promise<void>;
  stopInstall: () => Promise<void>;
  retryFailedUpdates: () => void;
  continueWithoutAdmin: () => void;
  closeBlockersAndRetry: (entry: BlockedUpdate) => Promise<void>;
  selectAurHelper: (helper: string) => void;
  closeAurConfirm: () => void;
  confirmAurUpdate: () => Promise<void>;
  startAurAll: () => Promise<void>;
  finishAurSession: (summary: AurSessionSummary | null, error?: string) => void;
}

type AurConfirmRequest = {
  keys: string[];
  regularKeys: string[];
  all: boolean;
  count: number;
};

type AurUpdateRequest = {
  keys: string[];
  regularKeys: string[];
  all: boolean;
  helper: string;
};

function canStartInstall(ctx: AppContext): boolean {
  return (
    !ctx.refs.installInFlight &&
    ctx.activeOperations[0]().length === 0 &&
    ctx.phase[0]() === "ready"
  );
}

function prepareInstallUi(ctx: AppContext): void {
  ctx.phase[1]("installing");
  ctx.installError[1](null);
  ctx.elevationCancelled[1](null);
  ctx.uninstallError[1](null);
  ctx.installFailures[1]([]);
  ctx.progress[1](null);
  ctx.installStage[1](null);
  ctx.stageStartedAt[1](null);
  ctx.refs.lastStageMarker = null;
  ctx.closeUninstallPlan();
  ctx.closeBatchUninstall();
}

async function openAurConfirmImpl(ctx: AppContext, request: AurConfirmRequest): Promise<void> {
  try {
    const helpers = await invoke<AurHelpersView>("aur_helpers");
    if (helpers.installed.length === 0) {
      ctx.installError[1](t("aur.noHelper"));
      return;
    }
    const saved = helpers.saved && helpers.installed.includes(helpers.saved) ? helpers.saved : null;
    const selectedHelper =
      helpers.selected && helpers.installed.includes(helpers.selected) ? helpers.selected : null;
    ctx.aurConfirm[1]({
      keys: request.keys,
      regularKeys: request.regularKeys,
      all: request.all,
      count: request.count,
      helpers: helpers.installed,
      helper: saved ?? selectedHelper ?? helpers.installed[0] ?? null,
    });
  } catch (error) {
    ctx.installError[1](String(error));
  }
}

async function runAurUpdateImpl(ctx: AppContext, request: AurUpdateRequest): Promise<void> {
  if (!canStartInstall(ctx)) return;
  ctx.refs.installInFlight = true;
  ctx.stoppingInstall[1](false);
  let terminalStarted = false;
  try {
    prepareInstallUi(ctx);
    if (request.regularKeys.length > 0) {
      const summary = await invoke<InstallSummary>("install_updates", {
        profilePath: null,
        keys: request.regularKeys,
        elevateMode: "auto",
      });
      if (summary.logPath) ctx.logPath[1](summary.logPath);
      if (summary.failed > 0 || summary.cancelled) {
        ctx.pushActivity({
          name: t("aur.updateAll"),
          ok: false,
          detail: t("aur.skippedAfterRepository"),
          tooltip: t("aur.skippedAfterRepository"),
        });
        return;
      }
    }
    const session = await invoke<AurSessionStart>("aur_session_start", {
      profilePath: null,
      keys: request.all ? [] : request.keys,
      all: request.all,
      helper: request.helper,
      cols: 100,
      rows: 28,
    });
    terminalStarted = true;
    ctx.aurSession[1](session);
  } catch (error) {
    const message = String(error);
    ctx.installError[1](message);
    ctx.pushActivity({
      name: t("aur.sessionFailed"),
      ok: false,
      detail: message,
      tooltip: message,
    });
  } finally {
    if (!terminalStarted) {
      ctx.refs.installInFlight = false;
      ctx.phase[1]("ready");
    }
  }
}

function finishAurSessionImpl(
  ctx: AppContext,
  summary: AurSessionSummary | null,
  error?: string,
): void {
  ctx.aurSession[1](null);
  ctx.refs.installInFlight = false;
  ctx.stoppingInstall[1](false);
  ctx.phase[1]("ready");
  if (summary) {
    if (summary.logPath) ctx.logPath[1](summary.logPath);
    const updated = summary.outcomes.filter((item) => item.kind === "updated").length;
    const pending = summary.outcomes.filter((item) => item.kind === "pending").length;
    const failed = summary.outcomes.filter((item) => item.kind === "failed").length;
    const cancelled = summary.outcomes.some((item) => item.kind === "cancelled");
    ctx.pushActivity({
      name: t("aur.sessionFinished"),
      ok: failed === 0 && !cancelled,
      detail: t("aur.sessionSummary", {
        updated: String(updated),
        pending: String(pending),
        failed: String(failed),
      }),
      tooltip: summary.outcomes.map((item) => `${item.name}: ${item.kind}`).join("\n"),
    });
  } else if (error) {
    ctx.installError[1](error);
    ctx.pushActivity({
      name: t("aur.sessionFailed"),
      ok: false,
      detail: error,
      tooltip: error,
    });
  }
}

async function invokeInstallUpdates(
  ctx: AppContext,
  keys: string[],
  elevateMode: "auto" | "never",
): Promise<void> {
  try {
    const summary = await invoke<InstallSummary>("install_updates", {
      profilePath: null,
      keys,
      elevateMode,
    });
    if (summary.logPath) ctx.logPath[1](summary.logPath);
  } catch (error) {
    const message = String(error);
    if (isElevationCancelled(message)) {
      ctx.elevationCancelled[1](keys);
    } else {
      ctx.installError[1](message);
    }
  }
}

async function installRegularKeysImpl(
  ctx: AppContext,
  keys: string[],
  elevateMode: "auto" | "never",
): Promise<void> {
  if (!canStartInstall(ctx)) return;
  ctx.refs.installInFlight = true;
  ctx.stoppingInstall[1](false);
  try {
    prepareInstallUi(ctx);
    await invokeInstallUpdates(ctx, keys, elevateMode);
    ctx.installStage[1](null);
    ctx.stageStartedAt[1](null);
    ctx.phase[1]("ready");
  } finally {
    ctx.stoppingInstall[1](false);
    ctx.refs.installInFlight = false;
  }
}

async function installKeysImpl(
  ctx: AppContext,
  keys: string[],
  elevateMode: "auto" | "never" = "auto",
): Promise<void> {
  if (!canStartInstall(ctx)) return;
  const aurKeys = keys.filter((key) =>
    ctx.updates[0]().some((update) => keyOf(update) === key && update.provider === "aur"),
  );
  if (aurKeys.length === 0) {
    await installRegularKeysImpl(ctx, keys, elevateMode);
    return;
  }
  const aurSet = new Set(aurKeys);
  const regularKeys = keys.filter((key) => !aurSet.has(key));
  await openAurConfirmImpl(ctx, {
    keys: aurKeys,
    regularKeys,
    all: false,
    count: aurKeys.length,
  });
}

async function confirmAurUpdateImpl(ctx: AppContext): Promise<void> {
  const pending = ctx.aurConfirm[0]();
  const helper = pending?.helper;
  if (!pending || !helper) return;
  ctx.aurConfirm[1](null);
  if (pending.helpers.length > 1) {
    try {
      await invoke("aur_set_helper", { helper });
    } catch (error) {
      ctx.installError[1](String(error));
      return;
    }
  }
  await runAurUpdateImpl(ctx, {
    keys: pending.keys,
    regularKeys: pending.regularKeys,
    all: pending.all,
    helper,
  });
}

async function startAurAllImpl(ctx: AppContext): Promise<void> {
  if (!canStartInstall(ctx)) return;
  const count = ctx.updates[0]().filter((update) => update.provider === "aur").length;
  if (count === 0) return;
  await openAurConfirmImpl(ctx, { keys: [], regularKeys: [], all: true, count });
}

async function stopInstallImpl(ctx: AppContext): Promise<void> {
  if (ctx.stoppingInstall[0]()) return;
  ctx.stoppingInstall[1](true);
  try {
    const operation = ctx.activeOperations[0]().find((item) => item.kind === "install");
    if (operation) await invoke("cancel_operation", { id: operation.id });
    else await invoke("cancel_install");
  } catch {
    ctx.stoppingInstall[1](false);
  }
}

async function closeBlockersAndRetryImpl(ctx: AppContext, entry: BlockedUpdate): Promise<void> {
  if (ctx.busy()) return;
  try {
    await invoke("close_blockers", { key: entry.key });
    ctx.blocked[1]((previous) => previous.filter((item) => item.key !== entry.key));
    await installKeysImpl(ctx, [entry.key]);
  } catch (error) {
    const message = String(error);
    ctx.blocked[1]((previous) =>
      previous.map((item) => (item.key === entry.key ? { ...item, closeError: message } : item)),
    );
  }
}

async function installSelectedImpl(ctx: AppContext): Promise<void> {
  const keys = ctx
    .tabUpdates()
    .filter(
      (update) =>
        !update.wslDistro && !isPendingReboot(update) && ctx.selected[0]().has(keyOf(update)),
    )
    .map((update) => keyOf(update));
  await installKeysImpl(ctx, keys);
}

function retryFailedUpdatesImpl(ctx: AppContext): void {
  const keys = ctx.installFailures[0]().map((item) => item.key);
  if (keys.length > 0) void installKeysImpl(ctx, keys);
}

function continueWithoutAdminImpl(ctx: AppContext): void {
  const keys = ctx.elevationCancelled[0]();
  ctx.elevationCancelled[1](null);
  if (keys && keys.length > 0) void installKeysImpl(ctx, keys, "never");
}

function selectAurHelperImpl(ctx: AppContext, helper: string): void {
  ctx.aurConfirm[1]((previous) => (previous ? { ...previous, helper } : previous));
}

function closeAurConfirmImpl(ctx: AppContext): void {
  ctx.aurConfirm[1](null);
}

export function createInstallActions(ctx: AppContext): InstallApi {
  return {
    installSelected: () => installSelectedImpl(ctx),
    installKeys: (keys, elevateMode = "auto") => installKeysImpl(ctx, keys, elevateMode),
    stopInstall: () => stopInstallImpl(ctx),
    retryFailedUpdates: () => retryFailedUpdatesImpl(ctx),
    continueWithoutAdmin: () => continueWithoutAdminImpl(ctx),
    closeBlockersAndRetry: (entry) => closeBlockersAndRetryImpl(ctx, entry),
    selectAurHelper: (helper) => selectAurHelperImpl(ctx, helper),
    closeAurConfirm: () => closeAurConfirmImpl(ctx),
    confirmAurUpdate: () => confirmAurUpdateImpl(ctx),
    startAurAll: () => startAurAllImpl(ctx),
    finishAurSession: (summary, error) => finishAurSessionImpl(ctx, summary, error),
  };
}
