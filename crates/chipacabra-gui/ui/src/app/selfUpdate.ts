import { invoke } from "@tauri-apps/api/core";
import { t } from "../i18n";
import type { CliUpdateInfo, FullUpdateOutcome, SelfUpdateInfo } from "../types";
import type { AppContext } from "./context";

export interface SelfUpdateApi {
  checkSelfUpdate: (options?: { manual?: boolean }) => Promise<void>;
  installSelfUpdate: () => Promise<void>;
  installFullUpdate: () => Promise<void>;
  checkCliUpdate: (options?: { manual?: boolean }) => Promise<void>;
  installCliUpdate: () => Promise<void>;
}

function notifyUpdateOnce(component: "app" | "cli", version: string): void {
  const body = t(component === "app" ? "notify.selfUpdateBody" : "notify.cliUpdateBody", {
    version,
  });
  void invoke("notify_self_update", {
    component,
    version,
    title: "Chipacabra",
    body,
  }).catch(() => {});
}

async function checkSelfUpdateImpl(
  ctx: AppContext,
  options: { manual?: boolean } = {},
): Promise<void> {
  const manual = options.manual !== false;
  ctx.selfUpdateBusy[1](true);
  if (manual) {
    ctx.selfUpdateError[1](null);
    ctx.selfUpdateMessage[1](null);
  }
  try {
    const result = await invoke<SelfUpdateInfo | null>("self_update_check");
    ctx.selfUpdate[1](result);
    if (result && result.version !== result.currentVersion) {
      notifyUpdateOnce("app", result.version);
    }
    if (!result && manual) {
      ctx.selfUpdateMessage[1](t("settings.selfUpdateUpToDate"));
    }
  } catch (error) {
    if (manual) ctx.selfUpdateError[1](String(error));
  } finally {
    ctx.selfUpdateBusy[1](false);
  }
}

async function installSelfUpdateImpl(ctx: AppContext): Promise<void> {
  ctx.selfUpdateBusy[1](true);
  ctx.selfUpdateInstalling[1](true);
  ctx.selfUpdateError[1](null);
  ctx.selfUpdateProgress[1](null);
  try {
    await invoke("self_update_install");
    ctx.selfUpdate[1](null);
    ctx.selfUpdateMessage[1](t("settings.selfUpdateInstalled"));
  } catch (error) {
    ctx.selfUpdateError[1](String(error));
  } finally {
    ctx.selfUpdateBusy[1](false);
    ctx.selfUpdateInstalling[1](false);
    ctx.selfUpdateProgress[1](null);
  }
}

async function installFullUpdateImpl(ctx: AppContext): Promise<void> {
  ctx.selfUpdateBusy[1](true);
  ctx.selfUpdateInstalling[1](true);
  ctx.selfUpdateError[1](null);
  ctx.selfUpdateMessage[1](null);
  ctx.selfUpdateProgress[1](null);
  try {
    const outcome = await invoke<FullUpdateOutcome | undefined>("full_update_install");
    if (outcome?.cliUpdated || !outcome) ctx.cliUpdate[1](null);
    if (outcome?.guiUpdated || !outcome) ctx.selfUpdate[1](null);
    ctx.selfUpdateMessage[1](t("updateDialog.done"));
    if (outcome && !outcome.restarted) {
      ctx.updateDialogOpen[1](false);
    }
  } catch (error) {
    ctx.selfUpdateError[1](String(error));
  } finally {
    ctx.selfUpdateBusy[1](false);
    ctx.selfUpdateInstalling[1](false);
    ctx.selfUpdateProgress[1](null);
  }
}

async function checkCliUpdateImpl(
  ctx: AppContext,
  options: { manual?: boolean } = {},
): Promise<void> {
  const manual = options.manual !== false;
  ctx.cliUpdateBusy[1](true);
  if (manual) {
    ctx.cliUpdateError[1](null);
    ctx.cliUpdateMessage[1](null);
  }
  try {
    const result = await invoke<CliUpdateInfo | null>("cli_update_check");
    ctx.cliUpdate[1](result);
    if (result && result.version !== result.currentVersion) {
      notifyUpdateOnce("cli", result.version);
    }
    if (!result && manual) ctx.cliUpdateMessage[1](t("settings.cliUpdateUpToDate"));
  } catch (error) {
    if (manual) ctx.cliUpdateError[1](String(error));
  } finally {
    ctx.cliUpdateBusy[1](false);
  }
}

async function installCliUpdateImpl(ctx: AppContext): Promise<void> {
  ctx.cliUpdateBusy[1](true);
  ctx.selfUpdateInstalling[1](true);
  ctx.cliUpdateError[1](null);
  ctx.cliUpdateMessage[1](null);
  ctx.cliUpdateProgress[1](null);
  try {
    await invoke("cli_update_install");
    ctx.cliUpdate[1](null);
    ctx.cliUpdateMessage[1](t("settings.cliUpdateInstalled"));
  } catch (error) {
    ctx.cliUpdateError[1](String(error));
  } finally {
    ctx.cliUpdateBusy[1](false);
    ctx.selfUpdateInstalling[1](false);
    ctx.cliUpdateProgress[1](null);
  }
}

export function createSelfUpdateActions(ctx: AppContext): SelfUpdateApi {
  return {
    checkSelfUpdate: (options = {}) => checkSelfUpdateImpl(ctx, options),
    installSelfUpdate: () => installSelfUpdateImpl(ctx),
    installFullUpdate: () => installFullUpdateImpl(ctx),
    checkCliUpdate: (options = {}) => checkCliUpdateImpl(ctx, options),
    installCliUpdate: () => installCliUpdateImpl(ctx),
  };
}
