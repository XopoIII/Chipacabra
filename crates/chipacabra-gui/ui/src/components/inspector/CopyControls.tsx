import { Show } from "solid-js";
import Check from "lucide-solid/icons/check";
import Copy from "lucide-solid/icons/copy";
import { t } from "../../i18n";

export function CopyIconButton(props: { active: boolean; ariaLabel: string; onClick: () => void }) {
  return (
    <button
      class="meta-link-btn"
      type="button"
      aria-label={props.ariaLabel}
      onClick={props.onClick}
    >
      <span class="btn-icon">
        <Show when={props.active} fallback={<Copy class="icon-svg" />}>
          <Check class="icon-svg" />
        </Show>
      </span>
    </button>
  );
}

export function CopyLabeledButton(props: {
  active: boolean;
  ariaLabel: string;
  onClick: () => void;
}) {
  return (
    <button
      class="meta-link-btn"
      type="button"
      aria-label={props.ariaLabel}
      onClick={props.onClick}
    >
      <span class="btn-icon">
        <Show when={props.active} fallback={<Copy class="icon-svg" />}>
          <Check class="icon-svg" />
        </Show>
      </span>
      {props.active ? t("common.copied") : t("common.copy")}
    </button>
  );
}
