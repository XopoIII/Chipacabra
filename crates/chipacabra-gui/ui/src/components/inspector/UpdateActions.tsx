import { Show } from "solid-js";
import { t } from "../../i18n";
import type { UpdateView } from "../../types";
import type { InspectorProps } from "./types";
import { RemoveRuleButton, UninstallButton } from "./UninstallButton";

export function UpdateActions(props: {
  update: UpdateView;
  view: InspectorProps;
  isSkipped: boolean;
  isSystem: boolean;
  pendingReboot: boolean;
  appKey: string;
}) {
  return (
    <div class="inspector-actions">
      <Show
        when={props.isSkipped}
        fallback={
          <>
            <button
              class="btn btn-primary"
              type="button"
              disabled={props.view.busy || props.pendingReboot}
              onClick={() => props.view.onInstallOne(props.update)}
            >
              {props.pendingReboot ? t("update.restartPending") : t("inspector.updateNow")}
            </button>
            <Show when={!props.isSystem}>
              <button
                class="btn"
                type="button"
                disabled={props.view.busy}
                onClick={() => props.view.onSkip(props.update)}
              >
                {t("update.skip")}
              </button>
            </Show>
          </>
        }
      >
        <button
          class="btn btn-primary"
          type="button"
          disabled={props.view.busy}
          onClick={() => props.view.onRestoreSkipped(props.update)}
        >
          {t("inspector.restoreUpdate")}
        </button>
      </Show>
      <RemoveRuleButton view={props.view} rule={props.update.profileRule} />
      <Show when={!props.isSystem}>
        <UninstallButton view={props.view} name={props.update.name} appKey={props.appKey} />
      </Show>
    </div>
  );
}
