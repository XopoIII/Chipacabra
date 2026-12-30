import Check from "lucide-solid/icons/check";
import { t } from "../../i18n";
import type { UpdateView } from "../../types";
import { isPendingReboot } from "../../utils";
import { UpdateRowActions } from "./UpdateRowActions";
import { UpdateRowContent } from "./UpdateRowContent";

export type UpdateRowProps = {
  update: UpdateView;
  checked: boolean;
  focused: boolean;
  removing: boolean;
  skipping: boolean;
  busy: boolean;
  disableCheck?: boolean;
  systemMode?: boolean;
  onToggleCheck: () => void;
  onFocus: () => void;
  onQuickUpdate: () => void;
  onSkip: () => void;
};

export function UpdateRow(props: UpdateRowProps) {
  const pendingReboot = () => isPendingReboot(props.update);

  return (
    <div
      class={`item-row${props.focused ? " focused" : ""}${props.checked ? " checked" : ""}${
        props.removing ? " removing" : ""
      }`}
    >
      {/* oxlint-disable jsx-a11y/prefer-tag-over-role -- keep the existing button-based checkbox DOM contract */}
      <button
        class={`row-check${props.checked ? " checked" : ""}`}
        type="button"
        role="checkbox"
        aria-checked={props.checked ? "true" : "false"}
        aria-label={t("update.selectAria", { name: props.update.name })}
        disabled={props.disableCheck || pendingReboot()}
        onClick={props.onToggleCheck}
      >
        <Check class="icon-svg" aria-hidden="true" />
      </button>
      {/* oxlint-enable jsx-a11y/prefer-tag-over-role */}

      <button
        class="row-body"
        type="button"
        aria-pressed={props.focused ? "true" : "false"}
        onClick={props.onFocus}
      >
        <UpdateRowContent row={props} />
      </button>

      <UpdateRowActions row={props} />
    </div>
  );
}
