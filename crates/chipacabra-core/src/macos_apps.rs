//! Built-in update sources for well-known macOS application bundles.
//!
//! The macOS scanner reports every application bundle it finds. Most of them
//! carry their own update metadata (Sparkle plist keys, Google `KSUpdateURL`,
//! Homebrew provenance), and this module fills the remaining gap with a
//! bundle-id keyed registry of first-party sources that do not advertise a
//! machine-readable feed inside the bundle.
//!
//! Matching uses `CFBundleIdentifier`, falling back to the normalized display
//! name when a bundle has no identifier. Adding another application only needs
//! an entry in [`KNOWN_APPS`].

use crate::model::InstalledApp;
use crate::scan::normalize;

/// First-party release indexes implemented by the `firstparty` provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FirstPartyApp {
    /// `VideoLAN` `VLC` for macOS.
    Vlc,
    /// Blender Foundation Blender for macOS.
    Blender,
}

impl FirstPartyApp {
    /// Stable package identifier used in updates and skip rules.
    pub(crate) fn package(self) -> &'static str {
        match self {
            Self::Vlc => "vlc",
            Self::Blender => "blender",
        }
    }

    /// Official release-index base URL.
    pub(crate) fn index_url(self) -> &'static str {
        match self {
            Self::Vlc => "https://get.videolan.org/vlc/last/macosx/",
            Self::Blender => "https://download.blender.org/release/",
        }
    }
}

/// How a built-in macOS application source is checked or classified.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BuiltinSource {
    /// GitHub Releases repository checked by the `github` provider.
    GitHub {
        /// Repository in `owner/repo` form.
        repo: &'static str,
    },
    /// Official release index checked by the `firstparty` provider.
    FirstParty(FirstPartyApp),
    /// The application updates itself through its own updater.
    SelfManaged {
        /// Provider-like label shown in the up-to-date list.
        provider: &'static str,
        /// Package identifier inside the vendor updater, when meaningful.
        source: Option<&'static str>,
    },
}

impl BuiltinSource {
    /// Provider and source label for the up-to-date list.
    pub(crate) fn provider_source(self) -> (String, Option<String>) {
        match self {
            Self::GitHub { repo } => ("github".to_owned(), Some(repo.to_owned())),
            Self::FirstParty(app) => ("firstparty".to_owned(), Some(app.package().to_owned())),
            Self::SelfManaged { provider, source } => {
                (provider.to_owned(), source.map(str::to_owned))
            }
        }
    }
}

/// One known macOS application and its built-in source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct KnownMacApp {
    /// `CFBundleIdentifier`.
    pub(crate) bundle_id: &'static str,
    /// Display name used for rules and name fallback.
    pub(crate) name: &'static str,
    /// Built-in update source.
    pub(crate) source: BuiltinSource,
}

/// Built-in macOS application source registry.
pub(crate) const KNOWN_APPS: &[KnownMacApp] = &[
    KnownMacApp {
        bundle_id: "dev.zed.Zed",
        name: "Zed",
        source: BuiltinSource::GitHub {
            repo: "zed-industries/zed",
        },
    },
    KnownMacApp {
        bundle_id: "com.happ.www",
        name: "Happ",
        source: BuiltinSource::GitHub {
            repo: "Happ-proxy/happ-desktop",
        },
    },
    KnownMacApp {
        bundle_id: "org.videolan.vlc",
        name: "VLC",
        source: BuiltinSource::FirstParty(FirstPartyApp::Vlc),
    },
    KnownMacApp {
        bundle_id: "org.blenderfoundation.blender",
        name: "Blender",
        source: BuiltinSource::FirstParty(FirstPartyApp::Blender),
    },
    KnownMacApp {
        bundle_id: "com.google.Chrome",
        name: "Google Chrome",
        source: BuiltinSource::SelfManaged {
            provider: "google-update",
            source: None,
        },
    },
    KnownMacApp {
        bundle_id: "com.roblox.RobloxPlayer",
        name: "Roblox",
        source: BuiltinSource::SelfManaged {
            provider: "roblox",
            source: Some("roblox-player"),
        },
    },
    KnownMacApp {
        bundle_id: "com.Roblox.RobloxStudio",
        name: "Roblox Studio",
        source: BuiltinSource::SelfManaged {
            provider: "roblox",
            source: Some("roblox-studio"),
        },
    },
    KnownMacApp {
        bundle_id: "dev.chipacabra.gui",
        name: "Chipacabra",
        source: BuiltinSource::SelfManaged {
            provider: "self-update",
            source: None,
        },
    },
];

/// Built-in GitHub application sources.
pub(crate) fn github_apps() -> impl Iterator<Item = &'static KnownMacApp> {
    KNOWN_APPS
        .iter()
        .filter(|app| matches!(app.source, BuiltinSource::GitHub { .. }))
}

/// Built-in source for an installed application bundle, when one is known.
///
/// Google Keystone applications are recognized generically from their
/// `KSUpdateURL` plist key, so Chrome Beta, Canary and other Google updater
/// apps are covered without separate registry entries.
pub(crate) fn source_for(app: &InstalledApp) -> Option<BuiltinSource> {
    if let Some(bundle_id) = app.meta.bundle_id.as_deref() {
        if let Some(known) = KNOWN_APPS
            .iter()
            .find(|known| known.bundle_id.eq_ignore_ascii_case(bundle_id))
        {
            return Some(known.source);
        }
    } else {
        let name = normalize::name(&app.name);
        if let Some(known) = KNOWN_APPS
            .iter()
            .find(|known| normalize::name(known.name) == name)
        {
            return Some(known.source);
        }
    }
    if app
        .meta
        .ks_update_url
        .as_deref()
        .is_some_and(|url| !url.trim().is_empty())
    {
        return Some(BuiltinSource::SelfManaged {
            provider: "google-update",
            source: None,
        });
    }
    None
}

/// Whether any installed application is covered by a built-in GitHub source.
pub(crate) fn has_github_source(apps: &[InstalledApp]) -> bool {
    apps.iter()
        .any(|app| matches!(source_for(app), Some(BuiltinSource::GitHub { .. })))
}

#[cfg(test)]
mod tests {
    use super::{
        BuiltinSource, FirstPartyApp, KNOWN_APPS, github_apps, has_github_source, source_for,
    };
    use crate::model::{
        AppMeta, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions,
    };

    fn app(name: &str, bundle_id: Option<&str>) -> InstalledApp {
        InstalledApp {
            entry_id: EntryId::new(format!("macos-app:/Applications/{name}.app")),
            name: name.to_owned(),
            publisher: None,
            version: None,
            reported_versions: ReportedVersions::default(),
            source: InstallSource::MacApplication,
            install: InstallInfo::default(),
            uninstall: None,
            meta: AppMeta {
                bundle_id: bundle_id.map(str::to_owned),
                ..AppMeta::default()
            },
        }
    }

    #[test]
    fn maps_known_bundle_ids_to_sources() {
        let zed = app("Zed", Some("dev.zed.Zed"));
        assert_eq!(
            source_for(&zed),
            Some(BuiltinSource::GitHub {
                repo: "zed-industries/zed"
            })
        );
        let vlc = app("VLC", Some("org.videolan.vlc"));
        assert_eq!(
            source_for(&vlc),
            Some(BuiltinSource::FirstParty(FirstPartyApp::Vlc))
        );
        let blender = app("Blender", Some("org.blenderfoundation.blender"));
        assert_eq!(
            source_for(&blender),
            Some(BuiltinSource::FirstParty(FirstPartyApp::Blender))
        );
    }

    #[test]
    fn maps_self_managed_apps_and_vendor_source_labels() {
        let chrome = app("Google Chrome", Some("com.google.Chrome"));
        assert_eq!(
            source_for(&chrome).map(BuiltinSource::provider_source),
            Some(("google-update".to_owned(), None))
        );
        let player = app("Roblox", Some("com.roblox.RobloxPlayer"));
        assert_eq!(
            source_for(&player).map(BuiltinSource::provider_source),
            Some(("roblox".to_owned(), Some("roblox-player".to_owned())))
        );
        let studio = app("Roblox Studio", Some("com.Roblox.RobloxStudio"));
        assert_eq!(
            source_for(&studio).map(BuiltinSource::provider_source),
            Some(("roblox".to_owned(), Some("roblox-studio".to_owned())))
        );
        let chipacabra = app("Chipacabra", Some("dev.chipacabra.gui"));
        assert_eq!(
            source_for(&chipacabra).map(BuiltinSource::provider_source),
            Some(("self-update".to_owned(), None))
        );
    }

    #[test]
    fn recognizes_google_updater_from_ks_update_url() {
        let mut chrome_beta = app("Google Chrome Beta", Some("com.google.Chrome.beta"));
        chrome_beta.meta.ks_update_url =
            Some("https://tools.google.com/service/update2".to_owned());
        assert_eq!(
            source_for(&chrome_beta).map(BuiltinSource::provider_source),
            Some(("google-update".to_owned(), None))
        );
    }

    #[test]
    fn falls_back_to_name_only_without_bundle_id() {
        let unnamed = app("VLC", None);
        assert_eq!(
            source_for(&unnamed),
            Some(BuiltinSource::FirstParty(FirstPartyApp::Vlc))
        );
        let different = app("VLC", Some("dev.example.other"));
        assert!(source_for(&different).is_none());
    }

    #[test]
    fn lists_github_apps_and_detects_inventory() {
        let names: Vec<_> = github_apps().map(|entry| entry.name).collect();
        assert!(names.contains(&"Zed"));
        assert!(names.contains(&"Happ"));
        for entry in KNOWN_APPS {
            assert_ne!(entry.bundle_id, "");
            assert_ne!(entry.name, "");
        }
        assert!(has_github_source(&[app("Zed", Some("dev.zed.Zed"))]));
        assert!(!has_github_source(&[app("VLC", Some("org.videolan.vlc"))]));
    }
}
