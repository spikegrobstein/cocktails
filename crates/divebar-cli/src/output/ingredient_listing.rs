//! Ingredient list records with optionally requested recipe-use counts.

use divebar::Ingredient;
use serde::Serialize;

/// One ingredient listing entry; structured output keeps existing ingredient fields flat.
#[derive(Debug, Serialize)]
pub(crate) struct IngredientListing<'a> {
    /// Complete ingredient definition, flattened in machine-readable output.
    #[serde(flatten)]
    pub(crate) ingredient: &'a Ingredient,

    /// Unique exact recipe uses, included only with `--histogram`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) recipe_count: Option<usize>,
}
