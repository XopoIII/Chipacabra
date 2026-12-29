use ratatui::crossterm::event::KeyCode;

use super::{key, ready_app, update};

#[test]
fn ignored_provider_forms_collapsed_group_and_is_excluded_from_toggle_all() {
    let mut app = ready_app();
    let mut gem = update("rake", "rake");
    gem.provider = "gem".to_owned();
    app.results.updates.push(gem);

    app.toggle_ignored_provider("gem");
    assert!(app.is_provider_ignored("gem"));
    assert_eq!(app.ignored_update_count(), 1);
    // 3 active updates + collapsed ignored-sources header.
    assert_eq!(app.updates_visible().len(), 4);

    app.on_key(key(KeyCode::Char('a')));
    assert_eq!(app.selected_count(), 3);
    app.on_key(key(KeyCode::Char('a')));
    assert_eq!(app.selected_count(), 0);

    // Explicit expansion still allows updating an ignored row individually.
    app.collapsed_groups.remove("ignored");
    assert_eq!(app.updates_visible().len(), 5);
    app.on_key(key(KeyCode::End));
    app.on_key(key(KeyCode::Char(' ')));
    assert_eq!(app.selected_count(), 1);
    assert_eq!(app.selected_updates()[0].provider, "gem");
}
