import { For, Show } from "solid-js";
import LoaderCircle from "lucide-solid/icons/loader-circle";
import { t } from "../../i18n";
import { providerChipClass } from "../../utils";
import type { MaintenanceController } from "./createMaintenanceController";
import { providerLabel } from "./helpers";
import { MaintenanceGroupCard } from "./MaintenanceGroupCard";
import type { CleanupViewProps } from "./types";

export function MaintenanceSection(props: {
  view: CleanupViewProps;
  controller: MaintenanceController;
}) {
  return (
    <Show
      when={
        props.view.providers.length > 0 ||
        props.controller.loadingActions() ||
        props.controller.actions().length > 0
      }
    >
      <div class="section-bar">
        <span class="section-label">{t("cleanup.sources")}</span>
        <span class="section-meta">{t("cleanup.sourcesDesc")}</span>
      </div>
      <div class="maintenance-sources">
        <For each={props.view.providers}>
          {(item) => (
            <span class={providerChipClass(item.provider)}>
              {providerLabel(item.provider)} · {item.count}
            </span>
          )}
        </For>
      </div>
      <Show when={props.controller.loadingActions()}>
        <div class="maintenance-list">
          <For each={[0, 1]}>
            {() => (
              <div class="group-card maintenance-card maintenance-loading">
                <span class="spinner" aria-hidden="true">
                  <LoaderCircle class="icon-svg" />
                </span>
                <span>{t("cleanup.loadingSources")}</span>
              </div>
            )}
          </For>
        </div>
      </Show>
      <Show when={!props.controller.loadingActions()}>
        <div class="maintenance-list">
          <For each={props.controller.maintenanceGroups()}>
            {(group) => (
              <MaintenanceGroupCard view={props.view} controller={props.controller} group={group} />
            )}
          </For>
        </div>
      </Show>
    </Show>
  );
}
