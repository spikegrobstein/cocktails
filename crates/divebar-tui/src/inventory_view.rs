//! Inventory checkbox list visibility choices.

use divebar::{Ingredient, InventoryGroup, StockState};

/// A view filter applied together with the inventory editor's fuzzy query.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum InventoryView {
    /// Every ingredient, regardless of explicit stock state.
    #[default]
    All,

    /// Explicitly checked items, not implied parent availability.
    InStock,

    /// Unchecked items only; partial items have their own view.
    NotInStock,

    /// Commented-out temporary stock.
    Partial,

    /// Ingredients curated into the booze group.
    Booze,

    /// Produce, preparations, and other extras.
    Extras,
}

impl InventoryView {
    /// Chooser order.
    pub const ALL: [Self; 6] = [
        Self::All,
        Self::InStock,
        Self::NotInStock,
        Self::Partial,
        Self::Booze,
        Self::Extras,
    ];

    /// User-facing view name.
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All ingredients",
            Self::InStock => "In stock",
            Self::NotInStock => "Not in stock",
            Self::Partial => "Partial stock",
            Self::Booze => "Booze",
            Self::Extras => "Extras",
        }
    }

    /// Test explicit state or curated grouping without inferring availability.
    pub(crate) fn includes(self, ingredient: &Ingredient, state: StockState) -> bool {
        match self {
            Self::All => true,
            Self::InStock => state == StockState::InStock,
            Self::NotInStock => state == StockState::NotInStock,
            Self::Partial => state == StockState::Partial,
            Self::Booze => ingredient.inventory_group == InventoryGroup::Booze,
            Self::Extras => ingredient.inventory_group == InventoryGroup::Extra,
        }
    }
}
