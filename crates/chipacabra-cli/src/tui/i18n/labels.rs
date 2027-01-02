//! Localized label helpers for Startup entities, Maintenance actions and Categories.

use chipacabra_core::autostart::{StartupScope, StartupSource, StartupState, StartupTrigger};
use chipacabra_core::maintenance::MaintenanceAction;
use chipacabra_core::model::UpdateCategory;

use super::{Locale, t, t_optional};

/// Localized label for a provider [`UpdateCategory`].
pub(in crate::tui) fn category_label(locale: Locale, category: UpdateCategory) -> &'static str {
    match category {
        UpdateCategory::Application => t(locale, "filter.catApplication"),
        UpdateCategory::Ecosystem => t(locale, "filter.catEcosystem"),
        UpdateCategory::System => t(locale, "filter.catSystem"),
    }
}

/// Localized label for an autostart [`StartupSource`].
pub(in crate::tui) fn startup_source_label(locale: Locale, source: StartupSource) -> &'static str {
    let key = match source {
        StartupSource::RegistryRun => "startup.source.registryRun",
        StartupSource::RegistryRunOnce => "startup.source.registryRunOnce",
        StartupSource::StartupFolder => "startup.source.startupFolder",
        StartupSource::ScheduledTask => "startup.source.scheduledTask",
        StartupSource::Service => "startup.source.service",
        StartupSource::Driver => "startup.source.driver",
        StartupSource::Winlogon => "startup.source.winlogon",
        StartupSource::ActiveSetup => "startup.source.activeSetup",
        StartupSource::WmiSubscription => "startup.source.wmiSubscription",
        StartupSource::ImageHijack => "startup.source.imageHijack",
        StartupSource::AppInit => "startup.source.appInit",
        StartupSource::ShellExtension => "startup.source.shellExtension",
        StartupSource::LaunchAgent => "startup.source.launchAgent",
        StartupSource::LaunchDaemon => "startup.source.launchDaemon",
        StartupSource::LoginItem => "startup.source.loginItem",
        StartupSource::SystemExtension => "startup.source.systemExtension",
        StartupSource::SystemdUnit => "startup.source.systemdUnit",
        StartupSource::XdgAutostart => "startup.source.xdgAutostart",
        StartupSource::Cron => "startup.source.cron",
        StartupSource::ShellProfile => "startup.source.shellProfile",
        StartupSource::Other => "startup.source.other",
    };
    t_optional(locale, key).unwrap_or_else(|| source.key())
}

/// Localized label for an autostart [`StartupState`].
pub(in crate::tui) fn startup_state_label(locale: Locale, state: StartupState) -> &'static str {
    match state {
        StartupState::Enabled => t(locale, "startup.state.enabled"),
        StartupState::Disabled => t(locale, "startup.state.disabled"),
        StartupState::Unknown => t(locale, "startup.state.unknown"),
    }
}

/// Localized label for an autostart [`StartupTrigger`].
pub(in crate::tui) fn startup_trigger_label(
    locale: Locale,
    trigger: StartupTrigger,
) -> &'static str {
    let key = match trigger {
        StartupTrigger::Login => "startup.trigger.login",
        StartupTrigger::Boot => "startup.trigger.boot",
        StartupTrigger::Shell => "startup.trigger.shell",
        StartupTrigger::Periodic => "startup.trigger.periodic",
        StartupTrigger::OnDemand => "startup.trigger.onDemand",
        StartupTrigger::Unknown => "startup.trigger.unknown",
    };
    t_optional(locale, key).unwrap_or_else(|| trigger.key())
}

/// Localized label for an autostart [`StartupScope`].
pub(in crate::tui) fn startup_scope_label(locale: Locale, scope: StartupScope) -> &'static str {
    match scope {
        StartupScope::User => t(locale, "startup.scope.user"),
        StartupScope::Machine => t(locale, "startup.scope.machine"),
    }
}

/// Localized display title for a [`MaintenanceAction`], falling back cleanly to a readable id.
pub(in crate::tui) fn maintenance_title(locale: Locale, action: &MaintenanceAction) -> String {
    let base = t_optional(locale, &action.title_key)
        .map_or_else(|| humanize_action_id(&action.id), str::to_owned);
    if let Some(target) = action.target.as_deref() {
        format!("{base} ({target})")
    } else {
        base
    }
}

/// Localized description for a [`MaintenanceAction`], when translated.
pub(in crate::tui) fn maintenance_description(
    locale: Locale,
    action: &MaintenanceAction,
) -> String {
    t_optional(locale, &action.description_key).map_or_default(str::to_owned)
}

/// Converts a dotted maintenance id like `storage.cargo_target` into `storage · cargo target`.
fn humanize_action_id(id: &str) -> String {
    id.replace('.', " · ").replace(['_', '-'], " ")
}
