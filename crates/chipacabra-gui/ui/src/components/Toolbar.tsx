import { For, Show } from "solid-js";
import Funnel from "lucide-solid/icons/funnel";
import Layers from "lucide-solid/icons/layers";
import RefreshCw from "lucide-solid/icons/refresh-cw";
import Search from "lucide-solid/icons/search";
import X from "lucide-solid/icons/x";
import { t, type TranslationKey } from "../i18n";
import type { GroupMode, NavTab, UpdateCategory } from "../types";
import {
  NO_SOURCE_FILTER,
  UPDATE_CATEGORY_ORDER,
  providerCategory,
  providerDisplayName,
} from "../utils";

type ToolbarProps = {
  activeTab: NavTab;
  title: string;
  meta: string;
  query: string;
  onQueryChange: (value: string) => void;
  searchRef: (el: HTMLInputElement) => void;
  providers: Array<[string, number]>;
  providerFilter: Set<string>;
  filterOpen: boolean;
  onToggleFilter: () => void;
  onProviderFilterChange: (providers: Set<string>) => void;
  visibleCount: number;
  totalCount: number;
  ignoredCount: number;
  groupMode: GroupMode;
  onToggleGroupMode: () => void;
  busy: boolean;
  onRefresh: () => void;
};

function providerOptionLabel(provider: string): string {
  if (provider === "wsl") return "WSL2";
  if (provider === NO_SOURCE_FILTER) return t("apps.noSourceTab");
  return providerDisplayName(provider);
}

function categoryLabelKey(category: UpdateCategory): TranslationKey {
  switch (category) {
    case "ecosystem":
      return "toolbar.categoryEcosystem";
    case "system":
      return "toolbar.categorySystem";
    default:
      return "toolbar.categoryApplication";
  }
}

function SearchBox(
  props: Pick<ToolbarProps, "activeTab" | "title" | "query" | "onQueryChange" | "searchRef">,
) {
  return (
    <div class="search-box">
      <span class="search-box-icon">
        <Search class="icon-svg" aria-hidden="true" />
      </span>
      <input
        ref={props.searchRef}
        class="search-input"
        type="text"
        aria-label={t("toolbar.searchAria")}
        placeholder={
          props.activeTab === "updates" ||
          props.activeTab === "system" ||
          props.activeTab === "apps"
            ? t("toolbar.searchNameOrPackage")
            : t("toolbar.searchPlaceholder", { title: props.title })
        }
        spellcheck={false}
        autocomplete="off"
        value={props.query}
        onInput={(event) => props.onQueryChange(event.currentTarget.value)}
        onKeyDown={(event) => {
          if (event.key === "Escape" && props.query) {
            event.preventDefault();
            props.onQueryChange("");
          }
        }}
      />
      <Show
        when={props.query}
        fallback={
          <span class="search-kbd" aria-hidden="true">
            /
          </span>
        }
      >
        <button
          class="search-clear"
          type="button"
          aria-label={t("toolbar.clearSearch")}
          onClick={() => props.onQueryChange("")}
        >
          <X class="icon-svg" aria-hidden="true" />
        </button>
      </Show>
    </div>
  );
}

function ProviderFilterPopover(
  props: Pick<ToolbarProps, "providers" | "providerFilter" | "onProviderFilterChange">,
) {
  const isProviderActive = (provider: string) =>
    props.providerFilter.size === 0 || props.providerFilter.has(provider);

  const categoryProviders = (category: UpdateCategory) =>
    props.providers.filter(([provider]) => providerCategory(provider) === category);

  const categories = () =>
    UPDATE_CATEGORY_ORDER.filter((category) => categoryProviders(category).length > 0);

  const toggleProvider = (provider: string) => {
    const next = new Set(props.providerFilter);
    if (props.providerFilter.size === 0) {
      // With no filter every provider is shown; picking one narrows to it,
      // matching the previous single-provider filter behavior.
      props.onProviderFilterChange(new Set([provider]));
      return;
    }
    if (next.has(provider)) next.delete(provider);
    else next.add(provider);
    props.onProviderFilterChange(next);
  };

  const toggleCategory = (category: UpdateCategory) => {
    const providers = categoryProviders(category).map(([provider]) => provider);
    if (providers.length === 0) return;
    const isOnly =
      props.providerFilter.size === providers.length &&
      providers.every((provider) => props.providerFilter.has(provider));
    props.onProviderFilterChange(isOnly ? new Set() : new Set(providers));
  };

  return (
    <div class="filter-popover" role="menu">
      <button
        class={`filter-option${props.providerFilter.size === 0 ? " active" : ""}`}
        type="button"
        onClick={() => props.onProviderFilterChange(new Set())}
      >
        <span>{t("toolbar.allProviders")}</span>
      </button>
      <For each={categories()}>
        {(category) => (
          <div class="filter-group">
            <button
              class={`filter-category${
                categoryProviders(category).every(([provider]) => isProviderActive(provider))
                  ? " active"
                  : ""
              }`}
              type="button"
              onClick={() => toggleCategory(category)}
            >
              <span>{t(categoryLabelKey(category))}</span>
              <span class="filter-count">
                {categoryProviders(category).reduce((sum, [, count]) => sum + count, 0)}
              </span>
            </button>
            <For each={categoryProviders(category)}>
              {([provider, count]) => (
                <button
                  class={`filter-option${isProviderActive(provider) ? " active" : ""}`}
                  type="button"
                  onClick={() => toggleProvider(provider)}
                >
                  <span>{providerOptionLabel(provider)}</span>
                  <span class="filter-count">{count}</span>
                </button>
              )}
            </For>
          </div>
        )}
      </For>
    </div>
  );
}

function ProviderFilter(
  props: Pick<
    ToolbarProps,
    "providers" | "providerFilter" | "filterOpen" | "onToggleFilter" | "onProviderFilterChange"
  >,
) {
  return (
    <div class="filter-wrap">
      <button
        class={`icon-btn${props.providerFilter.size > 0 ? " active" : ""}`}
        type="button"
        aria-label={t("toolbar.filterProviderAria")}
        title={
          props.providerFilter.size > 0
            ? t("toolbar.providerTitle", {
                provider: [...props.providerFilter].toSorted().join(", "),
              })
            : t("toolbar.filterByProvider")
        }
        aria-expanded={props.filterOpen ? "true" : "false"}
        onClick={props.onToggleFilter}
      >
        <Funnel class="icon-svg" aria-hidden="true" />
      </button>
      <Show when={props.filterOpen}>
        <ProviderFilterPopover
          providers={props.providers}
          providerFilter={props.providerFilter}
          onProviderFilterChange={props.onProviderFilterChange}
        />
      </Show>
    </div>
  );
}

export function Toolbar(props: ToolbarProps) {
  const showProviderFilter = () =>
    (props.activeTab === "updates" || props.activeTab === "system" || props.activeTab === "apps") &&
    props.providers.length > 1;

  return (
    <header class="toolbar" data-tauri-drag-region>
      <div class="toolbar-heading">
        <div class="toolbar-title-row">
          <span class="toolbar-title">{props.title}</span>
        </div>
        <span class="toolbar-meta">{props.meta}</span>
      </div>

      <Show when={props.activeTab !== "settings"}>
        <div class="toolbar-controls">
          <SearchBox
            activeTab={props.activeTab}
            title={props.title}
            query={props.query}
            onQueryChange={props.onQueryChange}
            searchRef={props.searchRef}
          />

          <Show when={showProviderFilter()}>
            <ProviderFilter
              providers={props.providers}
              providerFilter={props.providerFilter}
              filterOpen={props.filterOpen}
              onToggleFilter={props.onToggleFilter}
              onProviderFilterChange={props.onProviderFilterChange}
            />
          </Show>
          <Show
            when={
              (props.activeTab === "updates" ||
                props.activeTab === "system" ||
                props.activeTab === "apps") &&
              (props.providerFilter.size > 0 || props.ignoredCount > 0)
            }
          >
            <span class="toolbar-filter-status" title={t("toolbar.filteredTitle")}>
              {t("toolbar.filteredCount", {
                visible: props.visibleCount,
                total: props.totalCount,
              })}
              <Show when={props.ignoredCount > 0}>
                {" "}
                · {t("toolbar.ignoredCount", { count: props.ignoredCount })}
              </Show>
            </span>
          </Show>

          <Show when={props.activeTab === "updates"}>
            <button
              class={`icon-btn${props.groupMode === "provider" ? " active" : ""}`}
              type="button"
              aria-label={
                props.groupMode === "provider"
                  ? t("toolbar.flatList")
                  : t("toolbar.groupByProvider")
              }
              title={
                props.groupMode === "provider"
                  ? t("toolbar.switchToFlat")
                  : t("toolbar.groupByProviderTitle")
              }
              aria-pressed={props.groupMode === "provider" ? "true" : "false"}
              onClick={props.onToggleGroupMode}
            >
              <Layers class="icon-svg" aria-hidden="true" />
            </button>
          </Show>

          <button
            class="icon-btn"
            type="button"
            aria-label={t("toolbar.refreshAria")}
            title={t("toolbar.refreshTitle")}
            disabled={props.busy}
            onClick={props.onRefresh}
          >
            <RefreshCw class="icon-svg" aria-hidden="true" />
          </button>
        </div>
      </Show>
    </header>
  );
}
