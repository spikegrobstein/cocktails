//! A reusable similarity result with its score and human-readable explanation.

use serde::Serialize;

use crate::Recipe;

/// A related recipe ranked by shared, discriminatively weighted ingredients.
#[derive(Debug, Clone, Serialize)]
pub struct SimilarRecipe<'a> {
    /// Related recipe; never the source recipe itself.
    pub recipe: &'a Recipe,

    /// Weighted overlap score between zero and one, not a probability.
    pub score: f64,

    /// Explanations identifying the exact shared ingredient display names.
    pub reasons: Vec<String>,
}
