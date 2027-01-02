import { invoke } from "@tauri-apps/api/core";
import { t } from "../i18n";
import type {
  ConflictPick,
  ConflictResolution,
  DeviceLogin,
  GistSummary,
  GithubStatus,
  SyncConflict,
  SyncInfo,
  SyncOutcome,
  TouchIdStatus,
} from "../types";
import type { AppContext } from "./context";

export interface GithubApi {
  invokeGithub: <T>(command: string, args?: Record<string, unknown>) => Promise<T | undefined>;
  openSettings: () => void;
  loadGists: () => Promise<void>;
  loadTouchId: () => Promise<void>;
  enableTouchId: () => Promise<void>;
  startGithubLogin: () => Promise<void>;
  cancelGithubLogin: () => Promise<void>;
  saveGithubToken: () => Promise<void>;
  logoutGithub: () => Promise<void>;
  syncWithGist: (command: string, args: Record<string, unknown>) => Promise<void>;
  resolveSyncConflicts: (picks: ConflictPick[]) => Promise<void>;
  deleteSync: () => Promise<void>;
  disconnectSync: () => Promise<void>;
}

export function conflictKey(conflict: SyncConflict): string {
  return `${conflict.provider}\u0000${conflict.distro ?? ""}\u0000${conflict.name}`;
}

async function invokeGithubImpl<T>(
  ctx: AppContext,
  command: string,
  args?: Record<string, unknown>,
): Promise<T | undefined> {
  try {
    return await (args === undefined ? invoke<T>(command) : invoke<T>(command, args));
  } catch (error) {
    ctx.githubError[1](String(error));
    return undefined;
  }
}

async function loadGistsImpl(ctx: AppContext): Promise<void> {
  const list = await invokeGithubImpl<GistSummary[]>(ctx, "github_sync_list_gists");
  if (list) ctx.gists[1](list);
}

async function loadTouchIdImpl(ctx: AppContext): Promise<void> {
  try {
    const status = await invoke<TouchIdStatus | null>("touch_id_status");
    if (status) {
      ctx.touchIdStatus[1](status);
      if (status.enabled) ctx.touchIdError[1](null);
    }
  } catch {
    ctx.touchIdStatus[1](null);
  }
}

async function loadGithubStatusImpl(ctx: AppContext): Promise<void> {
  const status = await invokeGithubImpl<GithubStatus>(ctx, "github_status");
  if (status) {
    ctx.githubStatus[1](status);
    if (status.authenticated) void loadGistsImpl(ctx);
  }
}

async function loadGithubSyncInfoImpl(ctx: AppContext): Promise<void> {
  const info = await invokeGithubImpl<SyncInfo>(ctx, "github_sync_info");
  if (info) ctx.syncInfo[1](info);
}

function openSettingsImpl(ctx: AppContext): void {
  ctx.selectTab("settings");
  ctx.githubError[1](null);
  ctx.touchIdError[1](null);
  void loadTouchIdImpl(ctx);
  void loadGithubStatusImpl(ctx);
  void loadGithubSyncInfoImpl(ctx);
}

async function enableTouchIdImpl(ctx: AppContext): Promise<void> {
  ctx.touchIdBusy[1](true);
  ctx.touchIdError[1](null);
  try {
    const status = await invoke<TouchIdStatus>("enable_touch_id");
    ctx.touchIdStatus[1](status);
  } catch (error) {
    ctx.touchIdError[1](String(error));
  } finally {
    ctx.touchIdBusy[1](false);
  }
}

async function startGithubLoginImpl(ctx: AppContext): Promise<void> {
  ctx.githubBusy[1](true);
  ctx.githubError[1](null);
  ctx.githubLogin[1](null);
  const login = await invokeGithubImpl<DeviceLogin>(ctx, "github_login_start");
  if (login) {
    ctx.githubLogin[1](login);
    void invokeGithubImpl(ctx, "github_open_browser", { url: login.verificationUri });
    const status = await invokeGithubImpl<GithubStatus>(ctx, "github_login_poll");
    if (status) {
      ctx.githubStatus[1](status);
      ctx.githubError[1](null);
      if (status.authenticated) void loadGistsImpl(ctx);
    }
  }
  ctx.githubLogin[1](null);
  ctx.githubBusy[1](false);
}

async function cancelGithubLoginImpl(ctx: AppContext): Promise<void> {
  ctx.githubError[1](null);
  await invokeGithubImpl(ctx, "github_login_cancel");
}

async function saveGithubTokenImpl(ctx: AppContext): Promise<void> {
  ctx.githubBusy[1](true);
  ctx.githubError[1](null);
  const status = await invokeGithubImpl<GithubStatus>(ctx, "github_login_token", {
    token: ctx.githubTokenInput[0](),
  });
  if (status) {
    ctx.githubStatus[1](status);
    ctx.githubTokenInput[1]("");
    ctx.githubTokenOpen[1](false);
    if (status.authenticated) void loadGistsImpl(ctx);
  }
  ctx.githubBusy[1](false);
}

async function logoutGithubImpl(ctx: AppContext): Promise<void> {
  ctx.githubBusy[1](true);
  ctx.githubError[1](null);
  const status = await invokeGithubImpl<GithubStatus>(ctx, "github_logout");
  if (status) {
    ctx.githubStatus[1](status);
    ctx.gists[1]([]);
  }
  ctx.githubBusy[1](false);
}

function applySyncOutcomeImpl(ctx: AppContext, outcome: SyncOutcome): void {
  if (outcome.gistId) {
    ctx.syncInfo[1]((previous) => ({
      ...(previous ?? { lastSync: null }),
      gistId: outcome.gistId,
    }));
  }
  if (outcome.report) {
    const report = outcome.report;
    ctx.syncInfo[1]({
      gistId: report.gistId,
      lastSync: {
        at: Math.floor(Date.now() / 1000),
        added: report.added,
        updated: report.updated,
        removed: report.removed,
        rules: report.rules,
      },
    });
    ctx.syncMessage[1](
      t("settings.syncMessage", {
        added: report.added,
        updated: report.updated,
        removed: report.removed,
        rules: report.rules,
      }),
    );
    ctx.syncConflicts[1]([]);
    ctx.syncResolutions[1]({});
    ctx.syncError[1](null);
    void loadGistsImpl(ctx);
  }
  if (outcome.conflicts && outcome.conflicts.length > 0) {
    ctx.syncConflicts[1](outcome.conflicts);
    ctx.syncMessage[1](null);
  }
}

async function syncWithGistImpl(
  ctx: AppContext,
  command: string,
  args: Record<string, unknown>,
): Promise<void> {
  ctx.syncBusy[1](true);
  ctx.githubError[1](null);
  ctx.syncMessage[1](null);
  ctx.syncConflicts[1]([]);
  ctx.syncResolutions[1]({});
  const outcome = await invokeGithubImpl<SyncOutcome>(ctx, command, args);
  if (outcome) applySyncOutcomeImpl(ctx, outcome);
  ctx.syncBusy[1](false);
}

async function resolveSyncConflictsImpl(ctx: AppContext, picks: ConflictPick[]): Promise<void> {
  const chosen: Record<string, ConflictResolution> = { ...ctx.syncResolutions[0]() };
  for (const pick of picks) {
    chosen[conflictKey(pick.conflict)] = {
      name: pick.conflict.name,
      provider: pick.conflict.provider,
      distro: pick.conflict.distro ?? null,
      side: pick.side,
    };
  }
  ctx.syncResolutions[1](chosen);
  ctx.syncBusy[1](true);
  ctx.githubError[1](null);
  ctx.syncMessage[1](null);
  const outcome = await invokeGithubImpl<SyncOutcome>(ctx, "github_sync_resolve", {
    profilePath: null,
    resolutions: Object.values(chosen),
  });
  if (outcome) applySyncOutcomeImpl(ctx, outcome);
  ctx.syncBusy[1](false);
}

async function deleteSyncImpl(ctx: AppContext): Promise<void> {
  ctx.syncBusy[1](true);
  ctx.githubError[1](null);
  ctx.syncMessage[1](null);
  ctx.syncConflicts[1]([]);
  ctx.syncResolutions[1]({});
  const info = await invokeGithubImpl<SyncInfo>(ctx, "github_sync_delete");
  if (info) {
    ctx.syncInfo[1](info);
    ctx.syncMessage[1](null);
    ctx.syncConfirmDelete[1](false);
  }
  ctx.syncBusy[1](false);
}

async function disconnectSyncImpl(ctx: AppContext): Promise<void> {
  ctx.syncBusy[1](true);
  ctx.githubError[1](null);
  ctx.syncMessage[1](null);
  ctx.syncConfirmDelete[1](false);
  ctx.syncConflicts[1]([]);
  ctx.syncResolutions[1]({});
  const info = await invokeGithubImpl<SyncInfo>(ctx, "github_sync_disconnect");
  if (info) {
    ctx.syncInfo[1](info);
    ctx.syncMessage[1](null);
  }
  ctx.syncBusy[1](false);
}

export function createGithubActions(ctx: AppContext): GithubApi {
  return {
    invokeGithub: (command, args) => invokeGithubImpl(ctx, command, args),
    openSettings: () => openSettingsImpl(ctx),
    loadGists: () => loadGistsImpl(ctx),
    loadTouchId: () => loadTouchIdImpl(ctx),
    enableTouchId: () => enableTouchIdImpl(ctx),
    startGithubLogin: () => startGithubLoginImpl(ctx),
    cancelGithubLogin: () => cancelGithubLoginImpl(ctx),
    saveGithubToken: () => saveGithubTokenImpl(ctx),
    logoutGithub: () => logoutGithubImpl(ctx),
    syncWithGist: (command, args) => syncWithGistImpl(ctx, command, args),
    resolveSyncConflicts: (picks) => resolveSyncConflictsImpl(ctx, picks),
    deleteSync: () => deleteSyncImpl(ctx),
    disconnectSync: () => disconnectSyncImpl(ctx),
  };
}
