import { For } from "solid-js";
import { t } from "../../i18n";
import type { MaintenanceAction } from "../../types";
import type { MaintenanceController } from "./createMaintenanceController";
import { actionPaths } from "./helpers";
import { MaintenancePathRow } from "./MaintenancePathRow";
import type { CleanupViewProps } from "./types";

export function MaintenancePaths(props: {
  view: CleanupViewProps;
  controller: MaintenanceController;
  action: MaintenanceAction;
}) {
  const paths = () => actionPaths(props.action);

  return (
    <div class="maintenance-paths">
      <span class="maintenance-path-hint">
        {props.action.command ? t("cleanup.commandHint") : t("cleanup.pathHint")}
      </span>
      <For each={paths()}>
        {(detail) => (
          <MaintenancePathRow
            view={props.view}
            controller={props.controller}
            action={props.action}
            detail={detail}
          />
        )}
      </For>
    </div>
  );
}
