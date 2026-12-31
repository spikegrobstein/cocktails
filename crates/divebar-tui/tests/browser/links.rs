//! Link focus starts empty, wraps, reveals itself, and follows typed destinations.

use super::*;
use divebar_tui::LinkTarget;

/// Open a deterministic recipe in a full-screen view.
fn recipe_app() -> App {
    let mut app = app();
    key(&mut app, KeyCode::Char('2'));
    search(&mut app, "negroni");
    key(&mut app, KeyCode::Enter);
    app
}

/// The first movement selects an endpoint; repeated movement never deselects.
#[test]
fn links_wrap_without_an_empty_stop() {
    let mut app = recipe_app();
    assert_eq!(app.focused_link(), None);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.focused_link(), None);

    key(&mut app, KeyCode::Down);
    let first = app.focused_link().unwrap();
    assert_eq!(first, LinkTarget::Ingredient("gin".into()));
    key(&mut app, KeyCode::Up);
    let last = app.focused_link().unwrap();
    assert!(matches!(last, LinkTarget::Recipe(_)));
    key(&mut app, KeyCode::Tab);
    assert_eq!(app.focused_link(), Some(first));
    key(&mut app, KeyCode::BackTab);
    assert_eq!(app.focused_link(), Some(last));

    for _ in 0..30 {
        key(&mut app, KeyCode::Down);
        assert!(app.focused_link().is_some());
    }

    let mut app = recipe_app();
    app.handle_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::SHIFT));
    assert!(matches!(app.focused_link(), Some(LinkTarget::Recipe(_))));
}

/// Internal links preserve the old recipe's focus and open ingredients without changing lists.
#[test]
fn ingredient_links_and_saved_focus() {
    let mut app = recipe_app();
    key(&mut app, KeyCode::Tab);
    key(&mut app, KeyCode::Enter);
    assert!(app.modal_recipe().is_none());
    assert_eq!(app.modal_ingredient().unwrap().id, "gin");
    assert_eq!(app.focused_link(), None);
    assert!(screen(&mut app, 100, 20).contains("Gin · Esc to close"));

    key(&mut app, KeyCode::Char('{'));
    assert_eq!(app.modal_recipe().unwrap().id, "negroni");
    assert_eq!(
        app.focused_link(),
        Some(LinkTarget::Ingredient("gin".into()))
    );
    key(&mut app, KeyCode::Char('}'));
    assert_eq!(app.modal_ingredient().unwrap().id, "gin");
    key(&mut app, KeyCode::Down);
    assert_eq!(app.focused_link(), None); // Gin has no outgoing definition links.
}

/// Catalog IDs remain navigation keys, never extra labels in previews, modals, or recents.
#[test]
fn rendered_details_use_names_without_ids() {
    let mut app = app();
    ingredient(&mut app, "sweet-vermouth");
    let preview = screen(&mut app, 200, 100);
    assert!(preview.contains("Sweet vermouth"));
    assert!(!preview.contains("ID:"));

    key(&mut app, KeyCode::Char('2'));
    search(&mut app, "Negroni");
    let preview = screen(&mut app, 200, 100);
    assert!(preview.contains("Boulevardier") && preview.contains("Gin Sipper"));
    assert!(!preview.contains("ID:"));
    assert!(!preview.contains("[boulevardier]") && !preview.contains("[gin-sipper]"));

    key(&mut app, KeyCode::Enter);
    let recipe = screen(&mut app, 200, 100);
    assert!(recipe.contains("Negroni · Esc to close"));
    assert!(!recipe.contains("ID:") && !recipe.contains("[negroni]"));

    key(&mut app, KeyCode::Tab);
    assert_eq!(
        app.focused_link(),
        Some(LinkTarget::Ingredient("gin".into()))
    );
    key(&mut app, KeyCode::Enter);
    let ingredient = screen(&mut app, 200, 100);
    assert!(ingredient.contains("Gin · Esc to close"));
    assert!(!ingredient.contains("ID:") && !ingredient.contains("[gin]"));

    key(&mut app, KeyCode::Char('H'));
    let recent = screen(&mut app, 200, 100);
    assert!(recent.contains("Recently viewed"));
    assert!(!recent.contains("ID:") && !recent.contains("[negroni]"));
}

/// Only shifted brackets/braces navigate; old bindings and plain brackets do not.
#[test]
fn shifted_bracket_history_bindings() {
    let mut app = recipe_app();
    key(&mut app, KeyCode::Tab);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.modal_ingredient().unwrap().id, "gin");

    for event in [
        KeyEvent::new(KeyCode::Char('['), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char(']'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char('['), KeyModifiers::CONTROL),
        KeyEvent::new(KeyCode::Char(']'), KeyModifiers::CONTROL),
        KeyEvent::new(KeyCode::Left, KeyModifiers::CONTROL),
        KeyEvent::new(KeyCode::Right, KeyModifiers::CONTROL),
        KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL),
        KeyEvent::new(KeyCode::Char('l'), KeyModifiers::CONTROL),
        KeyEvent::new(KeyCode::Char('{'), KeyModifiers::ALT),
    ] {
        app.handle_key(event);
        assert_eq!(app.modal_ingredient().unwrap().id, "gin", "{event:?}");
    }

    let mut release = KeyEvent::new(KeyCode::Char('{'), KeyModifiers::SHIFT);
    release.kind = KeyEventKind::Release;
    app.handle_key(release);
    assert_eq!(app.modal_ingredient().unwrap().id, "gin");
    app.handle_key(KeyEvent::new(KeyCode::Char('{'), KeyModifiers::SHIFT));
    assert_eq!(app.modal_recipe().unwrap().id, "negroni");
    app.handle_key(KeyEvent::new(KeyCode::Char('}'), KeyModifiers::SHIFT));
    assert_eq!(app.modal_ingredient().unwrap().id, "gin");

    let text = screen(&mut app, 100, 30);
    assert!(text.contains("? Help"));
    assert!(!text.contains("Shift+[/]"));
    key(&mut app, KeyCode::Esc);
    assert!(app.modal_ingredient().is_none() && app.modal_recipe().is_none());
}

/// Following similar recipes participates in back/forward history without moving the list.
#[test]
fn similar_drink_links_have_history() {
    let mut app = recipe_app();
    key(&mut app, KeyCode::Up);
    let Some(LinkTarget::Recipe(id)) = app.focused_link() else {
        panic!("expected similar drink")
    };
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.modal_recipe().unwrap().id, id);
    assert_eq!(app.selected_recipe().unwrap().id, "negroni");
    assert_eq!(app.focused_link(), None);

    key(&mut app, KeyCode::Char('{'));
    assert_eq!(app.modal_recipe().unwrap().id, "negroni");
    assert_eq!(app.focused_link(), Some(LinkTarget::Recipe(id.clone())));
    key(&mut app, KeyCode::Char('}'));
    assert_eq!(app.modal_recipe().unwrap().id, id);
}

/// Tab focuses links in the preview; Escape releases focus without moving the selected row.
#[test]
fn side_panel_focus_and_history_origin() {
    let mut app = app();
    key(&mut app, KeyCode::Char('2'));
    search(&mut app, "negroni");
    assert_eq!(app.focused_link(), None);
    key(&mut app, KeyCode::Tab);
    assert_eq!(
        app.focused_link(),
        Some(LinkTarget::Ingredient("gin".into()))
    );
    key(&mut app, KeyCode::Down);
    assert_eq!(
        app.focused_link(),
        Some(LinkTarget::Ingredient("campari".into()))
    );
    assert_eq!(app.selected_recipe().unwrap().id, "negroni");
    key(&mut app, KeyCode::Esc);
    key(&mut app, KeyCode::Tab);
    key(&mut app, KeyCode::Enter);
    assert!(app.modal_ingredient().is_some());
    key(&mut app, KeyCode::Char('{'));
    assert_eq!(app.modal_recipe().unwrap().id, "negroni");
}

/// Selecting links below the fold reveals and inverts them in both themes and after resize.
#[test]
fn selected_links_are_revealed_and_inverted() {
    for color in [false, true] {
        let mut app = App::new(catalog(), None, color);
        key(&mut app, KeyCode::Char('2'));
        search(&mut app, "negroni");
        key(&mut app, KeyCode::Enter);
        key(&mut app, KeyCode::Up);

        for width in [100, 80] {
            let mut terminal = Terminal::new(TestBackend::new(width, 20)).unwrap();
            terminal.draw(|frame| app.draw(frame)).unwrap();
            assert!(app.scroll_offset() > 0);
            assert!(
                terminal
                    .backend()
                    .buffer()
                    .content
                    .iter()
                    .any(|cell| { cell.modifier.contains(Modifier::REVERSED | Modifier::BOLD) })
            );
        }
    }
}

/// The rendered bullet, spacing, and amount stay plain when the ingredient name is focused.
#[test]
fn focused_ingredient_excludes_bullet_and_amount() {
    for color in [false, true] {
        let theme = if color {
            Theme::default()
        } else {
            Theme::monochrome()
        };
        let mut app = App::new(catalog(), None, color);
        key(&mut app, KeyCode::Char('2'));
        search(&mut app, "Negroni");
        key(&mut app, KeyCode::Enter);
        key(&mut app, KeyCode::Tab);
        let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
        terminal.draw(|frame| app.draw(frame)).unwrap();
        let buffer = terminal.backend().buffer();
        let (x, y) = (0..30)
            .find_map(|y| {
                let text: String = (0..100).map(|x| buffer[(x, y)].symbol()).collect();
                text.find("• 1 oz Gin")
                    .map(|offset| (text[..offset].chars().count() as u16, y))
            })
            .expect("ingredient row is visible");

        for column in x..x + 7 {
            let cell = &buffer[(column, y)];
            assert!(
                !cell
                    .modifier
                    .intersects(Modifier::REVERSED | Modifier::BOLD | Modifier::UNDERLINED)
            );
            assert_eq!(cell.fg, theme.base().fg.unwrap_or(Color::Reset));
        }
        for column in x + 7..x + 10 {
            let cell = &buffer[(column, y)];
            assert!(cell.modifier.contains(Modifier::REVERSED | Modifier::BOLD));
            assert_eq!(cell.fg, theme.link().fg.unwrap_or(Color::Reset));
        }
    }
}

/// Both built-ins drive backgrounds, overlays, and every link through one semantic color.
#[test]
fn theme_roles_apply_to_all_link_types_and_overlays() {
    use divebar_tui::{ColorDepth, Colorscheme};

    for scheme in [Colorscheme::tokyonight(), Colorscheme::catppuccin()] {
        for depth in [
            ColorDepth::Truecolor,
            ColorDepth::Ansi256,
            ColorDepth::Ansi16,
            ColorDepth::Monochrome,
        ] {
            let theme = Theme::new(scheme.clone(), depth);
            let mut app = App::with_theme(catalog(), None, theme.clone());
            key(&mut app, KeyCode::Char('2'));
            search(&mut app, "Negroni");
            key(&mut app, KeyCode::Enter);
            let mut seen = [false; 3];

            for _ in 0..10 {
                key(&mut app, KeyCode::Tab);
                match app.focused_link().unwrap() {
                    LinkTarget::Ingredient(_) => seen[0] = true,
                    LinkTarget::Url(_) => seen[1] = true,
                    LinkTarget::Recipe(_) => seen[2] = true,
                }
                let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
                terminal.draw(|frame| app.draw(frame)).unwrap();
                let buffer = terminal.backend().buffer();
                assert_eq!(buffer[(98, 1)].bg, theme.base().bg.unwrap_or(Color::Reset));
                let focused: Vec<_> = buffer
                    .content
                    .iter()
                    .filter(|cell| cell.modifier.contains(Modifier::REVERSED | Modifier::BOLD))
                    .collect();
                assert!(!focused.is_empty());
                assert!(
                    focused
                        .iter()
                        .all(|cell| cell.fg == theme.link().fg.unwrap_or(Color::Reset))
                );
            }
            assert_eq!(seen, [true; 3]);

            key(&mut app, KeyCode::Char('H'));
            let mut terminal = Terminal::new(TestBackend::new(120, 30)).unwrap();
            terminal.draw(|frame| app.draw(frame)).unwrap();
            assert_eq!(
                terminal.backend().buffer()[(21, 12)].bg,
                theme.base().bg.unwrap_or(Color::Reset)
            );
        }
    }
}

/// Horizontal vim aliases act exactly like arrows without appearing in the footer.
#[test]
fn horizontal_vim_navigation_and_search_text() {
    let mut app = app();
    ingredient(&mut app, "gin");
    key(&mut app, KeyCode::Char('l'));
    assert_eq!(app.mode(), Mode::IngredientRecipes);
    key(&mut app, KeyCode::Char('h'));
    assert_eq!(app.mode(), Mode::Ingredients);

    key(&mut app, KeyCode::Tab);
    key(&mut app, KeyCode::Char('h'));
    key(&mut app, KeyCode::Char('l'));
    assert_eq!(app.mode(), Mode::IngredientRecipes);

    key(&mut app, KeyCode::Char('/'));
    for character in "hl".chars() {
        key(&mut app, KeyCode::Char(character));
    }
    assert_eq!(app.query(), "hl");
    assert_eq!(app.mode(), Mode::IngredientRecipes);
}
