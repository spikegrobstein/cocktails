//! Real-layout regression checks for browser paging, wheel routing, and scrollbars.

use super::*;
use crate::{detail_target::DetailTarget, recent_modal::RecentModal};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind};
use divebar::{Catalog, Ingredient, Recipe};
use ratatui::{Terminal, backend::TestBackend};

/// Sixty used ingredients/recipes, long details, and twenty direct retailer links.
fn app() -> App {
    let links = (0..20)
        .map(|n| format!("{{name='Store {n}',url='https://example.com/{n}'}}"))
        .collect::<Vec<_>>()
        .join(",");
    let ingredients: Vec<Ingredient> = (0..60)
        .map(|n| {
            toml::from_str(&format!(
                "id='item-{n}'\nname='Ingredient {n:02}'\nnotes=[{}]\nstore_links=[{links}]",
                (0..80)
                    .map(|line| format!("'Detail line {line} for ingredient {n}.'"))
                    .collect::<Vec<_>>()
                    .join(",")
            ))
            .unwrap()
        })
        .collect();
    let recipes: Vec<Recipe> = (0..60).map(|n| toml::from_str(&format!(
        "id='drink-{n}'\nname='Drink {n:02}'\ningredients=[{{ingredient='item-{n}',amount='1',unit='fl_oz'}}]\ninstructions=['Stir.']\nnotes=[{}]",
        (0..80).map(|line| format!("'Recipe detail line {line}.'")).collect::<Vec<_>>().join(",")
    )).unwrap()).collect();
    App::new(Catalog::new(ingredients, recipes).unwrap(), None, false)
}

/// Draw a complete frame and retain real viewport measurements.
fn draw(app: &mut App, width: u16, height: u16) -> Terminal<TestBackend> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| app.draw(frame)).unwrap();
    terminal
}

/// Apply a normal key press.
fn key(app: &mut App, code: KeyCode) {
    app.handle_key(KeyEvent::new(code, KeyModifiers::NONE));
}

/// Send an unmodified wheel event to a pane's interior.
fn wheel(app: &mut App, region: ScrollRegion, down: bool) -> bool {
    app.handle_mouse(MouseEvent {
        kind: if down {
            MouseEventKind::ScrollDown
        } else {
            MouseEventKind::ScrollUp
        },
        column: region.area.x + 1,
        row: region.area.y + 1,
        modifiers: KeyModifiers::NONE,
    })
}

/// Resolve an exact current pane.
fn region(app: &App, target: ScrollTarget) -> ScrollRegion {
    *app.scroll_regions
        .iter()
        .find(|region| region.target == target)
        .unwrap()
}

/// Lists move by their content height and advance the viewport, not just a fixed ten rows.
#[test]
fn paging_lists_search_and_resizes() {
    let mut app = app();
    draw(&mut app, 120, 20);
    let rows = region(&app, ScrollTarget::Ingredients).rows;
    key(&mut app, KeyCode::PageDown);
    assert_eq!(app.ingredients.state.selected(), Some(rows));
    assert_eq!(app.ingredients.state.offset(), rows);
    key(&mut app, KeyCode::PageUp);
    assert_eq!(app.ingredients.state.selected(), Some(0));
    assert_eq!(app.ingredients.state.offset(), 0);
    key(&mut app, KeyCode::Char('/'));
    draw(&mut app, 120, 12);
    let rows = region(&app, ScrollTarget::Ingredients).rows;
    key(&mut app, KeyCode::PageDown);
    assert_eq!(app.ingredients.state.selected(), Some(rows));
    assert!(app.query().is_empty() && app.is_searching());
    key(&mut app, KeyCode::Esc);
    key(&mut app, KeyCode::Char('2'));
    draw(&mut app, 120, 30);
    let rows = region(&app, ScrollTarget::Recipes(Mode::Recipes)).rows;
    key(&mut app, KeyCode::PageDown);
    assert_eq!(app.recipes.state.selected(), Some(rows));
    assert_eq!(app.recipes.state.offset(), rows);
    for _ in 0..20 {
        key(&mut app, KeyCode::PageDown);
    }
    assert_eq!(app.recipes.state.selected(), Some(59));
    assert_eq!(app.recipes.state.offset(), 60 - rows);
    key(&mut app, KeyCode::Char('1'));
    key(&mut app, KeyCode::Char('r'));
    draw(&mut app, 120, 20);
    key(&mut app, KeyCode::PageDown);
    assert_eq!(app.drill.state.selected(), Some(0));
}

/// Side panels and full-screen modals page by wrapped content height and clamp at both ends.
#[test]
fn detail_paging_and_resize_clamping() {
    let mut app = app();
    key(&mut app, KeyCode::Tab);
    draw(&mut app, 120, 20);
    let pane = *app
        .scroll_regions
        .iter()
        .find(|r| matches!(r.target, ScrollTarget::Details { .. }))
        .unwrap();
    let start = app.scroll_offset();
    key(&mut app, KeyCode::PageDown);
    assert_eq!(
        usize::from(app.scroll_offset()),
        usize::from(start) + pane.rows
    );
    key(&mut app, KeyCode::PageUp);
    assert_eq!(app.scroll_offset(), start);
    app.visit(DetailTarget::Recipe(0));
    draw(&mut app, 60, 15);
    let rows = app.scroll_regions[0].rows;
    key(&mut app, KeyCode::PageDown);
    assert_eq!(usize::from(app.scroll_offset()), rows);
    key(&mut app, KeyCode::End);
    assert_eq!(app.scroll_offset(), app.max_scroll_offset());
    draw(&mut app, 160, 100);
    assert!(app.scroll_offset() <= app.max_scroll_offset());
}

/// Wheel targeting works over unlinked details and list whitespace without activating anything.
#[test]
fn wheel_scrolls_only_the_hovered_pane() {
    let mut app = app();
    draw(&mut app, 120, 20);
    let list = region(&app, ScrollTarget::Ingredients);
    let details = *app
        .scroll_regions
        .iter()
        .find(|r| matches!(r.target, ScrollTarget::Details { .. }))
        .unwrap();
    assert!(wheel(&mut app, details, true));
    assert_eq!(app.scroll_offset(), 3);
    assert_eq!(app.ingredients.state.selected(), Some(0));
    assert!(wheel(&mut app, list, true));
    assert_eq!(app.ingredients.state.selected(), Some(3));
    assert_eq!(app.ingredients.state.offset(), 3);
    assert_eq!(app.scroll_offset(), 0);
    assert!(app.pending_url.is_none());
    assert!(!app.handle_mouse(MouseEvent {
        kind: MouseEventKind::ScrollDown,
        column: 1,
        row: 0,
        modifiers: KeyModifiers::NONE
    }));
    assert!(!app.handle_mouse(MouseEvent {
        kind: MouseEventKind::ScrollDown,
        column: list.area.x + 1,
        row: list.area.y + 1,
        modifiers: KeyModifiers::CONTROL
    }));
    // A new modal rejects wheel events using the underlying, not-yet-redrawn layout.
    app.visit(DetailTarget::Recipe(0));
    assert!(!wheel(&mut app, list, true));
    assert!(!wheel(&mut app, details, true));
    assert_eq!(app.modal.as_ref().unwrap().scroll, 0);
}

/// The pinned ingredient column can be wheeled independently from its recipe scope.
#[test]
fn wheel_on_pinned_ingredients_rebuilds_drill_scope() {
    let mut app = app();
    key(&mut app, KeyCode::Char('r'));
    draw(&mut app, 120, 20);
    let pane = region(&app, ScrollTarget::Ingredients);
    assert!(wheel(&mut app, pane, true));
    assert_eq!(app.ingredients.state.selected(), Some(3));
    assert_eq!(app.visible_recipes().next().unwrap().id, "drink-3");
}

/// Both chooser types support paging and wheel movement with no modal click-through.
#[test]
fn choosers_scroll_without_opening_links_or_pages() {
    let mut app = app();
    app.recent_modal = Some(RecentModal::new(
        (0..60).map(DetailTarget::Ingredient).collect(),
    ));
    draw(&mut app, 120, 30);
    let pane = region(&app, ScrollTarget::Recent);
    key(&mut app, KeyCode::PageDown);
    assert_eq!(
        app.recent_modal.as_ref().unwrap().state.selected(),
        Some(pane.rows)
    );
    assert!(wheel(&mut app, pane, true));
    assert_eq!(
        app.recent_modal.as_ref().unwrap().state.selected(),
        Some(pane.rows + 3)
    );
    assert!(!app.handle_mouse(MouseEvent {
        kind: MouseEventKind::ScrollDown,
        column: 1,
        row: 3,
        modifiers: KeyModifiers::NONE
    }));
    assert!(app.modal.is_none());
    key(&mut app, KeyCode::Esc);
    app.open_shopping();
    draw(&mut app, 120, 30);
    let pane = *app.scroll_regions.first().unwrap();
    key(&mut app, KeyCode::PageDown);
    assert_eq!(
        app.shopping.as_ref().unwrap().state.selected(),
        Some(pane.rows)
    );
    key(&mut app, KeyCode::PageUp);
    assert_eq!(app.shopping.as_ref().unwrap().state.selected(), Some(0));
    assert!(wheel(&mut app, pane, true));
    assert_eq!(app.shopping.as_ref().unwrap().state.selected(), Some(3));
    assert!(app.pending_url.is_none());
}

/// Overflowing panes receive visible scrollbar thumbs without taking text columns.
#[test]
fn scrollbars_are_on_borders_and_hidden_for_fitting_content() {
    let mut app = app();
    let terminal = draw(&mut app, 120, 20);
    for pane in &app.scroll_regions {
        assert!(
            (pane.area.y + 1..pane.area.bottom() - 1)
                .any(|y| terminal.backend().buffer()[(pane.area.right() - 1, y)].symbol() == "█")
        );
    }
    key(&mut app, KeyCode::Char('r'));
    let terminal = draw(&mut app, 120, 20);
    let pane = region(&app, ScrollTarget::Recipes(Mode::IngredientRecipes));
    assert!(
        (pane.area.y + 1..pane.area.bottom() - 1)
            .all(|y| terminal.backend().buffer()[(pane.area.right() - 1, y)].symbol() != "█")
    );
    app.open_shopping();
    let terminal = draw(&mut app, 120, 30);
    let pane = app.scroll_regions[0];
    assert!(
        (pane.area.y + 1..pane.area.bottom() - 1)
            .any(|y| terminal.backend().buffer()[(pane.area.right() - 1, y)].symbol() == "█")
    );
}
