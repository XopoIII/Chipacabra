//! Mouse event handling using the frame-rendered [`HitMap`].

use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use super::App;
use crate::tui::model::{HitTarget, ModalButtonId, Section, contains};

impl App {
    /// Handles one terminal mouse event (clicks and scroll wheel).
    pub(in crate::tui) fn on_mouse(&mut self, event: MouseEvent) {
        if !self.prefs.mouse_enabled {
            return;
        }
        if self.has_modal_open() {
            let inside_modal = contains(self.hit_map.modal_area, event.column, event.row);
            match event.kind {
                MouseEventKind::ScrollUp if inside_modal => self.scroll_active_modal(KeyCode::Up),
                MouseEventKind::ScrollDown if inside_modal => {
                    self.scroll_active_modal(KeyCode::Down);
                }
                MouseEventKind::Down(MouseButton::Left) if !inside_modal => {
                    self.dismiss_modal_on_outside_click();
                }
                MouseEventKind::Down(MouseButton::Left) if inside_modal => {
                    self.handle_modal_click(event.column, event.row);
                }
                _ => {}
            }
            return;
        }

        match event.kind {
            MouseEventKind::ScrollUp => {
                if contains(self.hit_map.inspector_area, event.column, event.row) {
                    self.inspector.scroll = self.inspector.scroll.saturating_sub(3);
                } else if contains(self.hit_map.list_area, event.column, event.row) {
                    self.move_cursor(-3);
                }
            }
            MouseEventKind::ScrollDown => {
                if contains(self.hit_map.inspector_area, event.column, event.row) {
                    self.inspector.scroll = self
                        .inspector
                        .scroll
                        .saturating_add(3)
                        .min(self.inspector.max_scroll);
                } else if contains(self.hit_map.list_area, event.column, event.row) {
                    self.move_cursor(3);
                }
            }
            MouseEventKind::Down(MouseButton::Left) => {
                let Some(target) = self.hit_map.hit(event.column, event.row).cloned() else {
                    self.filter.editing = false;
                    return;
                };
                if target != HitTarget::Search {
                    self.filter.editing = false;
                }
                self.handle_hit(target);
            }
            _ => {}
        }
    }

    /// Scrolls the topmost open modal (3 lines in text overlays, 1 row in list modals).
    fn scroll_active_modal(&mut self, code: KeyCode) {
        let steps = if self.confirm.is_none()
            && self.aur.picker.is_none()
            && self.uninstall_modal.is_none()
            && self.learn.is_none()
            && self.self_update.modal.is_none()
            && self.settings_modal.is_none()
            && self.startup_delete_modal.is_none()
            && self.skip_modal.is_none()
            && self.provider_filter_modal.is_none()
            && self.maintenance_paths_modal.is_none()
            && self.doctor_modal.is_none()
            && self.quarantine_modal.is_none()
            && self.detail.is_some()
        {
            3
        } else {
            1
        };
        for _ in 0..steps {
            self.on_key(KeyEvent::new(code, KeyModifiers::NONE));
        }
    }

    /// Dispatches clicks on interactive rows, checkboxes and buttons inside an open modal.
    fn handle_modal_click(&mut self, column: u16, row: u16) {
        let Some(target) = self.hit_map.hit(column, row).cloned() else {
            return;
        };
        match target {
            HitTarget::ModalRow(index) => self.dispatch_modal_row(index, false),
            HitTarget::ModalCheck(index) => self.dispatch_modal_row(index, true),
            HitTarget::ModalButton(button) => self.dispatch_modal_button(button),
            _ => {}
        }
    }

    /// Routes a modal row/checkbox click to the topmost open modal (matching Z-order).
    fn dispatch_modal_row(&mut self, index: usize, is_check: bool) {
        if self.confirm.is_some() {
            return;
        }
        if self.aur.picker.is_some() {
            self.on_aur_picker_click_row(index);
        } else if self.uninstall_modal.is_some() {
            self.on_uninstall_click_row(index, is_check);
        } else if self.learn.is_some() {
            self.on_learn_click_row(index);
        } else if self.self_update.modal.is_some() {
            // Self-update uses footer buttons only.
        } else if self.settings_modal.is_some() {
            self.on_settings_click_row(index);
        } else if self.startup_delete_modal.is_some() {
            self.on_startup_delete_check(index);
        } else if self.skip_modal.is_some() {
            self.on_skip_modal_click_row(index);
        } else if self.provider_filter_modal.is_some() {
            self.on_provider_filter_click_row(index);
        } else if self.maintenance_paths_modal.is_some() {
            self.on_maintenance_paths_click_row(index);
        } else if self.doctor_modal.is_some() {
            self.on_doctor_click_row(index);
        } else if self.quarantine_modal.is_some() {
            self.on_quarantine_click_row(index);
        }
    }

    /// Routes a modal footer button click to the topmost open modal (matching Z-order).
    fn dispatch_modal_button(&mut self, button: ModalButtonId) {
        if self.confirm.is_some() {
            self.on_confirm_button(button);
        } else if self.aur.picker.is_some() {
            self.on_aur_picker_button(button);
        } else if self.uninstall_modal.is_some() {
            self.on_uninstall_button(button);
        } else if self.learn.is_some() {
            self.on_learn_button(button);
        } else if self.self_update.modal.is_some() {
            match button {
                ModalButtonId::Confirm => self.trigger_self_update_primary(),
                ModalButtonId::Cancel => self.close_self_update_modal(),
                _ => {}
            }
        } else if self.settings_modal.is_some() {
            self.on_settings_button(button);
        } else if self.startup_delete_modal.is_some() {
            self.on_startup_delete_button(button);
        } else if self.skip_modal.is_some() {
            self.on_skip_modal_button(button);
        } else if self.provider_filter_modal.is_some() {
            self.on_provider_filter_button(button);
        } else if self.maintenance_paths_modal.is_some() {
            self.on_maintenance_paths_button(button);
        } else if self.doctor_modal.is_some() {
            self.on_doctor_button(button);
        } else if self.quarantine_modal.is_some() {
            self.on_quarantine_button(button);
        } else if self.detail.is_some() {
            self.on_detail_button(button);
        }
    }

    /// Closes dismissible overlays when the user clicks outside their popup.
    fn dismiss_modal_on_outside_click(&mut self) {
        if self.confirm.is_some()
            || self.uninstall_modal.is_some()
            || self.startup_delete_modal.is_some()
            || self.self_update_modal_is_busy()
        {
            return;
        }
        if self.has_modal_open() {
            self.on_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        }
    }

    /// Dispatches one left-click [`HitTarget`] in the main workspace.
    fn handle_hit(&mut self, target: HitTarget) {
        match target {
            HitTarget::Nav(section) => self.switch_section(section),
            HitTarget::Undo => self.open_quarantine_modal(),
            HitTarget::Doctor => self.open_doctor(),
            HitTarget::Settings => self.open_settings(),
            HitTarget::SelfUpdate => self.open_self_update_modal(),
            HitTarget::WslProgress => self.open_wsl_progress_overlay(),
            HitTarget::Search => self.start_filter(),
            HitTarget::ProviderFilter => self.open_provider_filter_modal(),
            HitTarget::GroupToggle => self.toggle_group_mode(),
            HitTarget::SortCycle => self.cycle_update_sort(),
            HitTarget::IgnoredIndicator => self.on_ignored_indicator_click(),
            HitTarget::BannerAction => self.trigger_banner_action(),
            HitTarget::StartupSubTab(tab) => {
                if self.section == Section::Startup {
                    self.set_startup_sub_tab(tab);
                }
            }
            HitTarget::StartupAdvanced => self.toggle_startup_advanced(),
            HitTarget::StartupDetailed => self.request_detailed_startup_scan(),
            HitTarget::StartupDelete => self.open_startup_delete_modal(),
            HitTarget::Refresh => self.refresh_current_section(),
            HitTarget::AppsSubTab(tab) => {
                if self.section == Section::Apps {
                    self.set_apps_sub_tab(tab);
                }
            }
            HitTarget::CleanupSubTab(tab) => {
                if self.section == Section::Cleanup {
                    self.cleanup_sub_tab = tab;
                    self.inspector.scroll = 0;
                    self.ensure_maintenance_loaded();
                    self.clamp_cursor();
                }
            }
            HitTarget::Row(index) => {
                self.set_cursor(index);
                if matches!(self.section, Section::Updates | Section::System) {
                    let _ = self.toggle_current_group();
                }
            }
            HitTarget::RowCheck(index) => {
                self.set_cursor(index);
                self.toggle_current();
            }
            HitTarget::PrimaryAction => self.trigger_primary_action(),
            HitTarget::SecondaryAction => self.trigger_secondary_action(),
            HitTarget::TertiaryAction => self.trigger_tertiary_action(),
            HitTarget::ModalRow(_) | HitTarget::ModalCheck(_) | HitTarget::ModalButton(_) => {}
        }
    }
}
