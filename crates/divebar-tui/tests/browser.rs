//! Terminal-independent navigation, live search, sorting, modal, and rendering tests.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use divebar::{Catalog, Ingredient, Inventory, Recipe};
use divebar_tui::{App, Mode, SortOrder, Theme};
use ratatui::{
    Terminal,
    backend::TestBackend,
    style::{Color, Modifier},
};

/// Link focus, internal navigation, and wrapped selection rendering.
#[path = "browser/links.rs"]
mod links;

/// Centered recent-item chooser and its independent navigation semantics.
#[path = "browser/recent.rs"]
mod recent;

/// Context-sensitive ingredient retailer/product chooser behavior.
#[path = "browser/shopping.rs"]
mod shopping;

/// Mouse hit-testing and list/detail activation.
#[path = "browser/mouse.rs"]
mod mouse;

/// Ingredient drink-use visibility toggle and its interaction with other filters.
#[path = "browser/used_filter.rs"]
mod used_filter;

/// History shortcuts preserve viewports and forward branches until a new visit is made.
#[test]
fn recipe_navigation_history() {
    let mut app = app();
    key(&mut app, KeyCode::Char('{'));
    assert!(app.modal_recipe().is_none());
    key(&mut app, KeyCode::Char('2'));
    search(&mut app, "negroni");
    key(&mut app, KeyCode::Enter);
    screen(&mut app, 100, 20);
    key(&mut app, KeyCode::End);
    let saved_scroll = app.scroll_offset();
    assert!(saved_scroll > 0);
    key(&mut app, KeyCode::Esc);

    search(&mut app, "boulevardier");
    key(&mut app, KeyCode::Enter);
    app.handle_key(KeyEvent::new(KeyCode::Char('['), KeyModifiers::SHIFT));
    assert_eq!(app.modal_recipe().unwrap().id, "negroni");
    assert_eq!(app.scroll_offset(), saved_scroll);
    key(&mut app, KeyCode::Char('{'));
    assert_eq!(app.modal_recipe().unwrap().id, "negroni");
    key(&mut app, KeyCode::Char('}'));
    assert_eq!(app.modal_recipe().unwrap().id, "boulevardier");
    app.handle_key(KeyEvent::new(KeyCode::Char(']'), KeyModifiers::SHIFT));
    assert_eq!(app.modal_recipe().unwrap().id, "boulevardier");

    key(&mut app, KeyCode::Char('{'));
    key(&mut app, KeyCode::Esc);
    search(&mut app, "black-russian");
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Char('}'));
    assert_eq!(app.modal_recipe().unwrap().id, "black-russian");

    key(&mut app, KeyCode::Esc);
    key(&mut app, KeyCode::Char('/'));
    key(&mut app, KeyCode::Char('{'));
    assert!(app.is_searching());
    assert!(app.modal_recipe().is_none());
    assert_eq!(app.query(), "black-russian{");
}

/// Check a detail label's rendered cells, not just its unstyled text.
fn assert_detail_style(app: &mut App, label: &str, tone: Color, bold: bool) {
    let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
    terminal.draw(|frame| app.draw(frame)).unwrap();
    let buffer = terminal.backend().buffer();

    // Details occupy the right pane (or the whole screen in a modal).
    let start = if app.modal_recipe().is_some() { 1 } else { 47 };
    for y in 3..38 {
        let row: String = (start..119).map(|x| buffer[(x, y)].symbol()).collect();

        if let Some(offset) = row.find(label) {
            let x = start + row[..offset].chars().count() as u16;
            let cell = &buffer[(x, y)];
            assert_eq!(cell.fg, tone, "{label}");
            assert_eq!(cell.modifier.contains(Modifier::BOLD), bold, "{label}");
            return;
        }
    }

    panic!("detail label {label:?} not visible");
}

/// Ingredient, recipe, and modal details use semantic emphasis in both themes.
#[test]
fn rich_detail_styles_and_monochrome() {
    for color in [false, true] {
        let theme = if color {
            Theme::default()
        } else {
            Theme::monochrome()
        };
        let catalog = catalog();
        let inventory = Inventory::from_text("gin", &catalog).unwrap();
        let mut app = App::new(catalog, Some(inventory), color);
        key(&mut app, KeyCode::Char('a'));
        ingredient(&mut app, "bourbon");

        assert_detail_style(
            &mut app,
            "Bourbon",
            theme.title().fg.unwrap_or(Color::Reset),
            true,
        );
        assert_detail_style(
            &mut app,
            "Categories",
            theme.accent().fg.unwrap_or(Color::Reset),
            true,
        );

        key(&mut app, KeyCode::Char('2'));
        search(&mut app, "gin-sipper");
        key(&mut app, KeyCode::Char('a'));
        assert_detail_style(
            &mut app,
            "Makes one drink",
            theme.muted().fg.unwrap_or(Color::Reset),
            false,
        );
        assert_detail_style(
            &mut app,
            "Inventory: available",
            theme.success().fg.unwrap_or(Color::Reset),
            true,
        );
        assert_detail_style(
            &mut app,
            "Instructions",
            theme.accent().fg.unwrap_or(Color::Reset),
            true,
        );

        key(&mut app, KeyCode::Enter);
        assert_detail_style(
            &mut app,
            "Ingredients",
            theme.accent().fg.unwrap_or(Color::Reset),
            true,
        );
    }
}

/// Construct a small, relationship-rich catalog with long details for scroll tests.
fn catalog() -> Catalog {
    let definitions = [
        "id='gin'\nname='Gin'\naliases=['juniper spirit']",
        "id='campari'\nname='Campari'\nparents=['liqueur']",
        "id='sweet-vermouth'\nname='Sweet vermouth'",
        "id='bourbon'\nname='Bourbon'\nparents=['whiskey']\nsubstitutions=[{ingredient='rye',notes='Spicier variation.'}]",
        "id='rye'\nname='Rye'\nparents=['whiskey']",
        "id='whiskey'\nname='Whiskey'",
        "id='liqueur'\nname='Liqueur'",
        "id='coffee-liqueur'\nname='Coffee liqueur'\nparents=['liqueur']",
        "id='kahlua'\nname='Kahlúa'\naliases=['Kahlua']\nparents=['coffee-liqueur']",
        "id='vodka'\nname='Vodka'",
        "id='simple-syrup'\nname='Simple syrup'\ninstructions=['Mix sugar and water.','Cool and refrigerate.']",
    ];
    let ingredients: Vec<Ingredient> = definitions
        .iter()
        .map(|text| toml::from_str(text).unwrap())
        .collect();
    let specs = [
        (
            "negroni",
            "Negroni",
            vec!["gin", "campari", "sweet-vermouth"],
        ),
        (
            "boulevardier",
            "Boulevardier",
            vec!["bourbon", "campari", "sweet-vermouth"],
        ),
        (
            "black-russian",
            "Black Russian",
            vec!["vodka", "coffee-liqueur"],
        ),
        ("gin-sipper", "Gin Sipper", vec!["gin"]),
        (
            "coffee-old-fashioned",
            "Coffee Old Fashioned",
            vec!["bourbon", "coffee-liqueur"],
        ),
    ];
    let recipes = specs.into_iter().map(|(id, name, ids)| {
        let requirements: Vec<_> = ids.iter().map(|ingredient| {
            format!("{{ingredient={ingredient:?}, amount='1', unit='fl_oz'}}")
        }).collect();

        let mut recipe: Recipe = toml::from_str(&format!(
            "id={id:?}\nname={name:?}\ningredients=[{}]\ninstructions=['Stir with ice.','Strain into a glass.']\nsources=['https://example.com/reference']",
            requirements.join(",")
        )).unwrap();

        recipe.notes = (0..25).map(|index| format!(
            "Long detail note {index}: keep the complete preparation and provenance visible while scrolling."
        )).collect();

        recipe
    }).collect();

    Catalog::new(ingredients, recipes).unwrap()
}

/// Build the default browser without inventory filtering.
fn app() -> App {
    App::new(catalog(), None, false)
}

/// Apply an ordinary press event.
fn key(app: &mut App, code: KeyCode) {
    app.handle_key(KeyEvent::new(code, KeyModifiers::NONE));
}

/// Replace the active query through real search keys and commit it.
fn search(app: &mut App, query: &str) {
    key(app, KeyCode::Char('/'));
    app.handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));

    for character in query.chars() {
        key(app, KeyCode::Char(character));
    }

    key(app, KeyCode::Enter);
}

/// Select a specific ingredient among the fuzzy result rows without mutating internals.
fn ingredient(app: &mut App, id: &str) {
    search(app, id);

    for _ in 0..app.visible_ingredients().count() {
        if app
            .selected_ingredient()
            .is_some_and(|ingredient| ingredient.id == id)
        {
            return;
        }

        key(app, KeyCode::Down);
    }

    panic!("ingredient {id} not found");
}

/// Render into a Ratatui test buffer and return its visible cells as text.
fn screen(app: &mut App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();

    terminal.draw(|frame| app.draw(frame)).unwrap();

    let buffer = terminal.backend().buffer();

    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Default layout selects an ingredient and always shows mode/key hints.
#[test]
fn initial_ingredient_layout() {
    let mut app = app();
    let text = screen(&mut app, 120, 30);

    assert_eq!(app.mode(), Mode::Ingredients);
    assert!(app.selected_ingredient().is_some());
    assert!(text.contains("Ingredient details") && text.contains("Drinks:"));
    assert!(!text.contains("exact uses") && !text.contains("including subtypes"));
    assert!(text.contains("1 Ingredients") && text.contains("2 Recipes"));
    assert!(text.lines().last().unwrap().contains("Quit"));
}

/// Panel titles omit focus state and numeric scroll offsets even while scrolling.
#[test]
fn panel_titles_keep_navigation_indicators_out_of_text() {
    let mut app = app();
    key(&mut app, KeyCode::Char('2'));
    let text = screen(&mut app, 100, 20);
    assert!(text.contains("Recipe details"));
    assert!(!text.contains("focused") && !text.contains("0/0"));
    key(&mut app, KeyCode::Enter);
    let text = screen(&mut app, 100, 20);
    assert!(!text.lines().next().unwrap().contains('/'));
    key(&mut app, KeyCode::PageDown);
    assert!(app.scroll_offset() > 0);
    let text = screen(&mut app, 100, 20);
    assert!(!text.lines().next().unwrap().contains('/'));
}

/// Tabs retain numbered labels, have distinct surfaces, and switch by mouse without clearing state.
#[test]
fn numbered_tabs_have_active_and_inactive_styles() {
    use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};

    for depth in [
        divebar_tui::ColorDepth::Truecolor,
        divebar_tui::ColorDepth::Ansi256,
        divebar_tui::ColorDepth::Ansi16,
        divebar_tui::ColorDepth::Monochrome,
    ] {
        let theme = Theme::new(divebar_tui::Colorscheme::tokyonight(), depth);
        let mut app = App::with_theme(catalog(), None, theme.clone());
        let mut terminal = Terminal::new(TestBackend::new(120, 30)).unwrap();
        terminal.draw(|frame| app.draw(frame)).unwrap();
        let buffer = terminal.backend().buffer();
        assert_cell_style(&buffer[(12, 0)], theme.chrome().patch(theme.tab(true)));
        assert_cell_style(&buffer[(28, 0)], theme.chrome().patch(theme.tab(false)));
        if depth == divebar_tui::ColorDepth::Monochrome {
            assert_eq!(buffer[(0, 0)].bg, Color::Reset);
            assert!(buffer[(12, 0)].modifier.contains(Modifier::REVERSED));
        } else {
            assert_eq!(buffer[(0, 0)].bg, Color::Black);
            assert_eq!(buffer[(100, 0)].bg, Color::Black);
            assert_ne!(buffer[(12, 0)].bg, buffer[(28, 0)].bg);
        }
        assert!(app.handle_mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: 28,
            row: 0,
            modifiers: KeyModifiers::NONE
        }));
        assert_eq!(app.mode(), Mode::Recipes);
        terminal.draw(|frame| app.draw(frame)).unwrap();
        assert_cell_style(
            &terminal.backend().buffer()[(28, 0)],
            theme.chrome().patch(theme.tab(true)),
        );
        key(&mut app, KeyCode::Char('1'));
        key(&mut app, KeyCode::Char('r'));
        terminal.draw(|frame| app.draw(frame)).unwrap();
        assert_cell_style(
            &terminal.backend().buffer()[(12, 0)],
            theme.chrome().patch(theme.tab(true)),
        );
    }
}

/// Compare resolved cell colors and emphasis with a semantic style's unset-color defaults.
fn assert_cell_style(cell: &ratatui::buffer::Cell, style: ratatui::style::Style) {
    assert_eq!(cell.fg, style.fg.unwrap_or(Color::Reset));
    assert_eq!(cell.bg, style.bg.unwrap_or(Color::Reset));
    assert_eq!(cell.modifier, style.add_modifier);
}

/// The footer is centered on each row and never separates a key from its action.
#[test]
fn centered_legend_keeps_whole_hints() {
    let mut app = app();

    for width in [80, 100, 120, 200] {
        let text = screen(&mut app, width, 30);
        let rows: Vec<_> = text.lines().collect();
        let footer = &rows[28..];

        assert!(footer.iter().any(|row| row.contains("? Help")), "{width}");
        assert!(!footer.iter().any(|row| row.contains("Subtypes")
            || row.contains("Recent")
            || row.contains("Reverse")));
        assert!(footer[1].contains("q Quit"));

        for row in footer.iter().filter(|row| row.contains(" · ")) {
            let left = row.chars().take_while(|c| *c == ' ').count();
            let right = row.chars().rev().take_while(|c| *c == ' ').count();
            assert!(
                left.abs_diff(right) <= 1,
                "not centered at width {width}: {row:?}"
            );
        }
    }
}

/// Ingredient drill-down uses three panes; modal Escape and pane Escape are distinct.
#[test]
fn ingredient_recipe_modal_and_escape_stack() {
    let mut app = app();

    ingredient(&mut app, "gin");
    key(&mut app, KeyCode::Char('r'));

    assert_eq!(app.mode(), Mode::IngredientRecipes);
    assert_eq!(app.visible_recipes().count(), 2);

    let text = screen(&mut app, 140, 30);

    assert!(text.contains("Recipes for Gin"));
    assert!(!text.contains("pinned") && !text.contains("focused") && !text.contains("0/0"));
    assert!(text.contains("Recipe details"));

    search(&mut app, "negroni");
    key(&mut app, KeyCode::Enter);

    assert_eq!(app.modal_recipe().unwrap().id, "negroni");

    let text = screen(&mut app, 100, 30);

    assert!(text.contains("Esc to close") && text.contains("Instructions"));
    assert!(!text.contains("Recipes for Gin"));

    key(&mut app, KeyCode::Esc);
    assert!(app.modal_recipe().is_none());
    assert_eq!(app.mode(), Mode::IngredientRecipes);

    key(&mut app, KeyCode::Esc);
    assert_eq!(app.mode(), Mode::Ingredients);
    assert_eq!(app.selected_ingredient().unwrap().id, "gin");
}

/// Ingredient Enter/right-arrow and recipe-mode shortcuts provide equivalent navigation.
#[test]
fn mode_shortcuts_and_bounds() {
    let mut app = app();

    ingredient(&mut app, "gin");
    key(&mut app, KeyCode::Right);
    assert_eq!(app.mode(), Mode::IngredientRecipes);

    key(&mut app, KeyCode::Left);
    assert_eq!(app.mode(), Mode::Ingredients);

    key(&mut app, KeyCode::Enter);
    assert_eq!(app.mode(), Mode::IngredientRecipes);

    key(&mut app, KeyCode::Char('2'));
    assert_eq!(app.mode(), Mode::Recipes);

    key(&mut app, KeyCode::Home);
    let first = app.selected_recipe().unwrap().id.clone();
    key(&mut app, KeyCode::Up);
    assert_eq!(app.selected_recipe().unwrap().id, first);

    key(&mut app, KeyCode::End);
    let last = app.selected_recipe().unwrap().id.clone();
    key(&mut app, KeyCode::Down);
    assert_eq!(app.selected_recipe().unwrap().id, last);

    key(&mut app, KeyCode::Char('i'));
    assert_eq!(app.mode(), Mode::Ingredients);

    key(&mut app, KeyCode::Char('b'));
    assert_eq!(app.mode(), Mode::Recipes);
}

/// Search includes aliases/substitutions and does not treat typed shortcut letters as commands.
#[test]
fn live_fuzzy_search_and_shortcut_text() {
    let mut app = app();

    search(&mut app, "juniper");
    assert!(
        app.visible_ingredients()
            .any(|ingredient| ingredient.id == "gin")
    );

    key(&mut app, KeyCode::Char('2'));
    search(&mut app, "Kahlua");
    assert!(
        app.visible_recipes()
            .any(|recipe| recipe.id == "black-russian")
    );

    search(&mut app, "rye");
    assert!(
        app.visible_recipes()
            .any(|recipe| recipe.id == "coffee-old-fashioned")
    );

    key(&mut app, KeyCode::Char('/'));
    app.handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));

    for character in "qS12r".chars() {
        key(&mut app, KeyCode::Char(character));
    }

    assert!(!app.should_quit());
    assert_eq!(app.mode(), Mode::Recipes);
    assert_eq!(app.query(), "qS12r");
    assert!(screen(&mut app, 120, 30).contains("Fuzzy find"));
}

/// Escape restores the previous filter and selected identity, while Enter commits edits.
#[test]
fn search_cancel_and_unicode_editing() {
    let mut app = app();

    ingredient(&mut app, "gin");
    key(&mut app, KeyCode::Char('/'));
    app.handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));
    key(&mut app, KeyCode::Char('ú'));
    key(&mut app, KeyCode::Backspace);

    assert!(app.query().is_empty());

    for character in "Kahlua".chars() {
        key(&mut app, KeyCode::Char(character));
    }
    key(&mut app, KeyCode::Esc);

    assert_eq!(app.query(), "gin");
    assert_eq!(app.selected_ingredient().unwrap().id, "gin");
    assert!(!app.is_searching());

    search(&mut app, "Kahlua");
    assert_eq!(app.query(), "Kahlua");

    key(&mut app, KeyCode::Esc);
    assert!(app.query().is_empty());
}

/// Global and ingredient-specific recipe searches do not leak into each other.
#[test]
fn independent_list_queries() {
    let mut app = app();

    key(&mut app, KeyCode::Char('2'));
    search(&mut app, "black");
    key(&mut app, KeyCode::Char('1'));
    ingredient(&mut app, "gin");
    key(&mut app, KeyCode::Char('r'));
    search(&mut app, "negroni");
    key(&mut app, KeyCode::Esc);
    key(&mut app, KeyCode::Char('2'));

    assert_eq!(app.query(), "black");
    assert_eq!(app.selected_recipe().unwrap().id, "black-russian");
}

/// Both list types sort by meaningful counts, reverse deterministically, and retain selection.
#[test]
fn count_sorting_and_reversal() {
    let catalog = catalog();
    let mut app = App::new(catalog.clone(), None, false);
    let selected = app.selected_ingredient().unwrap().id.clone();

    key(&mut app, KeyCode::Char('s'));

    assert_eq!(app.sort_order(), SortOrder::Count);
    assert_eq!(app.selected_ingredient().unwrap().id, selected);

    let counts: Vec<_> = app
        .visible_ingredients()
        .map(|ingredient| catalog.ingredient_recipe_count(&ingredient.id, None))
        .collect();
    assert!(counts.windows(2).all(|pair| pair[0] >= pair[1]));

    let forward: Vec<_> = app
        .visible_ingredients()
        .map(|ingredient| ingredient.id.clone())
        .collect();
    key(&mut app, KeyCode::Char('S'));
    let backward: Vec<_> = app
        .visible_ingredients()
        .map(|ingredient| ingredient.id.clone())
        .collect();

    assert_eq!(backward, forward.into_iter().rev().collect::<Vec<_>>());
    assert!(app.is_reversed());

    key(&mut app, KeyCode::Char('2'));
    key(&mut app, KeyCode::Char('s'));
    let counts: Vec<_> = app
        .visible_recipes()
        .map(|recipe| recipe.ingredients.len())
        .collect();

    assert!(counts.windows(2).all(|pair| pair[0] >= pair[1]));
    assert!(screen(&mut app, 120, 30).contains("ingredient count"));

    app.handle_key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::SHIFT));
    assert!(app.is_reversed());

    key(&mut app, KeyCode::Char('s'));
    assert_eq!(app.sort_order(), SortOrder::Name);
}

/// Optional subtype expansion updates drill-downs without inventing substitutions.
#[test]
fn ingredient_category_scope() {
    let mut app = app();
    key(&mut app, KeyCode::Char('f'));

    ingredient(&mut app, "whiskey");
    key(&mut app, KeyCode::Char('r'));
    assert_eq!(app.visible_recipes().count(), 0);

    key(&mut app, KeyCode::Esc);
    key(&mut app, KeyCode::Char('c'));
    assert!(app.includes_subtypes());

    key(&mut app, KeyCode::Char('r'));
    assert_eq!(app.visible_recipes().count(), 2);

    key(&mut app, KeyCode::Char('c'));
    assert!(!app.includes_subtypes());
    assert_eq!(app.visible_recipes().count(), 0);
}

/// Inventory is on initially when supplied and can be toggled without changing definitions.
#[test]
fn inventory_filter_toggle() {
    let catalog = catalog();
    let inventory = Inventory::from_text("gin\ncampari\nsweet-vermouth", &catalog).unwrap();
    let mut app = App::new(catalog, Some(inventory), false);

    assert!(app.available_only());
    key(&mut app, KeyCode::Char('2'));
    assert_eq!(app.visible_recipes().count(), 2);

    key(&mut app, KeyCode::Char('a'));
    assert!(!app.available_only());
    assert_eq!(app.visible_recipes().count(), 5);

    key(&mut app, KeyCode::Char('a'));
    assert_eq!(app.visible_recipes().count(), 2);
    assert!(screen(&mut app, 120, 30).contains("? Help"));
}

/// Empty catalogs and no-match searches have safe navigation and visible empty-state guidance.
#[test]
fn empty_lists_are_safe() {
    let mut app = App::new(Catalog::new(vec![], vec![]).unwrap(), None, false);

    for code in [
        KeyCode::Down,
        KeyCode::Up,
        KeyCode::End,
        KeyCode::Char('s'),
        KeyCode::Char('S'),
        KeyCode::Char('r'),
    ] {
        key(&mut app, code);
    }

    assert!(app.selected_ingredient().is_none());
    assert_eq!(app.mode(), Mode::Ingredients);
    assert!(screen(&mut app, 120, 30).contains("No ingredients match"));

    key(&mut app, KeyCode::Char('2'));
    key(&mut app, KeyCode::Enter);

    assert!(app.selected_recipe().is_none() && app.modal_recipe().is_none());
    assert!(screen(&mut app, 120, 30).contains("No recipes match"));

    search(&mut app, "zzzzzz");
    key(&mut app, KeyCode::Down);
    assert_eq!(app.visible_recipes().count(), 0);
}

/// Modal scrolling is bounded, survives resizes, and does not alter the underlying list.
#[test]
fn scrolling_and_resizing_modals() {
    let mut app = app();

    key(&mut app, KeyCode::Char('2'));
    search(&mut app, "negroni");
    key(&mut app, KeyCode::Enter);
    screen(&mut app, 100, 20);

    assert!(app.max_scroll_offset() > 0);

    key(&mut app, KeyCode::PageDown);
    assert!(app.scroll_offset() > 0);

    key(&mut app, KeyCode::End);
    assert_eq!(app.scroll_offset(), app.max_scroll_offset());

    key(&mut app, KeyCode::PageUp);
    assert!(app.scroll_offset() < app.max_scroll_offset());

    let narrow = screen(&mut app, 80, 20);
    assert!(!narrow.contains("Make the window larger"));

    key(&mut app, KeyCode::Home);
    assert_eq!(app.scroll_offset(), 0);

    key(&mut app, KeyCode::Esc);
    assert_eq!(app.selected_recipe().unwrap().id, "negroni");
}

/// Side details scroll and clamp when the viewport changes; tiny layouts never panic.
#[test]
fn side_scrolling_and_small_viewports() {
    let mut app = app();

    key(&mut app, KeyCode::Char('2'));
    key(&mut app, KeyCode::Tab);
    screen(&mut app, 100, 20);
    key(&mut app, KeyCode::PageDown);
    assert!(app.scroll_offset() > 0);

    key(&mut app, KeyCode::PageUp);
    assert_eq!(app.scroll_offset(), 0);

    for (width, height) in [(1, 1), (20, 5), (59, 20), (100, 9)] {
        screen(&mut app, width, height);
    }

    assert!(screen(&mut app, 50, 20).contains("Make the window larger"));
    screen(&mut app, 100, 20);

    key(&mut app, KeyCode::Esc);
    key(&mut app, KeyCode::Char('1'));
    ingredient(&mut app, "gin");
    key(&mut app, KeyCode::Char('r'));
    assert!(!screen(&mut app, 80, 20).contains("Make the window larger"));
    assert!(screen(&mut app, 80, 19).contains("Make the window larger"));
}

/// No-color rendering uses modifiers rather than explicit foreground/background colors.
#[test]
fn no_color_theme_and_release_events() {
    let mut app = app();
    let selected = app.selected_ingredient().unwrap().id.clone();
    let mut release = KeyEvent::new(KeyCode::Down, KeyModifiers::NONE);
    release.kind = KeyEventKind::Release;

    app.handle_key(release);
    assert_eq!(app.selected_ingredient().unwrap().id, selected);

    let mut terminal = Terminal::new(TestBackend::new(120, 30)).unwrap();
    terminal.draw(|frame| app.draw(frame)).unwrap();

    assert!(
        terminal
            .backend()
            .buffer()
            .content
            .iter()
            .all(|cell| { cell.fg == Color::Reset && cell.bg == Color::Reset })
    );
}

/// Quit keys work normally and Ctrl-C remains effective while editing a search.
#[test]
fn quit_shortcuts() {
    let mut app = app();
    key(&mut app, KeyCode::Char('q'));
    assert!(app.should_quit());

    let mut app = App::new(catalog(), None, false);
    key(&mut app, KeyCode::Char('/'));
    app.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
    assert!(app.should_quit());
}

/// True-color theme paths apply actual accents without affecting navigation.
#[test]
fn color_theme_and_repeat_navigation() {
    let mut app = App::new(catalog(), None, true);
    let first = app.selected_ingredient().unwrap().id.clone();
    let mut repeat = KeyEvent::new(KeyCode::Down, KeyModifiers::NONE);
    repeat.kind = KeyEventKind::Repeat;

    app.handle_key(repeat);
    assert_ne!(app.selected_ingredient().unwrap().id, first);

    let mut terminal = Terminal::new(TestBackend::new(120, 30)).unwrap();
    terminal.draw(|frame| app.draw(frame)).unwrap();

    assert!(
        terminal
            .backend()
            .buffer()
            .content
            .iter()
            .any(|cell| Some(cell.fg) == Theme::default().accent().fg)
    );
}

/// Inventory changes that remove a pinned ingredient safely return to ingredient mode.
#[test]
fn filtering_can_remove_the_pinned_ingredient() {
    let catalog = catalog();
    let inventory = Inventory::from_text("gin", &catalog).unwrap();
    let mut app = App::new(catalog, Some(inventory), false);

    key(&mut app, KeyCode::Char('a'));
    ingredient(&mut app, "bourbon");
    key(&mut app, KeyCode::Char('r'));
    key(&mut app, KeyCode::Char('a'));

    assert_eq!(app.mode(), Mode::Ingredients);
    assert!(app.selected_ingredient().is_none());
    assert!(screen(&mut app, 120, 30).contains("No ingredients match"));
}

/// A long search still places its cursor in the field instead of outside the terminal.
#[test]
fn long_search_cursor_stays_inside_viewport() {
    let mut app = app();

    key(&mut app, KeyCode::Char('/'));

    for character in
        "非常に長い検索文字列abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz".chars()
    {
        key(&mut app, KeyCode::Char(character));
    }

    let mut terminal = Terminal::new(TestBackend::new(80, 20)).unwrap();
    terminal.draw(|frame| app.draw(frame)).unwrap();
    let (x, y) = ratatui::backend::Backend::get_cursor_position(terminal.backend_mut())
        .map(|position| (position.x, position.y))
        .unwrap();

    assert!(x < 80 && y < 20);
}
/// Vim movement matches arrow navigation in every list and respects list boundaries.
#[test]
fn vim_list_navigation() {
    let mut app = app();

    for mode in [Mode::Ingredients, Mode::IngredientRecipes, Mode::Recipes] {
        match mode {
            Mode::Ingredients => {}
            Mode::IngredientRecipes => {
                ingredient(&mut app, "gin");
                key(&mut app, KeyCode::Char('r'));
            }
            Mode::Recipes => key(&mut app, KeyCode::Char('2')),
        }

        key(&mut app, KeyCode::Home);
        let first = if mode == Mode::Ingredients {
            app.selected_ingredient().unwrap().id.clone()
        } else {
            app.selected_recipe().unwrap().id.clone()
        };

        key(&mut app, KeyCode::Char('k'));
        key(&mut app, KeyCode::Char('j'));
        let next = if mode == Mode::Ingredients {
            app.selected_ingredient().unwrap().id.clone()
        } else {
            app.selected_recipe().unwrap().id.clone()
        };
        assert_ne!(first, next);

        key(&mut app, KeyCode::Char('k'));
        let previous = if mode == Mode::Ingredients {
            &app.selected_ingredient().unwrap().id
        } else {
            &app.selected_recipe().unwrap().id
        };
        assert_eq!(&first, previous);
    }
}

/// Control movement edits selection, not text; ordinary j/k remain searchable letters.
#[test]
fn vim_search_navigation() {
    let mut app = app();

    for mode in [Mode::Ingredients, Mode::IngredientRecipes, Mode::Recipes] {
        match mode {
            Mode::Ingredients => {}
            Mode::IngredientRecipes => {
                key(&mut app, KeyCode::Esc);
                ingredient(&mut app, "gin");
                key(&mut app, KeyCode::Char('r'));
            }
            Mode::Recipes => {
                key(&mut app, KeyCode::Esc);
                key(&mut app, KeyCode::Char('2'));
            }
        }

        key(&mut app, KeyCode::Home);
        key(&mut app, KeyCode::Char('/'));
        let first = app
            .selected_ingredient()
            .filter(|_| mode == Mode::Ingredients)
            .map(|item| item.id.clone())
            .or_else(|| app.selected_recipe().map(|item| item.id.clone()))
            .unwrap();
        let query = app.query().to_owned();

        app.handle_key(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::CONTROL));
        let next = if mode == Mode::Ingredients {
            &app.selected_ingredient().unwrap().id
        } else {
            &app.selected_recipe().unwrap().id
        };
        assert_ne!(&first, next);
        assert_eq!(app.query(), query);
        assert!(app.is_searching());

        app.handle_key(KeyEvent::new(KeyCode::Char('k'), KeyModifiers::CONTROL));
        let previous = if mode == Mode::Ingredients {
            &app.selected_ingredient().unwrap().id
        } else {
            &app.selected_recipe().unwrap().id
        };
        assert_eq!(&first, previous);
        key(&mut app, KeyCode::Char('j'));
        key(&mut app, KeyCode::Char('k'));
        assert_eq!(app.query(), format!("{query}jk"));
    }
}

/// Modal vim keys cycle links without selecting a different underlying recipe row.
#[test]
fn vim_modal_scrolling() {
    let mut app = app();
    key(&mut app, KeyCode::Char('2'));
    key(&mut app, KeyCode::Enter);
    screen(&mut app, 100, 20);
    let id = app.modal_recipe().unwrap().id.clone();

    key(&mut app, KeyCode::Char('j'));
    assert!(app.focused_link().is_some());
    key(&mut app, KeyCode::Char('k'));
    let last = app.focused_link();
    assert!(matches!(last, Some(divebar_tui::LinkTarget::Recipe(_))));
    key(&mut app, KeyCode::Char('k'));
    assert_ne!(app.focused_link(), last);
    assert_eq!(app.modal_recipe().unwrap().id, id);
}
