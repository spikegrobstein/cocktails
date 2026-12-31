//! Mouse clicks target visible rows, not headers, borders, or items hidden by overlays.

use super::*;
use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};

/// Press the left mouse button at a terminal coordinate.
fn click(app: &mut App, x: u16, y: u16) -> bool {
    app.handle_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    })
}

/// Locate a display name inside a column, accounting for character boundaries.
fn position(text: &str, label: &str, left: usize, right: usize) -> Option<(u16, u16)> {
    text.lines().enumerate().find_map(|(y, line)| {
        let column: String = line.chars().skip(left).take(right - left).collect();
        column
            .find(label)
            .map(|offset| ((left + column[..offset].chars().count()) as u16, y as u16))
    })
}

/// Clicking ingredient/recipe rows selects them and leaves the normal two-pane layout.
#[test]
fn click_ingredient_and_recipe_rows() {
    let mut app = app();
    screen(&mut app, 120, 30);
    let expected = app.visible_ingredients().nth(1).unwrap().id.clone();
    assert!(click(&mut app, 5, 5));
    assert_eq!(app.selected_ingredient().unwrap().id, expected);
    assert_eq!(app.mode(), Mode::Ingredients);
    assert!(!click(&mut app, 0, 5));
    assert!(!click(&mut app, 5, 3));

    key(&mut app, KeyCode::Char('2'));
    screen(&mut app, 120, 30);
    let expected = app.visible_recipes().nth(1).unwrap().id.clone();
    assert!(click(&mut app, 5, 5));
    assert_eq!(app.selected_recipe().unwrap().id, expected);
    assert!(app.modal_recipe().is_none());
}

/// A scrolled table's first screen row maps to its catalog item, not absolute row zero.
#[test]
fn mouse_respects_scrolled_list_offsets() {
    let catalog = catalog();
    let mut ingredients = catalog.ingredients().to_vec();
    let mut recipes = catalog.recipes().to_vec();
    for index in 0..30 {
        let mut ingredient = ingredients[0].clone();
        ingredient.id = format!("extra-{index}");
        ingredient.name = format!("Extra {index:02}");
        ingredient.aliases.clear();
        let mut recipe = recipes[0].clone();
        recipe.id = format!("extra-{index}");
        recipe.name = format!("Extra {index:02}");
        recipe.ingredients[0].ingredient = ingredient.id.clone();
        ingredients.push(ingredient);
        recipes.push(recipe);
    }
    let mut app = App::new(Catalog::new(ingredients, recipes).unwrap(), None, false);
    key(&mut app, KeyCode::End);
    let text = screen(&mut app, 120, 20);
    let (id, x, y) = app
        .visible_ingredients()
        .filter_map(|ingredient| {
            position(&text, &ingredient.name, 1, 44).map(|(x, y)| (ingredient.id.clone(), x, y))
        })
        .min_by_key(|(_, _, y)| *y)
        .unwrap();
    assert_ne!(id, app.visible_ingredients().next().unwrap().id);
    assert!(click(&mut app, x, y));
    assert_eq!(app.selected_ingredient().unwrap().id, id);
}

/// Clicking a pinned ingredient refreshes the recipe scope and clears its old query.
#[test]
fn click_pinned_ingredient_refreshes_drill_down() {
    let mut app = app();
    ingredient(&mut app, "gin");
    key(&mut app, KeyCode::Esc);
    key(&mut app, KeyCode::Char('r'));
    search(&mut app, "Negroni");
    let text = screen(&mut app, 140, 30);
    let (x, y) = position(&text, "Bourbon", 1, 35).unwrap();
    assert!(click(&mut app, x, y));
    assert_eq!(app.mode(), Mode::IngredientRecipes);
    assert_eq!(app.selected_ingredient().unwrap().id, "bourbon");
    assert!(app.query().is_empty());
    assert_eq!(app.visible_recipes().count(), 2);
}

/// Stale maps cannot click through overlays; motion, releases and modified clicks do nothing.
#[test]
fn mouse_ignores_non_clicks_and_overlay_backgrounds() {
    let mut app = app();
    screen(&mut app, 120, 30);
    for kind in [
        MouseEventKind::Moved,
        MouseEventKind::Up(MouseButton::Left),
        MouseEventKind::Down(MouseButton::Right),
        MouseEventKind::Drag(MouseButton::Left),
    ] {
        assert!(!app.handle_mouse(MouseEvent {
            kind,
            column: 5,
            row: 5,
            modifiers: KeyModifiers::NONE
        }));
    }
    assert!(!app.handle_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: 5,
        row: 5,
        modifiers: KeyModifiers::SHIFT
    }));
    key(&mut app, KeyCode::Char('H'));
    assert!(!click(&mut app, 5, 5));
    screen(&mut app, 120, 30);
    assert!(!click(&mut app, 5, 5));
    key(&mut app, KeyCode::Esc);
    key(&mut app, KeyCode::Char('2'));
    screen(&mut app, 120, 30);
    key(&mut app, KeyCode::Enter);
    assert!(!click(&mut app, 5, 5));
}

/// Clicks activate only linked names, in both the preview and full-screen recipe.
#[test]
fn click_detail_links_and_preserve_history() {
    let mut app = app();
    key(&mut app, KeyCode::Char('2'));
    search(&mut app, "Negroni");
    let text = screen(&mut app, 120, 40);
    let (x, y) = position(&text, "Gin", 47, 119).unwrap();
    assert!(!click(&mut app, x - 2, y)); // Quantity/spacing is not a link.
    assert!(click(&mut app, x, y));
    assert_eq!(app.modal_ingredient().unwrap().id, "gin");
    key(&mut app, KeyCode::Char('{'));
    assert_eq!(app.modal_recipe().unwrap().id, "negroni");
    assert_eq!(
        app.focused_link(),
        Some(divebar_tui::LinkTarget::Ingredient("gin".into()))
    );

    let text = screen(&mut app, 120, 100);
    let (x, y) = position(&text, "Boulevardier", 1, 119).unwrap();
    assert!(click(&mut app, x, y));
    assert_eq!(app.modal_recipe().unwrap().id, "boulevardier");
    assert_eq!(app.selected_recipe().unwrap().id, "negroni");
    key(&mut app, KeyCode::Char('{'));
    assert_eq!(app.modal_recipe().unwrap().id, "negroni");
}

/// Product/search chooser clicks activate links; covered recipe links cannot be clicked through.
#[test]
fn click_shopping_entries() {
    let catalog = catalog();
    let mut ingredients = catalog.ingredients().to_vec();
    ingredients
        .iter_mut()
        .find(|item| item.id == "gin")
        .unwrap()
        .store_search = true;
    let mut app = App::new(
        divebar::Catalog::new(ingredients, catalog.recipes().to_vec()).unwrap(),
        None,
        false,
    );
    ingredient(&mut app, "gin");
    key(&mut app, KeyCode::Char('^'));
    let text = screen(&mut app, 120, 30);
    let (x, y) = position(&text, "Search Curiada", 20, 100).unwrap();
    assert!(click(&mut app, x, y));
    assert_eq!(app.selected_shopping_link().unwrap().name, "Search Curiada");
    assert!(!click(&mut app, 5, 5));
    assert!(app.is_shopping_open());
}

/// Recent-item clicks reopen that exact snapshot entry and dismiss the chooser.
#[test]
fn click_recent_entry() {
    let mut app = app();
    key(&mut app, KeyCode::Char('2'));
    search(&mut app, "Negroni");
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Tab);
    key(&mut app, KeyCode::Enter); // Gin.
    key(&mut app, KeyCode::Char('H'));
    let text = screen(&mut app, 120, 30);
    let (x, y) = position(&text, "Negroni", 20, 100).unwrap();
    assert!(click(&mut app, x, y));
    assert!(!app.is_recent_open());
    assert_eq!(app.modal_recipe().unwrap().id, "negroni");
}
