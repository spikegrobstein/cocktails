//! Hiding unused ingredients without changing search, stock, or recipe browsing.

use super::*;

/// The toggle starts on, preserves a surviving selection, and restores omitted rows.
#[test]
fn toggle_preserves_search_sort_and_selection() {
    let mut app = app();
    assert!(app.used_only());
    assert!(!app.visible_ingredients().any(|i| i.id == "simple-syrup"));
    key(&mut app, KeyCode::Char('f'));
    let original: Vec<_> = app.visible_ingredients().map(|i| i.id.clone()).collect();
    assert!(original.iter().any(|id| id == "simple-syrup"));
    assert!(!app.used_only());
    assert!(screen(&mut app, 160, 30).contains("f With drinks"));
    ingredient(&mut app, "gin");
    let query = app.query().to_owned();
    key(&mut app, KeyCode::Char('s'));
    let order = app.sort_order();
    key(&mut app, KeyCode::Char('f'));
    assert!(app.used_only());
    assert_eq!(app.query(), query);
    assert_eq!(app.sort_order(), order);
    assert_eq!(app.selected_ingredient().unwrap().id, "gin");
    search(&mut app, "");
    assert!(!app.visible_ingredients().any(|i| i.id == "simple-syrup"));
    assert!(!app.visible_ingredients().any(|i| i.id == "rye"));
    assert!(screen(&mut app, 120, 30).contains("with drinks only"));
    key(&mut app, KeyCode::Char('f'));
    assert!(!app.used_only());
    assert_eq!(app.visible_ingredients().count(), original.len());
    assert!(!screen(&mut app, 120, 30).contains("with drinks only"));
}

/// A search can become empty when hiding zero-use ingredients; toggling off restores it.
#[test]
fn empty_results_and_empty_catalog_are_safe() {
    let mut app = app();
    search(&mut app, "simple-syrup");
    assert_eq!(app.visible_ingredients().count(), 0);
    assert!(app.selected_ingredient().is_none());
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.mode(), Mode::Ingredients);
    key(&mut app, KeyCode::Char('f'));
    assert_eq!(app.query(), "simple-syrup");
    assert_eq!(app.selected_ingredient().unwrap().id, "simple-syrup");

    let mut empty = App::new(Catalog::new(vec![], vec![]).unwrap(), None, false);
    assert!(empty.used_only());
    assert_eq!(empty.visible_ingredients().count(), 0);
    screen(&mut empty, 60, 10);
}

/// Counts honor inventory and category expansion as those settings change.
#[test]
fn inventory_and_category_settings_recompute_visibility() {
    let catalog = catalog();
    let inventory = Inventory::from_text("gin\ncampari\nbourbon\n", &catalog).unwrap();
    let mut app = App::new(catalog, Some(inventory), false);
    assert!(app.used_only());
    assert_eq!(
        app.visible_ingredients()
            .map(|i| i.id.as_str())
            .collect::<Vec<_>>(),
        ["gin"]
    );
    key(&mut app, KeyCode::Char('a'));
    assert!(app.visible_ingredients().any(|i| i.id == "bourbon"));
    assert!(!app.visible_ingredients().any(|i| i.id == "whiskey"));
    key(&mut app, KeyCode::Char('c'));
    assert!(app.visible_ingredients().any(|i| i.id == "whiskey"));
    key(&mut app, KeyCode::Char('c'));
    assert!(!app.visible_ingredients().any(|i| i.id == "whiskey"));
    assert!(app.used_only());
}

/// Search text, recipe modes, details, and key repeats must not toggle the ingredient filter.
#[test]
fn toggle_is_context_sensitive_and_press_only() {
    let mut app = app();
    key(&mut app, KeyCode::Char('f'));
    key(&mut app, KeyCode::Char('/'));
    key(&mut app, KeyCode::Char('f'));
    assert_eq!(app.query(), "f");
    assert!(!app.used_only());
    key(&mut app, KeyCode::Esc);
    for kind in [KeyEventKind::Repeat, KeyEventKind::Release] {
        let mut event = KeyEvent::new(KeyCode::Char('f'), KeyModifiers::NONE);
        event.kind = kind;
        app.handle_key(event);
        assert!(!app.used_only());
    }
    ingredient(&mut app, "gin");
    key(&mut app, KeyCode::Tab);
    key(&mut app, KeyCode::Char('f'));
    assert!(!app.used_only());
    key(&mut app, KeyCode::Esc);
    key(&mut app, KeyCode::Char('r'));
    key(&mut app, KeyCode::Char('f'));
    assert!(!app.used_only());
    key(&mut app, KeyCode::Esc);
    key(&mut app, KeyCode::Char('f'));
    key(&mut app, KeyCode::Char('2'));
    let count = app.visible_recipes().count();
    key(&mut app, KeyCode::Char('f'));
    assert!(app.used_only());
    assert_eq!(app.visible_recipes().count(), count);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Char('f'));
    assert!(app.used_only());
    key(&mut app, KeyCode::Esc);
    key(&mut app, KeyCode::Char('1'));
    assert!(app.used_only());
}

/// Explicit recipe alternatives count as associated drinks too.
#[test]
fn explicit_alternatives_are_not_hidden() {
    let catalog = catalog();
    let mut recipes = catalog.recipes().to_vec();
    recipes[0].ingredients[0].alternatives.push("rye".into());
    let catalog = Catalog::new(catalog.ingredients().to_vec(), recipes).unwrap();
    let app = App::new(catalog, None, false);
    assert!(app.used_only());
    assert!(app.visible_ingredients().any(|i| i.id == "rye"));
}
