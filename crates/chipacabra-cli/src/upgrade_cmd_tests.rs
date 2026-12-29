use super::{UpgradeOptions, selection_allowed};
use chipacabra_core::gui_settings::GuiSettings;

fn options<'a>(
    id: Option<&'a str>,
    all: bool,
    auto: bool,
    filter: &'a crate::filters::UpdateFilter,
) -> UpgradeOptions<'a> {
    UpgradeOptions {
        id,
        all,
        auto,
        aur_all: false,
        aur_helper: None,
        dry_run: false,
        json: false,
        close_blockers: false,
        yes: false,
        stop_on_error: false,
        filter,
    }
}

#[test]
fn ignored_provider_is_excluded_from_bulk_but_explicit_selection_wins() {
    let ignored = GuiSettings {
        ignored_providers: vec!["gem".to_owned()],
        ..GuiSettings::default()
    };
    let empty = crate::filters::UpdateFilter::default();
    let all = options(None, true, false, &empty);
    assert!(!selection_allowed(
        "gem", "rake", false, &all, false, &ignored
    ));
    assert!(selection_allowed(
        "winget", "Git.Git", false, &all, false, &ignored
    ));
    let explicit_id = options(Some("rake"), false, false, &empty);
    assert!(selection_allowed(
        "gem",
        "rake",
        false,
        &explicit_id,
        false,
        &ignored
    ));
    let provider_filter = crate::filters::UpdateFilter {
        providers: vec!["gem".to_owned()],
        ..crate::filters::UpdateFilter::default()
    };
    let explicit_provider = options(None, true, false, &provider_filter);
    assert!(selection_allowed(
        "gem",
        "rake",
        false,
        &explicit_provider,
        false,
        &ignored
    ));
    let auto = options(None, false, true, &empty);
    assert!(!selection_allowed(
        "gem", "rake", false, &auto, true, &ignored
    ));
    assert!(selection_allowed(
        "winget", "Git.Git", false, &auto, true, &ignored
    ));
}

#[test]
fn dependency_only_gem_is_skipped_by_bulk_all_unless_explicitly_selected() {
    let settings = GuiSettings::default();
    let empty = crate::filters::UpdateFilter::default();
    let all = options(None, true, false, &empty);
    assert!(!selection_allowed(
        "gem", "rack", true, &all, false, &settings
    ));
    assert!(selection_allowed(
        "gem", "sinatra", false, &all, false, &settings
    ));

    let explicit_id = options(Some("rack"), false, false, &empty);
    assert!(selection_allowed(
        "gem",
        "rack",
        true,
        &explicit_id,
        false,
        &settings
    ));
    let provider_filter = crate::filters::UpdateFilter {
        providers: vec!["gem".to_owned()],
        ..crate::filters::UpdateFilter::default()
    };
    let explicit_provider = options(None, true, false, &provider_filter);
    assert!(selection_allowed(
        "gem",
        "rack",
        true,
        &explicit_provider,
        false,
        &settings
    ));
    let only_filter = crate::filters::UpdateFilter {
        only: vec!["rack".to_owned()],
        ..crate::filters::UpdateFilter::default()
    };
    let explicit_only = options(None, true, false, &only_filter);
    assert!(selection_allowed(
        "gem",
        "rack",
        true,
        &explicit_only,
        false,
        &settings
    ));
    let auto = options(None, false, true, &empty);
    assert!(selection_allowed(
        "gem", "rack", true, &auto, true, &settings
    ));
}
