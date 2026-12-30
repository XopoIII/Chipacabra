import { Show } from "solid-js";
import { t } from "../../i18n";
import type { UpdateView } from "../../types";

export function UpdateNotices(props: {
  update: UpdateView;
  pendingReboot: boolean;
  restartRequired: boolean;
}) {
  return (
    <>
      <Show when={props.pendingReboot}>
        <div class="notes-card warn">
          <span class="notes-content">{t("inspector.restartPendingNote")}</span>
        </div>
      </Show>
      <Show when={props.restartRequired}>
        <div class="notes-card">
          <span class="notes-content">{t("inspector.restartRequiredNote")}</span>
        </div>
      </Show>
      <Show when={props.update.requiredBy && props.update.requiredBy.length > 0}>
        <div class="notes-card">
          <span class="notes-content">
            {t("inspector.dependencyOf", {
              names: (props.update.requiredBy ?? []).join(", "),
            })}
          </span>
        </div>
      </Show>
    </>
  );
}
