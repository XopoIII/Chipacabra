import { Show } from "solid-js";
import type { MaintenanceAction, MaintenancePath } from "../../types";
import { formatBytes } from "../../utils";
import type { MaintenanceController } from "./createMaintenanceController";
import { PathCleanControls } from "./PathCleanControls";
import type { CleanupViewProps } from "./types";

export function MaintenancePathRow(props: {
  view: CleanupViewProps;
  controller: MaintenanceController;
  action: MaintenanceAction;
  detail: MaintenancePath;
}) {
  const resultKey = () => `${props.action.id}\u0000${props.detail.path}`;
  const pathResult = () => props.controller.pathResults()[resultKey()];
  const pathRunning = () => {
    const active = props.controller.running();
    return active?.actionId === props.action.id && active.path === props.detail.path;
  };
  const pathConfirming = () => {
    const pending = props.controller.confirmPath();
    return pending?.actionId === props.action.id && pending.path === props.detail.path;
  };

  return (
    <div class="maintenance-path-row">
      <div class="maintenance-path-main">
        <span class="maintenance-path-value mono" title={props.detail.path}>
          {props.detail.path}
        </span>
        <Show when={props.detail.sizeBytes > 0}>
          <span class="row-size-tag">{formatBytes(props.detail.sizeBytes)}</span>
        </Show>
      </div>
      <Show when={props.action.command === null}>
        <PathCleanControls
          view={props.view}
          controller={props.controller}
          action={props.action}
          path={props.detail.path}
          confirming={pathConfirming()}
          running={pathRunning()}
        />
      </Show>
      <Show when={pathResult()}>
        {(entry) => (
          <span
            class={`maintenance-path-result${entry().ok ? "" : " error"}`}
            title={entry().detail ?? undefined}
          >
            {entry().text}
          </span>
        )}
      </Show>
    </div>
  );
}
