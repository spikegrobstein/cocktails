//! Human-curated ingredient groups for inventory browsing.

use serde::{Deserialize, Serialize};

/// A display grouping, independent of stock, store searching, and ingredient identity.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InventoryGroup {
    /// Spirits, wine, beer, liqueurs, and other curated alcoholic bar ingredients.
    Booze,

    /// Produce, seasonings, preparations, and other extras.
    #[default]
    Extra,
}

impl InventoryGroup {
    /// Omit the default grouping when serializing legacy records.
    pub(crate) fn is_extra(&self) -> bool {
        *self == Self::Extra
    }
}
