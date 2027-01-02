//! Section-specific key bindings and external link/path helpers.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use crate::tui::app::{App, row_update};
use crate::tui::format;
use crate::tui::model::{AppsSubTab, CleanupSubTab, Section};

impl App {
    /// Handles keys specific to the active section.
    pub(in crate::tui::app) fn on_section_key(&mut self, key: KeyEvent) {
        match self.section {
            Section::Updates | Section::System => self.on_updates_key(key),
            Section::Apps => self.on_apps_key(key),
            Section::Startup => self.on_startup_key(key),
            Section::Cleanup => self.on_cleanup_key(key),
            Section::Activity => self.on_activity_key(key),
        }
    }

    /// Updates-section key bindings.
    fn on_updates_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('n') => self.open_update_details(),
            KeyCode::Char('i') => self.toggle_skip_current(),
            KeyCode::Char('x') => self.start_uninstall_flow(),
            KeyCode::Char('X') => self.request_remove_current_source(),
            KeyCode::Char('g') => self.toggle_group_mode(),
            KeyCode::Char('p') => self.open_provider_filter_modal(),
            KeyCode::Char('o') => self.open_current_release_url(),
            KeyCode::Char('y') => self.copy_current_cli(),
            KeyCode::Char('R') => self.retry_failed_updates(),
            KeyCode::Char('l') => {
                if self.section == Section::Updates {
                    self.switch_to_unmanaged();
                }
            }
            KeyCode::Char('c') if !self.blockers.is_empty() => self.close_blockers_and_retry(),
            KeyCode::Char('A') if self.section == Section::System => self.start_aur_all(),
            KeyCode::Char('S') => self.cycle_update_sort(),
            KeyCode::Char('u') => self.start_install(),
            KeyCode::Enter if !self.toggle_current_group() => self.open_update_details(),
            _ => {}
        }
    }

    /// Jumps to the unmanaged applications sub-tab in Apps.
    fn switch_to_unmanaged(&mut self) {
        self.section = Section::Apps;
        self.apps_sub_tab = AppsSubTab::Unmanaged;
        self.provider_filters.clear();
        self.filter.text.clear();
        self.filter.editing = false;
        self.inspector.scroll = 0;
        self.clamp_cursor();
        self.set_status("unmanaged applications: press Enter to find a source");
    }

    /// Apps-section key bindings.
    fn on_apps_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('[') | KeyCode::Left => {
                let tab = self.apps_sub_tab.previous();
                self.set_apps_sub_tab(tab);
            }
            KeyCode::Char(']') | KeyCode::Right => {
                let tab = self.apps_sub_tab.next();
                self.set_apps_sub_tab(tab);
            }
            KeyCode::Char('p') => self.open_provider_filter_modal(),
            KeyCode::Char('e') => self.reveal_current_path(),
            KeyCode::Char('n') => self.open_app_details(),
            KeyCode::Char('X') => self.request_remove_current_source(),
            KeyCode::Enter | KeyCode::Char('l') => {
                if self
                    .apps_visible()
                    .get(self.cursor())
                    .is_some_and(|row| !row.managed())
                {
                    self.learn_current_unmanaged();
                } else if matches!(key.code, KeyCode::Enter) {
                    self.open_app_details();
                }
            }
            KeyCode::Char('x') => self.start_uninstall_flow(),
            _ => {}
        }
    }

    /// Cleanup-section key bindings.
    fn on_cleanup_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('[' | ']') | KeyCode::Left | KeyCode::Right => {
                self.cleanup_sub_tab = self.cleanup_sub_tab.toggle();
                self.inspector.scroll = 0;
                self.ensure_maintenance_loaded();
                self.clamp_cursor();
            }
            KeyCode::Char('u') => match self.cleanup_sub_tab {
                CleanupSubTab::Leftovers => self.confirm_clean(),
                CleanupSubTab::Maintenance => self.confirm_maintenance(),
            },
            KeyCode::Char('p') if self.cleanup_sub_tab == CleanupSubTab::Maintenance => {
                self.open_maintenance_paths_or_details();
            }
            KeyCode::Char('e') => self.reveal_current_path(),
            KeyCode::Enter => match self.cleanup_sub_tab {
                CleanupSubTab::Leftovers => self.open_leftover_details(),
                CleanupSubTab::Maintenance => self.open_maintenance_paths_or_details(),
            },
            KeyCode::Char('n') => match self.cleanup_sub_tab {
                CleanupSubTab::Leftovers => self.open_leftover_details(),
                CleanupSubTab::Maintenance => self.open_action_details(),
            },
            _ => {}
        }
    }

    /// Activity-section key bindings.
    fn on_activity_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Enter | KeyCode::Char('n') => self.open_history_details(),
            KeyCode::Char('e') => self.reveal_log_path(),
            _ => {}
        }
    }

    /// Opens the highlighted update's release URL in the default browser.
    fn open_current_release_url(&mut self) {
        let Some(row) = self.updates_visible().get(self.cursor()).cloned() else {
            return;
        };
        let Some(update) = row_update(&self.results, &row) else {
            return;
        };
        let Some(url) = &update.release_url else {
            self.set_status("no release URL available for this update");
            return;
        };
        match chipacabra_app::settings::open_browser(url) {
            Ok(()) => self.set_status(format!("opened {url}")),
            Err(error) => self.set_status(format!("cannot open browser: {error}")),
        }
    }

    /// Copies the highlighted update's CLI upgrade command via OSC 52.
    fn copy_current_cli(&mut self) {
        let Some(row) = self.updates_visible().get(self.cursor()).cloned() else {
            return;
        };
        let Some(update) = row_update(&self.results, &row) else {
            return;
        };
        let cmd = format::cli_command_for_update(update);
        format::copy_osc52(&cmd);
        self.set_status(format!("copied: {cmd}"));
    }

    /// Reveals the latest operation log file in the OS file manager.
    pub(super) fn reveal_log_path(&mut self) {
        let Some(path) = self.log_path.as_ref().map(|p| p.display().to_string()) else {
            self.set_status("no operation log recorded in this session yet");
            return;
        };
        match format::reveal_path(&path) {
            Ok(()) => self.set_status(format!("revealed {path}")),
            Err(error) => self.set_status(format!("cannot reveal log: {error}")),
        }
    }

    /// Reveals the highlighted app or leftover's path in the OS file manager.
    fn reveal_current_path(&mut self) {
        let path = match self.section {
            Section::Apps => self
                .apps_visible()
                .get(self.cursor())
                .and_then(|row| chipacabra_app::keys::install_path(&row.app)),
            Section::Cleanup if self.cleanup_sub_tab == CleanupSubTab::Leftovers => self
                .leftovers_visible()
                .get(self.cursor())
                .and_then(|item| item.path.as_ref().map(|p| p.display().to_string())),
            _ => None,
        };
        let Some(path) = path else {
            self.set_status("no local path available to reveal");
            return;
        };
        match format::reveal_path(&path) {
            Ok(()) => self.set_status(format!("revealed {path}")),
            Err(error) => self.set_status(format!("cannot reveal path: {error}")),
        }
    }
}
