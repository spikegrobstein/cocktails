//! Compact similar-drink output, with optional ingredient-overlap explanations.

use divebar::SimilarRecipe;
use serde::Serialize;

/// A recommendation's display identity and score, rather than its entire recipe.
#[derive(Debug, Serialize)]
pub(crate) struct SimilarDrink<'a> {
    /// Stable identifier usable with `recipes show`.
    pub(crate) id: &'a str,

    /// Human-readable cocktail name.
    pub(crate) name: &'a str,

    /// Weighted ingredient-overlap score, not a probability.
    pub(crate) score: f64,

    /// Explanations included only when explicitly requested.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) reasons: Vec<String>,
}

impl<'a> SimilarDrink<'a> {
    /// Convert a library recommendation into a compact CLI result.
    ///
    /// Discards explanations when details are disabled, keeping all four output
    /// formats consistent and avoiding full nested recipes in machine output.
    pub(crate) fn from_match(item: SimilarRecipe<'a>, show_details: bool) -> Self {
        Self {
            id: &item.recipe.id,
            name: &item.recipe.name,
            score: item.score,
            reasons: if show_details {
                item.reasons
            } else {
                Vec::new()
            },
        }
    }
}
