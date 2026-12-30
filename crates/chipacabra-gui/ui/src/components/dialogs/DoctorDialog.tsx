import { For, Show } from "solid-js";
import Check from "lucide-solid/icons/check";
import CircleHelp from "lucide-solid/icons/circle-question-mark";
import LoaderCircle from "lucide-solid/icons/loader-circle";
import TriangleAlert from "lucide-solid/icons/triangle-exclamation-point";
import { t } from "../../i18n";
import type { DoctorCheck, DoctorFixReport } from "../../types";
import { resolveText } from "../../utils";
import { ModalBackdrop } from "./ModalBackdrop";

function DoctorFixError(props: { error: string | null }) {
  return (
    <Show when={props.error}>
      {(err) => (
        <div class="notice error">
          <span class="notice-icon">
            <TriangleAlert class="icon-svg" aria-hidden="true" />
          </span>
          <span class="notice-body">
            <span class="notice-title">{t("doctor.fixErrorTitle")}</span>
            <span class="notice-text">{err()}</span>
          </span>
        </div>
      )}
    </Show>
  );
}

function DoctorFixReportNotice(props: { report: DoctorFixReport; onOpenSettings: () => void }) {
  return (
    <>
      <Show when={props.report.fixed.length > 0}>
        <div class="notice ok">
          <span class="notice-icon">
            <Check class="icon-svg" aria-hidden="true" />
          </span>
          <span class="notice-body">
            <span class="notice-title">{t("doctor.fixedTitle")}</span>
            <For each={props.report.fixed}>
              {(line, index) => (
                <span class="notice-text">
                  {resolveText(props.report.fixedMessages?.[index()], line)}
                </span>
              )}
            </For>
          </span>
        </div>
      </Show>
      <Show when={props.report.manual.length > 0}>
        <div class="notice warning">
          <span class="notice-icon">
            <CircleHelp class="icon-svg" aria-hidden="true" />
          </span>
          <span class="notice-body">
            <span class="notice-title">{t("doctor.manualTitle")}</span>
            <For each={props.report.manual}>
              {(line, index) => (
                <span class="notice-text">
                  {resolveText(props.report.manualMessages?.[index()], line)}
                </span>
              )}
            </For>
            <Show when={props.report.openSettings}>
              <div class="settings-actions">
                <button class="btn btn-sm" type="button" onClick={props.onOpenSettings}>
                  {t("doctor.openGithubSettings")}
                </button>
              </div>
            </Show>
          </span>
        </div>
      </Show>
      <Show when={props.report.failed.length > 0}>
        <div class="notice error">
          <span class="notice-icon">
            <TriangleAlert class="icon-svg" aria-hidden="true" />
          </span>
          <span class="notice-body">
            <span class="notice-title">{t("doctor.failedTitle")}</span>
            <For each={props.report.failed}>
              {(line, index) => (
                <span class="notice-text">
                  {resolveText(props.report.failedMessages?.[index()], line)}
                </span>
              )}
            </For>
          </span>
        </div>
      </Show>
    </>
  );
}

function DoctorCheckRow(props: { check: DoctorCheck }) {
  return (
    <div class={`doctor-row ${props.check.status}`}>
      <span class="doctor-icon">
        {props.check.status === "fail" ? (
          <TriangleAlert class="icon-svg" aria-hidden="true" />
        ) : props.check.status === "warn" ? (
          <CircleHelp class="icon-svg" aria-hidden="true" />
        ) : (
          <Check class="icon-svg" aria-hidden="true" />
        )}
      </span>
      <span class="doctor-text">
        <span class="doctor-label">{resolveText(props.check.labelMessage, props.check.label)}</span>
        <span class="doctor-detail">
          {resolveText(props.check.detailMessage, props.check.detail)}
        </span>
      </span>
    </div>
  );
}

export function DoctorDialog(props: {
  open: boolean;
  checks: DoctorCheck[];
  fixing: boolean;
  fixReport: DoctorFixReport | null;
  fixError: string | null;
  onFixAll: () => void;
  onOpenSettings: () => void;
  onRefresh: () => void;
  onClose: () => void;
}) {
  const hasIssues = () => props.checks.some((check) => check.status !== "ok");

  return (
    <Show when={props.open}>
      <ModalBackdrop label={t("doctor.aria")} onClose={props.onClose} compact>
        <div class="modal-head">
          <div>
            <div class="modal-title">{t("doctor.title")}</div>
            <div class="modal-subtitle">{t("doctor.subtitle")}</div>
          </div>
        </div>
        <div class="modal-body">
          <DoctorFixError error={props.fixError} />
          <Show when={props.fixReport}>
            {(report) => (
              <DoctorFixReportNotice report={report()} onOpenSettings={props.onOpenSettings} />
            )}
          </Show>
          <For each={props.checks}>{(check) => <DoctorCheckRow check={check} />}</For>
        </div>
        <div class="modal-footer">
          <Show when={hasIssues()}>
            <button
              class="btn btn-primary modal-footer-spacer"
              type="button"
              disabled={props.fixing}
              onClick={props.onFixAll}
            >
              <Show when={props.fixing} fallback={t("doctor.fixAll")}>
                <span class="spinner" aria-hidden="true">
                  <LoaderCircle class="icon-svg" />
                </span>
                {t("doctor.fixing")}
              </Show>
            </button>
          </Show>
          <button class="btn" type="button" disabled={props.fixing} onClick={props.onRefresh}>
            {t("doctor.checkAgain")}
          </button>
          <button class="btn" type="button" disabled={props.fixing} onClick={props.onClose}>
            {t("common.close")}
          </button>
        </div>
      </ModalBackdrop>
    </Show>
  );
}
