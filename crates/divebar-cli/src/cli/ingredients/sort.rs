//! Ingredient-list sort modes shared by listing and search.

use clap::ValueEnum;

/// Ordering of ingredient display names or exact recipe-use counts.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum IngredientSort {
    /// Display names A–Z, ignoring case and accents.
    Alpha,

    /// Display names Z–A, ignoring case and accents.
    Reversed,

    /// Most-used first, breaking count ties alphabetically.
    Use,
}
