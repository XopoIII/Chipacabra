//! Up-to-date application view construction.

use chipacabra_core::config::Profile;
use chipacabra_core::model::{InstalledApp, provider_category};
use chipacabra_core::ops;

use super::{UpToDateView, install_path, install_source_label, profile_rule, up_to_date_key};

impl UpToDateView {
    /// Builds a view from an installed application and its resolved provider.
    pub fn from_parts(app: &InstalledApp, provider: String, source: Option<String>) -> Self {
        let key = up_to_date_key(&provider, source.as_deref(), app.entry_id.as_str());
        let category = provider_category(&provider);
        Self {
            key,
            name: app.name.clone(),
            publisher: app.publisher.clone(),
            version: app.version.as_ref().map(ToString::to_string),
            provider,
            category,
            source,
            icon: chipacabra_core::icon::icon_data_url(app),
            install_path: install_path(app),
            executable_path: app
                .install
                .executable
                .as_ref()
                .map(|path| path.display().to_string()),
            bundle_id: app.meta.bundle_id.clone(),
            install_source: install_source_label(app.source).to_owned(),
            version_source: app.meta.version_source,
            newer_than_source: None,
            profile_rule: None,
        }
    }

    /// Builds a view including the profile rule covering the application.
    pub fn from_with_profile(item: &ops::UpToDateApp, profile: &Profile) -> Self {
        let mut view = Self::from_parts(&item.app, item.provider.clone(), item.source.clone());
        view.newer_than_source.clone_from(&item.newer_than_source);
        view.profile_rule =
            profile_rule::rule_for_app(profile, &item.app, &item.provider, item.source.as_deref());
        view
    }
}

impl From<&ops::UpToDateApp> for UpToDateView {
    fn from(item: &ops::UpToDateApp) -> Self {
        let mut view = Self::from_parts(&item.app, item.provider.clone(), item.source.clone());
        view.newer_than_source.clone_from(&item.newer_than_source);
        view
    }
}
