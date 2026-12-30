//! Catalog destinations displayed in full-screen detail views.

/// An immutable catalog index; external URLs never become in-app pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DetailTarget {
    /// Ingredient definition.
    Ingredient(usize),

    /// One-drink recipe.
    Recipe(usize),
}
