import { Show } from "solid-js";
import LoaderCircle from "lucide-solid/icons/loader-circle";
import { t } from "../../i18n";
import { displayVersion, isPendingReboot, isSystemUpdate } from "../../utils";
import type { UpdateRowProps } from "./UpdateRow";

export function UpdateRowActions(props: { row: UpdateRowProps }) {
  const allowSkip = () => !props.row.systemMode && !isSystemUpdate(props.row.update);
  const pendingReboot = () => isPendingReboot(props.row.update);

  return (
    <div class="row-hover-actions">
      <Show when={!props.row.update.wslDistro && !pendingReboot()}>
        <button
          class="btn btn-sm"
          type="button"
          aria-label={t("update.updateAria", { name: props.row.update.name })}
          disabled={props.row.busy}
          onClick={props.row.onQuickUpdate}
        >
          {t("update.update")}
        </button>
        <Show when={allowSkip()}>
          <button
            class="btn btn-ghost btn-sm"
            type="button"
            aria-label={t("update.skipAria", {
              name: props.row.update.name,
              version: displayVersion(props.row.update.available),
            })}
            disabled={props.row.busy}
            onClick={props.row.onSkip}
          >
            <Show when={props.row.skipping} fallback={t("update.skip")}>
              <span class="spinner" aria-hidden="true">
                <LoaderCircle class="icon-svg" />
              </span>
            </Show>
          </button>
        </Show>
      </Show>
    </div>
  );
}
