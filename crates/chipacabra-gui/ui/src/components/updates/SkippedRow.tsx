import { Show } from "solid-js";
import LoaderCircle from "lucide-solid/icons/loader-circle";
import { t } from "../../i18n";
import type { UpdateView } from "../../types";
import { displayVersion, keyOf, providerLabel } from "../../utils";
import { AppTile } from "../AppTile";
import type { UpdatesViewProps } from "./types";

export function SkippedRow(props: { view: UpdatesViewProps; update: UpdateView }) {
  const key = () => keyOf(props.update);
  const restoring = () => props.view.restoringKey === key();
  const focused = () =>
    props.view.inspectorTarget?.kind === "skipped" && props.view.inspectorTarget.key === key();

  return (
    <div class={`item-row${focused() ? " focused" : ""}`}>
      <button
        class="row-body"
        type="button"
        onClick={() => props.view.onFocusSkipped(props.update)}
      >
        <AppTile name={props.update.name} icon={props.update.icon} size="sm" />
        <span class="row-info">
          <span class="row-title-line">
            <span class="row-name">{props.update.name}</span>
            <span class="chip">{providerLabel(props.update)}</span>
          </span>
          <span class="row-sub-line mono">
            {displayVersion(props.update.version)} → {displayVersion(props.update.available)}
          </span>
        </span>
      </button>
      <button
        class="btn btn-sm"
        type="button"
        disabled={props.view.busy}
        aria-busy={restoring() ? "true" : "false"}
        aria-label={t("update.restoreAria", {
          name: props.update.name,
          version: displayVersion(props.update.available),
        })}
        onClick={() => props.view.onRestoreSkipped(props.update)}
      >
        <Show when={restoring()} fallback={t("update.restore")}>
          <span class="spinner" aria-hidden="true">
            <LoaderCircle class="icon-svg" />
          </span>
          {t("update.restoring")}
        </Show>
      </button>
    </div>
  );
}
