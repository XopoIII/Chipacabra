//! Key handlers for each Find Source (`learn`) modal sub-stage.

use chipacabra_core::matching;
use chipacabra_core::ops::PackageCandidate;
use chipacabra_core::providers::github::RepoPreview;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::LearnState;
use crate::tui::app::App;
use crate::tui::app::keys::edit_text_input;
use crate::tui::worker;

impl App {
    /// Handles keys in the ranked candidate list.
    pub(super) fn on_candidates_key(
        &mut self,
        key: KeyEvent,
        app_name: String,
        matches: Vec<matching::RepoMatch>,
        packages: Vec<PackageCandidate>,
        mut cursor: usize,
    ) -> Option<LearnState> {
        let total = matches.len().saturating_add(packages.len());
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.set_status("source search cancelled");
                return None;
            }
            KeyCode::Up | KeyCode::Char('k') => cursor = cursor.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') if total > 0 => {
                cursor = (cursor + 1).min(total - 1);
            }
            KeyCode::PageUp => cursor = cursor.saturating_sub(8),
            KeyCode::PageDown if total > 0 => cursor = (cursor + 8).min(total - 1),
            KeyCode::Home => cursor = 0,
            KeyCode::End | KeyCode::Char('G') if total > 0 => cursor = total - 1,
            KeyCode::Char('u') => {
                self.set_status("paste a GitHub URL or owner/repo");
                return Some(LearnState::Manual {
                    app_name,
                    input: String::new(),
                    error: None,
                });
            }
            KeyCode::Char('a') => {
                if let Some(selected) = matches.get(cursor) {
                    self.set_status("optional asset substring (empty = auto); Enter adds");
                    return Some(LearnState::Asset {
                        app_name,
                        repo: selected.candidate.full_name.clone(),
                        input: String::new(),
                        error: None,
                    });
                }
            }
            KeyCode::Enter => {
                if let Some(matched) = matches.get(cursor) {
                    let repo = matched.candidate.full_name.clone();
                    if self.workers_enabled() {
                        worker::spawn_learn_preview(
                            self.profile.clone(),
                            app_name.clone(),
                            repo.clone(),
                            self.tx.clone(),
                        );
                        return Some(LearnState::Previewing { app_name, repo });
                    }
                    let app = self.unmanaged_app_by_name(&app_name);
                    if self.try_learn(&app, Some(&repo), None) {
                        return None;
                    }
                } else if let Some(package) = packages.get(cursor.saturating_sub(matches.len())) {
                    if self.workers_enabled() {
                        let source = format!("{} {}", package.source, package.id);
                        worker::spawn_learn_package(
                            self.profile_path.clone(),
                            app_name.clone(),
                            package.source.clone(),
                            package.id.clone(),
                            self.gist_push_enabled(),
                            self.tx.clone(),
                        );
                        return Some(LearnState::Saving { app_name, source });
                    }
                    let app = self.unmanaged_app_by_name(&app_name);
                    if self.try_learn_package(&app, package) {
                        return None;
                    }
                }
            }
            _ => {}
        }
        Some(LearnState::Candidates {
            app_name,
            matches,
            packages,
            cursor,
        })
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "destructured LearnState::Preview fields"
    )]
    pub(super) fn on_preview_key(
        &mut self,
        key: KeyEvent,
        app_name: String,
        preview: Box<RepoPreview>,
        installed_version: Option<String>,
        existing_rule: Option<chipacabra_app::views::ProfileRuleView>,
        match_score: Option<i32>,
        mut asset_cursor: usize,
        mut error: Option<String>,
    ) -> Option<LearnState> {
        let total = preview.compatible_assets.len() + 1;
        match key.code {
            KeyCode::Esc => {
                if let Some(back) = self.restore_candidates_backup(&app_name) {
                    return Some(back);
                }
                self.set_status("source preview cancelled");
                return None;
            }
            KeyCode::Char('q') => {
                self.set_status("source preview cancelled");
                return None;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                asset_cursor = asset_cursor.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                asset_cursor = (asset_cursor + 1).min(total - 1);
            }
            KeyCode::Home => asset_cursor = 0,
            KeyCode::End | KeyCode::Char('G') => asset_cursor = total - 1,
            KeyCode::Char('a') => {
                return Some(LearnState::Asset {
                    app_name,
                    repo: preview.full_name,
                    input: String::new(),
                    error: None,
                });
            }
            KeyCode::Char('o') => {
                if let Some(url) = &preview.html_url {
                    let _ = chipacabra_app::settings::open_browser(url);
                }
            }
            KeyCode::Char('d') if existing_rule.is_some() => {
                if let Some(rule) = &existing_rule {
                    self.confirm_remove_source(rule.name.clone(), rule.provider.clone());
                }
            }
            KeyCode::Enter => {
                let asset = if asset_cursor == 0 {
                    None
                } else {
                    preview.compatible_assets.get(asset_cursor - 1).cloned()
                };
                if self.workers_enabled() {
                    let source = format!("github {}", preview.full_name);
                    worker::spawn_learn_github(
                        self.profile_path.clone(),
                        app_name.clone(),
                        preview.full_name,
                        asset,
                        self.gist_push_enabled(),
                        self.tx.clone(),
                    );
                    return Some(LearnState::Saving { app_name, source });
                }
                let app = self.unmanaged_app_by_name(&app_name);
                if self.try_learn(&app, Some(&preview.full_name), asset.as_deref()) {
                    return None;
                }
                error = Some(self.status().to_owned());
            }
            _ => {}
        }
        Some(LearnState::Preview {
            app_name,
            preview,
            installed_version,
            existing_rule,
            match_score,
            asset_cursor,
            error,
        })
    }

    pub(super) fn on_asset_key(
        &mut self,
        key: KeyEvent,
        app_name: String,
        repo: String,
        mut input: String,
        mut error: Option<String>,
    ) -> Option<LearnState> {
        match key.code {
            KeyCode::Esc => {
                if let Some(back) = self.restore_candidates_backup(&app_name) {
                    return Some(back);
                }
                self.set_status("source search cancelled");
                return None;
            }
            KeyCode::Enter => {
                let asset = input.trim();
                let asset = (!asset.is_empty()).then_some(asset.to_owned());
                if self.workers_enabled() {
                    let source = format!("github {repo}");
                    worker::spawn_learn_github(
                        self.profile_path.clone(),
                        app_name.clone(),
                        repo,
                        asset,
                        self.gist_push_enabled(),
                        self.tx.clone(),
                    );
                    return Some(LearnState::Saving { app_name, source });
                }
                let app = self.unmanaged_app_by_name(&app_name);
                if self.try_learn(&app, Some(&repo), asset.as_deref()) {
                    return None;
                }
                error = Some(self.status().to_owned());
            }
            _ => {
                if edit_text_input(&mut input, key) {
                    error = None;
                }
            }
        }
        Some(LearnState::Asset {
            app_name,
            repo,
            input,
            error,
        })
    }

    pub(super) fn on_manual_key(
        &mut self,
        key: KeyEvent,
        app_name: String,
        mut input: String,
        mut error: Option<String>,
    ) -> Option<LearnState> {
        match key.code {
            KeyCode::Esc => {
                if let Some(back) = self.restore_candidates_backup(&app_name) {
                    return Some(back);
                }
                self.set_status("source search cancelled");
                return None;
            }
            KeyCode::Enter => {
                let repo = input.trim().to_owned();
                if repo.is_empty() {
                    error = Some("enter a GitHub URL or owner/repo".to_owned());
                } else if self.workers_enabled() {
                    worker::spawn_learn_preview(
                        self.profile.clone(),
                        app_name.clone(),
                        repo.clone(),
                        self.tx.clone(),
                    );
                    return Some(LearnState::Previewing { app_name, repo });
                } else {
                    let app = self.unmanaged_app_by_name(&app_name);
                    if self.try_learn(&app, Some(&repo), None) {
                        return None;
                    }
                    error = Some(self.status().to_owned());
                }
            }
            _ => {
                if edit_text_input(&mut input, key) {
                    error = None;
                }
            }
        }
        Some(LearnState::Manual {
            app_name,
            input,
            error,
        })
    }
}
