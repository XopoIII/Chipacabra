import { For, Show } from "solid-js";
import { t } from "../../i18n";
import type { UpdateSortMode } from "../../types";
import { isPendingReboot, UPDATE_SORT_ORDER, updateSortLabel } from "../../utils";
import type { UpdatesViewProps } from "./types";
import { HostProviderGroupList } from "./HostProviderGroupList";
import { ViewUpdateRow } from "./ViewUpdateRow";

export function HostUpdatesSection(props: { view: UpdatesViewProps }) {
  const hasInstallableAur = () =>
    Boolean(props.view.onInstallAllAur) &&
    props.view.hostFiltered.some((update) => update.provider === "aur" && !isPendingReboot(update));

  return (
    <Show when={props.view.hostFiltered.length > 0}>
      <div class="section-bar">
        <span class="section-label">
          {props.view.systemMode
            ? t("system.section", { count: props.view.hostFiltered.length })
            : t("updates.hostUpdates", { count: props.view.hostFiltered.length })}
        </span>
        <select
          class="sort-select"
          aria-label={t("updates.sortAria")}
          value={props.view.sortMode}
          onChange={(event) => props.view.onSortChange(event.currentTarget.value as UpdateSortMode)}
        >
          <For each={UPDATE_SORT_ORDER}>
            {(mode) => (
              <option value={mode}>{t("updates.sortBy", { field: updateSortLabel(mode) })}</option>
            )}
          </For>
        </select>
        <Show when={props.view.hostFiltered.some((update) => !isPendingReboot(update))}>
          <button class="btn btn-sm" type="button" onClick={props.view.onToggleAllVisible}>
            {props.view.allVisibleSelected ? t("updates.clearSelection") : t("updates.selectAll")}
          </button>
        </Show>
        <Show when={props.view.systemMode && hasInstallableAur()}>
          <button
            class="btn btn-sm btn-ghost"
            type="button"
            disabled={props.view.busy}
            onClick={() => props.view.onInstallAllAur?.()}
          >
            {t("aur.updateAll")}
          </button>
        </Show>
      </div>

      <Show
        when={props.view.groupMode === "provider"}
        fallback={
          <div class="list-stack">
            <For each={props.view.hostFiltered}>
              {(update) => <ViewUpdateRow view={props.view} update={update} />}
            </For>
          </div>
        }
      >
        <HostProviderGroupList view={props.view} />
      </Show>
    </Show>
  );
}
