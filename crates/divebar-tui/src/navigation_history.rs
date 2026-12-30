//! In-session back/forward history for explicitly opened detail views.

use crate::detail_view::DetailView;

/// Ordered visits and a cursor; opening a new destination discards the forward branch.
#[derive(Debug, Default)]
pub(crate) struct NavigationHistory {
    /// Visited views, including their saved viewport state.
    entries: Vec<DetailView>,

    /// Active history position; none until the first deliberate visit.
    position: Option<usize>,
}

impl NavigationHistory {
    /// Save the current view without adding a visit or changing the forward branch.
    pub(crate) fn save(&mut self, view: &DetailView) {
        if let Some(position) = self.position {
            self.entries[position] = view.clone();
        }
    }

    /// Visit an item; adjacent repeated opens do not create duplicate history entries.
    pub(crate) fn visit(&mut self, view: DetailView) {
        if self
            .position
            .is_some_and(|position| self.entries[position].target == view.target)
        {
            return;
        }

        self.entries
            .truncate(self.position.map_or(0, |position| position + 1));
        self.entries.push(view);
        self.position = Some(self.entries.len() - 1);
    }

    /// Move by one entry, returning none at either boundary without moving the cursor.
    pub(crate) fn travel(&mut self, forward: bool) -> Option<DetailView> {
        let position = self.position?;
        let next = if forward {
            position.checked_add(1)?
        } else {
            position.checked_sub(1)?
        };
        let view = self.entries.get(next)?.clone();

        self.position = Some(next);

        Some(view)
    }
}
