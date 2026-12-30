import { Show } from "solid-js";
import CircleArrowUp from "lucide-solid/icons/circle-arrow-up";
import TriangleAlert from "lucide-solid/icons/triangle-exclamation-point";
import { t } from "../../i18n";
import type { CliUpdateInfo, SelfUpdateInfo, SelfUpdateProgress } from "../../types";
import { formatBytes } from "../../utils";
import { ReleaseNotes } from "../ReleaseNotes";
import { ModalBackdrop } from "./ModalBackdrop";

function updateProgressPercent(progress: SelfUpdateProgress | null): number | null {
  if (!progress) return null;
  if (progress.stage === "installing") return 100;
  if (progress.total !== null && progress.total > 0) {
    return Math.min(100, Math.round((progress.downloaded / progress.total) * 100));
  }
  return null;
}

function updateStageLabel(progress: SelfUpdateProgress | null): string {
  if (!progress) return t("updateDialog.installing");
  const prefix =
    progress.source === "cli" ? t("updateDialog.stageCli") : t("updateDialog.stageApp");
  if (progress.stage === "installing") {
    return `${prefix} ${t("updateDialog.installingPhase")}`;
  }
  if (progress.total !== null && progress.total > 0) {
    const percent = Math.min(100, Math.round((progress.downloaded / progress.total) * 100));
    return `${prefix} ${t("selfUpdate.progress", {
      percent,
      downloaded: formatBytes(progress.downloaded),
      total: formatBytes(progress.total),
    })}`;
  }
  return `${prefix} ${t("selfUpdate.progressUnknown", {
    downloaded: formatBytes(progress.downloaded),
  })}`;
}

function SelfUpdateComponents(props: {
  selfUpdate: SelfUpdateInfo | null;
  cliUpdate: CliUpdateInfo | null;
}) {
  return (
    <div class="self-update-components">
      <div class="self-update-section-label">{t("updateDialog.components")}</div>
      <Show when={props.selfUpdate}>
        {(app) => (
          <div class="self-update-component">
            <span class="self-update-component-name">{t("updateDialog.appComponent")}</span>
            <span class="mono self-update-component-ver">
              v{app().currentVersion} → v{app().version}
            </span>
          </div>
        )}
      </Show>
      <Show when={props.cliUpdate}>
        {(cli) => (
          <div class="self-update-component">
            <span class="self-update-component-info">
              <span class="self-update-component-name">{t("updateDialog.cliComponent")}</span>
              <span class="self-update-component-path mono">{cli().path}</span>
            </span>
            <span class="mono self-update-component-ver">
              v{cli().currentVersion} → v{cli().version}
            </span>
          </div>
        )}
      </Show>
    </div>
  );
}

function SelfUpdateProgressBox(props: { progress: SelfUpdateProgress | null }) {
  const percent = () => updateProgressPercent(props.progress);
  const label = () => updateStageLabel(props.progress);
  return (
    <div class="self-update-progress-box">
      <div class="scan-head">
        <span class="scan-stage-label">{label()}</span>
        <Show when={percent() !== null}>
          <span class="scan-percent">{percent()}%</span>
        </Show>
      </div>
      <div
        class="progress-track"
        // oxlint-disable-next-line jsx-a11y/prefer-tag-over-role -- Native <progress> cannot host the custom track/fill markup
        role="progressbar"
        aria-valuemin="0"
        aria-valuemax="100"
        aria-valuenow={percent() ?? 0}
      >
        <span class="progress-fill" style={{ width: `${percent() ?? 35}%` }} />
      </div>
    </div>
  );
}

export function SelfUpdateDialog(props: {
  open: boolean;
  selfUpdate: SelfUpdateInfo | null;
  cliUpdate: CliUpdateInfo | null;
  busy: boolean;
  progress: SelfUpdateProgress | null;
  error: string | null;
  message: string | null;
  onInstall: () => void;
  onOpenUrl: (url: string) => void;
  onClose: () => void;
}) {
  const targetVersion = () => props.selfUpdate?.version ?? props.cliUpdate?.version ?? "";
  const willRestart = () => Boolean(props.selfUpdate);

  return (
    <Show when={props.open}>
      <ModalBackdrop
        label={t("updateDialog.aria")}
        onClose={props.busy ? undefined : props.onClose}
        compact
        cardClass="self-update-modal"
      >
        <div class="modal-head">
          <div class="self-update-head-row">
            <span class="self-update-head-icon" aria-hidden="true">
              <CircleArrowUp class="icon-svg" />
            </span>
            <div>
              <div class="modal-title">{t("updateDialog.title", { version: targetVersion() })}</div>
              <div class="modal-subtitle">{t("updateDialog.subtitle")}</div>
            </div>
          </div>
        </div>

        <div class="modal-body">
          <SelfUpdateComponents selfUpdate={props.selfUpdate} cliUpdate={props.cliUpdate} />

          <Show when={props.selfUpdate?.notes?.trim()}>
            {(notes) => (
              <div class="self-update-notes-wrap">
                <div class="self-update-section-label">{t("updateDialog.notes")}</div>
                <div class="self-update-notes">
                  <ReleaseNotes text={notes()} onOpenUrl={props.onOpenUrl} />
                </div>
              </div>
            )}
          </Show>

          <Show when={props.busy}>
            <SelfUpdateProgressBox progress={props.progress} />
          </Show>

          <Show when={props.message && !props.busy}>
            {(msg) => <p class="settings-line muted">{msg()}</p>}
          </Show>

          <Show when={props.error}>
            {(err) => (
              <div class="notice error">
                <span class="notice-icon">
                  <TriangleAlert class="icon-svg" aria-hidden="true" />
                </span>
                <span class="notice-body">
                  <span class="notice-text">{err()}</span>
                </span>
              </div>
            )}
          </Show>
        </div>

        <div class="modal-footer">
          <button class="btn btn-ghost" type="button" disabled={props.busy} onClick={props.onClose}>
            {t("common.close")}
          </button>
          <Show when={props.selfUpdate || props.cliUpdate}>
            <button
              class="btn btn-primary"
              type="button"
              disabled={props.busy}
              onClick={props.onInstall}
            >
              {props.busy
                ? t("updateDialog.installing")
                : props.error
                  ? t("updateDialog.retry")
                  : willRestart()
                    ? t("updateDialog.installRestart")
                    : t("updateDialog.install")}
            </button>
          </Show>
        </div>
      </ModalBackdrop>
    </Show>
  );
}
