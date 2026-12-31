//! Mouse transitions use the clipped hit map produced by rendering.

use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Position;

use crate::{App, Mode, mouse_action::MouseAction};

impl App {
    /// Select/activate a left-click target, or scroll the pane under the wheel pointer.
    ///
    /// Returns whether an action was handled. Clicks on headers, borders, and empty
    /// space are ignored, as are modified events, releases, drags, and motion.
    /// The wheel scrolls three rows in the pane under the pointer, not keyboard focus.
    /// Overlay state is checked again so a stale map cannot click through a modal.
    pub fn handle_mouse(&mut self, event: MouseEvent) -> bool {
        if self.needs_resize {
            return false;
        }
        if let Some(help) = &mut self.help {
            return help.handle_mouse(event);
        }
        if event.modifiers.is_empty()
            && matches!(
                event.kind,
                MouseEventKind::ScrollDown | MouseEventKind::ScrollUp
            )
        {
            let point = Position::new(event.column, event.row);
            let region = self
                .scroll_regions
                .iter()
                .rev()
                .find(|region| region.area.contains(point))
                .copied();
            return region.is_some_and(|region| {
                self.scroll_pane(
                    region,
                    if event.kind == MouseEventKind::ScrollDown {
                        3
                    } else {
                        -3
                    },
                )
            });
        }
        if event.kind != MouseEventKind::Down(MouseButton::Left) || !event.modifiers.is_empty() {
            return false;
        }
        let point = Position::new(event.column, event.row);
        let Some(action) = self
            .mouse_regions
            .iter()
            .rev()
            .find(|region| region.area.contains(point))
            .map(|region| region.action.clone())
        else {
            return false;
        };

        match action {
            MouseAction::Tab(mode) => {
                if self.modal.is_some()
                    || self.shopping.is_some()
                    || self.recent_modal.is_some()
                    || self.search.is_some()
                {
                    return false;
                }
                self.switch_mode(mode);
            }
            MouseAction::Ingredient(index) => {
                if self.modal.is_some() || self.shopping.is_some() || self.recent_modal.is_some() {
                    return false;
                }
                if self.mode == Mode::Recipes
                    || (self.search.is_some() && self.mode != Mode::Ingredients)
                {
                    return false;
                }
                let Some(position) = self.ingredient_rows.iter().position(|&item| item == index)
                else {
                    return false;
                };
                if self.mode == Mode::IngredientRecipes
                    && self.ingredients.state.selected() != Some(position)
                {
                    self.drill.query.clear();
                    self.drill.state.select(None);
                }
                self.ingredients.state.select(Some(position));
                self.reset_details();
                self.refresh();
            }
            MouseAction::Recipe(index) => {
                if self.modal.is_some() || self.shopping.is_some() || self.recent_modal.is_some() {
                    return false;
                }
                let Some(position) = self
                    .active_recipe_rows()
                    .iter()
                    .position(|&item| item == index)
                else {
                    return false;
                };
                self.active_browser_mut().state.select(Some(position));
                self.reset_details();
            }
            MouseAction::DetailLink {
                owner,
                index,
                target,
            } => {
                if self.shopping.is_some()
                    || self.recent_modal.is_some()
                    || self.search.is_some()
                    || self.current_target() != Some(owner)
                {
                    return false;
                }
                if self
                    .current_document()
                    .links
                    .get(index)
                    .is_none_or(|link| link.target != target)
                {
                    return false;
                }
                self.link_cursor_mut().selected = Some(index);
                self.link_cursor_mut().reveal = true;
                if self.modal.is_none() {
                    self.details_active = true;
                }
                self.follow_link();
            }
            MouseAction::RecentItem { index, target } => {
                let Some(menu) = &self.recent_modal else {
                    return false;
                };
                if self.shopping.is_some() || menu.items.get(index) != Some(&target) {
                    return false;
                }
                self.recent_modal = None;
                self.visit(target);
            }
            MouseAction::ShoppingItem {
                ingredient,
                index,
                url,
            } => {
                let Some(menu) = &mut self.shopping else {
                    return false;
                };
                if self.recent_modal.is_some()
                    || menu.ingredient != ingredient
                    || menu.links.get(index).is_none_or(|link| link.url != url)
                {
                    return false;
                }
                menu.state.select(Some(index));
                self.pending_url = crate::link_target::web_url(&url);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    //! Link activation uses actual rendered regions and never launches browsers in tests.

    use super::*;
    use crate::{LinkTarget, detail_target::DetailTarget};
    use crossterm::event::KeyModifiers;

    /// Fixture whose long ingredient name wraps even in a full-screen viewport.
    fn app() -> App {
        let ingredient = toml::from_str("id='gin'\nname='界界 A Very Long Botanical Gin Name With Several Words And More Words To Ensure Wrapping Even In Eighty Columns'\nstore_search=true").unwrap();
        let recipe = toml::from_str("id='sipper'\nname='Sipper'\ningredients=[{ingredient='gin',amount='1',unit='fl_oz'}]\ninstructions=['Stir.']\nsources=['https://example.com/a?q=1']").unwrap();
        let mut app = App::new(
            divebar::Catalog::new(vec![ingredient], vec![recipe]).unwrap(),
            None,
            false,
        );
        app.visit(DetailTarget::Recipe(0));
        app
    }

    /// Draw a small real frame to populate clipped/Unicode-aware hit regions.
    fn draw(app: &mut App) {
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| app.draw(frame)).unwrap();
    }

    /// Click the top-left cell of a selected rendered region.
    fn click(app: &mut App, area: ratatui::layout::Rect) -> bool {
        app.handle_mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: area.x,
            row: area.y,
            modifiers: KeyModifiers::NONE,
        })
    }

    /// A URL click queues its complete target, preserving the in-app navigation history.
    #[test]
    fn clicked_source_queues_full_url() {
        let mut app = app();
        draw(&mut app);
        let area = app
            .mouse_regions
            .iter()
            .find(|region| {
                matches!(
                    &region.action,
                    MouseAction::DetailLink {
                        target: LinkTarget::Url(_),
                        ..
                    }
                )
            })
            .unwrap()
            .area;
        assert!(click(&mut app, area));
        app.open_pending_url_with(|url| {
            assert_eq!(url, "https://example.com/a?q=1");
            Ok(())
        });
        assert_eq!(app.modal_recipe().unwrap().id, "sipper");
        assert_eq!(app.recent_items().count(), 1);
    }

    /// Continuation fragments activate their link, while stale page maps are rejected.
    #[test]
    fn wrapped_links_and_stale_regions() {
        let mut app = app();
        draw(&mut app);
        let regions: Vec<_> = app
            .mouse_regions
            .iter()
            .filter(|region| {
                matches!(
                    &region.action,
                    MouseAction::DetailLink {
                        target: LinkTarget::Ingredient(_),
                        ..
                    }
                )
            })
            .map(|r| r.area)
            .collect();
        assert!(regions.len() > 1);
        assert!(click(&mut app, *regions.last().unwrap()));
        assert_eq!(app.modal_ingredient().unwrap().id, "gin");
        // No draw yet: the map still belongs to the old recipe.
        assert!(!click(&mut app, regions[0]));
    }

    /// Clicking a search entry sends its encoded ingredient query through the same browser path.
    #[test]
    fn clicked_store_search_queues_url() {
        let mut app = app();
        app.move_link(false);
        app.open_shopping();
        draw(&mut app);
        let area = app
            .mouse_regions
            .iter()
            .find(|region| matches!(&region.action, MouseAction::ShoppingItem { index: 1, .. }))
            .unwrap()
            .area;
        assert!(click(&mut app, area));
        app.open_pending_url_with(|url| {
            let parsed = url::Url::parse(url).unwrap();
            assert_eq!(parsed.host_str(), Some("curiada.com"));
            assert_eq!(
                parsed.query_pairs().next().unwrap().1,
                "界界 A Very Long Botanical Gin Name With Several Words And More Words To Ensure Wrapping Even In Eighty Columns"
            );
            Ok(())
        });
        assert!(app.is_shopping_open());
    }
}
