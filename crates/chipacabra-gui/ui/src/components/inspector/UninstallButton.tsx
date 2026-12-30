import { Show } from "solid-js";
import Trash from "lucide-solid/icons/trash";
import { t } from "../../i18n";
import type { ProfileRule } from "../../types";
import type { InspectorProps } from "./types";

export function UninstallButton(props: { view: InspectorProps; name: string; appKey: string }) {
  const blocked = () => props.view.uninstallBlocked ?? props.view.busy;

  return (
    <button
      class="btn btn-danger-ghost"
      type="button"
      aria-label={t("inspector.uninstallAria", { name: props.name })}
      disabled={blocked()}
      title={blocked() ? t("operation.blocked") : undefined}
      onClick={() => props.view.onUninstallKey(props.appKey, props.name)}
    >
      <span class="btn-icon">
        <Trash class="icon-svg" aria-hidden="true" />
      </span>
      {t("inspector.uninstall")}
    </button>
  );
}

export function RemoveRuleButton(props: {
  view: InspectorProps;
  rule: ProfileRule | null | undefined;
}) {
  return (
    <Show when={props.rule}>
      {(rule) => (
        <button
          class="btn"
          type="button"
          disabled={props.view.busy}
          onClick={() => props.view.onRemoveRule(rule())}
        >
          {t("inspector.removeSourceRule")}
        </button>
      )}
    </Show>
  );
}
