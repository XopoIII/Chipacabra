//! Preflight blocker detection for TUI install batches and live Inspector focus.

use std::collections::BTreeMap;

use super::super::{App, row_update};
use crate::tui::model::Section;
use crate::tui::worker;

/// Builds a keyed blocker map for the selected updates using a detector.
pub(super) fn preflight_blocker_map<F>(
    updates: &[chipacabra_core::model::AppUpdate],
    detect: F,
) -> BTreeMap<String, Vec<chipacabra_core::blockers::Blocker>>
where
    F: Fn(&chipacabra_core::model::AppUpdate) -> Vec<chipacabra_core::blockers::Blocker>,
{
    let mut map = BTreeMap::new();
    for update in updates {
        let blockers = detect(update);
        if !blockers.is_empty() {
            map.insert(chipacabra_app::update_key(update), blockers);
        }
    }
    map
}

impl App {
    /// Triggers a one-time background blocker check for the currently focused update
    /// so the Inspector displays running blockers automatically (matching GUI).
    pub(in crate::tui) fn request_preflight_for_current(&mut self) {
        if !self.workers_enabled() || !matches!(self.section, Section::Updates | Section::System) {
            return;
        }
        let Some(row) = self.updates_visible().get(self.cursor()).cloned() else {
            return;
        };
        let Some(update) = row_update(&self.results, &row).cloned() else {
            return;
        };
        let key = chipacabra_app::update_key(&update);
        if self.preflight_checked_keys.insert(key) {
            worker::spawn_preflight_blockers(update, self.tx.clone());
        }
    }

    /// Stores the result of a background Inspector blocker probe.
    pub(in crate::tui) fn apply_preflight_blockers(
        &mut self,
        key: String,
        blockers: Vec<chipacabra_core::blockers::Blocker>,
    ) {
        if blockers.is_empty() {
            self.preflight_blocker_map.remove(&key);
        } else {
            self.preflight_blocker_map.insert(key, blockers);
        }
    }

    /// Caches and reports blocking processes found before an install batch.
    pub(in crate::tui) fn report_preflight_blockers(
        &mut self,
        updates: &[chipacabra_core::model::AppUpdate],
    ) -> bool {
        let detected = preflight_blocker_map(updates, chipacabra_core::blockers::detect);
        if detected.is_empty() {
            return false;
        }
        let mut found = Vec::new();
        for blockers in detected.values() {
            found.extend(blockers.iter().cloned());
        }
        let list = chipacabra_core::blockers::describe(&found);
        self.preflight_blocker_map.extend(detected);
        self.blockers = found;
        self.set_status(format!("blocked by {list} - press c to close and retry"));
        true
    }

    /// Blocking processes detected for one update's preflight.
    pub(in crate::tui) fn blockers_for_update(
        &self,
        update: &chipacabra_core::model::AppUpdate,
    ) -> &[chipacabra_core::blockers::Blocker] {
        self.preflight_blocker_map
            .get(&chipacabra_app::update_key(update))
            .map_or(&[], Vec::as_slice)
    }

    /// Seeds preflight blockers in tests without spawning process detection.
    #[cfg(test)]
    pub(in crate::tui) fn set_preflight_blockers_for_test(
        &mut self,
        update: &chipacabra_core::model::AppUpdate,
        blockers: Vec<chipacabra_core::blockers::Blocker>,
    ) {
        self.preflight_blocker_map
            .insert(chipacabra_app::update_key(update), blockers);
    }
}

#[cfg(test)]
mod preflight_tests {
    use super::preflight_blocker_map;
    use chipacabra_core::blockers::Blocker;
    use chipacabra_core::model::{
        AppMeta, AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions,
        Scope,
    };

    fn update(package: &str) -> AppUpdate {
        AppUpdate {
            app: InstalledApp {
                entry_id: EntryId::new(package),
                name: package.to_owned(),
                publisher: None,
                version: None,
                reported_versions: ReportedVersions::default(),
                source: InstallSource::PackageManager,
                install: InstallInfo::default(),
                uninstall: None,
                meta: AppMeta::default(),
            },
            package: package.to_owned(),
            available: "2.0".to_owned(),
            provider: "winget".to_owned(),
            source: None,
            current_released: None,
            available_released: None,
            release_notes: None,
            release_url: None,
            scope: Scope::Host,
            devel: false,
        }
    }

    #[test]
    fn maps_blocking_processes_by_update_key() {
        let blocked = update("KDE.Krita");
        let clear = update("Git.Git");
        let map = preflight_blocker_map(&[blocked.clone(), clear], |item| {
            if item.package == "KDE.Krita" {
                vec![Blocker {
                    name: "krita.exe".to_owned(),
                    pid: 42,
                }]
            } else {
                Vec::new()
            }
        });
        assert_eq!(map.len(), 1);
        assert_eq!(
            map.get(&chipacabra_app::update_key(&blocked))
                .map(|blockers| blockers[0].name.as_str()),
            Some("krita.exe")
        );
    }
}
