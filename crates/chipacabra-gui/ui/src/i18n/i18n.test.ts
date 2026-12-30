import { afterEach, describe, expect, it, vi } from "vitest";

import {
  LANGUAGE_STORAGE_KEY,
  SUPPORTED_LOCALES,
  browserLocale,
  catalogFor,
  hasTranslation,
  initI18n,
  languagePreference,
  locale,
  localeDirection,
  localeDocumentAttributes,
  localeNativeName,
  message,
  normalizeLocale,
  normalizedSystemLocale,
  plural,
  readStoredLanguagePreference,
  resetI18nForTests,
  resolveLocale,
  setLanguagePreference,
  systemLocaleTag,
  t,
  tMessage,
  translate,
} from "./index";

afterEach(() => {
  localStorage.clear();
  resetI18nForTests("en-US");
  vi.restoreAllMocks();
});

describe("i18n locale catalogs and resolution", () => {
  it("keeps every locale catalog in sync with the English keys", () => {
    const keys = Object.keys(catalogFor("en")).toSorted();
    expect(SUPPORTED_LOCALES).toEqual(["en", "ru", "zh", "es"]);
    for (const localeCode of SUPPORTED_LOCALES) {
      const catalog = catalogFor(localeCode);
      expect(Object.keys(catalog).toSorted()).toEqual(keys);
      for (const key of keys) {
        expect(catalog[key]?.length ?? 0).toBeGreaterThan(0);
      }
    }
    expect(catalogFor("xx")).toBe(catalogFor("en"));
  });

  it("falls back to English when navigator.language is missing", () => {
    vi.spyOn(window.navigator, "language", "get").mockReturnValue("");
    expect(browserLocale()).toBe("en");
  });

  it("normalizes and resolves locales with English fallback", () => {
    expect(normalizeLocale("ru-RU")).toBe("ru");
    expect(normalizeLocale("ru_RU")).toBe("ru");
    expect(normalizeLocale("zh-Hans-CN")).toBe("zh");
    expect(normalizeLocale("en-US")).toBe("en");
    expect(normalizeLocale("es-ES")).toBe("es");
    expect(normalizeLocale("es_419")).toBe("es");
    expect(normalizeLocale("de-DE")).toBeNull();
    expect(normalizeLocale(null)).toBeNull();
    expect(normalizeLocale("")).toBeNull();

    expect(resolveLocale("system", "ru-RU")).toBe("ru");
    expect(resolveLocale("system", "zh-CN")).toBe("zh");
    expect(resolveLocale("system", "es-MX")).toBe("es");
    expect(resolveLocale("system", "de-DE")).toBe("en");
    expect(resolveLocale("zh", "ru-RU")).toBe("zh");
    expect(localeNativeName("en")).toBe("English");
    expect(localeNativeName("ru")).toBe("Русский");
    expect(localeNativeName("zh")).toBe("简体中文");
    expect(localeNativeName("es")).toBe("Español");
    expect(localeNativeName("xx")).toBe("xx");
    expect(localeDirection("es")).toBe("ltr");
    expect(localeDirection("xx")).toBe("ltr");
    expect(localeDocumentAttributes("zh")).toEqual({ lang: "zh-CN", dir: "ltr" });
    expect(localeDocumentAttributes("es")).toEqual({ lang: "es", dir: "ltr" });
    expect(localeDocumentAttributes("xx")).toEqual({ lang: "xx", dir: "ltr" });
  });
});

describe("i18n preferences and document language", () => {
  it("reads and validates the stored preference", () => {
    expect(readStoredLanguagePreference()).toBe("system");
    localStorage.setItem(LANGUAGE_STORAGE_KEY, "ru");
    expect(readStoredLanguagePreference()).toBe("ru");
    localStorage.setItem(LANGUAGE_STORAGE_KEY, "zh");
    expect(readStoredLanguagePreference()).toBe("zh");
    localStorage.setItem(LANGUAGE_STORAGE_KEY, "es");
    expect(readStoredLanguagePreference()).toBe("es");
    localStorage.setItem(LANGUAGE_STORAGE_KEY, "en");
    expect(readStoredLanguagePreference()).toBe("en");
    localStorage.setItem(LANGUAGE_STORAGE_KEY, "invalid");
    expect(readStoredLanguagePreference()).toBe("system");

    vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
      throw new Error("denied");
    });
    expect(readStoredLanguagePreference()).toBe("system");
  });

  it("initializes from the system locale and updates the document language", () => {
    initI18n("ru-RU");
    expect(systemLocaleTag()).toBe("ru-RU");
    expect(normalizedSystemLocale()).toBe("ru");
    expect(locale()).toBe("ru");
    expect(document.documentElement.lang).toBe("ru");
    expect(document.documentElement.dir).toBe("ltr");
    expect(t("nav.updates")).toBe("Обновления");

    initI18n("zh-Hans-CN");
    expect(locale()).toBe("zh");
    expect(document.documentElement.lang).toBe("zh-CN");
    expect(t("nav.updates")).toBe("更新");

    initI18n("es-ES");
    expect(locale()).toBe("es");
    expect(document.documentElement.lang).toBe("es");
    expect(document.documentElement.dir).toBe("ltr");
    expect(t("nav.updates")).toBe("Actualizaciones");

    initI18n("de-DE");
    expect(locale()).toBe("en");
    expect(document.documentElement.lang).toBe("en");
    expect(t("nav.updates")).toBe("Updates");

    initI18n(null);
    expect(systemLocaleTag()).toBe(browserLocale());
  });

  it("switches, persists and restores the language preference", () => {
    initI18n("en-US");
    expect(languagePreference()).toBe("system");
    setLanguagePreference("ru");
    expect(localStorage.getItem(LANGUAGE_STORAGE_KEY)).toBe("ru");
    expect(languagePreference()).toBe("ru");
    expect(locale()).toBe("ru");
    expect(t("nav.settings")).toBe("Настройки");

    setLanguagePreference("zh");
    expect(locale()).toBe("zh");
    expect(t("nav.settings")).toBe("设置");

    setLanguagePreference("es");
    expect(locale()).toBe("es");
    expect(t("nav.settings")).toBe("Configuración");

    vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
      throw new Error("denied");
    });
    expect(() => setLanguagePreference("system")).not.toThrow();
    expect(locale()).toBe("en");
    expect(languagePreference()).toBe("system");

    localStorage.clear();
    resetI18nForTests("ru-RU");
    expect(languagePreference()).toBe("system");
    expect(locale()).toBe("ru");
  });
});

describe("i18n translations and plurals", () => {
  it("interpolates parameters and detects missing translations", () => {
    initI18n("en-US");
    expect(t("toolbar.providerTitle", { provider: "brew" })).toBe("Provider: brew");
    expect(t("toolbar.providerTitle", {})).toBe("Provider: {provider}");
    expect(hasTranslation("nav.updates")).toBe(true);
    expect(hasTranslation("missing.key")).toBe(false);
    expect(t("nav.updates")).toBe("Updates");
    expect(translate({ "nav.updates": "Новости" }, "nav.updates")).toBe("Новости");
    expect(translate({}, "nav.updates")).toBe("Updates");
    expect(translate(undefined, "toolbar.providerTitle", { provider: "brew" })).toBe(
      "Provider: brew",
    );
    expect(translate({}, "missing.key")).toBe("missing.key");
  });

  it("translates structured backend messages and falls back to English", () => {
    initI18n("ru-RU");
    const messageValue = {
      key: "progress.stage.checkingProvider",
      params: { provider: "brew" },
      fallback: "Checking brew",
    };
    expect(tMessage(messageValue)).toBe("Проверка brew");
    expect(tMessage(null)).toBe("");
    expect(tMessage({ key: "unknown.key", fallback: "raw detail" })).toBe("raw detail");
    expect(tMessage({ key: "unknown.key", fallback: "" }, "fallback")).toBe("fallback");

    const built = message("activity.skippedDetail", { version: "2.0" });
    expect(built).toEqual({
      key: "activity.skippedDetail",
      params: { version: "2.0" },
      fallback: "Skipped 2.0",
    });
    expect(tMessage(built)).toBe("Пропущено 2.0");
    const plain = message("activity.updated");
    expect(plain.params).toBeUndefined();
    expect(tMessage(plain)).toBe("Обновлено");
  });

  it("selects plural forms for English, Russian, Chinese and Spanish", () => {
    initI18n("en-US");
    expect(plural(1, "status.updatesAvailable")).toBe("1 update available");
    expect(plural(3, "status.updatesAvailable")).toBe("3 updates available");
    expect(plural(1, "unknown.base")).toBe("1");

    initI18n("ru-RU");
    expect(plural(1, "status.updatesAvailable")).toBe("доступно 1 обновление");
    expect(plural(2, "status.updatesAvailable")).toBe("доступно 2 обновления");
    expect(plural(5, "status.updatesAvailable")).toBe("доступно 5 обновлений");
    expect(plural(21, "status.updatesAvailable")).toBe("доступно 21 обновление");

    initI18n("zh-CN");
    expect(plural(1, "status.updatesAvailable")).toBe("有 1 个可用更新");
    expect(plural(5, "status.updatesAvailable")).toBe("有 5 个可用更新");

    initI18n("es-ES");
    expect(plural(1, "status.updatesAvailable")).toBe("1 actualización disponible");
    expect(plural(3, "status.updatesAvailable")).toBe("3 actualizaciones disponibles");
  });
});
