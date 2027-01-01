import { Show } from "solid-js";
import Check from "lucide-solid/icons/check";
import TriangleAlert from "lucide-solid/icons/triangle-exclamation-point";
import { t } from "../../i18n";
import type { UpdatesViewProps } from "./types";

function FilterEmptyState(props: { view: UpdatesViewProps }) {
  return (
    <Show
      when={
        props.view.providerFilterActive &&
        props.view.hostFiltered.length === 0 &&
        props.view.wslGroups.length === 0 &&
        props.view.ignoredUpdates.length === 0 &&
        !props.view.checkError
      }
    >
      <div class="empty-state">
        <span class="empty-title">{t("updates.filterEmptyTitle")}</span>
        <span class="empty-desc">{t("updates.filterEmptyDesc")}</span>
        <button class="btn btn-sm" type="button" onClick={props.view.onClearProviderFilter}>
          {t("updates.clearFilter")}
        </button>
      </div>
    </Show>
  );
}

function AllClearEmptyState(props: { view: UpdatesViewProps }) {
  return (
    <Show
      when={
        !props.view.loading &&
        props.view.phase !== "installing" &&
        props.view.updates.length === 0 &&
        props.view.skipped.length === 0 &&
        !props.view.wslChecking &&
        !props.view.checkError
      }
    >
      <Show
        when={props.view.providerErrorCount > 0}
        fallback={
          <div class="empty-state">
            <span class="empty-badge">
              <Check class="icon-svg" aria-hidden="true" />
            </span>
            <span class="empty-title">
              {t(props.view.systemMode ? "system.emptyAll" : "updates.emptyTitle")}
            </span>
            <span class="empty-desc">
              {t(props.view.systemMode ? "system.emptyDesc" : "updates.emptyDesc")}
            </span>
          </div>
        }
      >
        <div class="empty-state">
          <span class="empty-badge warn">
            <TriangleAlert class="icon-svg" aria-hidden="true" />
          </span>
          <span class="empty-title">
            {t(props.view.systemMode ? "system.incompleteTitle" : "updates.incompleteTitle")}
          </span>
          <span class="empty-desc">
            {t(props.view.systemMode ? "system.incompleteDesc" : "updates.incompleteDesc", {
              count: props.view.providerErrorCount,
            })}
          </span>
          <button class="btn btn-sm" type="button" onClick={props.view.onRetryCheck}>
            {t("banner.retryCheck")}
          </button>
        </div>
      </Show>
    </Show>
  );
}

function NoMatchingEmptyState(props: { view: UpdatesViewProps }) {
  return (
    <Show
      when={
        props.view.updates.length > 0 &&
        props.view.hostFiltered.length === 0 &&
        props.view.wslGroups.length === 0 &&
        props.view.ignoredUpdates.length === 0 &&
        !props.view.providerFilterActive &&
        !props.view.checkError
      }
    >
      <div class="empty-state">
        <span class="empty-title">{t("updates.noMatchingTitle")}</span>
        <span class="empty-desc">
          {t("updates.noMatchingDesc", { query: props.view.query.trim() })}
        </span>
      </div>
    </Show>
  );
}

export function UpdatesEmptyStates(props: { view: UpdatesViewProps }) {
  return (
    <>
      <FilterEmptyState view={props.view} />
      <AllClearEmptyState view={props.view} />
      <NoMatchingEmptyState view={props.view} />
    </>
  );
}
