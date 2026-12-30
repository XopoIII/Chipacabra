import { t, type TranslationKey } from "../i18n";
import type {
  PackageCandidate,
  UpdateCategory,
  UpdateView,
  UpToDateView,
  WslGroup,
} from "../types";
import {
  ECOSYSTEM_PROVIDERS,
  LOCALIZED_PROVIDERS,
  SYSTEM_ORIGIN_PROVIDERS,
  SYSTEM_PROVIDERS,
} from "./constants";

export const UPDATE_CATEGORY_ORDER: UpdateCategory[] = ["application", "ecosystem", "system"];

export function packageKey(candidate: PackageCandidate): string {
  return `${candidate.source}:${candidate.id}`;
}

export function keyOf(update: UpdateView): string {
  const target = update.target ? `@${update.target}` : "";
  return update.wslDistro
    ? `${update.provider}:${update.wslDistro}:${update.manager ?? ""}:${update.package}${target}`
    : `${update.provider}:${update.package}${target}`;
}

export function upToDateKeyOf(app: UpToDateView): string {
  return app.key ?? `uptodate:${app.provider}:${app.source ?? app.name}`;
}

/** Whether an update belongs to the operating-system section. */
export function isSystemUpdate(update: UpdateView): boolean {
  if (update.origin) return update.origin === "system";
  return SYSTEM_ORIGIN_PROVIDERS.has(update.provider);
}

/** Broad source category; prefers the backend-serialized category when present. */
export function providerCategory(provider: string, category?: UpdateCategory): UpdateCategory {
  if (category) return category;
  if (ECOSYSTEM_PROVIDERS.has(provider)) return "ecosystem";
  if (SYSTEM_ORIGIN_PROVIDERS.has(provider) || provider === "wsl") return "system";
  return "application";
}

/** Whether an update is already installed/staged and only waiting for a system restart. */
export function isPendingReboot(update: UpdateView): boolean {
  return update.source === "reboot-pending";
}

/** Whether another installed package declares this update as a runtime dependency. */
export function isDependencyOnly(update: UpdateView): boolean {
  return (update.requiredBy?.length ?? 0) > 0;
}

/** Whether installing an update will require a system restart afterwards. */
export function requiresRestart(update: UpdateView): boolean {
  return update.source === "reboot";
}

/** Display label for a provider id, translating known system providers. */
export function providerDisplayName(provider: string): string {
  if (LOCALIZED_PROVIDERS.has(provider)) {
    return t(`provider.${provider}` as TranslationKey);
  }
  return provider;
}

export function providerLabel(update: UpdateView): string {
  if (update.wslDistro) {
    const manager = update.manager ? ` · ${update.manager}` : "";
    const target = update.target ? ` · ${update.target}` : "";
    return `WSL ${update.wslDistro}${manager}${target}`;
  }
  const label = providerDisplayName(update.provider);
  if (update.provider === "aur" && update.source) {
    return `${label} · ${update.source}`;
  }
  return update.target ? `${label} · ${update.target}` : label;
}

/** Source detail distinct from the provider id, when it adds information. */
export function sourceLabel(update: UpdateView): string | null {
  const source = update.source?.trim();
  if (!source) return null;
  if (source === update.provider) return null;
  if (source === "reboot" || source === "reboot-pending") return null;
  if (update.provider === "aur") return null;
  return source;
}

export function providerFamilyClass(provider: string): string {
  if (provider === "wsl") return "fam-wsl";
  if (provider === "github" || provider === "cli") return "fam-github";
  if (provider === "drivers") return "fam-driver";
  if (ECOSYSTEM_PROVIDERS.has(provider)) return "fam-ecosystem";
  if (SYSTEM_PROVIDERS.has(provider)) return "fam-system";
  return "";
}

export function providerChipClass(provider: string): string {
  const family = providerFamilyClass(provider);
  return family ? `chip ${family}` : "chip";
}

export function wslManagers(group: WslGroup): string {
  const managers = new Set<string>();
  for (const update of group.updates) {
    if (update.manager) managers.add(update.manager);
  }
  return [...managers].toSorted().join(", ");
}

export function upToDateEntry(update: UpdateView): UpToDateView {
  const installed = update.version;
  const name =
    installed && installed !== update.available && update.name.includes(installed)
      ? update.name.replace(installed, update.available)
      : update.name;
  const packageSource =
    update.provider === "github" ||
    update.provider === "cli" ||
    ECOSYSTEM_PROVIDERS.has(update.provider)
      ? update.package
      : null;
  return {
    key: `uptodate:${update.provider}:${packageSource ?? name}`,
    name,
    publisher: update.publisher ?? null,
    version: update.available,
    provider: update.provider,
    source: packageSource,
    icon: update.icon ?? null,
    installPath: update.installPath ?? null,
    executablePath: update.executablePath ?? null,
    bundleId: update.bundleId ?? null,
    installSource: update.installSource ?? null,
  };
}

export function cliCommandForUpdate(update: UpdateView): string {
  if (update.wslDistro) {
    return `cpc update "${update.package}" --distro "${update.wslDistro}"`;
  }
  return `cpc update "${update.package}"`;
}
