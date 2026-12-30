//! Modes identify the focused list and the corresponding screen layout.

/// Current browser layout and keyboard target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Ingredient list on the left and ingredient details on the right.
    Ingredients,

    /// Pinned ingredient, focused recipe list, and recipe details in three columns.
    IngredientRecipes,

    /// Global recipe list and recipe details in two columns.
    Recipes,
}
