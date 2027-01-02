import { invoke } from "@tauri-apps/api/core";
import { t } from "../i18n";
import type { LinkedStartupApp, StartupEntry, StartupReport } from "../types";
import { isElevationCancelled, upToDateKeyOf } from "../utils";
import type { AppContext } from "./context";

export interface StartupApi {
  scanStartup: (detailed: boolean) => Promise<void>;
  ensureStartupLoaded: () => Promise<void>;
  toggleStartupAdvanced: () => void;
  linkedStartupApp: (entry: StartupEntry) => LinkedStartupApp | null;
  startupAction: (
    entry: StartupEntry,
    action: "stop" | "start" | "disable" | "enable",
  ) => Promise<void>;
  openStartupDeleteDialog: (entry: StartupEntry) => void;
  closeStartupDeleteDialog: () => void;
  confirmStartupDelete: (cleanRelated: boolean, uninstallApp: boolean) => Promise<void>;
  openStartupApp: (linked: LinkedStartupApp) => void;
}

function normalizePath(path: string | null | undefined): string {
  return (path ?? "").replaceAll("\\", "/").replace(/\/+$/u, "").toLowerCase();
}

function compactName(value: string): string {
  return value.toLowerCase().replaceAll(/[^a-z0-9]+/gu, "");
}

// oxlint-disable-next-line complexity -- path, bundle id and name matching are kept in one matcher
function matchLinkedApp(ctx: AppContext, entry: StartupEntry): LinkedStartupApp | null {
  const program = normalizePath(entry.program);
  const entryName = entry.name.toLowerCase();
  const entryCompact = compactName(entry.name);
  const reverseDns = entry.name.includes(".");
  type Candidate = LinkedStartupApp & {
    executablePath: string | null;
    bundleId: string | null;
  };
  const candidates: Candidate[] = [
    ...ctx.upToDate[0]().map((app) => ({
      kind: "upToDate" as const,
      key: upToDateKeyOf(app),
      name: app.name,
      installPath: app.installPath ?? null,
      executablePath: app.executablePath ?? null,
      bundleId: app.bundleId ?? null,
    })),
    ...ctx.unmanaged[0]().map((app) => ({
      kind: "unmanaged" as const,
      key: app.key ?? `unmanaged:${app.name}`,
      name: app.name,
      installPath: app.installPath ?? null,
      executablePath: null,
      bundleId: app.bundleId ?? null,
    })),
  ];
  for (const candidate of candidates) {
    const install = normalizePath(candidate.installPath);
    const executable = normalizePath(candidate.executablePath);
    if (
      program &&
      ((install && (program === install || program.startsWith(`${install}/`))) ||
        (executable && program === executable))
    ) {
      return candidate;
    }
    const bundleId = candidate.bundleId?.toLowerCase();
    if (
      bundleId &&
      (entryName === bundleId ||
        entryName.startsWith(`${bundleId}.`) ||
        entryName.startsWith(`${bundleId}-`))
    ) {
      return candidate;
    }
    if (reverseDns) continue;
    const appName = candidate.name.toLowerCase();
    const appCompact = compactName(candidate.name);
    if (appName === entryName || (appCompact.length >= 4 && entryCompact.includes(appCompact))) {
      return candidate;
    }
  }
  return null;
}

function reportStartupActionError(ctx: AppContext, name: string, error: unknown): void {
  const message = String(error);
  if (isElevationCancelled(message)) return;
  ctx.startupError[1](message);
  ctx.pushActivity({ name, ok: false, detail: message, tooltip: message });
}

export function createStartupActions(ctx: AppContext): StartupApi {
  async function scanStartup(detailed: boolean): Promise<void> {
    if (ctx.startupLoading[0]()) return;
    ctx.startupLoading[1](true);
    ctx.startupError[1](null);
    try {
      const report = await invoke<StartupReport>("autostart_scan", { detailed });
      ctx.startupReport[1](report);
    } catch (error) {
      ctx.startupError[1](String(error));
    } finally {
      ctx.startupLoading[1](false);
    }
  }

  async function ensureStartupLoaded(): Promise<void> {
    if (ctx.startupReport[0]() !== null || ctx.startupLoading[0]()) return;
    await scanStartup(false);
  }

  function toggleStartupAdvanced(): void {
    ctx.startupAdvanced[1]((value) => !value);
  }

  function linkedStartupApp(entry: StartupEntry): LinkedStartupApp | null {
    return matchLinkedApp(ctx, entry);
  }

  async function startupAction(
    entry: StartupEntry,
    action: "stop" | "start" | "disable" | "enable",
  ): Promise<void> {
    if (ctx.startupBusyId[0]() !== null) return;
    ctx.startupBusyId[1](entry.id);
    ctx.startupError[1](null);
    try {
      await invoke("startup_action", { id: entry.id, action, cleanRelated: false });
      await scanStartup(ctx.startupReport[0]()?.detailed ?? false);
      void ctx.loadQuarantine();
      void ctx.loadHistory?.();
      ctx.pushActivity({
        name: entry.name,
        ok: true,
        detail: t(`startup.action.${action}` as "startup.action.stop"),
        tooltip: t(`startup.action.${action}` as "startup.action.stop"),
      });
    } catch (error) {
      reportStartupActionError(ctx, entry.name, error);
    } finally {
      ctx.startupBusyId[1](null);
    }
  }

  function openStartupDeleteDialog(entry: StartupEntry): void {
    ctx.startupDeleteDialog[1]({ entry, linkedApp: matchLinkedApp(ctx, entry) });
  }

  function closeStartupDeleteDialog(): void {
    if (ctx.startupBusyId[0]() === null) ctx.startupDeleteDialog[1](null);
  }

  async function confirmStartupDelete(cleanRelated: boolean, uninstallApp: boolean): Promise<void> {
    const dialog = ctx.startupDeleteDialog[0]();
    if (!dialog || ctx.startupBusyId[0]() !== null) return;
    const { entry, linkedApp } = dialog;
    ctx.startupBusyId[1](entry.id);
    ctx.startupError[1](null);
    try {
      const result = await invoke<{ removedPaths: string[]; warnings: string[] }>(
        "startup_action",
        { id: entry.id, action: "delete", cleanRelated },
      );
      ctx.startupDeleteDialog[1](null);
      await scanStartup(ctx.startupReport[0]()?.detailed ?? false);
      void ctx.loadQuarantine();
      void ctx.loadHistory?.();
      ctx.pushActivity({
        name: entry.name,
        ok: true,
        detail: t("startup.action.delete"),
        tooltip: result.warnings.join("\n") || t("startup.action.delete"),
      });
      if (uninstallApp && linkedApp) {
        await ctx.openUninstallPlan(linkedApp.key, linkedApp.name);
      }
    } catch (error) {
      reportStartupActionError(ctx, entry.name, error);
    } finally {
      ctx.startupBusyId[1](null);
    }
  }

  function openStartupApp(linked: LinkedStartupApp): void {
    ctx.selectTab("apps");
    ctx.appsSubTab[1](linked.kind === "unmanaged" ? "unmanaged" : "upToDate");
    ctx.providerFilter[1](new Set<string>());
    ctx.inspectorTarget[1](
      linked.kind === "unmanaged"
        ? { kind: "unmanaged", name: linked.name }
        : { kind: "upToDate", key: linked.key },
    );
    ctx.inspectorMobileOpen[1](true);
  }

  return {
    scanStartup,
    ensureStartupLoaded,
    toggleStartupAdvanced,
    linkedStartupApp,
    startupAction,
    openStartupDeleteDialog,
    closeStartupDeleteDialog,
    confirmStartupDelete,
    openStartupApp,
  };
}
