import { For, Show, createMemo, createSignal } from "solid-js";
import LoaderCircle from "lucide-solid/icons/loader-circle";
import { t, tMessage } from "../i18n";
import type { StartupEntry, StartupReport } from "../types";
import {
  STARTUP_CATEGORIES,
  type StartupCategory,
  type StartupSubTab,
  startupCategoryLabel,
  startupCategoryOf,
  startupScopeLabel,
  startupSourceChipClass,
  startupSourceLabel,
  startupStateLabel,
  startupTriggerLabel,
} from "../utils/startupCategories";

type StartupViewProps = {
  report: StartupReport | null;
  loading: boolean;
  error: string | null;
  query: string;
  advanced: boolean;
  focusedId: string | null;
  onFocus: (entry: StartupEntry) => void;
  onToggleAdvanced: () => void;
  onDetailedScan: () => void;
  onRetry: () => void;
};

type CategoryCounts = Record<StartupCategory, number>;

function matchesQuery(entry: StartupEntry, needle: string): boolean {
  if (!needle) return true;
  return [
    entry.name,
    entry.source,
    startupSourceLabel(entry.source),
    entry.state,
    startupStateLabel(entry.state),
    entry.trigger,
    startupTriggerLabel(entry.trigger),
    entry.program ?? "",
    entry.command,
    entry.location,
    entry.publisher ?? "",
  ]
    .join(" ")
    .toLowerCase()
    .includes(needle);
}

function StartupSubTabButton(props: {
  active: boolean;
  label: string;
  count: number;
  onClick: () => void;
}) {
  return (
    <button
      class={`segment-btn${props.active ? " active" : ""}`}
      type="button"
      role="tab"
      aria-selected={props.active ? "true" : "false"}
      onClick={props.onClick}
    >
      {props.label}
      <span class="segment-count">{props.count}</span>
    </button>
  );
}

function StartupCategoryTabs(props: {
  subTab: StartupSubTab;
  total: number;
  counts: CategoryCounts;
  showExtensions: boolean;
  onChange: (tab: StartupSubTab) => void;
}) {
  return (
    <div class="section-bar">
      <div class="segmented startup-tabs" role="tablist" aria-label={t("startup.tabsAria")}>
        <StartupSubTabButton
          active={props.subTab === "all"}
          label={startupCategoryLabel("all")}
          count={props.total}
          onClick={() => props.onChange("all")}
        />
        <StartupSubTabButton
          active={props.subTab === "apps"}
          label={startupCategoryLabel("apps")}
          count={props.counts.apps}
          onClick={() => props.onChange("apps")}
        />
        <StartupSubTabButton
          active={props.subTab === "tasks"}
          label={startupCategoryLabel("tasks")}
          count={props.counts.tasks}
          onClick={() => props.onChange("tasks")}
        />
        <StartupSubTabButton
          active={props.subTab === "services"}
          label={startupCategoryLabel("services")}
          count={props.counts.services}
          onClick={() => props.onChange("services")}
        />
        <Show when={props.showExtensions}>
          <StartupSubTabButton
            active={props.subTab === "extensions"}
            label={startupCategoryLabel("extensions")}
            count={props.counts.extensions}
            onClick={() => props.onChange("extensions")}
          />
        </Show>
      </div>
    </div>
  );
}

function StartupControls(props: StartupViewProps & { visibleCount: number }) {
  return (
    <>
      <div class="startup-controls">
        <label class="startup-toggle">
          <input
            type="checkbox"
            checked={props.advanced}
            onChange={() => props.onToggleAdvanced()}
          />
          <span>{t("startup.advanced")}</span>
        </label>
        <button
          class="btn btn-sm"
          type="button"
          disabled={props.loading}
          title={t("startup.detailedHint")}
          onClick={() => props.onDetailedScan()}
        >
          <Show when={props.loading} fallback={t("startup.detailed")}>
            <LoaderCircle class="icon-svg spinner" aria-hidden="true" />
            {t("startup.detailedScanning")}
          </Show>
        </button>
        <Show when={props.report}>
          {(report) => (
            <span class="startup-summary">
              {t("startup.count", {
                visible: props.visibleCount,
                total: report().entries.length,
              })}
            </span>
          )}
        </Show>
        <Show when={props.report?.detailed}>
          <span class="startup-badge">{t("startup.detailedBadge")}</span>
        </Show>
        <Show when={props.error}>
          {(error) => (
            <>
              <span class="startup-error">{error()}</span>
              <button class="btn btn-sm" type="button" onClick={() => props.onRetry()}>
                {t("startup.retry")}
              </button>
            </>
          )}
        </Show>
      </div>
      <Show when={props.report && props.report.warnings.length > 0}>
        <output class="startup-warnings">
          <span class="startup-warnings-title">
            {t("startup.warnings", { n: props.report?.warnings.length ?? 0 })}
          </span>
          <For each={props.report?.warnings ?? []}>
            {(warning, index) => (
              <span class="startup-warning">
                {tMessage(props.report?.warningMessages?.[index()], warning)}
              </span>
            )}
          </For>
        </output>
      </Show>
    </>
  );
}

function StartupRow(props: { entry: StartupEntry; selected: boolean; onSelect: () => void }) {
  return (
    <div class={`item-row${props.selected ? " focused" : ""}`}>
      <button
        class="row-body"
        type="button"
        aria-label={props.entry.name}
        aria-pressed={props.selected ? "true" : "false"}
        onClick={props.onSelect}
      >
        <span class="row-info">
          <span class="row-title-line">
            <span class="row-name">{props.entry.name}</span>
            <span class={`startup-state startup-state-${props.entry.state}`}>
              {startupStateLabel(props.entry.state)}
            </span>
            <Show when={props.entry.running === true}>
              <span class="startup-state startup-state-enabled">{t("startup.running")}</span>
            </Show>
            <Show when={props.entry.running === false}>
              <span class="startup-state">{t("startup.stopped")}</span>
            </Show>
            <Show when={props.entry.hidden}>
              <span class="startup-flag">{t("startup.flagHidden")}</span>
            </Show>
            <Show when={props.entry.orphaned}>
              <span class="startup-flag startup-flag-danger">{t("startup.flagOrphaned")}</span>
            </Show>
          </span>
          <span class="row-sub-line startup-sub-line">
            <span class={startupSourceChipClass(props.entry)}>
              {startupSourceLabel(props.entry.source)}
            </span>
            <span class="row-sub-text">
              {startupTriggerLabel(props.entry.trigger)} · {startupScopeLabel(props.entry.scope)} ·{" "}
              {props.entry.program || props.entry.command || props.entry.location}
            </span>
          </span>
        </span>
      </button>
    </div>
  );
}

type StartupGroup = { category: StartupCategory; entries: StartupEntry[] };

function StartupList(props: {
  visible: StartupEntry[];
  grouped: StartupGroup[];
  showGroups: boolean;
  focusedId: string | null;
  onFocus: (entry: StartupEntry) => void;
}) {
  return (
    <Show
      when={props.showGroups}
      fallback={
        <div class="list-stack">
          <For each={props.visible} keyed={(entry) => entry.id}>
            {(entry) => (
              <StartupRow
                entry={entry()}
                selected={props.focusedId === entry().id}
                onSelect={() => props.onFocus(entry())}
              />
            )}
          </For>
        </div>
      }
    >
      <For each={props.grouped} keyed={(group) => group.category}>
        {(group) => (
          <div class="startup-group">
            <div class="section-bar">
              <span class="section-label">
                {startupCategoryLabel(group().category)} · {group().entries.length}
              </span>
            </div>
            <div class="list-stack">
              <For each={group().entries} keyed={(entry) => entry.id}>
                {(entry) => (
                  <StartupRow
                    entry={entry()}
                    selected={props.focusedId === entry().id}
                    onSelect={() => props.onFocus(entry())}
                  />
                )}
              </For>
            </div>
          </div>
        )}
      </For>
    </Show>
  );
}

export function StartupView(props: StartupViewProps) {
  const [subTab, setSubTab] = createSignal<StartupSubTab>("all");

  const baseEntries = createMemo(() => {
    const report = props.report;
    if (!report) return [];
    const needle = props.query.trim().toLowerCase();
    return report.entries.filter(
      (entry) =>
        (props.advanced || (!entry.advanced && !entry.system)) && matchesQuery(entry, needle),
    );
  });

  const counts = createMemo<CategoryCounts>(() => {
    const next: CategoryCounts = { apps: 0, tasks: 0, services: 0, extensions: 0 };
    for (const entry of baseEntries()) {
      next[startupCategoryOf(entry)] += 1;
    }
    return next;
  });

  const showExtensions = createMemo(() => props.advanced || counts().extensions > 0);
  const activeTab = createMemo<StartupSubTab>(() =>
    subTab() === "extensions" && !showExtensions() ? "all" : subTab(),
  );

  const visible = createMemo(() => {
    const tab = activeTab();
    if (tab === "all") return baseEntries();
    return baseEntries().filter((entry) => startupCategoryOf(entry) === tab);
  });

  const grouped = createMemo<StartupGroup[]>(() => {
    if (activeTab() !== "all") return [];
    const buckets: Record<StartupCategory, StartupEntry[]> = {
      apps: [],
      tasks: [],
      services: [],
      extensions: [],
    };
    for (const entry of baseEntries()) {
      buckets[startupCategoryOf(entry)].push(entry);
    }
    return STARTUP_CATEGORIES.filter((category) => buckets[category].length > 0).map(
      (category) => ({
        category,
        entries: buckets[category],
      }),
    );
  });

  return (
    <>
      <StartupControls {...props} visibleCount={visible().length} />
      <Show when={props.report !== null}>
        <StartupCategoryTabs
          subTab={activeTab()}
          total={baseEntries().length}
          counts={counts()}
          showExtensions={showExtensions()}
          onChange={setSubTab}
        />
      </Show>
      <Show
        when={!props.loading || props.report !== null}
        fallback={
          <div class="scan-card">
            <div class="scan-head">
              <span class="scan-title">{t("startup.scanning")}</span>
            </div>
            <span class="scan-stage-label">{t("startup.scanning")}…</span>
          </div>
        }
      >
        <Show
          when={visible().length > 0}
          fallback={
            <div class="empty-state">
              <span class="empty-badge neutral">{t("startup.emptyBadge")}</span>
              <span class="empty-title">{t("startup.emptyTitle")}</span>
              <span class="empty-desc">{t("startup.empty")}</span>
            </div>
          }
        >
          <StartupList
            visible={visible()}
            grouped={grouped()}
            showGroups={activeTab() === "all" && grouped().length > 1}
            focusedId={props.focusedId}
            onFocus={props.onFocus}
          />
        </Show>
      </Show>
    </>
  );
}
