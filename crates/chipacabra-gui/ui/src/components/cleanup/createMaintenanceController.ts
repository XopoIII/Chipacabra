import { createEffect, createMemo, createSignal, type Accessor, type Setter } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import { t } from "../../i18n";
import type { MaintenanceAction, MaintenanceOutcome } from "../../types";
import { groupsByProvider, providerNames, resultText } from "./helpers";
import type {
  CleanupViewProps,
  ConfirmPath,
  MaintenanceGroup,
  ResultEntry,
  RunningAction,
} from "./types";

type MaintenanceState = {
  actions: Accessor<MaintenanceAction[]>;
  setActions: Setter<MaintenanceAction[]>;
  loadingActions: Accessor<boolean>;
  setLoadingActions: Setter<boolean>;
  results: Accessor<Record<string, ResultEntry>>;
  setResults: Setter<Record<string, ResultEntry>>;
  pathResults: Accessor<Record<string, ResultEntry>>;
  setPathResults: Setter<Record<string, ResultEntry>>;
  running: Accessor<RunningAction | null>;
  setRunning: Setter<RunningAction | null>;
  setConfirmAction: Setter<string | null>;
  setConfirmPath: Setter<ConfirmPath | null>;
  loadToken: { value: number };
};

export type MaintenanceController = {
  actions: Accessor<MaintenanceAction[]>;
  loadingActions: Accessor<boolean>;
  expandedActions: Accessor<Set<string>>;
  confirmAction: Accessor<string | null>;
  setConfirmAction: Setter<string | null>;
  confirmPath: Accessor<ConfirmPath | null>;
  setConfirmPath: Setter<ConfirmPath | null>;
  running: Accessor<RunningAction | null>;
  results: Accessor<Record<string, ResultEntry>>;
  pathResults: Accessor<Record<string, ResultEntry>>;
  maintenanceGroups: Accessor<MaintenanceGroup[]>;
  toggleExpanded: (actionId: string) => void;
  runAction: (action: MaintenanceAction, path?: string | null) => Promise<void>;
};

function nextLoadToken(state: MaintenanceState): number {
  state.loadToken.value += 1;
  return state.loadToken.value;
}

async function loadActions(
  state: MaintenanceState,
  providers: string[],
  showLoading: boolean,
): Promise<void> {
  if (showLoading) state.setLoadingActions(true);
  const token = nextLoadToken(state);
  try {
    const loaded = await invoke<MaintenanceAction[] | null>("maintenance_plan", {
      providers,
    });
    if (token === state.loadToken.value) setActionsSafely(state, loaded);
  } catch {
    if (token === state.loadToken.value) state.setActions([]);
  } finally {
    if (token === state.loadToken.value && showLoading) state.setLoadingActions(false);
  }
}

function setActionsSafely(state: MaintenanceState, loaded: MaintenanceAction[] | null): void {
  state.setActions(Array.isArray(loaded) ? loaded : []);
}

async function refreshProvider(state: MaintenanceState, provider: string): Promise<void> {
  const token = nextLoadToken(state);
  try {
    const loaded = await invoke<MaintenanceAction[] | null>("maintenance_plan", {
      providers: [provider],
    });
    if (token !== state.loadToken.value) return;
    const next = Array.isArray(loaded) ? loaded : [];
    state.setActions((previous) => [
      ...previous.filter((item) => item.provider !== provider),
      ...next,
    ]);
  } catch {
    // Keep the previous plan when a background refresh fails.
  }
}

async function runMaintenanceAction(
  state: MaintenanceState,
  props: CleanupViewProps,
  action: MaintenanceAction,
  path: string | null,
): Promise<void> {
  if (state.running() !== null) return;
  const pathKey = path === null ? null : `${action.id}\u0000${path}`;
  state.setRunning({ actionId: action.id, path });
  state.setConfirmAction(null);
  state.setConfirmPath(null);
  try {
    const args: Record<string, unknown> = {
      provider: action.provider,
      actionId: action.id,
    };
    if (path !== null) args.path = path;
    const outcome = await invoke<MaintenanceOutcome>("run_maintenance", args);
    const { text, detail } = resultText(outcome ?? null);
    const entry = { ok: !outcome?.cancelled, text, detail };
    state.setResults((previous) => ({ ...previous, [action.id]: entry }));
    if (pathKey !== null) {
      state.setPathResults((previous) => ({ ...previous, [pathKey]: entry }));
    }
    props.onCleaned?.();
  } catch (error) {
    const entry = {
      ok: false,
      text: t("cleanup.cleanFailed", { error: String(error) }),
    };
    state.setResults((previous) => ({ ...previous, [action.id]: entry }));
    if (pathKey !== null) {
      state.setPathResults((previous) => ({ ...previous, [pathKey]: entry }));
    }
  } finally {
    state.setRunning(null);
    props.onActionFinished?.();
  }
  void refreshProvider(state, action.provider);
}

export function createMaintenanceController(props: CleanupViewProps): MaintenanceController {
  const [actions, setActions] = createSignal<MaintenanceAction[]>([]);
  const [loadingActions, setLoadingActions] = createSignal(false);
  const [expandedActions, setExpandedActions] = createSignal<Set<string>>(new Set());
  const [confirmAction, setConfirmAction] = createSignal<string | null>(null);
  const [confirmPath, setConfirmPath] = createSignal<ConfirmPath | null>(null);
  const [running, setRunning] = createSignal<RunningAction | null>(null);
  const [results, setResults] = createSignal<Record<string, ResultEntry>>({});
  const [pathResults, setPathResults] = createSignal<Record<string, ResultEntry>>({});
  const state: MaintenanceState = {
    actions,
    setActions,
    loadingActions,
    setLoadingActions,
    results,
    setResults,
    pathResults,
    setPathResults,
    running,
    setRunning,
    setConfirmAction,
    setConfirmPath,
    loadToken: { value: 0 },
  };
  let lastProviders: string | null = null;

  createEffect(
    () => props.providers,
    (providers) => {
      const key = providers.map((item) => item.provider).join("|");
      if (key === lastProviders) return;
      lastProviders = key;
      void loadActions(state, providerNames(providers), true);
    },
  );

  const maintenanceGroups = createMemo(() => groupsByProvider(actions(), props.providers));

  const toggleExpanded = (actionId: string) => {
    setExpandedActions((previous) => {
      const next = new Set(previous);
      if (next.has(actionId)) next.delete(actionId);
      else next.add(actionId);
      return next;
    });
  };

  const runAction = (action: MaintenanceAction, path: string | null = null) =>
    runMaintenanceAction(state, props, action, path);

  return {
    actions,
    loadingActions,
    expandedActions,
    confirmAction,
    setConfirmAction,
    confirmPath,
    setConfirmPath,
    running,
    results,
    pathResults,
    maintenanceGroups,
    toggleExpanded,
    runAction,
  };
}
