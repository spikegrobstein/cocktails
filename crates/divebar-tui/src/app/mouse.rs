//! Mouse transitions use the clipped hit map produced by rendering.

use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Position;

use crate::{App, Mode, mouse_action::MouseAction};

impl App {
    /// Select a visible list row on an unmodified left-button press.
    ///
    /// Returns whether an action was handled. Headers, borders, empty space,
    /// modified clicks, releases, drags, motion, and other buttons are ignored.
    /// Overlay state is checked again so a stale map cannot click through a modal.
    pub fn handle_mouse(&mut self, event: MouseEvent) -> bool {
        if event.kind != MouseEventKind::Down(MouseButton::Left) || !event.modifiers.is_empty() {
            return false;
        }
        let point = Position::new(event.column, event.row);
        let Some(action) = self
            .mouse_regions
            .iter()
            .rev()
            .find(|region| region.area.contains(point))
            .map(|region| region.action)
        else {
            return false;
        };

        if self.modal.is_some() || self.shopping.is_some() || self.recent_modal.is_some() {
            return false;
        }
        match action {
            MouseAction::Ingredient(index) => {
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
        }
        true
    }
}
