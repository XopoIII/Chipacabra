import { Show } from "solid-js";
import { t } from "../../i18n";
import type { BlockerView, UpdateView } from "../../types";

export function BlockersCard(props: {
  update: UpdateView;
  blockers: BlockerView[];
  busy: boolean;
  onCloseBlockers: (update: UpdateView) => void;
}) {
  return (
    <Show when={props.blockers.length > 0}>
      <div class="meta-section">
        <span class="meta-heading">{t("inspector.blockers")}</span>
        <div class="notes-card warn blocker-card">
          <span class="notes-content">
            {props.blockers
              .map((blocker) => t("banner.blockerPid", { name: blocker.name, pid: blocker.pid }))
              .join(", ")}
          </span>
          <span class="settings-line muted">{t("inspector.blockersHint")}</span>
          <button
            class="btn btn-sm"
            type="button"
            disabled={props.busy}
            onClick={() => props.onCloseBlockers(props.update)}
          >
            {t("banner.closeRetry")}
          </button>
        </div>
      </div>
    </Show>
  );
}
