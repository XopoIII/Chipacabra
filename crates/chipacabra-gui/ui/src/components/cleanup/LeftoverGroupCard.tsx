import { For, Show, type Accessor, type Setter } from "solid-js";
import ChevronRight from "lucide-solid/icons/chevron-right";
import X from "lucide-solid/icons/x";
import { t } from "../../i18n";
import type { LeftoverView } from "../../types";
import { formatBytes } from "../../utils";
import { LeftoverRow } from "./LeftoverRow";
import type { CleanupViewProps, LeftoverGroup } from "./types";

export function LeftoverGroupCard(props: {
  view: CleanupViewProps;
  group: LeftoverGroup;
  open: boolean;
  onToggle: () => void;
  confirmGroup: Accessor<string | null>;
  setConfirmGroup: Setter<string | null>;
  isBlocked: (item: LeftoverView) => boolean;
}) {
  const confirming = () => props.confirmGroup() === props.group.kind;

  return (
    <div class="group-card">
      <div class="group-head">
        <button
          class="group-toggle"
          type="button"
          aria-expanded={props.open ? "true" : "false"}
          onClick={props.onToggle}
        >
          <span class={`group-caret${props.open ? " open" : ""}`}>
            <ChevronRight class="icon-svg" aria-hidden="true" />
          </span>
          <span class="group-title">{props.group.title}</span>
          <Show when={props.group.totalBytes > 0}>
            <span class="group-meta">{formatBytes(props.group.totalBytes)}</span>
          </Show>
          <span class="group-count">{props.group.items.length}</span>
        </button>
        <div class={`confirm-anchor${confirming() ? " bulk-confirm" : ""}`}>
          <Show when={confirming()}>
            <button
              class="icon-btn confirm-cancel"
              type="button"
              aria-label={t("cleanup.cancelDeleteAria")}
              disabled={props.view.busy}
              onClick={() => props.setConfirmGroup(null)}
            >
              <X class="icon-svg" aria-hidden="true" />
            </button>
          </Show>
          <button
            class={`btn btn-sm confirm-button${confirming() ? " btn-danger" : ""}`}
            type="button"
            disabled={props.view.busy || props.group.items.some(props.isBlocked)}
            aria-label={
              confirming()
                ? undefined
                : t("cleanup.deleteAllGroupAria", { name: props.group.title })
            }
            onClick={() => {
              if (confirming()) {
                props.view.onConfirmDeleteAll(props.group.items);
                props.setConfirmGroup(null);
              } else {
                props.setConfirmGroup(props.group.kind);
              }
            }}
          >
            <span class="confirm-label-stack">
              <span class="confirm-label-measure" aria-hidden="true">
                {t("cleanup.confirmDeleteAll")}
              </span>
              <span class="confirm-label">
                {confirming() ? t("cleanup.confirmDeleteAll") : t("cleanup.deleteAll")}
              </span>
            </span>
          </button>
        </div>
      </div>

      <Show when={props.open}>
        <div class="group-body">
          <For each={props.group.items}>
            {(item) => <LeftoverRow view={props.view} item={item} isBlocked={props.isBlocked} />}
          </For>
        </div>
      </Show>
    </div>
  );
}
