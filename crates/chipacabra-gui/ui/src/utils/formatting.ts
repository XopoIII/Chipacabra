import {
  hasTranslation,
  locale,
  plural as tPlural,
  t,
  tMessage,
  type TranslationKey,
} from "../i18n";
import type { Activity, LeftoverKind, LocalizedText, TextMessage } from "../types";
import { TILE_COLORS } from "./constants";

/** Formats a Unix timestamp as a local `YYYY-MM-DD` date. */
export function formatDateOnly(unixSeconds: number): string {
  const date = new Date(unixSeconds * 1000);
  if (Number.isNaN(date.getTime())) return "Unknown";
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${year}-${month}-${day}`;
}

export function leftoverKindLabel(kind: LeftoverKind): string {
  return t(`leftover.kind.${kind}` as TranslationKey);
}

export function leftoverGroupTitle(kind: LeftoverKind): string {
  return t(`leftover.group.${kind}` as TranslationKey);
}

export function leftoverRiskLabel(risk: string): string {
  if (risk === "safe" || risk === "review" || risk === "risky") {
    return t(`cleanup.risk.${risk}` as TranslationKey);
  }
  return risk;
}

export function historyActionLabel(action: string): string {
  const key = `history.action.${action}`;
  return hasTranslation(key) ? t(key as TranslationKey) : action;
}

/** Localized detail line for one activity row, including seeded history entries. */
export function activityDetail(item: Activity): string {
  if (item.history) {
    const entry = item.history;
    return `${historyActionLabel(entry.action)} · ${resolveText(entry.detailMessage, entry.detail)}`;
  }
  return resolveText(item.detail);
}

/** Localized tooltip for one activity row, including seeded history entries. */
export function activityTooltip(item: Activity): string {
  if (item.history) {
    const entry = item.history;
    const pkg = entry.package ? ` (${entry.package})` : "";
    return `${historyActionLabel(entry.action)} ${entry.name}${pkg}: ${resolveText(entry.detailMessage, entry.detail)}`;
  }
  return resolveText(item.tooltip);
}

export function displayVersion(version: string | null): string {
  if (!version) return "—";
  const metadata = version.search(/[+,]/u);
  return metadata === -1 ? version : version.slice(0, metadata);
}

/** Shortens URL package identifiers (such as Sparkle appcast feeds) to a compact source label. */
export function displayPackageId(pkg: string): string {
  const trimmed = pkg.trim();
  if (!/^https?:\/\//iu.test(trimmed)) return trimmed;
  try {
    const host = new URL(trimmed).hostname.toLowerCase().replace(/^www\./u, "");
    if (
      host === "github.com" ||
      host.endsWith(".github.com") ||
      host === "githubusercontent.com" ||
      host.endsWith(".githubusercontent.com") ||
      host.endsWith(".github.io")
    ) {
      return "github";
    }
    return host || trimmed;
  } catch {
    return trimmed;
  }
}

export function formatBytes(size: number): string {
  if (size < 1024) return `${size} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let value = size / 1024;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${value >= 10 ? value.toFixed(0) : value.toFixed(1)} ${units[unit]}`;
}

export function formatSpeed(bytesPerSecond: number): string {
  return `${formatBytes(Math.max(0, Math.round(bytesPerSecond)))}/s`;
}

/** Formats elapsed seconds as m:ss or h:mm:ss. */
export function formatElapsed(totalSeconds: number): string {
  const seconds = Math.max(0, Math.floor(totalSeconds));
  const minutes = Math.floor(seconds / 60);
  const remainder = seconds % 60;
  const paddedSeconds = String(remainder).padStart(2, "0");
  if (minutes >= 60) {
    const hours = Math.floor(minutes / 60);
    const paddedMinutes = String(minutes % 60).padStart(2, "0");
    return `${hours}:${paddedMinutes}:${paddedSeconds}`;
  }
  return `${minutes}:${paddedSeconds}`;
}

export function formatResetTime(resetAt?: number | null): string {
  return resetAt
    ? t("settings.resetsAt", {
        time: new Date(resetAt * 1000).toLocaleTimeString(locale()),
      })
    : "";
}

export function initials(name: string): string {
  const words = name.split(/[\s\-_.()[\]]+/u).filter((word) => /[\p{L}\p{N}]/u.test(word));
  if (words.length === 0) return "?";
  if (words.length === 1) return [...words[0]].slice(0, 2).join("").toUpperCase();
  return words
    .slice(0, 2)
    .map((word) => [...word][0])
    .join("")
    .toUpperCase();
}

function toInt32(value: number): number {
  const modulus = 4_294_967_296;
  const wrapped = ((Math.trunc(value) % modulus) + modulus) % modulus;
  return wrapped >= 2_147_483_648 ? wrapped - modulus : wrapped;
}

export function tileColor(name: string): string {
  let hash = 0;
  for (const char of name) {
    hash = toInt32(hash * 31 + (char.codePointAt(0) ?? 0));
  }
  const index = Math.abs(hash) % TILE_COLORS.length;
  return TILE_COLORS.at(index) ?? "#61afef";
}

export function plural(count: number, singular: string, pluralForm = `${singular}s`): string {
  return `${count} ${count === 1 ? singular : pluralForm}`;
}

export function formatWarningDetail(base: string, warnings: string[]): string {
  return warnings.length > 0 ? `${base} · ${tPlural(warnings.length, "warnings.count")}` : base;
}

export function formatLeftoverTooltip(
  removed: string[],
  notes: string[] | undefined,
  warnings: string[],
): string {
  const lines = [...removed, ...(notes ?? []), ...warnings];
  return lines.length > 0 ? lines.join("\n") : t("activity.cleanedUp");
}

export function formatUninstallTooltip(
  count: number,
  command: string | null,
  warnings: string[],
): string {
  const parts = [tPlural(count, "uninstall.removedCount")];
  if (command) parts.push(command);
  parts.push(...warnings);
  return parts.join("\n");
}

export function formatInstallResultDetail(
  ok: boolean,
  error: string | null,
  blockers?: Array<{ name: string; pid: number }>,
): { detail: string; tooltip: string } {
  if (ok) {
    const updated = t("activity.updated");
    return { detail: updated, tooltip: updated };
  }
  const list = blockers ?? [];
  const tooltip = error ?? t("activity.updateFailed");
  const detail =
    list.length > 0
      ? t("activity.blockedBy", {
          names: list
            .map((blocker) => t("banner.blockerPid", { name: blocker.name, pid: blocker.pid }))
            .join(", "),
        })
      : tooltip;
  return { detail, tooltip };
}

/** Renders a plain string or a structured localized message. */
export function resolveText(value: LocalizedText | null | undefined, fallback = ""): string {
  if (value === null || value === undefined) return fallback;
  return typeof value === "string" ? value : tMessage(value, value.fallback || fallback);
}

export function progressLabel(progress: { label: string; message?: TextMessage }): string {
  return resolveText(progress.message, progress.label);
}
