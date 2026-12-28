//! Measured ingredient requirements and explicit per-recipe alternatives.

use serde::{Deserialize, Serialize};

/// A measured ingredient requirement, with optional recipe-approved alternatives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecipeIngredient {
    /// Canonical ingredient ID, referencing an entry in the catalog.
    pub ingredient: String,

    /// A positive decimal string, e.g. "2" or "0.75", never fraction notation.
    pub amount: String,

    /// A unit identifier: "fl_oz", "dash", "leaf", "inch", "piece", or "tsp".
    pub unit: String,

    /// Optional preparation or size detail, such as "cooled briefly" or "large".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preparation: Option<String>,

    /// Ingredient IDs explicitly approved as alternatives in this recipe.
    ///
    /// These are OR choices, not additional required ingredients. Catalog searches
    /// index both the primary ingredient and these alternatives.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alternatives: Vec<String>,
}
