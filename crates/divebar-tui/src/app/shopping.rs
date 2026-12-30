//! Context-sensitive shopping menus and deferred URL opening.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use divebar::{Ingredient, StoreLink};

use crate::{
    App, LinkTarget, Mode, detail_target::DetailTarget, link_target::web_url,
    shopping_modal::ShoppingModal,
};

impl App {
    /// Whether the ingredient store-link chooser is open.
    pub fn is_shopping_open(&self) -> bool {
        self.shopping.is_some()
    }

    /// Ingredient owning the currently open store-link chooser.
    pub fn shopping_ingredient(&self) -> Option<&Ingredient> {
        self.shopping
            .as_ref()
            .map(|menu| &self.catalog.ingredients()[menu.ingredient])
    }

    /// Product/search links in the open menu, or an empty slice if it is closed.
    pub fn shopping_links(&self) -> &[StoreLink] {
        self.shopping
            .as_ref()
            .map_or(&[], |menu| menu.links.as_slice())
    }

    /// Highlighted store-link destination, if the menu contains any entries.
    pub fn selected_shopping_link(&self) -> Option<&StoreLink> {
        let menu = self.shopping.as_ref()?;
        menu.state
            .selected()
            .and_then(|index| menu.links.get(index))
    }

    /// Current ingredient page, or an explicitly focused ingredient in a recipe.
    pub(crate) fn shopping_context(&self) -> Option<usize> {
        if let Some(view) = &self.modal {
            if let DetailTarget::Ingredient(index) = view.target {
                return Some(index);
            }
        } else if self.mode == Mode::Ingredients {
            return self
                .ingredients
                .state
                .selected()
                .and_then(|position| self.ingredient_rows.get(position))
                .copied();
        } else if !self.details_active {
            return None;
        }

        if let Some(LinkTarget::Ingredient(id)) = self.focused_link() {
            self.catalog
                .ingredients()
                .iter()
                .position(|ingredient| ingredient.id == id)
        } else {
            None
        }
    }

    /// Open a menu only in an ingredient context; preserve underlying focus and history.
    pub(crate) fn open_shopping(&mut self) {
        if let Some(index) = self.shopping_context() {
            self.shopping = Some(ShoppingModal::new(
                index,
                self.catalog.ingredients()[index].shopping_links(),
            ));
            self.notice = None;
        }
    }

    /// Handle chooser keys without leaking movement or activation into the page underneath.
    pub(crate) fn handle_shopping(&mut self, key: KeyEvent) {
        let menu = self.shopping.as_mut().expect("shopping menu is open");
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => menu.move_by(false),
            KeyCode::Up | KeyCode::Char('k') | KeyCode::BackTab => menu.move_by(true),
            KeyCode::Tab => menu.move_by(key.modifiers.contains(KeyModifiers::SHIFT)),
            KeyCode::Home => menu.state.select((!menu.links.is_empty()).then_some(0)),
            KeyCode::End => menu.state.select(menu.links.len().checked_sub(1)),
            KeyCode::Esc | KeyCode::Left | KeyCode::Char('h') => self.shopping = None,
            KeyCode::Char('^') if key.kind == KeyEventKind::Press => self.shopping = None,
            KeyCode::Enter | KeyCode::Right | KeyCode::Char('l')
                if key.kind == KeyEventKind::Press =>
            {
                if let Some(link) = self.selected_shopping_link() {
                    self.pending_url = web_url(&link.url);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    //! No browser activity occurs until activation, and failures preserve the chooser.

    use super::*;

    /// Direct links work independently of search opt-in and activation repeats are ignored.
    #[test]
    fn chooser_defers_browser_effects() {
        let ingredient = toml::from_str("id='campari'\nname='Campari'\nstore_links=[{name='Product',url='https://example.com/campari'}]").unwrap();
        let mut app = App::new(
            divebar::Catalog::new(vec![ingredient], vec![]).unwrap(),
            None,
            false,
        );
        // This fixture has no recipes; reveal unused ingredients before shopping.
        app.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::NONE));
        app.handle_key(KeyEvent::new(KeyCode::Char('^'), KeyModifiers::NONE));
        assert!(app.pending_url.is_none());
        app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        app.open_pending_url_with(|url| {
            assert_eq!(url, "https://example.com/campari");
            Err(std::io::Error::other("browser missing"))
        });
        assert!(app.is_shopping_open() && !app.should_quit());
        assert!(app.notice.as_ref().unwrap().contains("browser missing"));
        let mut repeat = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        repeat.kind = KeyEventKind::Repeat;
        app.handle_key(repeat);
        app.open_pending_url_with(|_| panic!("repeat must not open another browser"));
    }
}
