import { t, type TranslationKey } from "../../i18n";
import type {
  LeftoverView,
  MaintenanceAction,
  MaintenanceOutcome,
  MaintenancePath,
} from "../../types";
import { compactPath, formatBytes, leftoverGroupTitle } from "../../utils";
import type { LeftoverGroup, MaintenanceGroup } from "./types";

export function providerNames(providers: { provider: string }[]): string[] {
  return [...providers.map((item) => item.provider), "storage", "chipacabra"].filter(
    (provider, index, list) => list.indexOf(provider) === index,
  );
}

export function providerLabel(provider: string): string {
  return provider === "wsl" ? "WSL2" : provider;
}

function resultSummary(outcome: MaintenanceOutcome | null): string {
  if (outcome?.cancelled) return t("cleanup.stopped");
  const freed = outcome?.freedBytes;
  const removed = outcome?.removedItems ?? 0;
  if (freed !== null && freed !== undefined && freed > 0) {
    return removed > 0
      ? t("cleanup.cleaned", { size: formatBytes(freed), count: removed })
      : t("cleanup.cleanedSize", { size: formatBytes(freed) });
  }
  if (removed > 0) return t("cleanup.cleanedNoSize", { count: removed });
  return t("cleanup.done");
}

export function resultText(outcome: MaintenanceOutcome | null): {
  text: string;
  detail: string | null;
} {
  const base = resultSummary(outcome);
  const warning = outcome?.warnings?.[0];
  return {
    text: warning ? `${base} · ${warning.slice(0, 220)}` : base,
    detail: outcome?.output ?? warning ?? null,
  };
}

export function actionPaths(action: MaintenanceAction): MaintenancePath[] {
  return action.pathDetails && action.pathDetails.length > 0
    ? action.pathDetails
    : action.paths.map((path) => ({ path, sizeBytes: 0 }));
}

export function actionTitle(action: MaintenanceAction): string {
  return action.target
    ? `${t(action.titleKey as TranslationKey)} · ${action.target}`
    : t(action.titleKey as TranslationKey);
}

export function actionPreview(action: MaintenanceAction): string {
  if (action.command) return action.command;
  const paths = actionPaths(action);
  if (paths.length === 0) return "";
  const shown = paths
    .slice(0, 2)
    .map((detail) => compactPath(detail.path))
    .join(" · ");
  return paths.length > 2 ? `${shown} · +${paths.length - 2}` : shown;
}

export function cleanButtonLabel(running: boolean, confirming: boolean): string {
  if (running) return t("cleanup.cleaning");
  if (confirming) return t("cleanup.confirmClean");
  return t("cleanup.clean");
}

export function groupLeftovers(leftovers: LeftoverView[]): LeftoverGroup[] {
  const map = new Map<LeftoverGroup["kind"], LeftoverView[]>();
  for (const item of leftovers) {
    const list = map.get(item.kind) ?? [];
    list.push(item);
    map.set(item.kind, list);
  }
  return [...map.entries()].map(([kind, items]) => ({
    kind,
    title: leftoverGroupTitle(kind),
    items,
    totalBytes: items.reduce((sum, entry) => sum + (entry.sizeBytes ?? 0), 0),
  }));
}

export function groupsByProvider(
  actions: MaintenanceAction[],
  providers: { provider: string }[],
): MaintenanceGroup[] {
  const order = providerNames(providers);
  const map = new Map<string, MaintenanceAction[]>();
  for (const action of actions) {
    const list = map.get(action.provider) ?? [];
    list.push(action);
    map.set(action.provider, list);
  }
  return order
    .map((provider) => ({ provider, actions: map.get(provider) ?? [] }))
    .filter((group) => group.actions.length > 0);
}
