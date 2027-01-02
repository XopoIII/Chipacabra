//! Localization support for the terminal UI.
//!
//! The flat JSON catalogs in `locales/tui/<code>.json` are compiled into the binary,
//! share the layout used by Weblate and Crowdin, and are validated by
//! `scripts/check-locales.mjs`. English is canonical; other locales fall back to
//! English for keys they do not translate.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use chipacabra_core::brand::IconColor;
use chipacabra_core::leftovers::{LeftoverKind, LeftoverRisk};

use super::format::VersionBump;
use super::theme::ThemeMode;

mod labels;
pub(in crate::tui) use labels::{
    category_label, maintenance_description, maintenance_title, startup_scope_label,
    startup_source_label, startup_state_label, startup_trigger_label,
};

/// Catalog sources in manifest order. Keep in sync with `locales/manifest.json`.
const CATALOG_SOURCES: &[(&str, &str)] = &[
    ("en", include_str!("../../../locales/tui/en.json")),
    ("ru", include_str!("../../../locales/tui/ru.json")),
    ("zh", include_str!("../../../locales/tui/zh.json")),
    ("es", include_str!("../../../locales/tui/es.json")),
];

fn parsed_catalogs() -> &'static [BTreeMap<String, String>] {
    static PARSED: OnceLock<Vec<BTreeMap<String, String>>> = OnceLock::new();
    PARSED.get_or_init(|| {
        CATALOG_SOURCES
            .iter()
            .map(|(_, source)| serde_json::from_str(source).unwrap_or_default())
            .collect()
    })
}

fn catalog_index(code: &str) -> Option<usize> {
    CATALOG_SOURCES
        .iter()
        .position(|(candidate, _)| *candidate == code)
}

fn catalog_for(index: usize) -> Option<&'static BTreeMap<String, String>> {
    parsed_catalogs().get(index)
}

fn pick<'a>(
    localized: Option<&'a BTreeMap<String, String>>,
    english: Option<&'a BTreeMap<String, String>>,
    key: &str,
) -> Option<&'a str> {
    localized
        .and_then(|catalog| catalog.get(key))
        .or_else(|| english.and_then(|catalog| catalog.get(key)))
        .map(String::as_str)
}

/// Concrete active locale, indexing the compiled-in catalog table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Locale(usize);

impl Default for Locale {
    fn default() -> Self {
        Self::EN
    }
}

impl Locale {
    /// English.
    pub(super) const EN: Self = Self(0);
    /// Russian.
    #[cfg(test)]
    pub(super) const RU: Self = Self(1);
    /// Simplified Chinese.
    #[cfg(test)]
    pub(super) const ZH: Self = Self(2);
    /// Spanish.
    #[cfg(test)]
    pub(super) const ES: Self = Self(3);

    fn from_primary(primary: &str) -> Option<Self> {
        catalog_index(primary).map(Self)
    }

    /// Returns the BCP 47 catalog code (`en`, `ru`, `zh`, `es`, ...).
    pub(super) fn code(self) -> &'static str {
        CATALOG_SOURCES.get(self.0).map_or("en", |(code, _)| *code)
    }

    /// Iterates every compiled-in locale in manifest order.
    #[cfg(test)]
    pub(super) fn all() -> impl Iterator<Item = Self> {
        (0..CATALOG_SOURCES.len()).map(Self)
    }
}

/// User-facing language preference persisted in local settings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Language {
    /// Follow the environment locale (`LC_ALL`, `LC_MESSAGES`, `LANG`), falling back to English.
    #[default]
    System,
    /// Explicitly selected catalog locale.
    Fixed(Locale),
}

impl Language {
    /// English.
    #[cfg(test)]
    pub(super) const EN: Self = Self::Fixed(Locale::EN);
    /// Russian.
    #[cfg(test)]
    pub(super) const RU: Self = Self::Fixed(Locale::RU);
    /// Simplified Chinese.
    #[cfg(test)]
    pub(super) const ZH: Self = Self::Fixed(Locale::ZH);
    /// Spanish.
    #[cfg(test)]
    pub(super) const ES: Self = Self::Fixed(Locale::ES);

    /// Stable settings key persisted in `gui-settings.json`.
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Fixed(locale) => locale.code(),
        }
    }

    /// Parses a persisted language key, defaulting to [`Self::System`].
    pub(super) fn from_str(value: &str) -> Self {
        let normalized = value.trim().to_lowercase().replace('_', "-");
        let primary = normalized.split('-').next().unwrap_or_default();
        if primary == "system" {
            return Self::System;
        }
        match Locale::from_primary(primary) {
            Some(locale) => Self::Fixed(locale),
            None => Self::System,
        }
    }

    /// Next language in cycle order.
    pub(super) fn next(self) -> Self {
        match self {
            Self::System => Self::Fixed(Locale(0)),
            Self::Fixed(locale) if locale.0 + 1 < CATALOG_SOURCES.len() => {
                Self::Fixed(Locale(locale.0 + 1))
            }
            Self::Fixed(_) => Self::System,
        }
    }

    /// Resolves to a concrete [`Locale`].
    pub(super) fn resolve(self) -> Locale {
        match self {
            Self::System => detect_system_locale(),
            Self::Fixed(locale) => locale,
        }
    }
}

/// Parses a locale tag such as `ru-RU`, `zh_CN` or `en_US.UTF-8`.
fn locale_from_tag(tag: &str) -> Option<Locale> {
    let trimmed = tag.trim().to_lowercase();
    if trimmed.is_empty() || trimmed == "c" || trimmed == "posix" {
        return None;
    }
    let primary = trimmed.split(['-', '_', '.']).next().unwrap_or_default();
    Locale::from_primary(primary)
}

/// Detects the terminal locale from POSIX environment variables or the OS locale.
fn detect_system_locale() -> Locale {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = std::env::var(var)
            && let Some(locale) = locale_from_tag(&value)
        {
            return locale;
        }
    }
    sys_locale::get_locale()
        .as_deref()
        .and_then(locale_from_tag)
        .unwrap_or(Locale::EN)
}

/// Looks up one localized string by key, falling back to English.
pub(super) fn t(locale: Locale, key: &str) -> &'static str {
    pick(catalog_for(locale.0), catalog_for(Locale::EN.0), key).unwrap_or("?")
}

/// Looks up one localized string by key, returning `None` when absent.
pub(super) fn t_optional(locale: Locale, key: &str) -> Option<&'static str> {
    pick(catalog_for(locale.0), catalog_for(Locale::EN.0), key)
}

/// Looks up a localized template and replaces `{name}` placeholders.
pub(super) fn t_fmt(locale: Locale, key: &str, params: &[(&str, &str)]) -> String {
    let mut out = t(locale, key).to_owned();
    for (name, value) in params {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// Resolves a core [`chipacabra_core::i18n::TextMessage`] using the active locale,
/// falling back to its embedded English string when the key is unknown.
pub(super) fn t_message(locale: Locale, msg: &chipacabra_core::i18n::TextMessage) -> String {
    let Some(template) = pick(catalog_for(locale.0), catalog_for(Locale::EN.0), &msg.key) else {
        return msg.fallback.clone();
    };
    let mut out = template.to_owned();
    for (name, value) in &msg.params {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// Localized label for a [`ThemeMode`].
pub(super) fn theme_label(locale: Locale, mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::Terminal => t(locale, "settings.theme.terminal"),
        ThemeMode::OneDark => t(locale, "settings.theme.oneDark"),
        ThemeMode::OneLight => t(locale, "settings.theme.oneLight"),
    }
}

/// Localized label for an [`IconColor`] preset.
pub(super) fn icon_color_label(locale: Locale, color: IconColor) -> &'static str {
    match color {
        IconColor::Auto => t(locale, "settings.iconColor.auto"),
        IconColor::Mint => t(locale, "settings.iconColor.mint"),
        IconColor::Coral => t(locale, "settings.iconColor.coral"),
        IconColor::Blue => t(locale, "settings.iconColor.blue"),
    }
}

/// Localized label for a [`Language`] preference.
pub(super) fn language_label(locale: Locale, lang: Language) -> &'static str {
    match lang {
        Language::System => t(locale, "settings.lang.system"),
        Language::Fixed(target) => t(target, "settings.lang.native"),
    }
}

/// Localized label for a [`LeftoverKind`].
pub(super) fn leftover_kind_label(locale: Locale, kind: LeftoverKind) -> &'static str {
    match kind {
        LeftoverKind::OrphanedApp => t(locale, "cleanup.kind.orphanedApp"),
        LeftoverKind::BrokenShortcut => t(locale, "cleanup.kind.brokenShortcut"),
        LeftoverKind::WslResidualConfig => t(locale, "cleanup.kind.wslResidual"),
        LeftoverKind::WslOrphanedPackage => t(locale, "cleanup.kind.wslOrphaned"),
        LeftoverKind::OrphanedAutostart => t(locale, "cleanup.kind.orphanedAutostart"),
        LeftoverKind::OrphanedData => t(locale, "cleanup.kind.orphanedData"),
        LeftoverKind::LinuxResidualConfig => t(locale, "cleanup.kind.linuxResidual"),
        LeftoverKind::LinuxOrphanedPackage => t(locale, "cleanup.kind.linuxOrphaned"),
        LeftoverKind::OrphanedAssociation => t(locale, "cleanup.kind.orphanedAssociation"),
    }
}

/// Localized label for a [`LeftoverRisk`].
pub(super) fn leftover_risk_label(locale: Locale, risk: LeftoverRisk) -> &'static str {
    match risk {
        LeftoverRisk::Safe => t(locale, "cleanup.risk.safe"),
        LeftoverRisk::Review => t(locale, "cleanup.risk.review"),
        LeftoverRisk::Risky => t(locale, "cleanup.risk.risky"),
    }
}

/// Localized label for a [`VersionBump`].
pub(super) fn bump_label(locale: Locale, bump: VersionBump) -> &'static str {
    match bump {
        VersionBump::Major => t(locale, "update.bump.major"),
        VersionBump::Minor => t(locale, "update.bump.minor"),
        VersionBump::Patch => t(locale, "update.bump.patch"),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CATALOG_SOURCES, Language, Locale, catalog_for, language_label, locale_from_tag, pick, t,
        t_fmt, t_message,
    };
    use std::collections::BTreeMap;

    #[test]
    fn resolves_translations_for_all_locales() {
        assert_eq!(t(Locale::EN, "nav.updates"), "Updates");
        assert_eq!(t(Locale::ES, "nav.updates"), "Actualizaciones");
        assert_ne!(t(Locale::RU, "nav.updates"), "Updates");
        assert_ne!(t(Locale::ZH, "nav.updates"), "Updates");
        for locale in Locale::all() {
            assert_ne!(t(locale, "nav.updates"), "");
            assert_eq!(Locale::code(locale), locale.code());
        }
        assert_eq!(
            t_fmt(
                Locale::EN,
                "updates.meta",
                &[("active", "3"), ("skipped", "1")]
            ),
            "3 active, 1 skipped"
        );
        assert_eq!(Language::from_str("ru"), Language::RU);
        assert_eq!(Language::from_str("zh"), Language::ZH);
        assert_eq!(Language::from_str("es"), Language::ES);
        assert_eq!(Language::from_str("es-ES"), Language::ES);
        assert_eq!(Language::from_str("zh_CN"), Language::ZH);
        assert_eq!(Language::from_str("system"), Language::System);
        assert_eq!(Language::from_str("de"), Language::System);
        assert_eq!(Language::ES.as_str(), "es");
        assert_eq!(Language::ES.next(), Language::System);
        assert_eq!(Language::ZH.next(), Language::ES);
        assert_eq!(Language::EN.resolve(), Locale::EN);
        assert_ne!(language_label(Locale::EN, Language::ES), "English");
        assert_eq!(language_label(Locale::ES, Language::System), "Sistema");
        assert_eq!(locale_from_tag("ru-RU"), Some(Locale::RU));
        assert_eq!(locale_from_tag("zh_CN.UTF-8"), Some(Locale::ZH));
        assert_eq!(locale_from_tag("es_ES.UTF-8"), Some(Locale::ES));
        assert_eq!(locale_from_tag("C"), None);
        assert_eq!(locale_from_tag(""), None);
        assert!(t(Locale::RU, "help.body").lines().count() > 5);
    }

    #[test]
    fn falls_back_to_english_for_missing_keys() {
        let english = BTreeMap::from([("nav.updates".to_owned(), "Updates".to_owned())]);
        let partial = BTreeMap::from([("nav.updates".to_owned(), "Actualizaciones".to_owned())]);
        let empty = BTreeMap::new();
        assert_eq!(
            pick(Some(&partial), Some(&english), "nav.updates"),
            Some("Actualizaciones")
        );
        assert_eq!(
            pick(Some(&empty), Some(&english), "nav.updates"),
            Some("Updates")
        );
        assert_eq!(pick(None, Some(&english), "nav.updates"), Some("Updates"));
        assert_eq!(pick(Some(&partial), Some(&english), "missing.key"), None);
        assert_eq!(t(Locale::ES, "missing.key"), "?");
        let message = chipacabra_core::i18n::TextMessage::new("missing.key", "Fallback text")
            .with_param("name", "value");
        assert_eq!(t_message(Locale::ES, &message), "Fallback text");
        let localized = chipacabra_core::i18n::TextMessage::new("nav.updates", "Updates");
        assert_eq!(t_message(Locale::ES, &localized), "Actualizaciones");
        let missing: BTreeMap<String, String> = BTreeMap::new();
        assert_eq!(pick(Some(&missing), None, "nav.updates"), None);
    }

    #[test]
    fn catalogs_are_complete_and_match_manifest() {
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../../../locales/manifest.json"))
                .expect("manifest json");
        let locale_codes: Vec<&str> = manifest["locales"]
            .as_array()
            .expect("locales array")
            .iter()
            .map(|entry| entry["code"].as_str().expect("locale code"))
            .collect();
        let table: Vec<&str> = CATALOG_SOURCES.iter().map(|(code, _)| *code).collect();
        assert_eq!(table, locale_codes);
        let english = catalog_for(0).expect("english catalog");
        for locale in Locale::all() {
            let catalog = catalog_for(locale.0).expect("catalog");
            assert_eq!(catalog.len(), english.len(), "{}", locale.code());
            for key in english.keys() {
                let value = catalog.get(key).unwrap_or_else(|| panic!("missing {key}"));
                assert!(!value.trim().is_empty(), "{} {key}", locale.code());
            }
        }
    }
}
