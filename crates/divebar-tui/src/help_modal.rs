//! Scrollable keyboard help shared by the browser and inventory editor.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseEvent, MouseEventKind};
use ratatui::{
    Frame,
    layout::{Position, Rect},
    text::Line,
    widgets::{Block, BorderType, Clear, Paragraph},
};

use crate::{Theme, detail_document::DetailDocument};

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
        let lines = self.lines(theme);
        let document = DetailDocument::plain(lines).wrap(usize::from(inner.width.max(1)), theme);
        self.rows = usize::from(inner.height);
        self.maximum = document.lines.len().saturating_sub(self.rows);
        self.scroll = self.scroll.min(self.maximum);
        frame.render_widget(Clear, self.area);
        frame.render_widget(block, self.area);
        frame.render_widget(
            Paragraph::new(
                document
                    .lines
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

    /// Build the full control reference, including intentionally hidden Vim aliases.
    fn lines(&self, theme: &Theme) -> Vec<Line<'static>> {
        let sections: &[(&str, &[&str])] = if self.inventory {
            &[
                (
                    "Inventory selection",
                    &[
                        "↑ / ↓ or k / j  Move between ingredients",
                        "Home / End  First / last ingredient",
                        "PgUp / PgDn  Move one visible screen of rows",
                        "Space / Enter  Toggle checked / unchecked; partial becomes checked",
                        "-  Toggle partial / unchecked; checked becomes partial",
                        "f  Choose All, In stock, Not in stock, Partial, Booze, or Extras",
                        "Stock-view membership stays fixed until you apply a view again.",
                    ],
                ),
                (
                    "Search and ingredient information",
                    &[
                        "/  Edit a live fuzzy query; Enter applies, Esc restores the previous query",
                        "Ctrl+u  Clear query; Ctrl+j / Ctrl+k or arrows move while searching",
                        "i  Open ingredient information; ^ opens product/store-search links",
                        "In details: arrows or Tab cycle links; Enter follows; Esc closes",
                        "PgUp/PgDn scroll details; { / } go back/forward; H opens recent items",
                    ],
                ),
                (
                    "Filename and saving",
                    &[
                        "r  Change the output filename; Enter accepts, Esc cancels, Ctrl+u clears",
                        "Esc / q  Offer save, discard, rename, or keep editing",
                        "Save prompt: Enter / s / y save; n / d discard; r rename; Esc / q edit",
                        "Replacement prompt: y replaces; Enter / n / Esc cancels; r renames",
                        "Partial items save as # ingredient-id and do not count as available stock.",
                        "Renaming changes the destination, not the inventory draft.",
                        "Ctrl+c  Quit without saving",
                    ],
                ),
                (
                    "Mouse and help",
                    &[
                        "Click a checkbox row to toggle; click a modal choice to activate it",
                        "Wheel scrolls the panel under the pointer without changing stock",
                        "?  Open help outside text entry; ? in search/filename input is literal",
                        "In help: arrows/j/k, PgUp/PgDn, Home/End, and wheel scroll",
                        "Esc / ? / Enter / q close help without changing the underlying view",
                    ],
                ),
            ]
        } else {
            &[
                (
                    "Tabs and selection",
                    &[
                        "1 / i  Ingredients tab; 2 / b  Recipes tab; or click a numbered tab",
                        "↑ / ↓ or k / j  Select an item",
                        "Home / End  First / last item; PgUp / PgDn move one visible screen",
                        "Enter / r / → / l on an ingredient  Browse its recipes",
                        "Enter on a recipe  Open its full-screen details",
                        "Esc / ← / h in the recipe drill-down  Return to ingredients",
                    ],
                ),
                (
                    "Search, sorting, and filters",
                    &[
                        "/  Edit a live fuzzy query; Enter applies; Esc restores the previous query",
                        "Ctrl+u clears the query; Ctrl+j / Ctrl+k or arrows move while searching",
                        "Esc in a list clears its query",
                        "s  Cycle sorting; S reverses the current order",
                        "f  Hide/show ingredients with zero matching drinks (hidden by default)",
                        "c  Include/exclude category descendants in drink counts and matches",
                        "a  Toggle availability filtering when an inventory is loaded",
                        "The f filter uses the current availability and category settings.",
                    ],
                ),
                (
                    "Details, stores, and history",
                    &[
                        "Tab / Shift+Tab  Focus links and cycle forward/backward",
                        "↑ / ↓ or k / j in details  Cycle links; Enter follows the selected link",
                        "PgUp / PgDn  Scroll a visible screen; Home/End jump within full-screen details",
                        "Esc closes details or returns focus to the list",
                        "^  Open store links for the current or focused ingredient",
                        "In choosers: arrows/Tab select; Enter / → / l opens; Esc / ← / h closes",
                        "PgUp/PgDn and the wheel also scroll choosers",
                        "Shift+[ / Shift+] ({ / })  Back / forward through deliberate visits",
                        "Shift+H  Open/close recently viewed items; plain h remains Left",
                    ],
                ),
                (
                    "Mouse, help, and exit",
                    &[
                        "Click rows to select, linked text to follow, or tabs to switch",
                        "Wheel scrolls the pane under the pointer, not the keyboard-focused pane",
                        "Modals block clicks and wheel events to the panes underneath",
                        "?  Open help outside text entry; ? in a search is literal",
                        "In help: arrows/j/k, PgUp/PgDn, Home/End, and wheel scroll",
                        "Esc / ? / Enter / q close help without changing the underlying view",
                        "q / Ctrl+c  Quit the browser (q is literal while typing a search)",
                    ],
                ),
            ]
        };
        let mut lines = Vec::new();
        for (heading, entries) in sections {
            if !lines.is_empty() {
                lines.push(Line::from(""));
            }
            lines.push(Line::styled(*heading, theme.accent()));
            lines.extend(entries.iter().map(|entry| Line::from(*entry)));
        }
        lines
    }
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
        draw(&mut app, 60, 14);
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
        let mut terminal = Terminal::new(TestBackend::new(80, 16)).unwrap();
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
                .lines(&Theme::monochrome())
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            for label in ["PgUp", "Home/End", "Ctrl+u", "Ctrl+j", "^", "Ctrl+c"] {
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
}
