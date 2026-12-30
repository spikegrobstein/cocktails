//! A stable snapshot of recent catalog visits displayed above the current page.

use ratatui::widgets::TableState;

use crate::{detail_target::DetailTarget, link_cursor::LinkCursor};

/// Recent-item chooser with independent selection and viewport.
#[derive(Debug)]
pub(crate) struct RecentModal {
    /// Most-recent-first unique destinations, frozen while the chooser is open.
    pub(crate) items: Vec<DetailTarget>,

    /// Table selection and viewport offset.
    pub(crate) state: TableState,
}

impl RecentModal {
    /// Snapshot recent visits without navigating or mutating back/forward history.
    pub(crate) fn new(items: Vec<DetailTarget>) -> Self {
        let selected = (!items.is_empty()).then_some(0);
        Self {
            items,
            state: TableState::default().with_selected(selected),
        }
    }

    /// Wrap around the list without entering an empty selection on a nonempty list.
    pub(crate) fn move_by(&mut self, backward: bool) {
        let mut cursor = LinkCursor {
            selected: self.state.selected(),
            ..Default::default()
        };
        cursor.step(self.items.len(), backward);
        self.state.select(cursor.selected);
    }
}
