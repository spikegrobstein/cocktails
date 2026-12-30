//! Typed scroll destinations from the latest rendered layout.

use crate::{Mode, detail_target::DetailTarget};

/// A scrollable pane, retaining ownership information to reject stale layouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScrollTarget {
    /// Ingredient table, including the pinned drill-down column.
    Ingredients,

    /// Recipe table in the rendered global or drill-down mode.
    Recipes(Mode),

    /// Wrapped side-panel or modal content belonging to a particular page.
    Details {
        /// Immutable catalog destination, absent for empty-result guidance.
        owner: Option<DetailTarget>,

        /// Whether this was a full-screen detail modal.
        modal: bool,
    },

    /// Recent-items chooser.
    Recent,

    /// Retailer chooser belonging to one ingredient.
    Shopping(usize),
}
