//! Serializable recipe records, each describing preparation of one drink.

use serde::{Deserialize, Serialize};

use crate::RecipeIngredient;

/// A recipe for one drink. Ingredient order and instruction order are meaningful.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    /// Stable kebab-case identifier, matching the recipe file's stem.
    pub id: String,

    /// Human-readable cocktail or specification name.
    pub name: String,

    /// Optional short description of the drink's character or variation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Source URLs retained for attribution and later review.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<String>,

    /// Recipe-specific variations, substitutions, and cautions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,

    /// Ordered measured ingredients for one drink; ice is normally preparation detail.
    pub ingredients: Vec<RecipeIngredient>,

    /// Nonempty ordered preparation steps.
    pub instructions: Vec<String>,
}
