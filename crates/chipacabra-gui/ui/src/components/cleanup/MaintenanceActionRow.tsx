import { Show } from "solid-js";
import type { MaintenanceAction } from "../../types";
import type { MaintenanceController } from "./createMaintenanceController";
import { MaintenanceActionInfo } from "./MaintenanceActionInfo";
import { MaintenanceActionSide } from "./MaintenanceActionSide";
import { MaintenancePaths } from "./MaintenancePaths";
import type { CleanupViewProps } from "./types";

export function MaintenanceActionRow(props: {
  view: CleanupViewProps;
  controller: MaintenanceController;
  action: MaintenanceAction;
}) {
  const result = () => props.controller.results()[props.action.id];
  const expanded = () => props.controller.expandedActions().has(props.action.id);

  return (
    <div class="maintenance-row">
      <MaintenanceActionInfo controller={props.controller} action={props.action} />
      <MaintenanceActionSide
        view={props.view}
        controller={props.controller}
        action={props.action}
      />
      <Show when={expanded()}>
        <MaintenancePaths view={props.view} controller={props.controller} action={props.action} />
      </Show>
      <Show when={result()}>
        {(entry) => (
          <span
            class={`maintenance-result${entry().ok ? "" : " error"}`}
            title={entry().detail ?? undefined}
          >
            {entry().text}
          </span>
        )}
      </Show>
    </div>
  );
}
