import { For, Show } from "solid-js";
import TriangleAlert from "lucide-solid/icons/triangle-exclamation-point";
import { t } from "../../i18n";
import type { CheckProgress } from "../../types";
import { progressLabel } from "../../utils";
import { ModalBackdrop } from "./ModalBackdrop";

export function WslProgressDialog(props: {
  open: boolean;
  checking: boolean;
  progress: CheckProgress;
  stages: CheckProgress[];
  error: string | null;
  onClose: () => void;
}) {
  return (
    <Show when={props.open}>
      <ModalBackdrop label={t("wslDialog.aria")} onClose={props.onClose} compact>
        <div class="modal-head">
          <div>
            <div class="modal-title">
              {props.checking
                ? t("wslDialog.checking")
                : props.error
                  ? t("wslDialog.failed")
                  : t("wslDialog.finished")}
            </div>
            <div class="modal-subtitle">{t("wslDialog.subtitle")}</div>
          </div>
        </div>
        <div class="modal-body">
          <div class="scan-head">
            <span class="scan-stage-label">{progressLabel(props.progress)}</span>
            <span class="scan-percent">{props.progress.percent}%</span>
          </div>
          <div
            class="progress-track"
            // oxlint-disable-next-line jsx-a11y/prefer-tag-over-role -- Native <progress> cannot host the custom track/fill markup
            role="progressbar"
            aria-label={t("wslDialog.progressAria")}
            aria-valuemin="0"
            aria-valuemax="100"
            aria-valuenow={props.progress.percent}
          >
            <span class="progress-fill" style={{ width: `${props.progress.percent}%` }} />
          </div>
          <Show when={props.error}>
            {(message) => (
              <div class="notice error">
                <span class="notice-icon">
                  <TriangleAlert class="icon-svg" aria-hidden="true" />
                </span>
                <span class="notice-body">
                  <span class="notice-title">{t("wslDialog.errorTitle")}</span>
                  <span class="notice-text">{message()}</span>
                </span>
              </div>
            )}
          </Show>
          <Show when={props.stages.length > 0}>
            <div class="scan-log">
              <For each={props.stages}>
                {(stage, index) => (
                  <div
                    class={`scan-log-row${
                      props.checking && index() === props.stages.length - 1 ? " active" : ""
                    }`}
                  >
                    <span>{progressLabel(stage)}</span>
                    <span class="mono">{stage.percent}%</span>
                  </div>
                )}
              </For>
            </div>
          </Show>
        </div>
        <div class="modal-footer">
          <button class="btn" type="button" onClick={props.onClose}>
            {t("common.close")}
          </button>
        </div>
      </ModalBackdrop>
    </Show>
  );
}
