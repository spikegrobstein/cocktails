//! Detail documents, link traversal, explicit visits, and deferred browser effects.

use std::io;

use crate::{
    App, LinkTarget, Mode, detail_document::DetailDocument, detail_target::DetailTarget,
    detail_view::DetailView, details, link_cursor::LinkCursor, link_target::web_url,
};

impl App {
    /// Currently focused link, or none before the first link movement in this view.
    pub fn focused_link(&self) -> Option<LinkTarget> {
        let selected = self.link_cursor().selected?;
        let document = self.current_document();
        document.links.get(selected).map(|link| link.target.clone())
    }

    /// Build semantic content for the modal or current side-panel selection.
    pub(crate) fn current_document(&self) -> DetailDocument {
        let target = self.current_target();
        match target {
            Some(DetailTarget::Ingredient(index)) => details::ingredient(
                &self.catalog,
                &self.catalog.ingredients()[index],
                self.use_counts[index],
                self.include_subtypes,
                &self.theme,
            ),
            Some(DetailTarget::Recipe(index)) => details::recipe(
                &self.catalog,
                &self.catalog.recipes()[index],
                self.effective_inventory(),
                &self.theme,
            ),
            None => DetailDocument::plain(vec!["No items match.".into()]),
        }
    }

    /// Resolve the current catalog item without consulting displayed text.
    pub(crate) fn current_target(&self) -> Option<DetailTarget> {
        self.modal.as_ref().map(|view| view.target).or_else(|| {
            if self.mode == Mode::Ingredients {
                self.ingredients
                    .state
                    .selected()
                    .and_then(|position| self.ingredient_rows.get(position))
                    .copied()
                    .map(DetailTarget::Ingredient)
            } else {
                self.active_recipe_index().map(DetailTarget::Recipe)
            }
        })
    }

    /// Borrow the active detail cursor without changing list focus.
    pub(crate) fn link_cursor(&self) -> &LinkCursor {
        self.modal
            .as_ref()
            .map_or(&self.preview_cursor, |view| &view.cursor)
    }

    /// Mutably borrow link focus for the active viewport.
    pub(crate) fn link_cursor_mut(&mut self) -> &mut LinkCursor {
        self.modal
            .as_mut()
            .map_or(&mut self.preview_cursor, |view| &mut view.cursor)
    }

    /// Focus the side details if necessary and cycle through links in document order.
    pub(crate) fn move_link(&mut self, backward: bool) {
        let count = self.current_document().links.len();
        if self.modal.is_none() {
            self.details_active = true;
        }
        self.link_cursor_mut().step(count, backward);
    }

    /// Follow exactly the focused destination, leaving filters and the underlying list alone.
    pub(crate) fn follow_link(&mut self) {
        let link = self.focused_link();
        if self.modal.is_none()
            && matches!(
                link,
                Some(LinkTarget::Ingredient(_) | LinkTarget::Recipe(_))
            )
            && let Some(target) = self.current_target()
        {
            let view = DetailView {
                target,
                scroll: self.detail_scroll,
                max_scroll: self.detail_max_scroll,
                cursor: self.preview_cursor.clone(),
            };
            self.history.visit(view.clone());
            self.modal = Some(view);
            self.remember(target);
        }

        match link {
            Some(LinkTarget::Ingredient(id)) => {
                if let Some(index) = self
                    .catalog
                    .ingredients()
                    .iter()
                    .position(|item| item.id == id)
                {
                    self.visit(DetailTarget::Ingredient(index));
                }
            }
            Some(LinkTarget::Recipe(id)) => {
                if let Some(index) = self.catalog.recipes().iter().position(|item| item.id == id) {
                    self.visit(DetailTarget::Recipe(index));
                }
            }
            Some(LinkTarget::Url(url)) => self.pending_url = web_url(&url),
            None => {}
        }
    }

    /// Open an internal page, saving the previous modal's focus and scroll position.
    pub(crate) fn visit(&mut self, target: DetailTarget) {
        self.shopping = None;
        if let Some(view) = &self.modal {
            self.history.save(view);
        }
        let view = DetailView {
            target,
            scroll: 0,
            max_scroll: 0,
            cursor: Default::default(),
        };
        self.history.visit(view.clone());
        self.modal = Some(view);
        self.remember(target);
        self.notice = None;
    }

    /// Move a destination to the front without duplicating it or altering history.
    pub(crate) fn remember(&mut self, target: DetailTarget) {
        self.recent_items.retain(|item| *item != target);
        self.recent_items.insert(0, target);
    }

    /// Consume one browser request through an injected cross-platform opener.
    ///
    /// Browser failures are nonfatal. Keeping effects outside key handling lets tests
    /// verify URLs and failures without launching a real browser.
    pub(crate) fn open_pending_url_with(&mut self, open: impl FnOnce(&str) -> io::Result<()>) {
        let Some(url) = self.pending_url.take().and_then(|url| web_url(&url)) else {
            return;
        };
        self.notice = open(&url)
            .err()
            .map(|error| format!("Could not open browser: {error}"));
    }
}

#[cfg(test)]
mod tests {
    //! Browser effects are consumed once and do not terminate the application.

    use super::*;

    /// The exact URL is forwarded once; failures are visible and do not alter the view.
    #[test]
    fn browser_requests_and_failures() {
        let mut app = App::new(divebar::Catalog::new(vec![], vec![]).unwrap(), None, false);
        app.pending_url = Some("https://example.com/a?q=1".into());
        app.open_pending_url_with(|url| {
            assert_eq!(url, "https://example.com/a?q=1");
            Err(io::Error::other("no browser installed"))
        });
        assert!(
            app.notice
                .as_ref()
                .unwrap()
                .contains("no browser installed")
        );
        assert!(!app.should_quit());
        app.open_pending_url_with(|_| panic!("request must be consumed"));

        app.pending_url = Some("file:///etc/passwd".into());
        app.open_pending_url_with(|_| panic!("non-web URL must not launch"));

        app.pending_url = Some("https://example.com".into());
        app.open_pending_url_with(|_| Ok(()));
        assert!(app.notice.is_none());
    }

    /// Source activation queues an exact URL; repeated Enter events cannot relaunch it.
    #[test]
    fn focused_source_activation() {
        use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
        let ingredient = toml::from_str("id='gin'\nname='Gin'").unwrap();
        let recipe = toml::from_str("id='sipper'\nname='Sipper'\ningredients=[{ingredient='gin',amount='1',unit='fl_oz'}]\ninstructions=['Stir.']\nsources=['Book, page 1','https://example.com/source']").unwrap();
        let mut app = App::new(
            divebar::Catalog::new(vec![ingredient], vec![recipe]).unwrap(),
            None,
            false,
        );
        app.visit(DetailTarget::Recipe(0));
        app.move_link(true);
        assert_eq!(
            app.focused_link(),
            Some(LinkTarget::Url("https://example.com/source".into()))
        );
        app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        app.open_pending_url_with(|url| {
            assert_eq!(url, "https://example.com/source");
            Err(io::Error::other("no browser installed"))
        });
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 20)).unwrap();
        terminal.draw(|frame| app.draw(frame)).unwrap();
        let buffer = terminal.backend().buffer();
        let text: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
        assert!(text.contains("Could not open browser: no browser installed"));

        let mut repeat = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        repeat.kind = KeyEventKind::Repeat;
        app.handle_key(repeat);
        app.open_pending_url_with(|_| panic!("repeat must not relaunch the browser"));
        assert!(app.modal_recipe().is_some());
        assert!(app.history.travel(false).is_none());
    }
}
