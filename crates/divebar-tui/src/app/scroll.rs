//! Full-viewport keyboard paging and pane-specific bounded wheel movement.

use crate::{
    App, Mode, scroll_region::ScrollRegion, scroll_target::ScrollTarget, scrolling::list_position,
};

/// Viewport paging, pointer routing, and scrollbar regression checks.
#[cfg(test)]
mod tests;

impl App {
    /// Scroll the keyboard-focused list, detail document, or topmost chooser by one viewport.
    pub(crate) fn page_scroll(&mut self, down: bool) {
        let target = if let Some(menu) = &self.shopping {
            ScrollTarget::Shopping(menu.ingredient)
        } else if self.recent_modal.is_some() {
            ScrollTarget::Recent
        } else if self.modal.is_some() || self.details_active {
            ScrollTarget::Details {
                owner: self.current_target(),
                modal: self.modal.is_some(),
            }
        } else if self.mode == Mode::Ingredients {
            ScrollTarget::Ingredients
        } else {
            ScrollTarget::Recipes(self.mode)
        };
        let region = self
            .scroll_regions
            .iter()
            .find(|region| region.target == target)
            .copied()
            .unwrap_or(ScrollRegion {
                area: Default::default(),
                rows: 1,
                target,
            });
        let amount = isize::try_from(region.rows.max(1)).unwrap_or(isize::MAX);
        self.scroll_pane(region, if down { amount } else { -amount });
    }

    /// Scroll only a still-visible pane; overlays never pass wheel events underneath.
    pub(crate) fn scroll_pane(&mut self, region: ScrollRegion, amount: isize) -> bool {
        let target = region.target;
        if let Some(menu) = &self.shopping {
            if target != ScrollTarget::Shopping(menu.ingredient) {
                return false;
            }
        } else if self.recent_modal.is_some() {
            if target != ScrollTarget::Recent {
                return false;
            }
        } else if self.modal.is_some()
            && !matches!(target, ScrollTarget::Details { modal: true, .. })
        {
            return false;
        }

        match target {
            ScrollTarget::Ingredients if self.mode != Mode::Recipes => {
                if self.search.is_some() && self.mode != Mode::Ingredients {
                    return false;
                }
                let (selected, offset) = list_position(
                    self.ingredients.state.selected(),
                    self.ingredients.state.offset(),
                    self.ingredient_rows.len(),
                    region.rows,
                    amount,
                );
                let changed = selected != self.ingredients.state.selected();
                self.ingredients.state.select(selected);
                *self.ingredients.state.offset_mut() = offset;
                if changed {
                    if self.mode == Mode::IngredientRecipes {
                        self.drill.query.clear();
                        self.drill.state.select(None);
                    }
                    self.reset_details();
                    self.refresh();
                }
            }
            ScrollTarget::Recipes(mode) if mode == self.mode && mode != Mode::Ingredients => {
                let length = self.active_recipe_rows().len();
                let state = &mut self.active_browser_mut().state;
                let (selected, offset) = list_position(
                    state.selected(),
                    state.offset(),
                    length,
                    region.rows,
                    amount,
                );
                state.select(selected);
                *state.offset_mut() = offset;
                self.reset_details();
            }
            ScrollTarget::Details { owner, modal }
                if owner == self.current_target() && modal == self.modal.is_some() =>
            {
                self.link_cursor_mut().reveal = false;
                self.scroll_by(amount.clamp(i32::MIN as isize, i32::MAX as isize) as i32);
            }
            ScrollTarget::Recent => {
                let Some(menu) = &mut self.recent_modal else {
                    return false;
                };
                let (selected, offset) = list_position(
                    menu.state.selected(),
                    menu.state.offset(),
                    menu.items.len(),
                    region.rows,
                    amount,
                );
                menu.state.select(selected);
                *menu.state.offset_mut() = offset;
            }
            ScrollTarget::Shopping(ingredient) => {
                let Some(menu) = &mut self.shopping else {
                    return false;
                };
                if menu.ingredient != ingredient {
                    return false;
                }
                let (selected, offset) = list_position(
                    menu.state.selected(),
                    menu.state.offset(),
                    menu.links.len(),
                    region.rows,
                    amount,
                );
                menu.state.select(selected);
                *menu.state.offset_mut() = offset;
            }
            _ => return false,
        }
        true
    }
}
