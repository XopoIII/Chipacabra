import { For } from "solid-js";
import { providerChipClass } from "../../utils";
import type { MaintenanceController } from "./createMaintenanceController";
import { providerLabel } from "./helpers";
import { MaintenanceActionRow } from "./MaintenanceActionRow";
import type { CleanupViewProps, MaintenanceGroup } from "./types";

export function MaintenanceGroupCard(props: {
  view: CleanupViewProps;
  controller: MaintenanceController;
  group: MaintenanceGroup;
}) {
  return (
    <div class="group-card maintenance-card">
      <div class="maintenance-head">
        <span class={providerChipClass(props.group.provider)}>
          {providerLabel(props.group.provider)}
        </span>
        <span class="group-meta">{props.group.actions.length}</span>
      </div>
      <div class="group-body">
        <For each={props.group.actions}>
          {(action) => (
            <MaintenanceActionRow view={props.view} controller={props.controller} action={action} />
          )}
        </For>
      </div>
    </div>
  );
}
