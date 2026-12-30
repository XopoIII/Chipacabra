import { t } from "../i18n";
import type { InstallProgress, InstallStageEvent } from "../types";
import { formatBytes, formatSpeed } from "./formatting";

function stageLabel(stage: string): string {
  switch (stage) {
    case "preparing":
      return t("status.stage.preparing");
    case "downloading":
      return t("status.stage.downloading");
    case "verifying":
      return t("status.stage.verifying");
    case "installing":
      return t("status.stage.installing");
    default:
      return stage;
  }
}

/** Whether enabling Touch ID failed because macOS denied writing sudo_local. */
export function touchIdNeedsFullDiskAccess(error: string): boolean {
  if (error.includes("full disk access required")) return true;
  return (
    error.includes("/etc/pam.d/sudo_local") &&
    /Operation not permitted|Permission denied/iu.test(error)
  );
}

/** Localized stage line shown next to the current update name. */
export function formatInstallStage(stage: InstallStageEvent | null): string {
  if (!stage) return "";
  const label = stageLabel(stage.stage);
  if (stage.detail) {
    return t("status.stageDetail", { stage: label, detail: stage.detail });
  }
  if (stage.stage !== "downloading") return label;
  if (stage.downloaded === null || stage.downloaded === undefined) return `${label}…`;
  const amount = formatBytes(stage.downloaded);
  const total =
    stage.totalBytes === null || stage.totalBytes === undefined
      ? ""
      : ` / ${formatBytes(stage.totalBytes)}`;
  if (
    stage.bytesPerSecond !== null &&
    stage.bytesPerSecond !== undefined &&
    stage.bytesPerSecond > 0
  ) {
    return t("status.downloading", {
      amount,
      total,
      speed: formatSpeed(stage.bytesPerSecond),
    });
  }
  return t("status.downloadingNoSpeed", { amount, total });
}

/** Fraction (0..1) of the whole install batch represented by the current item. */
export function installProgressFraction(
  progress: InstallProgress | null,
  stage: InstallStageEvent | null,
): number {
  if (!progress || progress.total <= 0) return 0;
  let within = 0;
  if (stage && stage.key === progress.key) {
    if (
      stage.stage === "downloading" &&
      stage.downloaded !== null &&
      stage.downloaded !== undefined &&
      stage.totalBytes !== null &&
      stage.totalBytes !== undefined &&
      stage.totalBytes > 0
    ) {
      within = Math.min(1, stage.downloaded / stage.totalBytes);
    } else if (stage.stage === "verifying") {
      within = 0.95;
    } else if (stage.stage === "installing") {
      within = 0.98;
    } else if (stage.stage === "downloading") {
      within = 0.05;
    }
  }
  return Math.min(1, Math.max(0, (progress.done + within) / progress.total));
}

/** Whether a backend error means the single UAC prompt was declined. */
export function isElevationCancelled(error: string): boolean {
  return error.replace(/^Error:\s*/u, "").startsWith("elevation cancelled");
}

/** First non-empty line of a multi-line error message. */
export function firstErrorLine(error: string): string {
  const line = error.split(/\r?\n/u).find((part) => part.trim() !== "");
  return (line ?? error).trim();
}
