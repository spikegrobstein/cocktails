//! Typed destinations associated with the last rendered mouse hit map.

/// An action on an immutable catalog index, never inferred from rendered text.
#[derive(Debug, Clone, Copy)]
pub(crate) enum MouseAction {
    /// Select an ingredient row, including the pinned list in a drill-down.
    Ingredient(usize),

    /// Select a recipe in the currently displayed recipe list.
    Recipe(usize),
}
