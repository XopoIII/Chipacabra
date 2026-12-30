import { Show } from "solid-js";
import ChevronRight from "lucide-solid/icons/chevron-right";
import { t, type TranslationKey } from "../../i18n";
import type { MaintenanceAction } from "../../types";
import type { MaintenanceController } from "./createMaintenanceController";
import { actionPaths, actionPreview, actionTitle } from "./helpers";

export function MaintenanceActionInfo(props: {
  controller: MaintenanceController;
  action: MaintenanceAction;
}) {
  const expanded = () => props.controller.expandedActions().has(props.action.id);
  const paths = () => actionPaths(props.action);

  return (
    <div class="maintenance-info">
      <span class="maintenance-title">{actionTitle(props.action)}</span>
      <span class="maintenance-desc">{t(props.action.descriptionKey as TranslationKey)}</span>
      <Show when={actionPreview(props.action)}>
        {(preview) => (
          <span
            class="maintenance-preview mono"
            title={paths()
              .map((detail) => detail.path)
              .join("\n")}
          >
            {preview()}
          </span>
        )}
      </Show>
      <Show when={paths().length > 0}>
        <button
          class="maintenance-paths-toggle"
          type="button"
          aria-expanded={expanded() ? "true" : "false"}
          onClick={() => props.controller.toggleExpanded(props.action.id)}
        >
          <span class={`group-caret${expanded() ? " open" : ""}`}>
            <ChevronRight class="icon-svg" aria-hidden="true" />
          </span>
          {expanded() ? t("cleanup.hidePaths") : t("cleanup.showPaths", { count: paths().length })}
        </button>
      </Show>
    </div>
  );
}
