//! Shared minimum terminal size and centered resize guidance.

use ratatui::{
    Frame,
    layout::Rect,
    text::Line,
    widgets::{Block, Paragraph},
};

use crate::Theme;

/// Minimum width for browser, inventory, and all modal layouts.
pub(crate) const MIN_WIDTH: u16 = 80;

/// Minimum height, leaving useful content space after header, borders, and footer.
pub(crate) const MIN_HEIGHT: u16 = 20;

/// Draw resize guidance instead of the application when the terminal is too small.
///
/// Arrows surround the centered message. Extremely small viewports safely clip
/// guidance rather than panicking; no underlying interactive regions are rendered.
pub(crate) fn draw_resize(frame: &mut Frame<'_>, theme: &Theme) -> bool {
    let area = frame.area();
    if area.width >= MIN_WIDTH && area.height >= MIN_HEIGHT {
        return false;
    }

    frame.render_widget(Block::default().style(theme.base()), area);
    let width = area.width.min(44);
    let height = area.height.min(5);
    let message = Rect::new(
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    );
    frame.render_widget(
        Paragraph::new(vec![
            Line::styled("↑", theme.accent()),
            Line::styled("← Make the window larger →", theme.title()),
            Line::from(format!("Minimum: {MIN_WIDTH} columns × {MIN_HEIGHT} rows")),
            Line::styled("↓", theme.accent()),
            Line::styled("Ctrl+c to exit", theme.muted()),
        ])
        .centered()
        .style(theme.base()),
        message,
    );
    true
}

#[cfg(test)]
mod tests {
    //! Thresholds, centered text, directional cues, and tiny dimensions.

    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    /// Exact minimum dimensions fit; either dimension below the minimum triggers guidance.
    #[test]
    fn minimum_dimensions_and_centered_guidance() {
        for (width, height, expected) in [
            (80, 20, false),
            (79, 20, true),
            (80, 19, true),
            (120, 15, true),
            (60, 40, true),
            (1, 1, true),
            (0, 0, true),
        ] {
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            let mut shown = false;
            terminal
                .draw(|frame| shown = draw_resize(frame, &Theme::monochrome()))
                .unwrap();
            assert_eq!(shown, expected, "{width} × {height}");
            if shown && width >= 44 && height >= 5 {
                let text: Vec<_> = (0..height)
                    .map(|y| {
                        (0..width)
                            .map(|x| terminal.backend().buffer()[(x, y)].symbol())
                            .collect::<String>()
                    })
                    .collect();
                let row = text
                    .iter()
                    .position(|line| line.contains("Make the window larger"))
                    .unwrap();
                assert_eq!(row, usize::from((height - 5) / 2 + 1));
                assert!(text[row - 1].contains('↑') && text[row + 2].contains('↓'));
                assert!(text[row].contains('←') && text[row].contains('→'));
                assert!(text[row + 1].contains("80 columns × 20 rows"));
                let left = text[row].chars().take_while(|c| *c == ' ').count();
                let right = text[row].chars().rev().take_while(|c| *c == ' ').count();
                assert!(left.abs_diff(right) <= 1);
            }
        }
    }

    /// Resizing suspends hidden browser actions and restores its modal, help offset, and query.
    #[test]
    fn browser_resize_preserves_context_and_blocks_stale_regions() {
        use crate::{App, detail_target::DetailTarget};
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind};
        use divebar::Catalog;

        let ingredient = toml::from_str("id='gin'\nname='Gin'").unwrap();
        let recipe = toml::from_str("id='sipper'\nname='Sipper'\ningredients=[{ingredient='gin',amount='1',unit='fl_oz'}]\ninstructions=['Stir.']").unwrap();
        let mut app = App::new(
            Catalog::new(vec![ingredient], vec![recipe]).unwrap(),
            None,
            false,
        );
        app.ingredients.query = "gin".to_owned();
        app.visit(DetailTarget::Recipe(0));
        app.handle_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE));
        let mut fitted = Terminal::new(TestBackend::new(80, 20)).unwrap();
        fitted.draw(|frame| app.draw(frame)).unwrap();
        app.handle_key(KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
        let scroll = app.help.as_ref().unwrap().scroll;
        let mut small = Terminal::new(TestBackend::new(79, 20)).unwrap();
        small.draw(|frame| app.draw(frame)).unwrap();
        for code in [
            KeyCode::Esc,
            KeyCode::Enter,
            KeyCode::Char('1'),
            KeyCode::Char('s'),
            KeyCode::Char('?'),
        ] {
            app.handle_key(KeyEvent::new(code, KeyModifiers::NONE));
        }
        assert!(app.is_help_open());
        assert_eq!(app.help.as_ref().unwrap().scroll, scroll);
        assert_eq!(app.modal_recipe().unwrap().id, "sipper");
        assert_eq!(app.ingredients.query, "gin");
        assert!(
            app.mouse_regions.is_empty()
                && app.scroll_regions.is_empty()
                && app.screen_links.is_empty()
        );
        assert!(!app.handle_mouse(MouseEvent {
            kind: MouseEventKind::ScrollDown,
            column: 20,
            row: 5,
            modifiers: KeyModifiers::NONE
        }));
        fitted.draw(|frame| app.draw(frame)).unwrap();
        assert_eq!(app.help.as_ref().unwrap().scroll, scroll);
        app.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert_eq!(app.modal_recipe().unwrap().id, "sipper");
        small.draw(|frame| app.draw(frame)).unwrap();
        app.handle_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE));
        assert!(app.should_quit());
    }

    /// Incomplete filename edits and stock states survive resizing without accepting hidden saves.
    #[test]
    fn inventory_resize_preserves_draft_and_filename_input() {
        use crate::{InventoryEditor, InventoryPhase};
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        use divebar::{Catalog, InventoryDraft, StockState};

        let ingredient = toml::from_str("id='gin'\nname='Gin'").unwrap();
        let catalog = Catalog::new(vec![ingredient], vec![]).unwrap();
        let draft = InventoryDraft::from_text("# gin\n", &catalog).unwrap();
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("stock");
        let mut editor =
            InventoryEditor::with_theme(catalog, &path, draft, Theme::monochrome()).unwrap();
        editor.handle_key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::NONE));
        editor.handle_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));
        let input = editor.filename_input().to_owned();
        let mut small = Terminal::new(TestBackend::new(80, 19)).unwrap();
        small.draw(|frame| editor.draw(frame)).unwrap();
        for code in [
            KeyCode::Enter,
            KeyCode::Esc,
            KeyCode::Char('-'),
            KeyCode::Char('q'),
        ] {
            editor.handle_key(KeyEvent::new(code, KeyModifiers::NONE));
        }
        assert_eq!(editor.filename_input(), input);
        assert_eq!(editor.phase(), InventoryPhase::Rename);
        assert_eq!(editor.stock_state("gin"), StockState::Partial);
        let mut fitted = Terminal::new(TestBackend::new(80, 20)).unwrap();
        fitted.draw(|frame| editor.draw(frame)).unwrap();
        editor.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert_eq!(editor.phase(), InventoryPhase::Browse);
        assert!(!path.exists());
        small.draw(|frame| editor.draw(frame)).unwrap();
        editor.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(editor.should_quit());
        assert!(!path.exists());
    }
}
