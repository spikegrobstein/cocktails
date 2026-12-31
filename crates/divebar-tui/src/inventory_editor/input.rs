//! Inventory editing keys and explicit save/replacement confirmations.

use std::{fs, io, path::PathBuf};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use divebar::{CatalogError, StockState};

use super::valid_path;
use crate::{
    InventoryEditor, InventoryPhase, InventoryView, detail_target::DetailTarget,
    search_session::SearchSession,
};

impl InventoryEditor {
    /// Apply a key; only confirmed saves perform filesystem writes.
    ///
    /// Releases are ignored. Ctrl-C discards without writing. Search and rename
    /// input take precedence over ordinary browsing shortcuts.
    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.kind == KeyEventKind::Release || self.should_quit() {
            return;
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.phase = InventoryPhase::Finished;
            return;
        }
        if self.needs_resize {
            return;
        }
        if let Some(help) = &mut self.help {
            if help.handle_key(key) {
                self.help = None;
            }
            return;
        }
        if !matches!(self.phase, InventoryPhase::Search | InventoryPhase::Rename)
            && key.code == KeyCode::Char('?')
            && !key
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            if key.kind == KeyEventKind::Press {
                self.help = Some(crate::help_modal::HelpModal::new(true));
            }
            return;
        }
        if self.is_info_open() {
            // Keep all browser navigation within the overlay, never in the stock list.
            self.detail.handle_key(key);
            if self.detail.quit {
                self.detail.quit = false;
                self.detail.modal = None;
                self.detail.shopping = None;
                self.detail.recent_modal = None;
            }
            return;
        }
        if self.phase == InventoryPhase::Search {
            self.search_key(key);
            return;
        }
        if self.phase == InventoryPhase::Rename {
            self.rename_key(key);
            return;
        }
        if key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            return;
        }
        match self.phase {
            InventoryPhase::ChooseView => match key.code {
                KeyCode::PageDown => {
                    self.view_cursor =
                        (self.view_cursor + usize::from(self.view_area.height.max(1))).min(5)
                }
                KeyCode::PageUp => {
                    self.view_cursor = self
                        .view_cursor
                        .saturating_sub(usize::from(self.view_area.height.max(1)))
                }
                KeyCode::Char(c @ '1'..='6') if key.kind == KeyEventKind::Press => {
                    self.set_view(InventoryView::ALL[(c as u8 - b'1') as usize]);
                    self.phase = InventoryPhase::Browse;
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    self.view_cursor = (self.view_cursor + 1).min(5)
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    self.view_cursor = self.view_cursor.saturating_sub(1)
                }
                KeyCode::Home => self.view_cursor = 0,
                KeyCode::End => self.view_cursor = 5,
                KeyCode::Enter if key.kind == KeyEventKind::Press => {
                    self.set_view(InventoryView::ALL[self.view_cursor]);
                    self.phase = InventoryPhase::Browse;
                }
                KeyCode::Esc | KeyCode::Char('q' | 'f') => self.phase = InventoryPhase::Browse,
                _ => {}
            },
            InventoryPhase::Browse => match key.code {
                KeyCode::Char('-') if key.kind == KeyEventKind::Press => self.toggle_partial(),
                KeyCode::Char('i' | '^') if key.kind == KeyEventKind::Press => {
                    if let Some(index) = self.current_index() {
                        self.detail.visit(DetailTarget::Ingredient(index));
                        if key.code == KeyCode::Char('^') {
                            self.detail.open_shopping();
                        }
                    }
                }
                KeyCode::Char('f') if key.kind == KeyEventKind::Press => {
                    self.view_cursor = InventoryView::ALL
                        .iter()
                        .position(|view| *view == self.view)
                        .unwrap_or(0);
                    self.phase = InventoryPhase::ChooseView;
                }
                KeyCode::Down | KeyCode::Char('j') => self.move_by(1),
                KeyCode::Up | KeyCode::Char('k') => self.move_by(-1),
                KeyCode::Home => self.move_by(isize::MIN),
                KeyCode::End => self.move_by(isize::MAX),
                KeyCode::PageDown => self.scroll_list(
                    isize::try_from(self.list_area.height.saturating_sub(2).max(1)).unwrap_or(1),
                ),
                KeyCode::PageUp => self.scroll_list(
                    -isize::try_from(self.list_area.height.saturating_sub(2).max(1)).unwrap_or(1),
                ),
                KeyCode::Char(' ') | KeyCode::Enter if key.kind == KeyEventKind::Press => {
                    self.toggle()
                }
                KeyCode::Char('/') if key.kind == KeyEventKind::Press => {
                    self.search = Some(SearchSession {
                        query: self.browser.query.clone(),
                        selected_item: self.current_index(),
                    });
                    self.phase = InventoryPhase::Search;
                }
                KeyCode::Char('r') if key.kind == KeyEventKind::Press => self.begin_rename(false),
                KeyCode::Esc | KeyCode::Char('q') => {
                    self.phase = InventoryPhase::ConfirmSave;
                    self.notice = None;
                }
                _ => {}
            },
            InventoryPhase::ConfirmSave => match key.code {
                KeyCode::Char('y' | 's') | KeyCode::Enter if key.kind == KeyEventKind::Press => {
                    self.request_save()
                }
                KeyCode::Char('n' | 'd') if key.kind == KeyEventKind::Press => {
                    self.phase = InventoryPhase::Finished
                }
                KeyCode::Char('r') if key.kind == KeyEventKind::Press => self.begin_rename(true),
                KeyCode::Esc | KeyCode::Char('q') => self.phase = InventoryPhase::Browse,
                _ => {}
            },
            InventoryPhase::ConfirmReplace => match key.code {
                KeyCode::Char('y') if key.kind == KeyEventKind::Press => self.save(true),
                KeyCode::Char('r') if key.kind == KeyEventKind::Press => self.begin_rename(true),
                KeyCode::Enter | KeyCode::Char('n' | 'q') | KeyCode::Esc => {
                    self.phase = InventoryPhase::Browse
                }
                _ => {}
            },
            _ => {}
        }
    }

    /// Handle mouse rows and modal choices without click-through.
    ///
    /// Left click selects and toggles a checkbox. Scrolling moves the cursor;
    /// clicks outside modal actions do nothing while any dialog is open.
    pub fn handle_mouse(&mut self, mouse: crossterm::event::MouseEvent) -> bool {
        use crossterm::event::{MouseButton, MouseEventKind};
        use ratatui::layout::Position;

        if !mouse.modifiers.is_empty() || self.should_quit() || self.needs_resize {
            return false;
        }
        if let Some(help) = &mut self.help {
            return help.handle_mouse(mouse);
        }
        if self.is_info_open() {
            return self.detail.handle_mouse(mouse);
        }
        let position = Position::new(mouse.column, mouse.row);
        if self.phase == InventoryPhase::ChooseView
            && self.view_area.contains(position)
            && matches!(
                mouse.kind,
                MouseEventKind::ScrollDown | MouseEventKind::ScrollUp
            )
        {
            self.view_cursor = if mouse.kind == MouseEventKind::ScrollDown {
                (self.view_cursor + 3).min(5)
            } else {
                self.view_cursor.saturating_sub(3)
            };
            return true;
        }
        if mouse.kind == MouseEventKind::Down(MouseButton::Left)
            && let Some((_, key)) = self
                .mouse_keys
                .iter()
                .find(|(area, _)| area.contains(position))
        {
            self.handle_key(KeyEvent::new(*key, KeyModifiers::NONE));
            return true;
        }
        if !matches!(self.phase, InventoryPhase::Browse | InventoryPhase::Search) {
            return false;
        }
        match mouse.kind {
            MouseEventKind::ScrollDown if self.list_area.contains(position) => self.scroll_list(3),
            MouseEventKind::ScrollUp if self.list_area.contains(position) => self.scroll_list(-3),
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some((_, row)) = self
                    .mouse_rows
                    .iter()
                    .find(|(area, _)| area.contains(position))
                {
                    self.browser.state.select(Some(*row));
                    self.toggle();
                } else {
                    return false;
                }
            }
            _ => return false,
        }
        true
    }

    /// Toggle the row's exact ID, never its descendants or substitutions.
    pub(crate) fn toggle(&mut self) {
        if let Some(index) = self.current_index() {
            let id = self.catalog.ingredients()[index].id.clone();
            let state = if self.stock_state(&id) == StockState::InStock {
                StockState::NotInStock
            } else {
                StockState::InStock
            };
            self.draft
                .set(&id, state, &self.catalog)
                .expect("catalog ID");
            self.refresh();
        }
    }

    /// Toggle partial stock; an active/absent item becomes partial, partial becomes absent.
    fn toggle_partial(&mut self) {
        if let Some(index) = self.current_index() {
            let id = self.catalog.ingredients()[index].id.clone();
            let state = if self.stock_state(&id) == StockState::Partial {
                StockState::NotInStock
            } else {
                StockState::Partial
            };
            self.draft
                .set(&id, state, &self.catalog)
                .expect("catalog ID");
            self.refresh();
        }
    }

    /// Move within visible rows without wrapping or toggling checks.
    fn move_by(&mut self, change: isize) {
        self.browser.move_by(change, self.rows.len());
    }

    /// Move the cursor and checkbox viewport together without changing inventory states.
    fn scroll_list(&mut self, change: isize) {
        let (selected, offset) = crate::scrolling::list_position(
            self.browser.state.selected(),
            self.browser.state.offset(),
            self.rows.len(),
            usize::from(self.list_area.height.saturating_sub(2)),
            change,
        );
        self.browser.state.select(selected);
        *self.browser.state.offset_mut() = offset;
    }

    /// Enter filename editing with a cancelable copy of the current path.
    fn begin_rename(&mut self, from_save: bool) {
        self.filename = self.path.to_string_lossy().into_owned();
        self.rename_from_save = from_save;
        self.phase = InventoryPhase::Rename;
        self.notice = None;
    }

    /// Edit a Unicode filename; acceptance never creates or replaces a file.
    fn rename_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.phase = if self.rename_from_save {
                    InventoryPhase::ConfirmSave
                } else {
                    InventoryPhase::Browse
                }
            }
            KeyCode::Enter if key.kind == KeyEventKind::Press => {
                let path = if self.filename == self.path.to_string_lossy() {
                    self.path.clone()
                } else {
                    PathBuf::from(&self.filename)
                };
                if valid_path(&path) {
                    self.path = path;
                    self.notice = None;
                    self.phase = if self.rename_from_save {
                        InventoryPhase::ConfirmSave
                    } else {
                        InventoryPhase::Browse
                    };
                } else {
                    self.notice =
                        Some("Enter a nonblank filename without control characters.".into());
                }
            }
            KeyCode::Backspace => {
                self.filename.pop();
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.filename.clear()
            }
            KeyCode::Char(c)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                    && !c.is_control() =>
            {
                self.filename.push(c)
            }
            _ => {}
        }
    }

    /// Edit/cancel a live fuzzy filter without touching checked IDs.
    fn search_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::PageDown => self.scroll_list(
                isize::try_from(self.list_area.height.saturating_sub(2).max(1)).unwrap_or(1),
            ),
            KeyCode::PageUp => self.scroll_list(
                -isize::try_from(self.list_area.height.saturating_sub(2).max(1)).unwrap_or(1),
            ),
            KeyCode::Enter => {
                self.phase = InventoryPhase::Browse;
                self.search = None;
            }
            KeyCode::Esc => {
                let original = self.search.take().expect("search rollback exists");
                self.browser.query = original.query;
                self.refresh();
                self.browser.restore(&self.rows, original.selected_item);
                self.phase = InventoryPhase::Browse;
            }
            KeyCode::Down => self.move_by(1),
            KeyCode::Up => self.move_by(-1),
            KeyCode::Char('j') if key.modifiers.contains(KeyModifiers::CONTROL) => self.move_by(1),
            KeyCode::Char('k') if key.modifiers.contains(KeyModifiers::CONTROL) => self.move_by(-1),
            KeyCode::Backspace => {
                self.browser.query.pop();
                self.refresh();
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.browser.query.clear();
                self.refresh();
            }
            KeyCode::Char(c)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                    && !c.is_control() =>
            {
                self.browser.query.push(c);
                self.refresh();
            }
            _ => {}
        }
    }

    /// Ask for replacement before writing an already existing regular file.
    fn request_save(&mut self) {
        match fs::symlink_metadata(&self.path) {
            Ok(metadata) if metadata.is_file() => self.phase = InventoryPhase::ConfirmReplace,
            Ok(_) => {
                self.notice = Some("Choose a regular file, not a directory or symlink.".into());
                self.phase = InventoryPhase::Browse;
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => self.save(false),
            Err(error) => {
                self.notice = Some(error.to_string());
                self.phase = InventoryPhase::Browse;
            }
        }
    }

    /// Save after confirmation; errors leave the complete draft editable.
    fn save(&mut self, replace: bool) {
        match self.draft.write_file(&self.path, replace) {
            Ok(()) => {
                self.saved = Some(self.path.clone());
                self.phase = InventoryPhase::Finished;
            }
            Err(CatalogError::Write { source, .. })
                if !replace && source.kind() == io::ErrorKind::AlreadyExists =>
            {
                self.phase = InventoryPhase::ConfirmReplace
            }
            Err(error) => {
                self.notice = Some(error.to_string());
                self.phase = InventoryPhase::Browse;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    //! External browser effects stay deferred and cannot mutate stock.

    use super::*;
    use crate::Theme;
    use divebar::{Catalog, InventoryDraft};

    /// Both keyboard and shared chooser activation preserve a draft on browser failure.
    #[test]
    fn store_activation_defers_url_opening() {
        let ingredient = toml::from_str(
            "id='gin'\nname='Gin'\nstore_links=[{name='Product',url='https://example.com/gin'}]",
        )
        .unwrap();
        let catalog = Catalog::new(vec![ingredient], vec![]).unwrap();
        let mut editor = InventoryEditor::with_theme(
            catalog,
            "Inventory.txt",
            InventoryDraft::default(),
            Theme::monochrome(),
        )
        .unwrap();
        editor.handle_key(KeyEvent::new(KeyCode::Char('^'), KeyModifiers::NONE));
        assert!(editor.detail.pending_url.is_none());
        editor.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        editor.detail.open_pending_url_with(|url| {
            assert_eq!(url, "https://example.com/gin");
            Err(io::Error::other("browser missing"))
        });
        assert!(
            editor
                .detail
                .notice
                .as_ref()
                .unwrap()
                .contains("browser missing")
        );
        assert!(editor.detail.is_shopping_open());
        assert_eq!(editor.selected_count(), 0);
        let mut repeat = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        repeat.kind = KeyEventKind::Repeat;
        editor.handle_key(repeat);
        editor
            .detail
            .open_pending_url_with(|_| panic!("repeat cannot open a URL"));
    }

    /// Checkbox paging uses real content height, with bounded pointer routing and no stock changes.
    #[test]
    fn inventory_pages_wheels_and_scrollbars() {
        use crossterm::event::{MouseEvent, MouseEventKind};
        use ratatui::{Terminal, backend::TestBackend};

        let ingredients = (0..60)
            .map(|n| toml::from_str(&format!("id='item-{n}'\nname='Item {n:02}'")).unwrap())
            .collect();
        let catalog = Catalog::new(ingredients, vec![]).unwrap();
        let mut editor = InventoryEditor::with_theme(
            catalog,
            "Inventory.txt",
            InventoryDraft::default(),
            Theme::monochrome(),
        )
        .unwrap();
        let mut terminal = Terminal::new(TestBackend::new(100, 20)).unwrap();
        terminal.draw(|frame| editor.draw(frame)).unwrap();
        let area = editor.list_area;
        let rows = usize::from(area.height - 2);
        assert!(
            (area.y + 1..area.bottom() - 1)
                .any(|y| terminal.backend().buffer()[(area.right() - 1, y)].symbol() == "█")
        );
        editor.handle_key(KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE));
        assert_eq!(editor.browser.state.selected(), Some(rows));
        assert_eq!(editor.browser.state.offset(), rows);
        editor.handle_key(KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE));
        assert_eq!(editor.browser.state.selected(), Some(0));
        let mut mouse = MouseEvent {
            kind: MouseEventKind::ScrollDown,
            column: area.x + 1,
            row: area.y + 1,
            modifiers: KeyModifiers::NONE,
        };
        assert!(editor.handle_mouse(mouse));
        assert_eq!(editor.browser.state.selected(), Some(3));
        assert_eq!(editor.browser.state.offset(), 3);
        assert_eq!(editor.selected_count(), 0);
        mouse.row = 0;
        assert!(!editor.handle_mouse(mouse));
        editor.handle_key(KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE));
        let mut small = Terminal::new(TestBackend::new(80, 20)).unwrap();
        small.draw(|frame| editor.draw(frame)).unwrap();
        let rows = usize::from(editor.list_area.height.saturating_sub(2).max(1));
        editor.handle_key(KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE));
        assert_eq!(editor.browser.state.selected(), Some(3 + rows));
        editor.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        editor.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::NONE));
        small.draw(|frame| editor.draw(frame)).unwrap();
        editor.handle_key(KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
        small.draw(|frame| editor.draw(frame)).unwrap();
        assert_eq!(editor.view_offset, 0);
        assert!(
            editor
                .mouse_keys
                .iter()
                .any(|(_, key)| *key == KeyCode::Char('6'))
        );
        assert!(!editor.handle_mouse(mouse));
        assert_eq!(editor.selected_count(), 0);
    }
}
