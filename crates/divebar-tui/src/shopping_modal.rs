//! Ingredient retailer/product links in a centered chooser.

use divebar::StoreLink;
use ratatui::widgets::ListState;

use crate::link_cursor::LinkCursor;

/// Independent selection and viewport over one ingredient's shopping links.
#[derive(Debug)]
pub(crate) struct ShoppingModal {
    /// Owner in the immutable ingredient catalog.
    pub(crate) ingredient: usize,

    /// Direct product links first, then opt-in searches.
    pub(crate) links: Vec<StoreLink>,

    /// Selection and scrolling, independent of the underlying detail/list view.
    pub(crate) state: ListState,
}

impl ShoppingModal {
    /// Open a stable snapshot without visiting a page or touching inventory.
    pub(crate) fn new(ingredient: usize, links: Vec<StoreLink>) -> Self {
        let selected = (!links.is_empty()).then_some(0);
        Self {
            ingredient,
            links,
            state: ListState::default().with_selected(selected),
        }
    }

    /// Wrap selection in either direction, safely handling an empty list.
    pub(crate) fn move_by(&mut self, backward: bool) {
        let mut cursor = LinkCursor {
            selected: self.state.selected(),
            ..Default::default()
        };
        cursor.step(self.links.len(), backward);
        self.state.select(cursor.selected);
    }
}
