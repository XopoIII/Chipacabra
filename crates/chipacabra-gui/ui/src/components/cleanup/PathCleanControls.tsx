import { Show } from "solid-js";
import X from "lucide-solid/icons/x";
import { t } from "../../i18n";
import type { MaintenanceAction } from "../../types";
import type { MaintenanceController } from "./createMaintenanceController";
import { cleanButtonLabel } from "./helpers";
import type { CleanupViewProps } from "./types";

export function PathCleanControls(props: {
  view: CleanupViewProps;
  controller: MaintenanceController;
  action: MaintenanceAction;
  path: string;
  confirming: boolean;
  running: boolean;
}) {
  const label = () => cleanButtonLabel(props.running, props.confirming);

  function onConfirmClick() {
    if (props.confirming) {
      void props.controller.runAction(props.action, props.path);
    } else {
      props.controller.setConfirmAction(null);
      props.controller.setConfirmPath({ actionId: props.action.id, path: props.path });
    }
  }

  return (
    <div class={`confirm-anchor${props.confirming ? " maintenance-confirm" : ""}`}>
      <Show when={props.confirming}>
        <button
          class="icon-btn confirm-cancel"
          type="button"
          aria-label={t("common.cancel")}
          disabled={props.running}
          onClick={() => props.controller.setConfirmPath(null)}
        >
          <X class="icon-svg" aria-hidden="true" />
        </button>
      </Show>
      <button
        class={`btn btn-sm confirm-button${
          props.confirming ? " btn-danger" : " maintenance-clean"
        }`}
        type="button"
        aria-label={props.confirming ? undefined : t("cleanup.cleanPathAria", { path: props.path })}
        disabled={
          props.confirming
            ? props.running
            : props.view.busy ||
              props.controller.running() !== null ||
              Boolean(props.view.isActionBlocked?.(props.action, props.path))
        }
        onClick={onConfirmClick}
      >
        <span class="confirm-label-stack">
          <span class="confirm-label-measure" aria-hidden="true">
            {t("cleanup.confirmClean")}
          </span>
          <span class="confirm-label-measure" aria-hidden="true">
            {t("cleanup.cleaning")}
          </span>
          <span class="confirm-label">{label()}</span>
        </span>
      </button>
    </div>
  );
}
