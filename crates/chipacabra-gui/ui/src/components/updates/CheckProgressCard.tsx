import { For, Show } from "solid-js";
import { t } from "../../i18n";
import type { CheckProgress } from "../../types";
import { progressLabel } from "../../utils";

export function CheckProgressCard(props: { progress: CheckProgress; stages: CheckProgress[] }) {
  const recentStages = () => props.stages.slice(-5);

  return (
    <div class="scan-card">
      <div class="scan-head">
        <span class="scan-title">{t("updates.scanning")}</span>
        <span class="scan-percent">{props.progress.percent}%</span>
      </div>
      {/* oxlint-disable jsx-a11y/prefer-tag-over-role -- keep the existing div-based progress track markup and styling */}
      <div
        class="progress-track"
        role="progressbar"
        aria-label={t("updates.checkingProgressAria")}
        aria-valuemin="0"
        aria-valuemax="100"
        aria-valuenow={props.progress.percent}
      >
        <span class="progress-fill" style={{ width: `${props.progress.percent}%` }} />
      </div>
      {/* oxlint-enable jsx-a11y/prefer-tag-over-role */}
      <span class="scan-stage-label">{progressLabel(props.progress)}…</span>
      <Show when={props.stages.length > 0}>
        <div class="scan-log">
          <For each={recentStages()}>
            {(stage, index) => (
              <div class={`scan-log-row${index() === recentStages().length - 1 ? " active" : ""}`}>
                <span>{progressLabel(stage)}</span>
                <span class="mono">{stage.percent}%</span>
              </div>
            )}
          </For>
        </div>
      </Show>
    </div>
  );
}
