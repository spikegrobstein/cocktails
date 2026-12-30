//! Ingredient shopping contexts, safe modal navigation, and display behavior.

use super::*;
use divebar::{Catalog, StoreLink};
use divebar_tui::LinkTarget;

/// Fixture with searchable gin, direct-only Campari, and disabled preparation ingredients.
fn app() -> App {
    let catalog = catalog();
    let mut ingredients = catalog.ingredients().to_vec();
    ingredients
        .iter_mut()
        .find(|i| i.id == "gin")
        .unwrap()
        .store_search = true;
    ingredients
        .iter_mut()
        .find(|i| i.id == "campari")
        .unwrap()
        .store_links = vec![StoreLink {
        name: "Campari product".into(),
        url: "https://example.com/campari".into(),
    }];
    App::new(
        Catalog::new(ingredients, catalog.recipes().to_vec()).unwrap(),
        None,
        false,
    )
}

/// The chooser wraps without changing the selected ingredient, filters, or recent history.
#[test]
fn ingredient_store_chooser() {
    let mut app = app();
    ingredient(&mut app, "gin");
    key(&mut app, KeyCode::Char('^'));
    assert!(app.is_shopping_open());
    assert_eq!(app.shopping_ingredient().unwrap().id, "gin");
    assert_eq!(app.shopping_links().len(), 5);
    let text = screen(&mut app, 120, 30);
    for label in [
        "Search BevMo",
        "Search Curiada",
        "Search Total Wine",
        "Search ReserveBar",
        "Search The Liquor Barn",
    ] {
        assert!(text.contains(label));
    }
    assert!(text.contains("Enter Open"));
    key(&mut app, KeyCode::Up);
    assert_eq!(
        app.selected_shopping_link().unwrap().name,
        "Search The Liquor Barn"
    );
    key(&mut app, KeyCode::Tab);
    assert_eq!(app.selected_shopping_link().unwrap().name, "Search BevMo");
    key(&mut app, KeyCode::End);
    key(&mut app, KeyCode::Home);
    assert_eq!(app.selected_shopping_link().unwrap().name, "Search BevMo");
    let mut repeat = KeyEvent::new(KeyCode::Char('^'), KeyModifiers::NONE);
    repeat.kind = KeyEventKind::Repeat;
    app.handle_key(repeat);
    assert!(app.is_shopping_open());
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.selected_ingredient().unwrap().id, "gin");
    assert_eq!(app.query(), "gin");
    assert_eq!(app.recent_items().count(), 0);
}

/// A focused recipe ingredient is the only valid context on a recipe page.
#[test]
fn recipe_ingredient_context_and_escape_stack() {
    let mut app = app();
    key(&mut app, KeyCode::Char('2'));
    search(&mut app, "Negroni");
    key(&mut app, KeyCode::Char('^'));
    assert!(!app.is_shopping_open());
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Char('^'));
    assert!(!app.is_shopping_open());
    key(&mut app, KeyCode::Tab);
    let focused = app.focused_link();
    key(&mut app, KeyCode::Char('^'));
    assert_eq!(app.shopping_ingredient().unwrap().id, "gin");
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.modal_recipe().unwrap().id, "negroni");
    assert_eq!(app.focused_link(), focused);
    key(&mut app, KeyCode::Tab);
    key(&mut app, KeyCode::Char('^'));
    assert_eq!(app.shopping_ingredient().unwrap().id, "campari");
    assert_eq!(app.shopping_links().len(), 1);
    assert_eq!(
        app.selected_shopping_link().unwrap().name,
        "Campari product"
    );
    key(&mut app, KeyCode::Char('h'));
    key(&mut app, KeyCode::Up); // Back to Gin.
    key(&mut app, KeyCode::Enter); // Ingredient page.
    key(&mut app, KeyCode::Char('^'));
    assert_eq!(app.shopping_ingredient().unwrap().id, "gin");
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.modal_ingredient().unwrap().id, "gin");
}

/// Side-panel focus works too; caret remains ordinary text while searching.
#[test]
fn preview_focus_and_search_text() {
    let mut app = app();
    key(&mut app, KeyCode::Char('2'));
    search(&mut app, "Negroni");
    key(&mut app, KeyCode::Tab);
    assert_eq!(
        app.focused_link(),
        Some(LinkTarget::Ingredient("gin".into()))
    );
    key(&mut app, KeyCode::Char('^'));
    assert!(app.is_shopping_open());
    key(&mut app, KeyCode::Char('H'));
    assert!(!app.is_shopping_open() && app.is_recent_open());
    key(&mut app, KeyCode::Esc);
    key(&mut app, KeyCode::Esc); // Release detail focus.
    key(&mut app, KeyCode::Char('/'));
    key(&mut app, KeyCode::Char('^'));
    assert_eq!(app.query(), "Negroni^");
    assert!(!app.is_shopping_open());
}

/// Disabled/empty ingredients are explained, and small/resized menus stay safe.
#[test]
fn disabled_store_search_and_empty_catalog() {
    let mut app = app();
    key(&mut app, KeyCode::Char('f'));
    ingredient(&mut app, "simple-syrup");
    key(&mut app, KeyCode::Char('^'));
    assert!(app.shopping_links().is_empty());
    assert!(screen(&mut app, 120, 30).contains("Store searching is disabled"));
    for code in [
        KeyCode::Up,
        KeyCode::Down,
        KeyCode::Home,
        KeyCode::End,
        KeyCode::Tab,
        KeyCode::Enter,
    ] {
        key(&mut app, code);
    }
    assert!(app.selected_shopping_link().is_none());
    for (width, height) in [(1, 1), (20, 5), (60, 10), (120, 30)] {
        screen(&mut app, width, height);
    }
    key(&mut app, KeyCode::Esc);
    let mut empty = App::new(Catalog::new(vec![], vec![]).unwrap(), None, false);
    key(&mut empty, KeyCode::Char('^'));
    assert!(!empty.is_shopping_open());
}
