import { invoke } from "@tauri-apps/api/core";
import type {
  GroupMode,
  IconColor,
  InspectorTarget,
  NavTab,
  TextSize,
  ThemeMode,
  ViewSettings,
  WindowSettings,
} from "../types";
import {
  applyTextSize,
  applyTheme,
  isEffectiveDarkTheme,
  keyOf,
  normalizeIconColor,
  storeIconColor,
} from "../utils";
import type { AppContext } from "./context";

export interface ViewSettingsApi {
  updateTheme: (mode: ThemeMode) => void;
  updateTextSize: (size: TextSize) => void;
  updateIconColor: (color: IconColor) => void;
  persistWindowSettings: (next: WindowSettings) => void;
  loadViewSettings: () => Promise<void>;
  loadWindowSettings: () => Promise<void>;
  updateGroupMode: (next: GroupMode) => void;
  updateProviderFilter: (next: Set<string>) => void;
  toggleIgnoredSource: (provider: string) => void;
  selectTab: (tab: NavTab) => void;
  focusInspector: (target: InspectorTarget) => void;
  toggleProviderGroup: (provider: string) => void;
  toggleDistro: (distro: string) => void;
}

type ViewOverrides = {
  groupMode?: GroupMode;
  providerFilter?: Set<string>;
  collapsedProviders?: Set<string>;
  ignoredProviders?: Set<string>;
  activeTab?: NavTab;
};

function persistViewSettings(ctx: AppContext, overrides: ViewOverrides = {}): void {
  const [groupMode] = ctx.groupMode;
  const [providerFilter] = ctx.providerFilter;
  const [collapsedProviders] = ctx.collapsedProviders;
  const [ignoredProviders] = ctx.ignoredProviders;
  const [activeTab] = ctx.activeTab;
  const view: ViewSettings = {
    groupMode: overrides.groupMode ?? groupMode(),
    providerFilter: [...(overrides.providerFilter ?? providerFilter())].toSorted(),
    collapsedProviders: [...(overrides.collapsedProviders ?? collapsedProviders())].toSorted(),
    ignoredProviders: [...(overrides.ignoredProviders ?? ignoredProviders())].toSorted(),
    activeTab: overrides.activeTab ?? activeTab(),
  };
  void invoke("save_view_settings", { view }).catch(() => {});
}

function isSavedNavTab(value: NavTab | undefined): boolean {
  return (
    value === "updates" ||
    value === "system" ||
    value === "apps" ||
    value === "startup" ||
    value === "cleanup" ||
    value === "activity"
  );
}

async function loadViewSettingsImpl(ctx: AppContext): Promise<void> {
  try {
    const saved = await invoke<ViewSettings | null>("load_view_settings");
    if (!saved) return;
    if (saved.groupMode === "provider" || saved.groupMode === "flat") {
      ctx.groupMode[1](saved.groupMode);
    }
    ctx.providerFilter[1](new Set(saved.providerFilter ?? []));
    ctx.collapsedProviders[1](new Set(saved.collapsedProviders ?? []));
    ctx.ignoredProviders[1](
      new Set((saved.ignoredProviders ?? []).map((provider) => provider.toLowerCase())),
    );
    if (isSavedNavTab(saved.activeTab)) {
      ctx.activeTab[1](saved.activeTab);
      if (saved.activeTab === "startup") void ctx.ensureStartupLoaded();
    }
  } catch {
    // Missing persisted settings fall back to defaults.
  }
}

async function loadWindowSettingsImpl(ctx: AppContext): Promise<void> {
  try {
    const saved = await invoke<WindowSettings | null>("get_window_settings");
    if (!saved) return;
    ctx.closeToTray[1](Boolean(saved.closeToTray));
    ctx.minimizeToTray[1](Boolean(saved.minimizeToTray));
  } catch {
    // Missing persisted window settings fall back to normal close/minimize.
  }
}

function updateThemeImpl(ctx: AppContext, mode: ThemeMode): void {
  ctx.theme[1](mode);
  applyTheme(mode);
  void invoke("set_icon_color", {
    color: ctx.iconColor[0](),
    darkTheme: isEffectiveDarkTheme(mode),
  }).catch(() => {});
}

function updateTextSizeImpl(ctx: AppContext, size: TextSize): void {
  ctx.textSize[1](size);
  applyTextSize(size);
}

function updateIconColorImpl(ctx: AppContext, color: IconColor): void {
  ctx.iconColor[1](color);
  storeIconColor(color);
  void invoke("set_icon_color", {
    color,
    darkTheme: isEffectiveDarkTheme(ctx.theme[0]()),
  }).catch(() => {});
}

function persistWindowSettingsImpl(ctx: AppContext, next: WindowSettings): void {
  ctx.closeToTray[1](next.closeToTray);
  ctx.minimizeToTray[1](next.minimizeToTray);
  void invoke("save_window_settings", { settings: next }).catch(() => {});
}

function updateGroupModeImpl(ctx: AppContext, next: GroupMode): void {
  ctx.groupMode[1](next);
  persistViewSettings(ctx, { groupMode: next });
}

function updateProviderFilterImpl(ctx: AppContext, next: Set<string>): void {
  ctx.providerFilter[1](next);
  if (next.size === 0) ctx.filterOpen[1](false);
  persistViewSettings(ctx, { providerFilter: next });
}

function updateIgnoredProvidersImpl(ctx: AppContext, next: Set<string>): void {
  ctx.ignoredProviders[1](next);
  const ignored = new Set([...next].map((provider) => provider.toLowerCase()));
  ctx.selected[1](
    (previous) =>
      new Set(
        [...previous].filter((key) => {
          const update = ctx.updates[0]().find((candidate) => keyOf(candidate) === key);
          return !update || !ignored.has(update.provider.toLowerCase());
        }),
      ),
  );
  persistViewSettings(ctx, { ignoredProviders: next });
}

function toggleIgnoredSourceImpl(ctx: AppContext, provider: string): void {
  const next = new Set(ctx.ignoredProviders[0]());
  const key = provider.toLowerCase();
  if (next.has(key)) next.delete(key);
  else next.add(key);
  updateIgnoredProvidersImpl(ctx, next);
}

function selectTabImpl(ctx: AppContext, tab: NavTab): void {
  ctx.activeTab[1](tab);
  ctx.filterOpen[1](false);
  ctx.query[1]("");
  // Keep the overview visible instead of selecting the first row automatically.
  ctx.inspectorTarget[1](null);
  if (tab !== "settings") {
    persistViewSettings(ctx, { activeTab: tab });
  }
  if (tab === "startup") void ctx.ensureStartupLoaded();
}

function focusInspectorImpl(ctx: AppContext, target: InspectorTarget): void {
  ctx.inspectorTarget[1](target);
  ctx.inspectorMobileOpen[1](true);
}

function toggleProviderGroupImpl(ctx: AppContext, provider: string): void {
  const next = new Set(ctx.collapsedProviders[0]());
  if (next.has(provider)) next.delete(provider);
  else next.add(provider);
  ctx.collapsedProviders[1](next);
  persistViewSettings(ctx, { collapsedProviders: next });
}

function toggleDistroImpl(ctx: AppContext, distro: string): void {
  ctx.expandedDistros[1]((previous) => {
    const next = new Set(previous);
    if (next.has(distro)) next.delete(distro);
    else next.add(distro);
    return next;
  });
}

function initializeIconColor(ctx: AppContext): void {
  void invoke<string>("get_icon_color")
    .then((saved) => {
      const normalized = normalizeIconColor(saved);
      ctx.iconColor[1](normalized);
      storeIconColor(normalized);
      return invoke("set_icon_color", {
        color: normalized,
        darkTheme: isEffectiveDarkTheme(ctx.theme[0]()),
      });
    })
    .catch(() => {
      // Ignore when running outside Tauri (e.g. unit tests or browser preview).
    });
}

export function createViewSettings(ctx: AppContext): ViewSettingsApi {
  initializeIconColor(ctx);
  return {
    updateTheme: (mode) => updateThemeImpl(ctx, mode),
    updateTextSize: (size) => updateTextSizeImpl(ctx, size),
    updateIconColor: (color) => updateIconColorImpl(ctx, color),
    persistWindowSettings: (next) => persistWindowSettingsImpl(ctx, next),
    loadViewSettings: () => loadViewSettingsImpl(ctx),
    loadWindowSettings: () => loadWindowSettingsImpl(ctx),
    updateGroupMode: (next) => updateGroupModeImpl(ctx, next),
    updateProviderFilter: (next) => updateProviderFilterImpl(ctx, next),
    toggleIgnoredSource: (provider) => toggleIgnoredSourceImpl(ctx, provider),
    selectTab: (tab) => selectTabImpl(ctx, tab),
    focusInspector: (target) => focusInspectorImpl(ctx, target),
    toggleProviderGroup: (provider) => toggleProviderGroupImpl(ctx, provider),
    toggleDistro: (distro) => toggleDistroImpl(ctx, distro),
  };
}
