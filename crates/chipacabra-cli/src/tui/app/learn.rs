//! Non-blocking update source picker with GitHub release preview for unmanaged apps.

use chipacabra_app::views::rule_for_app;
use chipacabra_core::matching;
use chipacabra_core::model::InstalledApp;
use chipacabra_core::ops::PackageCandidate;
use chipacabra_core::providers::github::RepoPreview;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::App;
use crate::tui::model::{ModalButtonId, Section};
use crate::tui::worker;

mod keys;
mod state;
pub(in crate::tui) use state::{GistPush, LearnState};

impl App {
    /// Starts a non-blocking GitHub and package-manager search for the highlighted unmanaged app.
    pub(super) fn learn_current_unmanaged(&mut self) {
        if self.mutating_busy() {
            self.set_status("wait for the current operation to finish");
            return;
        }
        let Some(row) = self.apps_visible().get(self.cursor()).cloned() else {
            return;
        };
        if row.managed() {
            self.set_status("this application already has an update source");
            return;
        }
        let app_name = row.app.name.clone();
        self.learn_candidates_backup = None;
        self.learn = Some(LearnState::Searching {
            app_name: app_name.clone(),
        });
        self.set_status(format!("searching update sources for {app_name}..."));
        if self.workers_enabled() {
            worker::spawn_learn_search(
                self.profile.clone(),
                self.results.unmanaged.clone(),
                app_name,
                self.tx.clone(),
            );
        }
    }

    /// Applies the completed background search for Find Source (discarded if modal closed).
    pub(super) fn on_learn_searched(
        &mut self,
        app_name: String,
        matches: Result<Vec<matching::RepoMatch>, String>,
        packages: Vec<PackageCandidate>,
    ) {
        let still_searching = matches!(
            &self.learn,
            Some(LearnState::Searching { app_name: current }) if current == &app_name
        );
        if !still_searching {
            return;
        }
        let matches = match matches {
            Ok(list) => list,
            Err(error) => {
                self.learn = Some(LearnState::Manual {
                    app_name,
                    input: String::new(),
                    error: Some(error),
                });
                return;
            }
        };
        if matches.is_empty() && packages.is_empty() {
            self.set_status(format!(
                "{app_name}: no candidates; paste a repository URL or owner/repo"
            ));
            self.learn = Some(LearnState::Manual {
                app_name,
                input: String::new(),
                error: None,
            });
        } else {
            self.learn_candidates_backup =
                Some((app_name.clone(), matches.clone(), packages.clone()));
            self.set_status(format!(
                "choose a source for {app_name}: Enter previews/adds, a asset, u manual URL"
            ));
            self.learn = Some(LearnState::Candidates {
                app_name,
                matches,
                packages,
                cursor: 0,
            });
        }
    }

    /// Applies the completed background repository preview (discarded if modal closed).
    pub(super) fn on_learn_previewed(
        &mut self,
        app_name: String,
        repo: String,
        preview: Result<RepoPreview, String>,
    ) {
        let still_previewing = matches!(
            &self.learn,
            Some(LearnState::Previewing { app_name: current, .. }) if current == &app_name
        );
        if !still_previewing {
            return;
        }
        match preview {
            Ok(preview) => {
                let app = self.unmanaged_app_by_name(&app_name);
                let installed_version = app.version.as_ref().map(ToString::to_string);
                let existing_rule =
                    rule_for_app(&self.profile, &app, "github", Some(&preview.full_name));
                let match_score = self
                    .learn_candidates_backup
                    .as_ref()
                    .filter(|(name, _, _)| name == &app_name)
                    .and_then(|(_, matches, _)| {
                        matches
                            .iter()
                            .find(|m| {
                                m.candidate
                                    .full_name
                                    .eq_ignore_ascii_case(&preview.full_name)
                            })
                            .map(|m| m.score)
                    });
                self.learn = Some(LearnState::Preview {
                    app_name,
                    preview: Box::new(preview),
                    installed_version,
                    existing_rule,
                    match_score,
                    asset_cursor: 0,
                    error: None,
                });
            }
            Err(error) => {
                self.learn = Some(LearnState::Manual {
                    app_name,
                    input: repo,
                    error: Some(error),
                });
            }
        }
    }

    /// Applies the completed background rule write.
    pub(super) fn on_learn_saved(
        &mut self,
        app_name: String,
        source: String,
        result: Result<(), String>,
    ) {
        match result {
            Ok(()) => self.after_learn(&app_name, &source),
            Err(error) => {
                self.set_status(format!("{app_name}: {error}"));
                if matches!(&self.learn, Some(LearnState::Saving { .. })) {
                    self.learn = Some(LearnState::Manual {
                        app_name,
                        input: String::new(),
                        error: Some(error),
                    });
                }
            }
        }
    }

    /// Returns to backed-up candidates for `app_name`, if available.
    fn restore_candidates_backup(&self, app_name: &str) -> Option<LearnState> {
        let (name, matches, packages) = self.learn_candidates_backup.as_ref()?;
        if name != app_name || (matches.is_empty() && packages.is_empty()) {
            return None;
        }
        Some(LearnState::Candidates {
            app_name: app_name.to_owned(),
            matches: matches.clone(),
            packages: packages.clone(),
            cursor: 0,
        })
    }

    pub(super) fn on_learn_key(&mut self, key: KeyEvent) {
        let Some(state) = self.learn.take() else {
            return;
        };
        let next = match state {
            LearnState::Searching { app_name } => {
                (!matches!(key.code, KeyCode::Esc | KeyCode::Char('q')))
                    .then_some(LearnState::Searching { app_name })
            }
            LearnState::Saving { app_name, source } => {
                Some(LearnState::Saving { app_name, source })
            }
            LearnState::Previewing { app_name, repo } => {
                if matches!(key.code, KeyCode::Esc | KeyCode::Char('q')) {
                    self.restore_candidates_backup(&app_name)
                } else {
                    Some(LearnState::Previewing { app_name, repo })
                }
            }
            LearnState::Candidates {
                app_name,
                matches,
                packages,
                cursor,
            } => self.on_candidates_key(key, app_name, matches, packages, cursor),
            LearnState::Preview {
                app_name,
                preview,
                installed_version,
                existing_rule,
                match_score,
                asset_cursor,
                error,
            } => self.on_preview_key(
                key,
                app_name,
                preview,
                installed_version,
                existing_rule,
                match_score,
                asset_cursor,
                error,
            ),
            LearnState::Asset {
                app_name,
                repo,
                input,
                error,
            } => self.on_asset_key(key, app_name, repo, input, error),
            LearnState::Manual {
                app_name,
                input,
                error,
            } => self.on_manual_key(key, app_name, input, error),
        };
        if let Some(state) = next {
            self.learn = Some(state);
        }
    }

    /// Handles mouse row click inside Find Source modal.
    pub(super) fn on_learn_click_row(&mut self, index: usize) {
        match self.learn.as_mut() {
            Some(LearnState::Candidates {
                matches,
                packages,
                cursor,
                ..
            }) => {
                let total = matches.len().saturating_add(packages.len());
                if index < total {
                    *cursor = index;
                }
            }
            Some(LearnState::Preview {
                preview,
                asset_cursor,
                ..
            }) => {
                let total = preview.compatible_assets.len() + 1;
                if index < total {
                    *asset_cursor = index;
                }
            }
            _ => {}
        }
    }

    /// Handles footer button clicks inside Find Source modal.
    pub(super) fn on_learn_button(&mut self, button: ModalButtonId) {
        let key = match (&self.learn, button) {
            (_, ModalButtonId::Cancel) => KeyCode::Esc,
            (_, ModalButtonId::Confirm) => KeyCode::Enter,
            (Some(LearnState::Candidates { .. }), ModalButtonId::Secondary) => KeyCode::Char('u'),
            (Some(LearnState::Candidates { .. }), ModalButtonId::Tertiary)
            | (Some(LearnState::Preview { .. }), ModalButtonId::Secondary) => KeyCode::Char('a'),
            (Some(LearnState::Preview { .. }), ModalButtonId::Tertiary) => KeyCode::Char('o'),
            (Some(LearnState::Preview { .. }), ModalButtonId::Extra) => KeyCode::Char('d'),
            _ => return,
        };
        self.on_learn_key(KeyEvent::new(key, KeyModifiers::NONE));
    }

    /// Finds the scanned unmanaged application by name.
    fn unmanaged_app_by_name(&self, name: &str) -> InstalledApp {
        self.results
            .unmanaged
            .iter()
            .find(|item| item.name == name)
            .cloned()
            .unwrap_or_else(|| InstalledApp {
                entry_id: chipacabra_core::model::EntryId::new("learn"),
                name: name.to_owned(),
                publisher: None,
                version: None,
                reported_versions: chipacabra_core::model::ReportedVersions::default(),
                source: chipacabra_core::model::InstallSource::PackageManager,
                install: chipacabra_core::model::InstallInfo::default(),
                uninstall: None,
                meta: chipacabra_core::model::AppMeta::default(),
            })
    }

    /// Whether learning a source should push the profile to the configured Gist.
    fn gist_push_enabled(&self) -> bool {
        self.gist_push == GistPush::Enabled
    }

    /// Writes a GitHub rule and starts a new check on success (sync path for unit tests).
    fn try_learn(&mut self, app: &InstalledApp, repo: Option<&str>, asset: Option<&str>) -> bool {
        match chipacabra_app::updates::learn_github(
            &self.profile_path,
            &app.name,
            repo,
            asset,
            None,
            self.gist_push_enabled(),
        ) {
            Ok(result) => {
                self.after_learn(&app.name, &format!("github {}", result.repo));
                true
            }
            Err(error) => {
                self.set_status(format!("{}: {error}", app.name));
                false
            }
        }
    }

    /// Writes a package-manager rule and starts a new check on success (sync path for unit tests).
    fn try_learn_package(&mut self, app: &InstalledApp, package: &PackageCandidate) -> bool {
        match chipacabra_app::updates::learn_package(
            &self.profile_path,
            &app.name,
            &package.source,
            &package.id,
            self.gist_push_enabled(),
        ) {
            Ok(id) => {
                self.after_learn(&app.name, &format!("{} {}", package.source, id));
                true
            }
            Err(error) => {
                self.set_status(format!("{}: {error}", app.name));
                false
            }
        }
    }

    /// Reloads the profile and starts a new check after learning a source.
    fn after_learn(&mut self, name: &str, source: &str) {
        if let Ok(profile) = chipacabra_app::profile::load(&self.profile_path) {
            self.profile = profile;
        }
        self.learn = None;
        self.learn_candidates_backup = None;
        self.set_status(format!("learned {name} -> {source}; refreshing..."));
        self.section = Section::Updates;
        self.filter.text.clear();
        self.filter.editing = false;
        self.start_check();
    }
}
