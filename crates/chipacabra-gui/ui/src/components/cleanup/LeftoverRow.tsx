import { Show } from "solid-js";
import FolderOpen from "lucide-solid/icons/folder-open";
import TriangleAlert from "lucide-solid/icons/triangle-exclamation-point";
import Trash from "lucide-solid/icons/trash";
import X from "lucide-solid/icons/x";
import { t } from "../../i18n";
import type { LeftoverView } from "../../types";
import { compactPath, formatBytes, leftoverRiskLabel, resolveText } from "../../utils";
import type { CleanupViewProps } from "./types";

export function LeftoverRow(props: {
  view: CleanupViewProps;
  item: LeftoverView;
  isBlocked: (item: LeftoverView) => boolean;
}) {
  const focused = () =>
    props.view.inspectorTarget?.kind === "leftover" &&
    props.view.inspectorTarget.id === props.item.id;
  const isRisky = () => Boolean(props.item.risk && props.item.risk !== "safe");
  const detailText = () => resolveText(props.item.detailMessage, props.item.detail);
  const subtitle = () => (props.item.path ? compactPath(props.item.path) : detailText());

  return (
    <div class={`item-row${focused() ? " focused" : ""}`}>
      <button
        class="row-body"
        type="button"
        aria-pressed={focused() ? "true" : "false"}
        onClick={() => props.view.onFocus(props.item)}
      >
        <span class={`leftover-kind-icon${isRisky() ? " warn" : ""}`}>
          <Show when={isRisky()} fallback={<FolderOpen class="icon-svg" aria-hidden="true" />}>
            <TriangleAlert class="icon-svg" aria-hidden="true" />
          </Show>
        </span>
        <span class="row-info">
          <span class="row-title-line">
            <span class="row-name" title={props.item.name}>
              {props.item.name}
            </span>
          </span>
          <span class="row-sub-line">
            <Show when={isRisky()}>
              <span class="chip warn">{leftoverRiskLabel(props.item.risk ?? "")}</span>
            </Show>
            <span class="row-sub-text mono" title={subtitle()}>
              {subtitle()}
            </span>
          </span>
        </span>
        <Show when={props.item.sizeBytes}>
          {(size) => <span class="row-size-tag">{formatBytes(size())}</span>}
        </Show>
      </button>

      <Show
        when={props.view.confirmId === props.item.id}
        fallback={
          <button
            class="icon-btn"
            type="button"
            aria-label={t("cleanup.deleteAria", { name: props.item.name })}
            title={
              props.isBlocked(props.item)
                ? t("operation.blocked")
                : t("cleanup.deleteTitle", { name: props.item.name })
            }
            disabled={props.view.busy || props.isBlocked(props.item)}
            onClick={() => props.view.onRequestDelete(props.item.id)}
          >
            <Trash class="icon-svg" aria-hidden="true" />
          </button>
        }
      >
        <div class="row-hover-actions confirm-anchor">
          <button
            class="icon-btn confirm-cancel"
            type="button"
            aria-label={t("cleanup.cancelDeleteAria")}
            disabled={props.view.busy}
            onClick={() => props.view.onRequestDelete(null)}
          >
            <X class="icon-svg" aria-hidden="true" />
          </button>
          <button
            class="btn btn-danger btn-sm confirm-button"
            type="button"
            disabled={props.view.busy || props.isBlocked(props.item)}
            onClick={() => props.view.onConfirmDelete(props.item)}
          >
            {t("common.delete")}
          </button>
        </div>
      </Show>
    </div>
  );
}
