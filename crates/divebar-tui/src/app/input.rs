//! Keyboard transitions, layered Escape handling, search rollback, and bounded scrolling.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::{App, Mode, detail_target::DetailTarget, search_session::SearchSession};

impl App {
    /// Apply one key event without requiring a live terminal.
    ///
    /// Release events are ignored. Search editing takes priority over shortcuts;
    /// modal navigation takes priority over underlying lists. Ctrl-C always quits.
    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.kind == KeyEventKind::Release {
            return;
        }

        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.quit = true;
            return;
        }

        if self.needs_resize {
            if key.code == KeyCode::Char('q')
                && !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
            {
                self.quit = true;
            }
            return;
        }

        if let Some(help) = &mut self.help {
            if help.handle_key(key) {
                self.help = None;
            }
            return;
        }
        if self.search.is_none()
            && key.code == KeyCode::Char('?')
            && !key
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            if key.kind == KeyEventKind::Press {
                self.help = Some(crate::help_modal::HelpModal::new(false));
            }
            return;
        }

        if !key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
            && matches!(key.code, KeyCode::PageDown | KeyCode::PageUp)
        {
            self.page_scroll(key.code == KeyCode::PageDown);
            return;
        }

        if self.search.is_some() {
            self.handle_search(key);
            return;
        }

        if key.modifiers.contains(KeyModifiers::CONTROL) {
            return;
        }

        // Traditional terminals send literal braces; enhanced protocols may retain
        // the bracket key plus Shift. Neither form conflicts with Escape.
        if !key.modifiers.contains(KeyModifiers::ALT) {
            let direction = match key.code {
                KeyCode::Char('{') => Some(false),
                KeyCode::Char('}') => Some(true),
                KeyCode::Char('[') if key.modifiers.contains(KeyModifiers::SHIFT) => Some(false),
                KeyCode::Char(']') if key.modifiers.contains(KeyModifiers::SHIFT) => Some(true),
                _ => None,
            };
            if let Some(forward) = direction {
                self.travel_history(forward);
                return;
            }
        }

        if key.code == KeyCode::Char('q') {
            self.quit = true;
            return;
        }

        if key.code == KeyCode::Char('H')
            || (key.code == KeyCode::Char('h') && key.modifiers.contains(KeyModifiers::SHIFT))
        {
            if key.kind == KeyEventKind::Press {
                self.shopping = None;
                self.recent_modal = if self.recent_modal.is_some() {
                    None
                } else {
                    Some(crate::recent_modal::RecentModal::new(
                        self.recent_items.clone(),
                    ))
                };
            }
            return;
        }

        if self.shopping.is_some() {
            self.handle_shopping(key);
            return;
        }

        if let Some(recent) = &mut self.recent_modal {
            match key.code {
                KeyCode::Down | KeyCode::Char('j') => recent.move_by(false),
                KeyCode::Up | KeyCode::Char('k') | KeyCode::BackTab => recent.move_by(true),
                KeyCode::Tab => recent.move_by(key.modifiers.contains(KeyModifiers::SHIFT)),
                KeyCode::Home => recent.state.select((!recent.items.is_empty()).then_some(0)),
                KeyCode::End => recent.state.select(recent.items.len().checked_sub(1)),
                KeyCode::Esc | KeyCode::Left | KeyCode::Char('h') => self.recent_modal = None,
                KeyCode::Enter | KeyCode::Right | KeyCode::Char('l')
                    if key.kind == KeyEventKind::Press =>
                {
                    if let Some(target) = recent
                        .state
                        .selected()
                        .and_then(|index| recent.items.get(index))
                        .copied()
                    {
                        self.recent_modal = None;
                        self.visit(target);
                    }
                }
                _ => {}
            }
            return;
        }

        if key.code == KeyCode::Char('^') && !key.modifiers.contains(KeyModifiers::ALT) {
            if key.kind == KeyEventKind::Press {
                self.open_shopping();
            }
            return;
        }

        if self.modal.is_some() {
            match key.code {
                KeyCode::Esc => {
                    if let Some(view) = self.modal.take() {
                        self.history.save(&view);
                    }
                }
                KeyCode::Down | KeyCode::Char('j') => self.move_link(false),
                KeyCode::Up | KeyCode::Char('k') | KeyCode::BackTab => self.move_link(true),
                KeyCode::Tab => self.move_link(key.modifiers.contains(KeyModifiers::SHIFT)),
                KeyCode::Enter if key.kind == KeyEventKind::Press => self.follow_link(),
                KeyCode::Home => self.modal.as_mut().expect("modal is open").scroll = 0,
                KeyCode::End => {
                    let modal = self.modal.as_mut().expect("modal is open");
                    modal.scroll = modal.max_scroll;
                }
                _ => {}
            }

            return;
        }

        if matches!(key.code, KeyCode::Tab | KeyCode::BackTab) {
            self.move_link(
                key.code == KeyCode::BackTab || key.modifiers.contains(KeyModifiers::SHIFT),
            );
            return;
        }

        if self.details_active {
            match key.code {
                KeyCode::Down | KeyCode::Char('j') => self.move_link(false),
                KeyCode::Up | KeyCode::Char('k') => self.move_link(true),
                KeyCode::Enter if key.kind == KeyEventKind::Press => self.follow_link(),
                KeyCode::Esc | KeyCode::Left | KeyCode::Char('h') => self.details_active = false,
                _ => {}
            }
            return;
        }

        match key.code {
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Home => self.move_selection(isize::MIN),
            KeyCode::End => self.move_selection(isize::MAX),
            KeyCode::Char('/') => self.start_search(),
            KeyCode::Char('1' | 'i') => self.switch_mode(Mode::Ingredients),
            KeyCode::Char('2' | 'b') => self.switch_mode(Mode::Recipes),
            KeyCode::Char('S') => self.reverse_sort(),
            KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::SHIFT) => {
                self.reverse_sort()
            }
            KeyCode::Char('s') => {
                let browser = self.active_browser_mut();
                browser.sort = browser.order().next();
                self.refresh();
            }
            KeyCode::Char('a') if self.inventory.is_some() => {
                self.available_only = !self.available_only;
                self.refresh();
                self.reset_details();
            }
            KeyCode::Char('c') if self.mode != Mode::Recipes => {
                self.include_subtypes = !self.include_subtypes;
                self.refresh();
                self.reset_details();
            }
            KeyCode::Char('f')
                if self.mode == Mode::Ingredients && key.kind == KeyEventKind::Press =>
            {
                self.used_only = !self.used_only;
                self.refresh();
                self.reset_details();
            }
            KeyCode::Char('r' | 'l') | KeyCode::Right if self.mode == Mode::Ingredients => {
                self.open_drill()
            }
            KeyCode::Enter if self.mode == Mode::Ingredients => self.open_drill(),
            KeyCode::Enter => self.open_recipe(),
            KeyCode::Esc | KeyCode::Left | KeyCode::Char('h')
                if self.mode == Mode::IngredientRecipes =>
            {
                self.switch_mode(Mode::Ingredients);
            }
            KeyCode::Esc => {
                self.active_browser_mut().query.clear();
                self.refresh();
                self.reset_details();
            }
            _ => {}
        }
    }

    /// Navigate the focused list without wrapping past its first/last row.
    fn move_selection(&mut self, direction: isize) {
        let length = if self.mode == Mode::Ingredients {
            self.ingredient_rows.len()
        } else {
            self.active_recipe_rows().len()
        };

        self.active_browser_mut().move_by(direction, length);
        self.reset_details();
    }

    /// Change modes, preserving each mode's independent query/sort/selection.
    pub(crate) fn switch_mode(&mut self, mode: Mode) {
        self.mode = mode;
        self.reset_details();
    }

    /// Open a fresh recipe drill-down for the currently selected ingredient.
    fn open_drill(&mut self) {
        if self.selected_ingredient().is_none() {
            return;
        }

        self.drill.query.clear();
        self.drill.state.select(None);
        self.mode = Mode::IngredientRecipes;
        self.refresh();
        self.reset_details();
    }

    /// Pin the selected recipe in an independent full-screen scroll viewport.
    fn open_recipe(&mut self) {
        if let Some(recipe) = self.active_recipe_index() {
            self.visit(DetailTarget::Recipe(recipe));
        }
    }

    /// Reopen the previous/next deliberate visit, preserving the current viewport.
    fn travel_history(&mut self, forward: bool) {
        self.recent_modal = None;
        self.shopping = None;
        if let Some(view) = &self.modal {
            self.history.save(view);
        }

        if let Some(view) = self.history.travel(forward) {
            self.remember(view.target);
            self.modal = Some(view);
        }
    }

    /// Reverse the current ordering without losing the selected item's identity.
    fn reverse_sort(&mut self) {
        let browser = self.active_browser_mut();
        browser.reversed = !browser.reversed;
        self.refresh();
    }

    /// Snapshot the current filter and catalog selection before live search editing.
    fn start_search(&mut self) {
        self.search = Some(SearchSession {
            query: self.active_browser().query.clone(),
            selected_item: self.active_item(),
        });
    }

    /// Edit a Unicode query, commit it, or restore the pre-search filter and item.
    fn handle_search(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('j') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.move_selection(1);
            }
            KeyCode::Char('k') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.move_selection(-1);
            }
            KeyCode::Enter => self.search = None,
            KeyCode::Esc => {
                let original = self.search.take().expect("search is active");
                self.active_browser_mut().query = original.query;
                self.refresh();

                let rows = if self.mode == Mode::Ingredients {
                    &self.ingredient_rows
                } else {
                    self.active_recipe_rows()
                };
                let position = original
                    .selected_item
                    .and_then(|index| rows.iter().position(|row| *row == index));

                if position.is_some() {
                    self.active_browser_mut().state.select(position);
                }

                self.reset_details();
            }
            KeyCode::Down => self.move_selection(1),
            KeyCode::Up => self.move_selection(-1),
            KeyCode::Backspace => {
                self.active_browser_mut().query.pop();
                self.refresh();
                self.reset_details();
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.active_browser_mut().query.clear();
                self.refresh();
                self.reset_details();
            }
            KeyCode::Char(character)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                self.active_browser_mut().query.push(character);
                self.refresh();
                self.reset_details();
            }
            _ => {}
        }
    }

    /// Bound scrolling to the last rendered side-panel or modal content extent.
    pub(crate) fn scroll_by(&mut self, change: i32) {
        if let Some(modal) = &mut self.modal {
            modal.scroll = modal
                .scroll
                .saturating_add_signed(change.clamp(i16::MIN.into(), i16::MAX.into()) as i16)
                .min(modal.max_scroll);
        } else {
            self.detail_scroll = self
                .detail_scroll
                .saturating_add_signed(change.clamp(i16::MIN.into(), i16::MAX.into()) as i16)
                .min(self.detail_max_scroll);
        }
    }

    /// Reset the side-panel viewport whenever its selected content changes.
    pub(crate) fn reset_details(&mut self) {
        self.detail_scroll = 0;
        self.detail_max_scroll = 0;
        self.preview_cursor = Default::default();
        self.details_active = false;
    }
}
