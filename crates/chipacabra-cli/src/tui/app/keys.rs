//! Top-level keyboard event dispatch and shared text-input editing for the TUI.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::App;
use crate::tui::model::{Phase, Section};

/// Shared single-line text input editor supporting `Backspace`, `Ctrl+U`, `Ctrl+W`,
/// while ignoring other `Ctrl`-modified characters so shortcuts never leak into inputs.
pub(super) fn edit_text_input(input: &mut String, key: KeyEvent) -> bool {
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        match key.code {
            KeyCode::Char('u' | 'U') => {
                input.clear();
                return true;
            }
            KeyCode::Char('w' | 'W') => {
                let trimmed = input.trim_end().len();
                input.truncate(trimmed);
                while input.chars().last().is_some_and(|ch| !ch.is_whitespace()) {
                    input.pop();
                }
                return true;
            }
            _ => return false,
        }
    }
    match key.code {
        KeyCode::Backspace => {
            input.pop();
            true
        }
        KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::ALT) => {
            input.push(ch);
            true
        }
        _ => false,
    }
}

impl App {
    /// Handles one key press, routing through modals, filter editing, global keys and section keys.
    pub(in crate::tui) fn on_key(&mut self, key: KeyEvent) {
        if self.handle_ctrl_key(key) || self.handle_modal_key(key) {
            return;
        }
        if self.filter.editing {
            self.on_filter_key(key);
            return;
        }
        if self.busy()
            && matches!(key.code, KeyCode::Esc | KeyCode::Char('c'))
            && self.cancel_current_operation()
        {
            return;
        }
        if self.handle_global_key(key) {
            return;
        }
        self.on_section_key(key);
    }

    /// Handles Control-modified shortcuts (`Ctrl+C`, `Ctrl+K`, `Ctrl+R`).
    fn handle_ctrl_key(&mut self, key: KeyEvent) -> bool {
        if !key.modifiers.contains(KeyModifiers::CONTROL) {
            return false;
        }
        match key.code {
            KeyCode::Char('c' | 'C') => {
                self.request_quit();
                true
            }
            KeyCode::Char('k' | 'K') if !self.has_modal_open() => {
                self.start_filter();
                true
            }
            KeyCode::Char('r' | 'R') if !self.has_modal_open() => {
                self.refresh_current_section();
                true
            }
            _ => false,
        }
    }

    /// Routes key presses to the topmost open modal, strictly matching `ui::draw` Z-order.
    fn handle_modal_key(&mut self, key: KeyEvent) -> bool {
        if self.confirm.is_some() {
            self.on_confirm_key(key);
        } else if self.aur.picker.is_some() {
            self.on_aur_picker_key(key);
        } else if self.uninstall_modal.is_some() {
            self.on_uninstall_modal_key(key);
        } else if self.learn.is_some() {
            self.on_learn_key(key);
        } else if self.self_update.modal.is_some() {
            self.on_self_update_key(key);
        } else if self.settings_modal.is_some() {
            self.on_settings_key(key);
        } else if self.startup_delete_modal.is_some() {
            self.on_startup_delete_modal_key(key);
        } else if self.skip_modal.is_some() {
            self.on_skip_modal_key(key);
        } else if self.provider_filter_modal.is_some() {
            self.on_provider_filter_key(key);
        } else if self.maintenance_paths_modal.is_some() {
            self.on_maintenance_paths_key(key);
        } else if self.doctor_modal.is_some() {
            self.on_doctor_modal_key(key);
        } else if self.quarantine_modal.is_some() {
            self.on_quarantine_key(key);
        } else if self.detail.is_some() {
            self.on_detail_key(key);
        } else {
            return false;
        }
        true
    }

    /// Handles global navigation, modal toggles, banner actions and list movement keys.
    fn handle_global_key(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Char('q') => self.request_quit(),
            KeyCode::Char('?') => self.open_help_overlay(),
            KeyCode::Char('L') => self.open_log_overlay(),
            KeyCode::Char('d') => self.open_doctor(),
            KeyCode::Char('s') => self.open_settings(),
            KeyCode::Char('U') => self.open_self_update_modal(),
            KeyCode::Char('z') => self.open_quarantine_modal(),
            KeyCode::Char('I') => self.inspector.visible = !self.inspector.visible,
            KeyCode::Char('c') if !self.blockers.is_empty() => self.close_blockers_and_retry(),
            KeyCode::Char('R') if !self.failed_updates.is_empty() => self.retry_failed_updates(),
            KeyCode::Char(character @ '1'..='6') => {
                if let Some(number) = character.to_digit(10)
                    && let Some(section) = Section::from_number(number as usize)
                {
                    self.switch_section(section);
                }
            }
            KeyCode::Tab => self.switch_section(self.section.next()),
            KeyCode::BackTab => self.switch_section(self.section.previous()),
            KeyCode::Esc => self.clear_active_filters(),
            KeyCode::Up | KeyCode::Char('k') => self.move_cursor(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_cursor(1),
            KeyCode::Char('K') => {
                self.inspector.scroll = self.inspector.scroll.saturating_sub(2);
            }
            KeyCode::Char('J') => {
                self.inspector.scroll = self
                    .inspector
                    .scroll
                    .saturating_add(2)
                    .min(self.inspector.max_scroll);
            }
            KeyCode::PageUp => self.move_cursor(-10),
            KeyCode::PageDown => self.move_cursor(10),
            KeyCode::Home => self.set_cursor(0),
            KeyCode::End | KeyCode::Char('G') => {
                let last = self.visible_len().saturating_sub(1);
                self.set_cursor(last);
            }
            KeyCode::Char(' ') => self.toggle_current(),
            KeyCode::Char('a') => self.toggle_all_visible(),
            KeyCode::Char('/') => self.start_filter(),
            KeyCode::Char('r') => self.refresh_current_section(),
            _ => return false,
        }
        true
    }

    /// Switches to another section while preserving the shared provider filter.
    pub(super) fn switch_section(&mut self, section: Section) {
        self.section = section;
        self.filter.text.clear();
        self.filter.editing = false;
        self.inspector.scroll = 0;
        self.reload_section_if_needed();
        self.clamp_cursor();
        self.request_preflight_for_current();
    }

    /// Requests quitting; cancels read-only checks cleanly, waits for mutating ops.
    fn request_quit(&mut self) {
        if self.phase == Phase::Checking || self.phase == Phase::Planning {
            if let Some(ctx) = &self.check_context {
                ctx.cancel();
            }
            self.quit = true;
        } else if self.mutating_busy() {
            self.set_status(
                "wait for the current operation to finish before quitting (Esc cancels)",
            );
        } else {
            self.quit = true;
        }
    }

    fn clear_active_filters(&mut self) {
        if !self.filter.text.is_empty() {
            self.filter.text.clear();
            self.clamp_cursor();
        } else if !self.provider_filters.is_empty() {
            self.provider_filters.clear();
            self.save_view_preferences();
            self.clamp_cursor();
        }
    }
}
