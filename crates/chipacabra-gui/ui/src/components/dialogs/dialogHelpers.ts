import { localeNativeName, normalizedSystemLocale, systemLocaleTag, t, tMessage } from "../../i18n";
import type { SelfUpdateProgress, TextMessage, UninstallPlan } from "../../types";
import { formatBytes } from "../../utils";

export function joinMetadata(parts: Array<string | null | undefined>, emptyText: string): string {
  const filtered = parts.filter((part): part is string => Boolean(part));
  return filtered.length > 0 ? filtered.join(" · ") : emptyText;
}

export function systemLanguageHint(): string {
  const normalized = normalizedSystemLocale();
  return normalized
    ? t("settings.systemLanguage", { language: localeNativeName(normalized) })
    : t("settings.systemLanguageUnsupported", { language: systemLocaleTag() });
}

export function downloadProgressText(progress: SelfUpdateProgress): string {
  if (progress.total !== null && progress.total > 0) {
    const percent = Math.min(100, Math.round((progress.downloaded / progress.total) * 100));
    return t("selfUpdate.progress", {
      percent,
      downloaded: formatBytes(progress.downloaded),
      total: formatBytes(progress.total),
    });
  }
  return t("selfUpdate.progressUnknown", {
    downloaded: formatBytes(progress.downloaded),
  });
}

export function isWslPlan(plan: UninstallPlan): boolean {
  return Boolean(plan.bundlePath?.startsWith("WSL "));
}

export function resolvePlanNote(plan: UninstallPlan, note: string, index: number): string {
  const message: TextMessage | undefined = plan.noteMessages?.[index];
  return message ? tMessage(message, note) : note;
}
