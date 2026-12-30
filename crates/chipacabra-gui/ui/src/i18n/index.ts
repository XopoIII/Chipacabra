import { createSignal, flush } from "solid-js";

import manifest from "../../../../../locales/manifest.json";
import enJson from "../../../../../locales/gui/en.json";

// The manifest provides locale metadata; English is imported directly so TypeScript
// infers the canonical key union. Other catalogs are discovered from the same flat JSON
// layout that Weblate and Crowdin use directly.

export type Locale = string;
export type LanguagePreference = "system" | Locale;
export type MessageParams = Record<string, string | number>;
export type LocaleDirection = "ltr" | "rtl";

export type TextMessage = {
  key: string;
  params?: Record<string, string>;
  fallback: string;
};

export type TranslationKey = keyof typeof enJson;

type LocaleDefinition = {
  code: string;
  nativeName: string;
  direction: LocaleDirection;
  htmlLang?: string;
};

const definitions = manifest.locales as LocaleDefinition[];
const catalogs: Record<Locale, Record<string, string>> = {};
const catalogModules = import.meta.glob<Record<string, string>>(
  "../../../../../locales/gui/*.json",
  { eager: true, import: "default" },
);
for (const [path, catalog] of Object.entries(catalogModules)) {
  const file = path.slice(path.lastIndexOf("/") + 1);
  catalogs[file.slice(0, file.length - ".json".length)] = catalog;
}

const en: Record<string, string> = enJson;

export const DEFAULT_LOCALE: Locale = manifest.default;
export const SUPPORTED_LOCALES: readonly Locale[] = definitions.map((entry) => entry.code);
export const LANGUAGE_STORAGE_KEY = "chipacabra.language";

export function localeDefinition(code: Locale): LocaleDefinition | undefined {
  return definitions.find((entry) => entry.code === code);
}

export function localeNativeName(code: Locale): string {
  return localeDefinition(code)?.nativeName ?? code;
}

export function localeDirection(code: Locale): LocaleDirection {
  return localeDefinition(code)?.direction ?? "ltr";
}

export function localeDocumentAttributes(code: Locale): {
  lang: string;
  dir: LocaleDirection;
} {
  const definition = localeDefinition(code);
  return {
    lang: definition?.htmlLang ?? definition?.code ?? code,
    dir: localeDirection(code),
  };
}

export function catalogFor(code: Locale): Record<string, string> {
  return catalogs[code] ?? en;
}

export function normalizeLocale(tag: string | null | undefined): Locale | null {
  if (!tag) return null;
  const primary = tag.trim().toLowerCase().replaceAll("_", "-").split("-")[0];
  return SUPPORTED_LOCALES.find((code) => code.toLowerCase() === primary) ?? null;
}

export function browserLocale(): string {
  try {
    if (typeof navigator !== "undefined" && navigator.language) return navigator.language;
  } catch {
    // Restricted environments may not expose navigator.language.
  }
  return "en";
}

export function resolveLocale(
  preference: LanguagePreference,
  systemLocale: string | null | undefined,
): Locale {
  if (preference !== "system") return preference;
  return normalizeLocale(systemLocale) ?? DEFAULT_LOCALE;
}

export function readStoredLanguagePreference(): LanguagePreference {
  try {
    const saved = localStorage.getItem(LANGUAGE_STORAGE_KEY);
    if (saved !== null && (saved === "system" || SUPPORTED_LOCALES.includes(saved))) {
      return saved;
    }
  } catch {
    // Storage may be unavailable in restricted environments.
  }
  return "system";
}

function applyDocumentLanguage(code: Locale) {
  try {
    if (typeof document !== "undefined") {
      const attributes = localeDocumentAttributes(code);
      document.documentElement.lang = attributes.lang;
      document.documentElement.dir = attributes.dir;
    }
  } catch {
    // Ignore environments without a document element.
  }
}

const initialSystemLocale = browserLocale();
const initialPreference = readStoredLanguagePreference();

const [preferenceSignal, setPreferenceSignal] = createSignal<LanguagePreference>(initialPreference);
const [systemLocaleSignal, setSystemLocaleSignal] = createSignal<string>(initialSystemLocale);
const [localeSignal, setLocaleSignal] = createSignal<Locale>(
  resolveLocale(initialPreference, initialSystemLocale),
);

applyDocumentLanguage(localeSignal());

/** Applies the system locale reported by the host before the first render. */
export function initI18n(systemLocale: string | null | undefined): void {
  const tag = systemLocale?.trim() || browserLocale();
  setSystemLocaleSignal(tag);
  const resolved = resolveLocale(preferenceSignal(), tag);
  setLocaleSignal(resolved);
  applyDocumentLanguage(resolved);
  flush();
}

/** Reactive UI locale. */
export function locale(): Locale {
  return localeSignal();
}

/** Reactive language preference, including the default `system` mode. */
export function languagePreference(): LanguagePreference {
  return preferenceSignal();
}

/** Raw system locale tag reported by the host. */
export function systemLocaleTag(): string {
  return systemLocaleSignal();
}

/** Supported system locale, or `null` when the system locale falls back to English. */
export function normalizedSystemLocale(): Locale | null {
  return normalizeLocale(systemLocaleSignal());
}

export function setLanguagePreference(preference: LanguagePreference): void {
  setPreferenceSignal(preference);
  try {
    localStorage.setItem(LANGUAGE_STORAGE_KEY, preference);
  } catch {
    // Ignore storage write failures.
  }
  const resolved = resolveLocale(preference, systemLocaleSignal());
  setLocaleSignal(resolved);
  applyDocumentLanguage(resolved);
  flush();
}

function interpolate(template: string, params?: MessageParams): string {
  if (!params) return template;
  return template.replaceAll(/\{(\w+)\}/gu, (match, name: string) =>
    name in params ? String(params[name]) : match,
  );
}

export function hasTranslation(key: string): boolean {
  return Object.prototype.hasOwnProperty.call(en, key);
}

export function translate(
  catalog: Partial<Record<string, string>> | undefined,
  key: string,
  params?: MessageParams,
): string {
  const fallback = hasTranslation(key) ? en[key] : undefined;
  const template = catalog?.[key] ?? fallback ?? key;
  return interpolate(template, params);
}

export function t(key: TranslationKey, params?: MessageParams): string {
  return translate(catalogs[localeSignal()], key, params);
}

/** Selects a plural form from `<base>.one/few/many/other` keys. */
export function plural(count: number, base: string, params?: MessageParams): string {
  const current = localeSignal();
  const category = new Intl.PluralRules(current).select(count);
  const candidates = [`${base}.${category}`, `${base}.other`];
  for (const candidate of candidates) {
    const template =
      catalogs[current]?.[candidate] ?? (hasTranslation(candidate) ? en[candidate] : undefined);
    if (template !== undefined) {
      return interpolate(template, { count, ...params });
    }
  }
  return String(count);
}

/** Translates a structured message from the backend, falling back to its English text. */
export function tMessage(entry: TextMessage | null | undefined, fallback = ""): string {
  if (!entry) return fallback;
  if (hasTranslation(entry.key)) {
    return t(entry.key as TranslationKey, entry.params);
  }
  return entry.fallback || fallback;
}

/** Builds a structured frontend message that re-renders when the language changes. */
export function message(key: TranslationKey, params?: MessageParams): TextMessage {
  const stringParams = params
    ? Object.fromEntries(Object.entries(params).map(([name, value]) => [name, String(value)]))
    : undefined;
  return {
    key,
    params: stringParams,
    fallback: interpolate(en[key] ?? key, params),
  };
}

/** Test hook restoring the initial preference after localStorage is cleared. */
export function resetI18nForTests(systemLocale?: string | null): void {
  initI18n(systemLocale ?? browserLocale());
  const stored = readStoredLanguagePreference();
  setPreferenceSignal(stored);
  const resolved = resolveLocale(stored, systemLocaleSignal());
  setLocaleSignal(resolved);
  applyDocumentLanguage(resolved);
  flush();
}
