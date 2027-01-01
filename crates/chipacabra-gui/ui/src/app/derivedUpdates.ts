import { createMemo } from "solid-js";
import type { ProviderGroup, UpdateView, WslGroup } from "../types";
import {
  NO_SOURCE_FILTER,
  activityDetail,
  activityTooltip,
  isDependencyOnly,
  isPendingReboot,
  isSystemUpdate,
  keyOf,
  matchesNameOrPackage,
  resolveText,
  sortUpdates,
  upToDateKeyOf,
} from "../utils";
import type { AppState } from "./state";

function createBaseMemos(state: AppState) {
  const [updates] = state.updates;
  const [skipped] = state.skipped;
  const [upToDate] = state.upToDate;
  const [wslApps] = state.wslApps;
  const [leftovers] = state.leftovers;
  const [uninstallSelection] = state.uninstallSelection;

  const selectedAppKeys = createMemo(() => {
    const selection = uninstallSelection();
    const keys = upToDate()
      .filter((app) => selection.has(upToDateKeyOf(app)))
      .map((app) => upToDateKeyOf(app));
    for (const app of wslApps()) {
      if (selection.has(app.key)) keys.push(app.key);
    }
    return keys;
  });

  const leftoverTotal = createMemo(() =>
    leftovers().reduce((total, item) => total + (item.sizeBytes ?? 0), 0),
  );

  const applicationUpdates = createMemo(() =>
    updates().filter((update) => !isSystemUpdate(update)),
  );
  const systemUpdates = createMemo(() => updates().filter((update) => isSystemUpdate(update)));
  const applicationSkipped = createMemo(() =>
    skipped().filter((update) => !isSystemUpdate(update)),
  );
  const [activeTab] = state.activeTab;
  const tabUpdates = createMemo(() => {
    switch (activeTab()) {
      case "system":
        return systemUpdates();
      case "updates":
        return applicationUpdates();
      default:
        return updates();
    }
  });

  return {
    selectedAppKeys,
    leftoverTotal,
    applicationUpdates,
    systemUpdates,
    applicationSkipped,
    tabUpdates,
  };
}

type BaseMemos = ReturnType<typeof createBaseMemos>;

function createProviderMemos(state: AppState, base: BaseMemos) {
  const [activeTab] = state.activeTab;
  const [ignoredProviders] = state.ignoredProviders;
  const [providerFilter] = state.providerFilter;
  const [updates] = state.updates;
  const [skipped] = state.skipped;
  const [upToDate] = state.upToDate;
  const [wslApps] = state.wslApps;
  const [unmanaged] = state.unmanaged;

  const updateProviders = createMemo(() => {
    const counts = new Map<string, number>();
    for (const update of base.tabUpdates()) {
      counts.set(update.provider, (counts.get(update.provider) ?? 0) + 1);
    }
    return [...counts.entries()].toSorted(([left], [right]) => left.localeCompare(right));
  });

  const appProviders = createMemo(() => {
    const counts = new Map<string, number>();
    for (const app of upToDate()) {
      counts.set(app.provider, (counts.get(app.provider) ?? 0) + 1);
    }
    const providers: Array<[string, number]> = [...counts.entries()].toSorted(([left], [right]) =>
      left.localeCompare(right),
    );
    if (wslApps().length > 0) {
      providers.push(["wsl", wslApps().length]);
    }
    if (unmanaged().length > 0) {
      providers.push([NO_SOURCE_FILTER, unmanaged().length]);
    }
    return providers;
  });

  const activeProviders = createMemo(() =>
    activeTab() === "apps" ? appProviders() : updateProviders(),
  );

  const allSourceProviders = createMemo(() => {
    const providers = new Set<string>(ignoredProviders());
    for (const update of updates()) providers.add(update.provider);
    for (const update of skipped()) providers.add(update.provider);
    for (const app of upToDate()) providers.add(app.provider);
    if (wslApps().length > 0) providers.add("wsl");
    if (unmanaged().length > 0) providers.add(NO_SOURCE_FILTER);
    return [...providers].toSorted();
  });

  const cleanupProviders = createMemo(() => {
    const counts = new Map<string, number>();
    for (const update of updates()) {
      counts.set(update.provider, (counts.get(update.provider) ?? 0) + 1);
    }
    for (const app of upToDate()) {
      counts.set(app.provider, (counts.get(app.provider) ?? 0) + 1);
    }
    return [...counts.entries()]
      .map(([provider, count]) => ({ provider, count }))
      .toSorted((left, right) => left.provider.localeCompare(right.provider));
  });

  const providerFilterAllows = (provider: string): boolean => {
    const filter = providerFilter();
    return filter.size === 0 || filter.has(provider);
  };
  const providerIsIgnored = (provider: string): boolean =>
    ignoredProviders().has(provider.trim().toLowerCase());

  return {
    updateProviders,
    appProviders,
    activeProviders,
    allSourceProviders,
    cleanupProviders,
    providerFilterAllows,
    providerIsIgnored,
  };
}

type ProviderMemos = ReturnType<typeof createProviderMemos>;

function createUpdateListMemos(state: AppState, base: BaseMemos, providers: ProviderMemos) {
  const [activeTab] = state.activeTab;
  const [query] = state.query;
  const [sortMode] = state.sortMode;

  const filteredUpdates = createMemo(() => {
    const needle = query().trim().toLowerCase();
    const matching = base.tabUpdates().filter((update) => {
      if (!providers.providerFilterAllows(update.provider)) return false;
      return matchesNameOrPackage(needle, update.name, update.package);
    });
    return sortUpdates(matching, sortMode());
  });

  const visibleUpdates = createMemo(() =>
    filteredUpdates().filter((update) => !providers.providerIsIgnored(update.provider)),
  );
  const ignoredUpdates = createMemo(() =>
    filteredUpdates().filter((update) => providers.providerIsIgnored(update.provider)),
  );

  const hostFiltered = createMemo(() => visibleUpdates().filter((update) => !update.wslDistro));

  const providerGroups = createMemo<ProviderGroup[]>(() => {
    const map = new Map<string, UpdateView[]>();
    for (const update of hostFiltered()) {
      const list = map.get(update.provider) ?? [];
      list.push(update);
      map.set(update.provider, list);
    }
    return [...map.entries()]
      .toSorted(([left], [right]) => left.localeCompare(right))
      .map(([provider, list]) => ({ provider, updates: list }));
  });

  const wslGroups = createMemo<WslGroup[]>(() => {
    if (activeTab() !== "updates") return [];
    const groups = new Map<string, UpdateView[]>();
    for (const update of visibleUpdates()) {
      const distro = update.wslDistro;
      if (!distro) continue;
      const list = groups.get(distro) ?? [];
      list.push(update);
      groups.set(distro, list);
    }
    return [...groups.entries()]
      .toSorted(([left], [right]) => left.localeCompare(right))
      .map(([distro, list]) => ({ distro, updates: list }));
  });

  return {
    filteredUpdates,
    visibleUpdates,
    ignoredUpdates,
    hostFiltered,
    providerGroups,
    wslGroups,
  };
}

type UpdateListMemos = ReturnType<typeof createUpdateListMemos>;

function createAppListMemos(state: AppState, providers: ProviderMemos) {
  const [query] = state.query;
  const [upToDate] = state.upToDate;
  const [wslApps] = state.wslApps;
  const [unmanaged] = state.unmanaged;
  const [uninstallSelection] = state.uninstallSelection;

  const filteredUpToDate = createMemo(() => {
    const needle = query().trim().toLowerCase();
    return upToDate().filter(
      (app) =>
        providers.providerFilterAllows(app.provider) &&
        matchesNameOrPackage(needle, app.name, app.source),
    );
  });

  const filteredWslApps = createMemo(() => {
    const needle = query().trim().toLowerCase();
    if (!providers.providerFilterAllows("wsl")) return [];
    return wslApps().filter((app) => matchesNameOrPackage(needle, app.name, app.package));
  });

  const allWslSelected = createMemo(() => {
    const visible = filteredWslApps();
    return visible.length > 0 && visible.every((app) => uninstallSelection().has(app.key));
  });

  const filteredUnmanaged = createMemo(() => {
    const needle = query().trim().toLowerCase();
    if (!providers.providerFilterAllows(NO_SOURCE_FILTER)) return [];
    return unmanaged().filter((app) => matchesNameOrPackage(needle, app.name, null));
  });

  return { filteredUpToDate, filteredWslApps, allWslSelected, filteredUnmanaged };
}

type AppListMemos = ReturnType<typeof createAppListMemos>;

function createVisibilityCountMemos(deps: {
  state: AppState;
  base: BaseMemos;
  updateLists: UpdateListMemos;
  appLists: AppListMemos;
}) {
  const { state, updateLists, appLists } = deps;
  const [activeTab] = state.activeTab;
  const [upToDate] = state.upToDate;
  const [wslApps] = state.wslApps;
  const [unmanaged] = state.unmanaged;

  const ignoredUpdateCount = createMemo(() => updateLists.ignoredUpdates().length);

  const filteredVisibleCount = createMemo(() => {
    if (activeTab() === "startup") {
      const report = deps.state.startupReport[0]();
      if (!report) return 0;
      const advanced = deps.state.startupAdvanced[0]();
      const needle = deps.state.query[0]().trim().toLowerCase();
      return report.entries.filter(
        (entry) =>
          (advanced || (!entry.advanced && !entry.system)) &&
          (!needle ||
            [
              entry.name,
              entry.source,
              entry.state,
              entry.trigger,
              entry.program ?? "",
              entry.command,
              entry.location,
              entry.publisher ?? "",
            ]
              .join(" ")
              .toLowerCase()
              .includes(needle)),
      ).length;
    }
    if (activeTab() === "apps") {
      return (
        appLists.filteredUpToDate().length +
        appLists.filteredWslApps().length +
        appLists.filteredUnmanaged().length
      );
    }
    return (
      updateLists.hostFiltered().length +
      updateLists.wslGroups().reduce((total, group) => total + group.updates.length, 0)
    );
  });

  const tabTotalCount = createMemo(() => {
    if (activeTab() === "startup") {
      return deps.state.startupReport[0]()?.entries.length ?? 0;
    }
    if (activeTab() === "apps") {
      return upToDate().length + wslApps().length + unmanaged().length;
    }
    return deps.base.tabUpdates().length;
  });

  const activeIgnoredCount = createMemo(() =>
    activeTab() === "updates" || activeTab() === "system" ? ignoredUpdateCount() : 0,
  );

  return { ignoredUpdateCount, filteredVisibleCount, tabTotalCount, activeIgnoredCount };
}

function createSearchMemos(state: AppState) {
  const [query] = state.query;
  const [leftovers] = state.leftovers;
  const [activity] = state.activity;

  const filteredLeftovers = createMemo(() => {
    const needle = query().trim().toLowerCase();
    if (!needle) return leftovers();
    return leftovers().filter((item) =>
      [
        item.name,
        resolveText(item.detailMessage, item.detail),
        resolveText(item.reasonMessage, item.reason ?? ""),
        item.path ?? "",
        item.kind,
      ]
        .join(" ")
        .toLowerCase()
        .includes(needle),
    );
  });

  const filteredActivity = createMemo(() => {
    const needle = query().trim().toLowerCase();
    if (!needle) return activity();
    return activity().filter((item) =>
      [item.name, activityDetail(item), activityTooltip(item)]
        .join(" ")
        .toLowerCase()
        .includes(needle),
    );
  });

  return { filteredLeftovers, filteredActivity };
}

function createSelectionMemos(
  state: AppState,
  base: BaseMemos,
  updateLists: UpdateListMemos,
  appLists: AppListMemos,
) {
  const [selected] = state.selected;
  const [uninstallSelection] = state.uninstallSelection;

  const selectedCount = createMemo(
    () =>
      base.tabUpdates().filter((update) => !update.wslDistro && selected().has(keyOf(update)))
        .length,
  );

  const selectedApplicationCount = createMemo(
    () => base.applicationUpdates().filter((update) => selected().has(keyOf(update))).length,
  );

  const allAppsSelected = createMemo(() => {
    const visible = appLists.filteredUpToDate();
    return (
      visible.length > 0 && visible.every((app) => uninstallSelection().has(upToDateKeyOf(app)))
    );
  });

  const allVisibleSelected = createMemo(() => {
    const visible = updateLists
      .hostFiltered()
      .filter((update) => !isPendingReboot(update) && !isDependencyOnly(update));
    return visible.length > 0 && visible.every((update) => selected().has(keyOf(update)));
  });

  return { selectedCount, selectedApplicationCount, allAppsSelected, allVisibleSelected };
}

export function createUpdatesDerived(state: AppState) {
  const base = createBaseMemos(state);
  const providers = createProviderMemos(state, base);
  const updateLists = createUpdateListMemos(state, base, providers);
  const appLists = createAppListMemos(state, providers);
  const counts = createVisibilityCountMemos({ state, base, updateLists, appLists });
  const search = createSearchMemos(state);
  const selection = createSelectionMemos(state, base, updateLists, appLists);
  return { ...base, ...providers, ...updateLists, ...appLists, ...counts, ...search, ...selection };
}

export type UpdatesDerived = ReturnType<typeof createUpdatesDerived>;
