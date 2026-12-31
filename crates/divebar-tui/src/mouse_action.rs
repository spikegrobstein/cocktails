//! Typed destinations associated with the last rendered mouse hit map.

/// An action on an immutable catalog index, never inferred from rendered text.
#[derive(Debug, Clone)]
pub(crate) enum MouseAction {
    /// Switch the top-level tab without clearing its filters or selection.
    Tab(crate::Mode),

    /// Select an ingredient row, including the pinned list in a drill-down.
    Ingredient(usize),

    /// Select a recipe in the currently displayed recipe list.
    Recipe(usize),

    /// Activate a text link only if its page and destination still match the rendered frame.
    DetailLink {
        /// Catalog page owning the link.
        owner: crate::detail_target::DetailTarget,

        /// Index in the page's ordered link collection.
        index: usize,

        /// Exact destination used to reject stale hit regions.
        target: crate::LinkTarget,
    },

    /// Reopen a snapshot entry in the recent-items chooser.
    RecentItem {
        /// Row within the chooser snapshot.
        index: usize,

        /// Catalog destination rendered on that row.
        target: crate::detail_target::DetailTarget,
    },

    /// Activate an explicitly rendered product/search link.
    ShoppingItem {
        /// Ingredient owning the chooser.
        ingredient: usize,

        /// Row within the chooser.
        index: usize,

        /// Exact URL rendered on that row.
        url: String,
    },
}
