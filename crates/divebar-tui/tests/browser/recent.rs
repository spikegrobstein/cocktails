//! Recent visits are unique, session-local, and independent of forward history.

use super::*;
use divebar_tui::LinkTarget;

/// Explicitly visit a recipe and then its first ingredient.
fn two_visits() -> App {
    let mut app = app();
    key(&mut app, KeyCode::Char('2'));
    search(&mut app, "negroni");
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Tab);
    key(&mut app, KeyCode::Enter);
    app
}

/// Shift+H opens a centered overlay; lowercase h is still reserved for navigation.
#[test]
fn recent_modal_key_and_centered_layout() {
    let mut app = two_visits();
    key(&mut app, KeyCode::Char('h'));
    assert!(!app.is_recent_open());
    key(&mut app, KeyCode::Char('H'));
    assert!(app.is_recent_open());
    let text = screen(&mut app, 120, 30);
    let rows: Vec<_> = text.lines().collect();
    let y = rows
        .iter()
        .position(|row| row.contains("Recently viewed"))
        .unwrap();
    let x = rows[y][..rows[y].find('╭').unwrap()].chars().count();
    assert!(
        (10..20).contains(&y),
        "chooser is not vertically centered: {y}"
    );
    assert_eq!(x, 20);
    assert!(text.contains("Ingredient") && text.contains("Negroni"));
    assert!(rows[29].contains("Esc Close"));

    app.handle_key(KeyEvent::new(KeyCode::Char('h'), KeyModifiers::SHIFT));
    assert!(!app.is_recent_open());
    assert_eq!(app.modal_ingredient().unwrap().id, "gin");
}

/// Opening and dismissing recents never discard the forward branch or mutate visits.
#[test]
fn recent_dismissal_preserves_forward_history() {
    let mut app = two_visits();
    app.handle_key(KeyEvent::new(KeyCode::Left, KeyModifiers::CONTROL));
    assert_eq!(app.modal_recipe().unwrap().id, "negroni");
    let before: Vec<_> = app.recent_items().collect();
    assert_eq!(
        before,
        vec![
            LinkTarget::Recipe("negroni".into()),
            LinkTarget::Ingredient("gin".into())
        ]
    );
    key(&mut app, KeyCode::Char('H'));
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.recent_items().collect::<Vec<_>>(), before);
    app.handle_key(KeyEvent::new(KeyCode::Right, KeyModifiers::CONTROL));
    assert_eq!(app.modal_ingredient().unwrap().id, "gin");
}

/// Choosing a recent item navigates normally, updates recency, and keeps items unique.
#[test]
fn reopen_recent_and_wrap_selection() {
    let mut app = two_visits();
    assert_eq!(app.recent_items().count(), 2);
    key(&mut app, KeyCode::Char('H'));
    key(&mut app, KeyCode::Up); // First wraps to last: Negroni.
    key(&mut app, KeyCode::Enter);
    assert!(!app.is_recent_open());
    assert_eq!(app.modal_recipe().unwrap().id, "negroni");
    assert_eq!(app.recent_items().count(), 2);
    assert_eq!(
        app.recent_items().next(),
        Some(LinkTarget::Recipe("negroni".into()))
    );

    key(&mut app, KeyCode::Char('H'));
    key(&mut app, KeyCode::Tab); // Gin.
    key(&mut app, KeyCode::Tab); // Wrap back to Negroni.
    key(&mut app, KeyCode::BackTab); // Gin again.
    key(&mut app, KeyCode::Char('l'));
    assert_eq!(app.modal_ingredient().unwrap().id, "gin");
    app.handle_key(KeyEvent::new(KeyCode::Left, KeyModifiers::CONTROL));
    assert_eq!(app.modal_recipe().unwrap().id, "negroni");
}

/// Empty recent lists are safe, search letters stay text, and resizing never panics.
#[test]
fn empty_recent_and_search_input() {
    let mut app = app();
    assert_eq!(app.recent_items().count(), 0);
    key(&mut app, KeyCode::Down);
    assert_eq!(app.recent_items().count(), 0);
    key(&mut app, KeyCode::Char('H'));
    for code in [
        KeyCode::Down,
        KeyCode::Up,
        KeyCode::Tab,
        KeyCode::BackTab,
        KeyCode::Home,
        KeyCode::End,
        KeyCode::Enter,
    ] {
        key(&mut app, code);
    }
    assert!(app.is_recent_open());
    assert!(screen(&mut app, 120, 30).contains("No recently viewed items yet."));
    for (width, height) in [(1, 1), (20, 5), (60, 10), (120, 30)] {
        screen(&mut app, width, height);
    }
    key(&mut app, KeyCode::Char('h'));
    assert!(!app.is_recent_open());
    key(&mut app, KeyCode::Char('/'));
    key(&mut app, KeyCode::Char('H'));
    assert_eq!(app.query(), "H");
    assert!(!app.is_recent_open());
}
