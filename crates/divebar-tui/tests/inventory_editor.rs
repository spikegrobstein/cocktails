//! Inventory checkbox transitions, modal isolation, safe saving, and themed rendering.

use std::{fs, path::Path};

use crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use divebar::{Catalog, Inventory, InventoryDraft, StockState};
use divebar_tui::{ColorDepth, Colorscheme, InventoryEditor, InventoryPhase, InventoryView, Theme};
use ratatui::{Terminal, backend::TestBackend, style::Color};

/// Tiny catalog with independent stock, groups, aliases, and store links.
fn catalog() -> Catalog {
    Catalog::new(vec![
        toml::from_str("id='gin'\nname='Gin'\naliases=['juniper']\ninventory_group='booze'\ndescription='Juniper spirit'\nstore_links=[{name='Product',url='https://example.com/gin'}]").unwrap(),
        toml::from_str("id='mint'\nname='Mint'\ndescription='Fresh leaves'").unwrap(),
        toml::from_str("id='vodka'\nname='Vodka'\ninventory_group='booze'\nparents=['gin']").unwrap(),
    ], vec![]).unwrap()
}

/// Construct an editor with a shared monochrome theme.
fn editor(path: &Path, text: &str) -> InventoryEditor {
    let catalog = catalog();
    let draft = InventoryDraft::from_text(text, &catalog).unwrap();
    InventoryEditor::with_theme(catalog, path, draft, Theme::monochrome()).unwrap()
}

/// Send one ordinary key press.
fn key(editor: &mut InventoryEditor, code: KeyCode) {
    editor.handle_key(KeyEvent::new(code, KeyModifiers::NONE));
}

/// Send Unicode text as ordinary key presses.
fn type_text(editor: &mut InventoryEditor, text: &str) {
    for c in text.chars() {
        key(editor, KeyCode::Char(c));
    }
}

/// Replace the current filter and commit it.
fn filter(editor: &mut InventoryEditor, query: &str) {
    key(editor, KeyCode::Char('/'));
    editor.handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));
    type_text(editor, query);
    key(editor, KeyCode::Enter);
}

/// Render all cells to text without needing a real terminal.
fn draw(editor: &mut InventoryEditor, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| editor.draw(frame)).unwrap();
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

/// Opening stock restores explicit active/partial states but not implied categories.
#[test]
fn preload_and_three_state_toggles() {
    let directory = tempfile::tempdir().unwrap();
    let mut editor = editor(&directory.path().join("stock.txt"), "# gin\nvodka\n");
    assert_eq!(editor.visible_ingredients().count(), 3);
    assert_eq!(editor.stock_state("gin"), StockState::Partial);
    assert!(!editor.is_checked("gin"));
    assert!(editor.is_checked("vodka"));
    key(&mut editor, KeyCode::Enter);
    assert!(editor.is_checked("gin"));
    key(&mut editor, KeyCode::Char('-'));
    assert_eq!(editor.stock_state("gin"), StockState::Partial);
    key(&mut editor, KeyCode::Char('-'));
    assert_eq!(editor.stock_state("gin"), StockState::NotInStock);
    key(&mut editor, KeyCode::Char(' '));
    assert!(editor.is_checked("gin"));
    assert_eq!(editor.selected_count(), 2);
}

/// Live filtering keeps hidden stock and supports cancellation/empty results/Unicode.
#[test]
fn search_keeps_hidden_stock_and_rolls_back() {
    let directory = tempfile::tempdir().unwrap();
    let mut editor = editor(&directory.path().join("stock"), "mint\n");
    filter(&mut editor, "juniper");
    assert_eq!(editor.current_ingredient().unwrap().id, "gin");
    key(&mut editor, KeyCode::Char('-'));
    assert!(editor.is_checked("mint"));
    key(&mut editor, KeyCode::Char('/'));
    type_text(&mut editor, "no-match-zzzzzz");
    assert_eq!(editor.visible_ingredients().count(), 0);
    key(&mut editor, KeyCode::Enter);
    key(&mut editor, KeyCode::Enter);
    key(&mut editor, KeyCode::Char('-'));
    assert_eq!(editor.selected_count(), 1);
    filter(&mut editor, "");
    key(&mut editor, KeyCode::End);
    key(&mut editor, KeyCode::Char('/'));
    type_text(&mut editor, "é");
    key(&mut editor, KeyCode::Esc);
    assert_eq!(editor.query(), "");
    assert_eq!(editor.current_ingredient().unwrap().id, "vodka");
    assert_eq!(editor.stock_state("gin"), StockState::Partial);
}

/// All six views combine with search, but stock changes keep the applied membership stable.
#[test]
fn stock_and_group_views() {
    let directory = tempfile::tempdir().unwrap();
    let mut editor = editor(&directory.path().join("stock"), "# gin\nmint\n");
    for (view, ids) in [
        (InventoryView::All, vec!["gin", "mint", "vodka"]),
        (InventoryView::InStock, vec!["mint"]),
        (InventoryView::NotInStock, vec!["vodka"]),
        (InventoryView::Partial, vec!["gin"]),
        (InventoryView::Booze, vec!["gin", "vodka"]),
        (InventoryView::Extras, vec!["mint"]),
    ] {
        editor.set_view(view);
        assert_eq!(
            editor
                .visible_ingredients()
                .map(|i| i.id.as_str())
                .collect::<Vec<_>>(),
            ids
        );
    }
    editor.set_view(InventoryView::Booze);
    filter(&mut editor, "mint");
    assert_eq!(editor.visible_ingredients().count(), 0);
    editor.set_view(InventoryView::Extras);
    assert_eq!(editor.visible_ingredients().count(), 1);
    editor.set_view(InventoryView::InStock);
    key(&mut editor, KeyCode::Enter);
    assert_eq!(editor.visible_ingredients().count(), 1);
    assert_eq!(editor.selected_count(), 0);
    editor.set_view(InventoryView::InStock);
    assert_eq!(editor.visible_ingredients().count(), 0);
    key(&mut editor, KeyCode::Char('f'));
    key(&mut editor, KeyCode::Home);
    key(&mut editor, KeyCode::Down);
    key(&mut editor, KeyCode::Esc);
    assert_eq!(editor.view(), InventoryView::InStock);
    key(&mut editor, KeyCode::Char('f'));
    key(&mut editor, KeyCode::Char('1'));
    assert_eq!(editor.view(), InventoryView::All);
}

/// Editing stock and fuzzy queries cannot evict items until a view is reapplied.
#[test]
fn stock_view_membership_is_a_snapshot() {
    let directory = tempfile::tempdir().unwrap();
    let mut editor = editor(&directory.path().join("stock"), "# gin\nmint\n");
    editor.set_view(InventoryView::NotInStock);
    assert_eq!(editor.current_ingredient().unwrap().id, "vodka");
    key(&mut editor, KeyCode::Enter);
    assert!(editor.is_checked("vodka"));
    assert_eq!(editor.visible_ingredients().count(), 1);
    assert!(draw(&mut editor, 100, 30).contains("[x]"));
    filter(&mut editor, "vodka");
    assert_eq!(editor.current_ingredient().unwrap().id, "vodka");
    key(&mut editor, KeyCode::Char('-'));
    assert_eq!(editor.stock_state("vodka"), StockState::Partial);
    assert_eq!(editor.visible_ingredients().count(), 1);
    key(&mut editor, KeyCode::Char('f'));
    key(&mut editor, KeyCode::Esc);
    assert_eq!(editor.visible_ingredients().count(), 1);
    key(&mut editor, KeyCode::Char('f'));
    key(&mut editor, KeyCode::Enter);
    assert_eq!(editor.view(), InventoryView::NotInStock);
    assert_eq!(editor.visible_ingredients().count(), 0);
    editor.set_view(InventoryView::Partial);
    key(&mut editor, KeyCode::End);
    assert_eq!(editor.current_ingredient().unwrap().id, "vodka");
    key(&mut editor, KeyCode::Char(' '));
    assert!(editor.is_checked("vodka"));
    assert!(
        editor
            .visible_ingredients()
            .any(|ingredient| ingredient.id == "vodka")
    );
}

/// Renaming is cancelable, validates blank input, and retains the whole draft.
#[test]
fn filename_modal_is_non_destructive() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("original");
    let mut editor = editor(&path, "# gin\nmint\n");
    key(&mut editor, KeyCode::Char('r'));
    editor.handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));
    key(&mut editor, KeyCode::Enter);
    assert_eq!(editor.phase(), InventoryPhase::Rename);
    assert!(editor.notice().is_some());
    type_text(&mut editor, "é inventory.txt");
    key(&mut editor, KeyCode::Esc);
    assert_eq!(editor.path(), path);
    key(&mut editor, KeyCode::Char('q'));
    key(&mut editor, KeyCode::Char('r'));
    editor.handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));
    type_text(&mut editor, "é inventory.txt");
    key(&mut editor, KeyCode::Enter);
    assert_eq!(editor.phase(), InventoryPhase::ConfirmSave);
    assert_eq!(editor.path(), Path::new("é inventory.txt"));
    assert!(editor.is_checked("mint"));
    assert_eq!(editor.stock_state("gin"), StockState::Partial);
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
}

/// Save confirmation writes sorted active/partial IDs and preserves ordinary notes.
#[test]
fn saves_partial_and_active_stock_with_notes() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("stock");
    let mut editor = editor(&path, "# personal notes\n# gin\nmint\n");
    key(&mut editor, KeyCode::Esc);
    assert_eq!(editor.phase(), InventoryPhase::ConfirmSave);
    assert!(!path.exists());
    key(&mut editor, KeyCode::Enter);
    assert!(editor.should_quit());
    assert_eq!(editor.saved_path(), Some(path.as_path()));
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "# personal notes\n# gin\nmint\n"
    );
    let inventory = Inventory::from_file(path, &catalog()).unwrap();
    assert!(inventory.has_ingredient("mint"));
    assert!(!inventory.has_ingredient("gin"));
}

/// Existing targets require explicit y; Enter is a safe cancellation.
#[test]
fn overwrite_requires_a_separate_confirmation() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("stock");
    fs::write(&path, "original contents").unwrap();
    let mut editor = editor(&path, "mint\n");
    key(&mut editor, KeyCode::Char('q'));
    key(&mut editor, KeyCode::Enter);
    assert_eq!(editor.phase(), InventoryPhase::ConfirmReplace);
    assert_eq!(fs::read_to_string(&path).unwrap(), "original contents");
    key(&mut editor, KeyCode::Enter);
    assert_eq!(editor.phase(), InventoryPhase::Browse);
    for code in [KeyCode::Char('q'), KeyCode::Enter, KeyCode::Char('y')] {
        key(&mut editor, code);
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), "mint\n");
    assert!(editor.should_quit());
}

/// Failed writes keep the draft, and discard/Ctrl-C never write.
#[test]
fn save_error_discard_and_interrupt_preserve_data() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("missing/stock");
    let mut editor = editor(&path, "# gin\nmint\n");
    key(&mut editor, KeyCode::Char('q'));
    key(&mut editor, KeyCode::Enter);
    assert_eq!(editor.phase(), InventoryPhase::Browse);
    assert!(editor.notice().is_some());
    assert!(editor.is_checked("mint"));
    assert_eq!(editor.stock_state("gin"), StockState::Partial);
    key(&mut editor, KeyCode::Char('q'));
    key(&mut editor, KeyCode::Char('n'));
    assert!(editor.should_quit());
    assert!(editor.saved_path().is_none());
    assert!(!path.exists());

    let mut interrupted = self::editor(&path, "mint\n");
    interrupted.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
    assert!(interrupted.should_quit());
    assert!(!path.exists());
}

/// Repeat/release toggle events cannot accidentally toggle or save twice.
#[test]
fn repeated_keys_do_not_toggle_or_confirm() {
    let directory = tempfile::tempdir().unwrap();
    let mut editor = editor(&directory.path().join("stock"), "");
    for kind in [KeyEventKind::Release, KeyEventKind::Repeat] {
        let mut event = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        event.kind = kind;
        editor.handle_key(event);
        assert_eq!(editor.selected_count(), 0);
    }
    key(&mut editor, KeyCode::Char('q'));
    let mut event = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
    event.kind = KeyEventKind::Repeat;
    editor.handle_key(event);
    assert!(!editor.should_quit());
}

/// Ingredient info and retailer choosers share browser behavior and isolate checkboxes.
#[test]
fn info_and_store_modals_never_toggle_stock() {
    let directory = tempfile::tempdir().unwrap();
    let mut editor = editor(&directory.path().join("stock"), "");
    key(&mut editor, KeyCode::Char('i'));
    assert!(editor.is_info_open());
    let text = draw(&mut editor, 100, 30);
    assert!(text.contains("Juniper spirit"));
    key(&mut editor, KeyCode::Char(' '));
    assert_eq!(editor.selected_count(), 0);
    key(&mut editor, KeyCode::Char('^'));
    assert!(draw(&mut editor, 100, 30).contains("Product"));
    key(&mut editor, KeyCode::Esc);
    assert!(editor.is_info_open());
    key(&mut editor, KeyCode::Esc);
    assert!(!editor.is_info_open());
    assert_eq!(editor.phase(), InventoryPhase::Browse);
    key(&mut editor, KeyCode::Char('^'));
    assert!(editor.is_info_open());
    key(&mut editor, KeyCode::Char('q'));
    assert!(!editor.is_info_open());
    assert!(!editor.should_quit());
}

/// Clicks select/toggle rows, but modal backgrounds cannot toggle hidden checkboxes.
#[test]
fn mouse_selection_and_modal_isolation() {
    let directory = tempfile::tempdir().unwrap();
    let mut editor = editor(&directory.path().join("stock"), "");
    draw(&mut editor, 100, 30);
    let mouse = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: 3,
        row: 3,
        modifiers: KeyModifiers::NONE,
    };
    assert!(editor.handle_mouse(mouse));
    assert!(editor.is_checked("gin"));
    key(&mut editor, KeyCode::Char('q'));
    draw(&mut editor, 100, 30);
    editor.handle_mouse(mouse);
    assert!(editor.is_checked("gin"));
    assert_eq!(editor.phase(), InventoryPhase::ConfirmSave);
}

/// Rendering uses the selected theme, no ANSI text, and survives tiny viewports.
#[test]
fn rendering_themes_legends_and_tiny_terminals() {
    for depth in [
        ColorDepth::Truecolor,
        ColorDepth::Ansi16,
        ColorDepth::Monochrome,
    ] {
        let directory = tempfile::tempdir().unwrap();
        let mut editor = InventoryEditor::with_theme(
            catalog(),
            directory.path().join("stock"),
            InventoryDraft::from_text("# gin\nmint\n", &catalog()).unwrap(),
            Theme::new(Colorscheme::catppuccin(), depth),
        )
        .unwrap();
        let text = draw(&mut editor, 120, 30);
        for expected in [
            "[-]",
            "[x]",
            "[ ]",
            "Space/Enter toggle",
            "- partial",
            "^ stores",
            "i info",
        ] {
            assert!(text.contains(expected), "{expected}");
        }
        assert!(!text.contains('\x1b'));
        assert!(!text.contains("j/k"));
        let mut terminal = Terminal::new(TestBackend::new(120, 30)).unwrap();
        terminal.draw(|frame| editor.draw(frame)).unwrap();
        if depth == ColorDepth::Monochrome {
            assert!(
                terminal
                    .backend()
                    .buffer()
                    .content()
                    .iter()
                    .all(|cell| cell.fg == Color::Reset && cell.bg == Color::Reset)
            );
        } else {
            assert!(
                terminal
                    .backend()
                    .buffer()
                    .content()
                    .iter()
                    .any(|cell| cell.fg != Color::Reset)
            );
        }
        for (width, height) in [(0, 0), (1, 1), (20, 5), (60, 10)] {
            draw(&mut editor, width, height);
            key(&mut editor, KeyCode::Char('f'));
            draw(&mut editor, width, height);
            key(&mut editor, KeyCode::Esc);
        }
    }
}

/// An empty catalog is navigable, and invalid filenames/catalog seeds are rejected.
#[test]
fn empty_catalog_and_invalid_editor_inputs() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("empty");
    let empty = Catalog::new(vec![], vec![]).unwrap();
    let mut editor = InventoryEditor::new(empty.clone(), &path, None).unwrap();
    for code in [
        KeyCode::Up,
        KeyCode::Down,
        KeyCode::Home,
        KeyCode::End,
        KeyCode::Enter,
        KeyCode::Char('-'),
        KeyCode::Char('i'),
        KeyCode::Char('^'),
    ] {
        key(&mut editor, code);
    }
    assert!(editor.current_ingredient().is_none());
    assert_eq!(editor.selected_count(), 0);
    assert!(draw(&mut editor, 80, 20).contains("No ingredients match."));
    assert!(InventoryEditor::new(empty.clone(), "", None).is_err());
    assert!(InventoryEditor::new(empty.clone(), "bad\nname", None).is_err());
    let inventory = Inventory::from_text("gin\n", &catalog()).unwrap();
    assert!(InventoryEditor::new(empty, &path, Some(&inventory)).is_err());
    key(&mut editor, KeyCode::Char('q'));
    key(&mut editor, KeyCode::Enter);
    assert_eq!(fs::read_to_string(path).unwrap(), "");
}

/// Unsafe existing targets cannot be written through even after save confirmation.
#[cfg(unix)]
#[test]
fn symlink_and_directory_targets_remain_untouched() {
    use std::os::unix::fs::symlink;

    let directory = tempfile::tempdir().unwrap();
    let original = directory.path().join("original");
    let link = directory.path().join("link");
    fs::write(&original, "private data").unwrap();
    symlink(&original, &link).unwrap();
    for path in [&link, &directory.path().to_owned()] {
        let mut editor = editor(path, "gin\n");
        key(&mut editor, KeyCode::Char('q'));
        key(&mut editor, KeyCode::Enter);
        assert_eq!(editor.phase(), InventoryPhase::Browse);
        assert!(editor.notice().unwrap().contains("regular file"));
        assert!(editor.is_checked("gin"));
    }
    assert_eq!(fs::read_to_string(original).unwrap(), "private data");
}
