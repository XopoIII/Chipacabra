import { For, Show, createEffect, createMemo, createSignal } from "solid-js";
import Box from "lucide-solid/icons/box";
import Check from "lucide-solid/icons/check";
import { t } from "../../i18n";
import type { InspectorTarget, UpToDateView } from "../../types";
import { displayVersion, isLinuxPlatform, providerChipClass, upToDateKeyOf } from "../../utils";
import { AppTile } from "../AppTile";
import { APP_LIST_PAGE_SIZE, type AppsViewProps } from "./types";

function AppsSubTabButton(props: {
  active: boolean;
  label: string;
  count: string | number;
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

function AppsSubTabs(
  props: Pick<
    AppsViewProps,
    "subTab" | "onSubTabChange" | "totalUpToDate" | "totalWsl" | "totalUnmanaged"
  >,
) {
  return (
    <div class="section-bar">
      <div class="segmented" role="tablist" aria-label={t("apps.filterAria")}>
        <AppsSubTabButton
          active={props.subTab === "all"}
          label={t("apps.all")}
          count={props.totalUpToDate + props.totalWsl + props.totalUnmanaged}
          onClick={() => props.onSubTabChange("all")}
        />
        <AppsSubTabButton
          active={props.subTab === "upToDate"}
          label={t("apps.upToDateTab")}
          count={props.totalUpToDate}
          onClick={() => props.onSubTabChange("upToDate")}
        />
        <AppsSubTabButton
          active={props.subTab === "wsl"}
          label={t(isLinuxPlatform() ? "apps.systemTab" : "apps.wslTab")}
          count={props.totalWsl}
          onClick={() => props.onSubTabChange("wsl")}
        />
        <AppsSubTabButton
          active={props.subTab === "unmanaged"}
          label={t("apps.noSourceTab")}
          count={props.totalUnmanaged}
          onClick={() => props.onSubTabChange("unmanaged")}
        />
      </div>
    </div>
  );
}

function UpToDateRow(props: {
  app: UpToDateView;
  inspectorTarget: InspectorTarget | null;
  selectedKeys: Set<string>;
  onToggleAppCheck: (app: UpToDateView) => void;
  onFocusUpToDate: (app: UpToDateView) => void;
}) {
  const key = upToDateKeyOf(props.app);
  const focused = () =>
    props.inspectorTarget?.kind === "upToDate" && props.inspectorTarget.key === key;
  const checked = () => props.selectedKeys.has(key);
  return (
    <div class={`item-row${focused() ? " focused" : ""}${checked() ? " checked" : ""}`}>
      {/* oxlint-disable jsx-a11y/prefer-tag-over-role -- custom styled button checkbox preserves existing row markup and styling */}
      <button
        class={`row-check${checked() ? " checked" : ""}`}
        type="button"
        role="checkbox"
        aria-checked={checked() ? "true" : "false"}
        aria-label={t("apps.selectAria", { name: props.app.name })}
        onClick={() => props.onToggleAppCheck(props.app)}
      >
        <Check class="icon-svg" aria-hidden="true" />
      </button>
      {/* oxlint-enable jsx-a11y/prefer-tag-over-role -- custom styled button checkbox preserves existing row markup and styling */}
      <button
        class="row-body"
        type="button"
        aria-pressed={focused() ? "true" : "false"}
        onClick={() => props.onFocusUpToDate(props.app)}
      >
        <AppTile name={props.app.name} icon={props.app.icon} size="md" />
        <span class="row-info">
          <span class="row-title-line">
            <span class="row-name" title={props.app.name}>
              {props.app.name}
            </span>
          </span>
          <span class="row-sub-line">
            <span class={providerChipClass(props.app.provider)}>{props.app.provider}</span>
            <Show
              when={
                props.app.source && props.app.source.toLowerCase() !== props.app.name.toLowerCase()
              }
            >
              <span class="row-sub-text mono">{props.app.source}</span>
            </Show>
          </span>
        </span>
        <span class="ver-col">
          <span class="chip fresh">{displayVersion(props.app.version)}</span>
          <Show when={props.app.newerThanSource}>
            {(version) => (
              <span
                class="chip warn"
                title={t("apps.newerThanSourceTitle", { version: version() })}
              >
                {t("apps.newerThanSourceChip", { version: version() })}
              </span>
            )}
          </Show>
        </span>
      </button>
    </div>
  );
}

export function AppsView(props: AppsViewProps) {
  const [visibleUpToDateCount, setVisibleUpToDateCount] = createSignal(APP_LIST_PAGE_SIZE);
  const visibleUpToDateList = createMemo(() => props.upToDate.slice(0, visibleUpToDateCount()));
  const remainingUpToDateCount = createMemo(() =>
    Math.max(0, props.upToDate.length - visibleUpToDateList().length),
  );
  const showMoreUpToDate = () =>
    setVisibleUpToDateCount((current) =>
      Math.min(props.upToDate.length, current + APP_LIST_PAGE_SIZE),
    );
  createEffect(
    () => props.upToDate,
    () => {
      // Reset paging when the filtered list is recomputed.
      setVisibleUpToDateCount(APP_LIST_PAGE_SIZE);
    },
  );

  const showUpToDate = () => props.subTab === "all" || props.subTab === "upToDate";
  const showWsl = () => props.subTab === "all" || props.subTab === "wsl";
  const showUnmanaged = () => props.subTab === "all" || props.subTab === "unmanaged";
  const isEmpty = () =>
    (!showUpToDate() || props.upToDate.length === 0) &&
    (!showWsl() || props.wslApps.length === 0) &&
    (!showUnmanaged() || props.unmanaged.length === 0);

  return (
    <>
      <AppsSubTabs
        subTab={props.subTab}
        onSubTabChange={props.onSubTabChange}
        totalUpToDate={props.totalUpToDate}
        totalWsl={props.totalWsl}
        totalUnmanaged={props.totalUnmanaged}
      />

      <Show when={showUpToDate() && props.upToDate.length > 0}>
        <div class="section-bar">
          <span class="section-label">
            {t("apps.upToDateSection", { count: props.upToDate.length })}
          </span>
          <button class="btn btn-sm" type="button" onClick={props.onToggleAllApps}>
            {props.allSelected ? t("apps.clearSelection") : t("apps.selectAll")}
          </button>
        </div>
        <div class="list-stack">
          <For each={visibleUpToDateList()}>
            {(app) => (
              <UpToDateRow
                app={app}
                inspectorTarget={props.inspectorTarget}
                selectedKeys={props.selectedKeys}
                onToggleAppCheck={props.onToggleAppCheck}
                onFocusUpToDate={props.onFocusUpToDate}
              />
            )}
          </For>
          <Show when={remainingUpToDateCount() > 0}>
            <div class="apps-list-footer">
              <span class="row-sub-text">
                {t("apps.shownCount", {
                  shown: visibleUpToDateList().length,
                  total: props.upToDate.length,
                })}
              </span>
              <button class="btn btn-sm" type="button" onClick={showMoreUpToDate}>
                {t("apps.showMore", { count: remainingUpToDateCount() })}
              </button>
            </div>
          </Show>
        </div>
      </Show>

      <Show when={props.loading && isEmpty()}>
        <div class="scan-card">
          <div class="scan-head">
            <span class="scan-title">{t("updates.scanning")}</span>
          </div>
          <span class="scan-stage-label">{t("progress.preparingCheck")}…</span>
        </div>
      </Show>

      <Show when={!props.loading && isEmpty()}>
        <div class="empty-state">
          <span class="empty-badge neutral">
            <Box class="icon-svg" aria-hidden="true" />
          </span>
          <span class="empty-title">{t("apps.emptyTitle")}</span>
          <span class="empty-desc">{t("apps.emptyDesc")}</span>
        </div>
      </Show>
    </>
  );
}
