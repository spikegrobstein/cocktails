//! Scrollable keyboard help shared by the browser and inventory editor.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseEvent, MouseEventKind};
use ratatui::{
    Frame,
    layout::{Position, Rect},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph},
};

use crate::{
    Theme,
    help_section::{BROWSER, INVENTORY},
};
use unicode_width::UnicodeWidthStr;

/// A read-only help overlay, independent of navigation history and stock editing.
#[derive(Debug)]
pub(crate) struct HelpModal {
    /// Whether the controls describe inventory editing instead of browsing.
    inventory: bool,

    /// Current wrapped-line offset.
    pub(crate) scroll: usize,

    /// Maximum offset at the last rendered width and height.
    pub(crate) maximum: usize,

    /// Last visible content height for full-screen paging.
    pub(crate) rows: usize,

    /// Last rendered panel, used to isolate wheel events.
    area: Rect,
}

impl HelpModal {
    /// Open browser or inventory help without changing any underlying state.
    pub(crate) fn new(inventory: bool) -> Self {
        Self {
            inventory,
            scroll: 0,
            maximum: 0,
            rows: 1,
            area: Rect::default(),
        }
    }

    /// Handle navigation and report whether the overlay should close.
    ///
    /// Non-navigation keys are consumed by the caller, never passed underneath.
    /// Release events and modified shortcuts do not dismiss or scroll help.
    pub(crate) fn handle_key(&mut self, key: KeyEvent) -> bool {
        if key.kind == KeyEventKind::Release
            || key
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            return false;
        }
        match key.code {
            KeyCode::Esc | KeyCode::Char('?' | 'q') | KeyCode::Enter
                if key.kind == KeyEventKind::Press =>
            {
                return true;
            }
            KeyCode::Down | KeyCode::Char('j') => self.scroll_by(1),
            KeyCode::Up | KeyCode::Char('k') => self.scroll_by(-1),
            KeyCode::PageDown => self.scroll_by(self.rows.max(1) as isize),
            KeyCode::PageUp => self.scroll_by(-(self.rows.max(1) as isize)),
            KeyCode::Home => self.scroll = 0,
            KeyCode::End => self.scroll = self.maximum,
            _ => {}
        }
        false
    }

    /// Scroll only over the help panel, ignoring clicks and modified events.
    pub(crate) fn handle_mouse(&mut self, event: MouseEvent) -> bool {
        if !event.modifiers.is_empty()
            || !self.area.contains(Position::new(event.column, event.row))
        {
            return false;
        }
        match event.kind {
            MouseEventKind::ScrollDown => self.scroll_by(3),
            MouseEventKind::ScrollUp => self.scroll_by(-3),
            _ => return false,
        }
        true
    }

    /// Keep wheel, arrow, and page scrolling within the last measured content bounds.
    fn scroll_by(&mut self, change: isize) {
        self.scroll = self.scroll.saturating_add_signed(change).min(self.maximum);
    }

    /// Draw themed, wrapped help and its scrollbar, recalculating bounds after resize.
    pub(crate) fn draw(&mut self, frame: &mut Frame<'_>, area: Rect, theme: &Theme) {
        let width = area.width.saturating_sub(4).min(104);
        let height = area.height.saturating_sub(4);
        self.area = Rect::new(
            area.x + area.width.saturating_sub(width) / 2,
            area.y + area.height.saturating_sub(height) / 2,
            width,
            height,
        );
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(if self.inventory {
                "Inventory help · Esc or ? to close"
            } else {
                "Browser help · Esc or ? to close"
            })
            .style(theme.base())
            .border_style(theme.border(true));
        let inner = block.inner(self.area);
        let lines = self.lines(usize::from(inner.width.max(1)), theme);
        self.rows = usize::from(inner.height);
        self.maximum = lines.len().saturating_sub(self.rows);
        self.scroll = self.scroll.min(self.maximum);
        frame.render_widget(Clear, self.area);
        frame.render_widget(block, self.area);
        frame.render_widget(
            Paragraph::new(
                lines
                    .into_iter()
                    .skip(self.scroll)
                    .take(self.rows)
                    .collect::<Vec<_>>(),
            ),
            inner,
        );
        crate::scrolling::draw_bar(
            frame,
            self.area,
            self.maximum + self.rows,
            self.scroll,
            self.rows,
            theme,
        );
        if area.height > 0 {
            let legend = if area.width >= 60 {
                "↑↓ Scroll · PgUp/PgDn Page · Home/End Jump · Esc/? Close"
            } else {
                "↑↓ Scroll · Pg Page · Esc/? Close"
            };
            frame.render_widget(
                Paragraph::new(legend).centered().style(theme.accent()),
                Rect::new(area.x, area.bottom() - 1, area.width, 1),
            );
        }
    }

    /// Lay out shortcut and description columns before scrolling so wrapped rows stay aligned.
    ///
    /// Keys remain bold/accented on every continuation line. Small terminals
    /// wrap each column independently; extremely narrow layouts stack the cells.
    fn lines(&self, width: usize, theme: &Theme) -> Vec<Line<'static>> {
        let sections = if self.inventory { INVENTORY } else { BROWSER };
        let width = width.max(1);
        let longest_key = sections
            .iter()
            .flat_map(|section| section.bindings.iter())
            .map(|(key, _)| UnicodeWidthStr::width(*key))
            .max()
            .unwrap_or(3);
        let key_width = longest_key.min(width.saturating_sub(3) / 3).max(1);
        let description_width = width.saturating_sub(key_width + 3).max(1);
        let mut lines = Vec::new();

        for (index, section) in sections.iter().enumerate() {
            if index > 0 {
                lines.push(Line::from(""));
            }
            lines.extend(
                wrapped(section.title, width)
                    .into_iter()
                    .map(|text| Line::styled(text, theme.title())),
            );
            if index == 0 && width >= 12 {
                lines.push(table_line("Key", "Action", key_width, theme, true));
            }
            for (key, description) in section.bindings {
                if width < 12 {
                    lines.extend(
                        wrapped(key, width)
                            .into_iter()
                            .filter(|line| !line.is_empty())
                            .map(|text| Line::styled(text, theme.accent())),
                    );
                    lines.extend(
                        wrapped(description, width)
                            .into_iter()
                            .map(|text| Line::styled(text, theme.base())),
                    );
                    continue;
                }
                let keys = wrapped(key, key_width);
                let descriptions = wrapped(description, description_width);
                for row in 0..keys.len().max(descriptions.len()) {
                    lines.push(table_line(
                        keys.get(row).map_or("", String::as_str),
                        descriptions.get(row).map_or("", String::as_str),
                        key_width,
                        theme,
                        false,
                    ));
                }
            }
        }
        lines
    }
}

/// Wrap one cell without inserting hyphens or counting UTF-8 bytes as terminal columns.
fn wrapped(text: &str, width: usize) -> Vec<String> {
    let options =
        textwrap::Options::new(width.max(1)).word_splitter(textwrap::WordSplitter::NoHyphenation);
    textwrap::wrap(text, options)
        .into_iter()
        .map(|line| line.into_owned())
        .collect()
}

/// Build an aligned table row with a highlighted key, muted separator, and plain description.
fn table_line(
    key: &str,
    description: &str,
    key_width: usize,
    theme: &Theme,
    heading: bool,
) -> Line<'static> {
    let padding = " ".repeat(key_width.saturating_sub(UnicodeWidthStr::width(key)));
    Line::from(vec![
        Span::styled(
            format!("{key}{padding}"),
            if heading {
                theme.title()
            } else {
                theme.accent()
            },
        ),
        Span::styled(" │ ", theme.muted()),
        Span::styled(
            description.to_owned(),
            if heading { theme.title() } else { theme.base() },
        ),
    ])
}

#[cfg(test)]
mod tests {
    //! Help is a modal input boundary, not a navigation or stock-editing action.

    use super::*;
    use crate::{
        App, ColorDepth, Colorscheme, InventoryEditor, InventoryPhase, detail_target::DetailTarget,
    };
    use divebar::{Catalog, InventoryDraft};
    use ratatui::{Terminal, backend::TestBackend, style::Color};

    /// Small catalog with actionable ingredient and web links.
    fn catalog() -> Catalog {
        let ingredient = toml::from_str(
            "id='gin'\nname='Gin'\nstore_links=[{name='Product',url='https://example.com/gin'}]",
        )
        .unwrap();
        let recipe = toml::from_str("id='sipper'\nname='Sipper'\ningredients=[{ingredient='gin',amount='1',unit='fl_oz'}]\ninstructions=['Stir.']\nsources=['https://example.com/source']").unwrap();
        Catalog::new(vec![ingredient], vec![recipe]).unwrap()
    }

    /// Construct an ordinary press event.
    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    /// Render any browser state to populate real modal bounds.
    fn draw(app: &mut App, width: u16, height: u16) -> Terminal<TestBackend> {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| app.draw(frame)).unwrap();
        terminal
    }

    /// Opening help preserves modal identity, link focus, history, filters, and tab state.
    #[test]
    fn help_preserves_underlying_browser_and_blocks_actions() {
        let mut app = App::new(catalog(), None, false);
        app.visit(DetailTarget::Recipe(0));
        app.handle_key(key(KeyCode::Tab));
        draw(&mut app, 80, 20);
        let focused = app.focused_link();
        let recent = app.recent_items().count();
        let selected = app.ingredients.state.selected();
        let mut repeat = key(KeyCode::Char('?'));
        repeat.kind = KeyEventKind::Repeat;
        app.handle_key(repeat);
        assert!(!app.is_help_open());
        app.handle_key(key(KeyCode::Char('?')));
        assert!(app.is_help_open());
        let terminal = draw(&mut app, 80, 20);
        assert!(
            terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .any(|cell| cell.symbol() == "█")
        );
        assert!(app.mouse_regions.is_empty() && app.screen_links.is_empty());
        for code in [
            KeyCode::Char('1'),
            KeyCode::Char('s'),
            KeyCode::Char('^'),
            KeyCode::Char('H'),
            KeyCode::Char('{'),
        ] {
            app.handle_key(key(code));
        }
        assert!(!app.handle_mouse(MouseEvent {
            kind: MouseEventKind::Down(crossterm::event::MouseButton::Left),
            column: 12,
            row: 0,
            modifiers: KeyModifiers::NONE
        }));
        assert!(!app.is_shopping_open());
        assert_eq!(app.ingredients.state.selected(), selected);
        assert_eq!(app.focused_link(), focused);
        assert_eq!(app.recent_items().count(), recent);
        app.handle_key(key(KeyCode::Enter));
        assert!(!app.is_help_open());
        assert_eq!(app.modal_recipe().unwrap().id, "sipper");
        assert!(app.pending_url.is_none());
        app.handle_key(key(KeyCode::Char('?')));
        app.handle_key(key(KeyCode::Char('q')));
        assert!(!app.is_help_open() && !app.should_quit());
    }

    /// Keyboard pages use the current visible height; wheel and resizing clamp safely.
    #[test]
    fn help_scrolls_pages_wheel_and_tiny_viewports() {
        let mut app = App::new(catalog(), None, false);
        app.handle_key(key(KeyCode::Char('?')));
        draw(&mut app, 80, 20);
        let rows = app.help.as_ref().unwrap().rows;
        app.handle_key(key(KeyCode::PageDown));
        assert_eq!(app.help.as_ref().unwrap().scroll, rows);
        app.handle_key(key(KeyCode::Home));
        let area = app.help.as_ref().unwrap().area;
        assert!(app.handle_mouse(MouseEvent {
            kind: MouseEventKind::ScrollDown,
            column: area.x + 1,
            row: area.y + 1,
            modifiers: KeyModifiers::NONE
        }));
        assert_eq!(app.help.as_ref().unwrap().scroll, 3);
        assert!(!app.handle_mouse(MouseEvent {
            kind: MouseEventKind::ScrollDown,
            column: 0,
            row: 0,
            modifiers: KeyModifiers::NONE
        }));
        app.handle_key(key(KeyCode::End));
        assert_eq!(
            app.help.as_ref().unwrap().scroll,
            app.help.as_ref().unwrap().maximum
        );
        draw(&mut app, 160, 100);
        assert_eq!(app.help.as_ref().unwrap().scroll, 0);
        for (width, height) in [(0, 0), (1, 1), (20, 5), (40, 10)] {
            draw(&mut app, width, height);
            app.handle_key(key(KeyCode::PageDown));
            assert!(app.help.as_ref().unwrap().scroll <= app.help.as_ref().unwrap().maximum);
        }
        app.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(app.should_quit());
    }

    /// Search retains literal punctuation, while choosers reopen unchanged after help.
    #[test]
    fn search_and_chooser_contexts() {
        let mut app = App::new(catalog(), None, false);
        app.handle_key(key(KeyCode::Char('/')));
        app.handle_key(key(KeyCode::Char('?')));
        assert_eq!(app.query(), "?");
        assert!(!app.is_help_open());
        app.handle_key(key(KeyCode::Esc));
        app.open_shopping();
        app.handle_key(key(KeyCode::Char('?')));
        draw(&mut app, 80, 20);
        app.handle_key(key(KeyCode::Down));
        assert_eq!(app.shopping.as_ref().unwrap().state.selected(), Some(0));
        app.handle_key(key(KeyCode::Esc));
        assert!(app.is_shopping_open());
        assert!(app.pending_url.is_none());
    }

    /// Inventory help consumes editing and mouse actions but restores its original dialog.
    #[test]
    fn inventory_help_does_not_change_drafts_or_dialogs() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("stock");
        let catalog = catalog();
        let draft = InventoryDraft::from_text("# gin\n", &catalog).unwrap();
        let mut editor =
            InventoryEditor::with_theme(catalog, &path, draft, Theme::monochrome()).unwrap();
        editor.handle_key(key(KeyCode::Char('r')));
        editor.handle_key(key(KeyCode::Char('?')));
        assert!(!editor.is_help_open());
        assert!(editor.filename_input().ends_with('?'));
        editor.handle_key(key(KeyCode::Esc));
        editor.handle_key(key(KeyCode::Char('f')));
        editor.handle_key(key(KeyCode::Char('?')));
        assert!(editor.is_help_open());
        let mut terminal = Terminal::new(TestBackend::new(80, 20)).unwrap();
        terminal.draw(|frame| editor.draw(frame)).unwrap();
        for code in [
            KeyCode::Char(' '),
            KeyCode::Char('-'),
            KeyCode::Char('r'),
            KeyCode::Char('f'),
        ] {
            editor.handle_key(key(code));
        }
        assert_eq!(editor.phase(), InventoryPhase::ChooseView);
        assert_eq!(editor.stock_state("gin"), divebar::StockState::Partial);
        assert_eq!(editor.path(), path);
        assert!(!path.exists());
        editor.handle_key(key(KeyCode::Esc));
        assert!(!editor.is_help_open());
        assert_eq!(editor.phase(), InventoryPhase::ChooseView);
        editor.handle_key(key(KeyCode::Esc));
        editor.handle_key(key(KeyCode::Char('i')));
        assert!(editor.is_info_open());
        editor.handle_key(key(KeyCode::Char('?')));
        assert!(editor.is_help_open());
        editor.handle_key(key(KeyCode::Esc));
        assert!(editor.is_info_open());
    }

    /// The full reference covers hidden controls and follows all supported theme depths.
    #[test]
    fn full_help_reference_and_theme_fallbacks() {
        for inventory in [false, true] {
            let help = HelpModal::new(inventory);
            let text = help
                .lines(102, &Theme::monochrome())
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            let lower = text.to_lowercase();
            for instruction in ["mouse", "click", "wheel", "pointer"] {
                assert!(!lower.contains(instruction), "{instruction}");
            }
            assert!(text.contains("Help") && text.contains("Exit"));
            for label in ["PgUp", "Home / End", "Ctrl+u", "Ctrl+j", "^", "Ctrl+c"] {
                assert!(text.contains(label), "{label}");
            }
            if !inventory {
                for label in ["Shift+[", "Shift+H", "f ", "c ", "a ", "S ", "1 / i"] {
                    assert!(text.contains(label), "{label}");
                }
            }
        }
        for depth in [
            ColorDepth::Truecolor,
            ColorDepth::Ansi256,
            ColorDepth::Ansi16,
            ColorDepth::Monochrome,
        ] {
            let mut app = App::with_theme(
                catalog(),
                None,
                Theme::new(Colorscheme::catppuccin(), depth),
            );
            app.handle_key(key(KeyCode::Char('?')));
            let terminal = draw(&mut app, 80, 20);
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
        }
    }

    /// Every key/description row and wrapped continuation uses the same terminal-column boundary.
    #[test]
    fn help_columns_align_and_wrap_without_losing_key_emphasis() {
        for inventory in [false, true] {
            for width in [1, 5, 11, 12, 34, 54, 74, 102] {
                let help = HelpModal::new(inventory);
                let theme = Theme::default();
                let lines = help.lines(width, &theme);
                assert!(
                    lines.iter().all(|line| line.width() <= width),
                    "width {width}"
                );
                let table: Vec<_> = lines.iter().filter(|line| line.spans.len() == 3).collect();
                if width < 12 {
                    continue;
                }
                assert!(!table.is_empty());
                let key_width = table[0].spans[0].width();
                for line in table {
                    assert_eq!(line.spans[0].width(), key_width);
                    assert_eq!(line.spans[1].content, " │ ");
                    assert!(
                        line.spans[0]
                            .style
                            .add_modifier
                            .contains(ratatui::style::Modifier::BOLD)
                    );
                }
            }
        }
        for theme in [Theme::default(), Theme::monochrome()] {
            let lines = HelpModal::new(false).lines(102, &theme);
            let binding = lines
                .iter()
                .find(|line| {
                    line.spans
                        .first()
                        .is_some_and(|span| span.content.trim() == "1 / i")
                })
                .unwrap();
            assert_eq!(binding.spans[0].style, theme.accent());
            assert_eq!(binding.spans[2].style, theme.base());
            assert!(
                !binding.spans[2]
                    .style
                    .add_modifier
                    .contains(ratatui::style::Modifier::BOLD)
            );
        }
    }
}
