import type { Accessor } from "solid-js";
import type {
  ActiveOperation,
  LeftoverView,
  MaintenanceAction,
  UpToDateView,
  UpdateView,
} from "../types";
import { keyOf, pathOverlaps, upToDateKeyOf } from "../utils";

type OperationTarget = {
  keys?: string[];
  identities?: string[];
  paths?: string[];
  providers?: string[];
};

export function matchesOperation(operation: ActiveOperation, target: OperationTarget): boolean {
  if (operation.global) return true;
  if (target.keys?.some((key) => operation.keys.includes(key))) return true;
  if (
    target.identities?.some((identity) => operation.identities.includes(identity.toLowerCase()))
  ) {
    return true;
  }
  if (target.providers?.some((provider) => operation.providers.includes(provider))) {
    return true;
  }
  return Boolean(
    target.paths?.some((path) => operation.paths.some((claimed) => pathOverlaps(claimed, path))),
  );
}

function maintenanceProvider(action: MaintenanceAction): string {
  if (action.provider === "wsl") {
    return `wsl:${action.target ?? action.id.split(":")[1] ?? ""}`;
  }
  if (action.provider === "flatpak-runtime") return "flatpak";
  return action.provider;
}

function existingPaths(paths: Array<string | null | undefined>): string[] {
  return paths.filter((path): path is string => Boolean(path));
}

function operationBlocked(
  activeOperations: Accessor<ActiveOperation[]>,
  target: OperationTarget,
): boolean {
  return activeOperations().some((operation) => matchesOperation(operation, target));
}

export function createBlocking(activeOperations: Accessor<ActiveOperation[]>) {
  const updateOperationBlocked = (update: UpdateView): boolean => {
    const identities = update.bundleId ? [`bundle:${update.bundleId.toLowerCase()}`] : [];
    return operationBlocked(activeOperations, {
      keys: [keyOf(update)],
      identities,
      paths: existingPaths([update.installPath, update.executablePath]),
    });
  };

  const upToDateOperationBlocked = (app: UpToDateView): boolean => {
    const identities = app.bundleId ? [`bundle:${app.bundleId.toLowerCase()}`] : [];
    return operationBlocked(activeOperations, {
      keys: [upToDateKeyOf(app)],
      identities,
      paths: existingPaths([app.installPath, app.executablePath]),
    });
  };

  const keyOperationBlocked = (key: string): boolean =>
    operationBlocked(activeOperations, {
      keys: [key],
      identities: [`key:${key.toLowerCase()}`],
    });

  const leftoverOperationBlocked = (item: LeftoverView): boolean =>
    operationBlocked(activeOperations, {
      identities: [`leftover:${item.id}`],
      paths: item.path ? [item.path] : [],
    });

  const maintenanceOperationBlocked = (
    action: MaintenanceAction,
    path: string | null = null,
  ): boolean =>
    operationBlocked(activeOperations, {
      providers: [maintenanceProvider(action)],
      paths: [...action.paths, ...(path ? [path] : [])],
    });

  return {
    updateOperationBlocked,
    upToDateOperationBlocked,
    keyOperationBlocked,
    leftoverOperationBlocked,
    maintenanceOperationBlocked,
  };
}

export type BlockingApi = ReturnType<typeof createBlocking>;
