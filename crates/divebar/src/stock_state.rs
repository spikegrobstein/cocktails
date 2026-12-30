//! Explicit states used while editing an inventory file.

/// One ingredient's inventory-editor state, without inferred category availability.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum StockState {
    /// Written as an active canonical ID.
    InStock,

    /// Omitted from the generated inventory file.
    #[default]
    NotInStock,

    /// Written as `# ingredient-id`, ignored by normal availability calculations.
    Partial,
}
