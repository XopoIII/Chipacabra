use ratatui::crossterm::event::KeyCode;

use super::{key, ready_app, update};

#[test]
fn dependency_only_gem_is_excluded_from_toggle_all_but_can_be_selected_explicitly() {
    let mut app = ready_app();
    let mut rack = update("rack", "rack");
    rack.provider = "gem".to_owned();
    rack.app.meta.required_by = vec!["sinatra".to_owned()];
    app.results.updates.push(rack);

    app.on_key(key(KeyCode::Char('a')));
    assert_eq!(app.selected_count(), 3);
    assert!(
        app.selected_updates()
            .iter()
            .all(|update| update.package != "rack")
    );

    app.on_key(key(KeyCode::Char('a')));
    app.on_key(key(KeyCode::End));
    app.on_key(key(KeyCode::Char(' ')));
    assert_eq!(app.selected_count(), 1);
    assert_eq!(app.selected_updates()[0].package, "rack");
}
