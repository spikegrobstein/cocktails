//! Persistent state for one independently searchable/sortable list.

use ratatui::widgets::TableState;

use crate::SortOrder;

/// Query, ordering, and viewport/selection state for one list.
#[derive(Debug, Default)]
pub(crate) struct BrowserList {
    /// Current committed or live-edited fuzzy query.
    pub(crate) query: String,

    /// Primary ordering choice.
    pub(crate) sort: SortOrder,

    /// Whether to reverse the entire chosen order.
    pub(crate) reversed: bool,

    /// Ratatui table selection and scrolling offset.
    pub(crate) state: TableState,
}

impl BrowserList {
    /// Borrow the current primary sort choice.
    pub(crate) fn order(&self) -> SortOrder {
        self.sort
    }

    /// Preserve the selected catalog index across filtering/sorting when possible.
    pub(crate) fn restore(&mut self, rows: &[usize], previous: Option<usize>) {
        let selected = previous
            .and_then(|index| rows.iter().position(|row| *row == index))
            .or_else(|| (!rows.is_empty()).then_some(0));

        self.state.select(selected);

        if selected.is_none() {
            *self.state.offset_mut() = 0;
        }
    }

    /// Move within list bounds, including when the list is empty.
    pub(crate) fn move_by(&mut self, change: isize, length: usize) {
        if length == 0 {
            self.state.select(None);
            return;
        }

        let current = self.state.selected().unwrap_or(0);

        self.state
            .select(Some(current.saturating_add_signed(change).min(length - 1)));
    }
}
