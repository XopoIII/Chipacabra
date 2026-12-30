import { Show } from "solid-js";
import X from "lucide-solid/icons/x";
import { t } from "../../i18n";
import type { MaintenanceAction } from "../../types";
import { formatBytes } from "../../utils";
import type { MaintenanceController } from "./createMaintenanceController";
import { cleanButtonLabel } from "./helpers";
import type { CleanupViewProps } from "./types";

export function MaintenanceActionSide(props: {
  view: CleanupViewProps;
  controller: MaintenanceController;
  action: MaintenanceAction;
}) {
  const runningAction = () => {
    const active = props.controller.running();
    return active?.actionId === props.action.id && active.path === null;
  };
  const confirming = () => props.controller.confirmAction() === props.action.id;
  const hasSize = () => {
    const size = props.action.sizeBytes;
    return size !== null && size !== undefined && size > 0;
  };
  const label = () => cleanButtonLabel(runningAction(), confirming());

  function onConfirmClick() {
    if (confirming()) {
      void props.controller.runAction(props.action);
    } else {
      props.controller.setConfirmPath(null);
      props.controller.setConfirmAction(props.action.id);
    }
  }

  return (
    <div class="maintenance-side">
      <Show when={hasSize()}>
        <span class="row-size-tag">{formatBytes(props.action.sizeBytes ?? 0)}</span>
      </Show>
      <Show when={props.action.requiresAdmin}>
        <span class="chip warn">{t("common.admin")}</span>
      </Show>
      <div class={`confirm-anchor${confirming() ? " maintenance-confirm" : ""}`}>
        <Show when={confirming()}>
          <button
            class="icon-btn confirm-cancel"
            type="button"
            aria-label={t("common.cancel")}
            disabled={runningAction()}
            onClick={() => props.controller.setConfirmAction(null)}
          >
            <X class="icon-svg" aria-hidden="true" />
          </button>
        </Show>
        <button
          class={`btn btn-sm confirm-button${confirming() ? " btn-danger" : " maintenance-clean"}`}
          type="button"
          aria-label={label()}
          disabled={
            confirming()
              ? runningAction()
              : props.view.busy ||
                props.controller.running() !== null ||
                Boolean(props.view.isActionBlocked?.(props.action, null))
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
    </div>
  );
}
