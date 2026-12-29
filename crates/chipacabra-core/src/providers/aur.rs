//! AUR package updates delegated to paru, yay or pikaur.

use crate::model::{AppUpdate, InstalledApp};
use crate::providers::{Provider, ProviderCheck, ProviderError};

/// Provider identifier for AUR packages.
pub(crate) const PROVIDER_ID: &str = crate::aur::PROVIDER_ID;

/// Provider for installed AUR packages checked through the selected helper.
#[derive(Debug, Clone, Copy, Default)]
pub struct Aur;

impl Provider for Aur {
    fn id(&self) -> &'static str {
        PROVIDER_ID
    }

    fn check(&self, _apps: &[InstalledApp]) -> ProviderCheck {
        let preferred = crate::gui_settings::load().aur_helper;
        crate::aur::check(preferred.as_deref())
    }

    fn update(&self, _update: &AppUpdate) -> Result<(), ProviderError> {
        Err(ProviderError::Unavailable(
            crate::aur::INTERACTIVE_REQUIRED.to_owned(),
        ))
    }

    fn update_with_progress(
        &self,
        _update: &AppUpdate,
        _progress: crate::progress::ProgressSink<'_>,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::Unavailable(
            crate::aur::INTERACTIVE_REQUIRED.to_owned(),
        ))
    }
}
