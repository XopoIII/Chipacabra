import { Show } from "solid-js";
import { t } from "../../i18n";
import type { LeftoverItem } from "../../types";
import { formatBytes, resolveText } from "../../utils";

export function UninstallPlanItem(props: {
  item: LeftoverItem;
  checked: boolean;
  busy: boolean;
  showNote: boolean;
  onToggle: () => void;
}) {
  const label = () => resolveText(props.item.labelMessage, props.item.label);
  return (
    <label class={`plan-item${props.item.risky ? " risky" : ""}`} aria-label={label()}>
      <input
        type="checkbox"
        checked={props.checked}
        disabled={props.busy}
        onChange={props.onToggle}
      />
      <span class="plan-item-body">
        <span class="plan-item-head">
          <span class="plan-item-label">{label()}</span>
          <Show when={props.item.requiresAdmin}>
            <span class="chip">{t("common.admin")}</span>
          </Show>
          <Show when={props.item.risky}>
            <span class="chip warn">{t("common.shared")}</span>
          </Show>
          <span class="plan-item-size">{formatBytes(props.item.size)}</span>
        </span>
        <span class="plan-item-path" title={props.item.path ?? props.item.id}>
          {props.item.path ?? props.item.id}
        </span>
        <Show when={props.showNote}>
          <Show when={props.item.note}>
            {(note) => <span class="plan-note">{resolveText(props.item.noteMessage, note())}</span>}
          </Show>
        </Show>
      </span>
    </label>
  );
}
