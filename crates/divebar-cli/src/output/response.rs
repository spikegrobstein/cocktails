//! Stable structured result envelopes for every successful CLI operation.

use divebar::{Ingredient, Recipe, ValidationIssue};
use serde::Serialize;

use super::colorscheme_listing::ColorschemeListing;
use super::ingredient_listing::IngredientListing;
use super::similar_drink::SimilarDrink;

/// Command results shared by the four renderers; machine formats include `kind`.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum Response<'a> {
    /// Built-in theme choices, independent of recipe/ingredient data.
    Colorschemes {
        /// Registered scheme names and variant labels in alphabetical order.
        colorschemes: Vec<ColorschemeListing>,
    },

    /// An ingredient listing or search result, including an empty result set.
    Ingredients {
        /// Matching ingredient records in deterministic order.
        ingredients: Vec<IngredientListing<'a>>,

        /// Human-rendering option; machine output carries numeric counts instead.
        #[serde(skip)]
        histogram: bool,
    },

    /// One fully specified ingredient.
    Ingredient {
        /// Ingredient identity, relationships, and preparation instructions.
        ingredient: &'a Ingredient,
    },

    /// A recipe listing or search result.
    Recipes {
        /// Matching complete recipes in deterministic order.
        recipes: Vec<&'a Recipe>,
    },

    /// One recipe and its default similar-drink suggestions.
    Recipe {
        /// Complete single-drink recipe.
        recipe: &'a Recipe,

        /// Ranked drink identities and scores, with explanations only on request.
        similar: Vec<SimilarDrink<'a>>,

        /// Whether supplies suffice when inventory filtering is active.
        #[serde(skip_serializing_if = "Option::is_none")]
        available: Option<bool>,
    },

    /// Explicitly requested related drinks.
    Similar {
        /// Source recipe used to produce the recommendations.
        recipe: &'a Recipe,

        /// Ranked drink identities and scores, with explanations only on request.
        similar: Vec<SimilarDrink<'a>>,
    },

    /// A full validation report; invalid reports are printed with exit status one.
    Validation {
        /// Whether all files and parsed records passed validation.
        valid: bool,

        /// Recipe TOML entries encountered, including unparsable files.
        recipes: usize,

        /// Ingredient TOML entries encountered, including unparsable files.
        ingredients: usize,

        /// Every independently detected file/semantic issue, in stable order.
        errors: Vec<ValidationIssue>,
    },

    /// Application identity and selected collection statistics.
    Overview {
        /// Executable name.
        application: &'static str,

        /// Version of the installed CLI crate.
        version: &'static str,

        /// Number of loaded cocktail recipes.
        recipes: usize,

        /// Number of loaded ingredient definitions.
        ingredients: usize,

        /// Number of makeable recipes, present only when inventory is active.
        #[serde(skip_serializing_if = "Option::is_none")]
        available_recipes: Option<usize>,

        /// Number of explicit on-hand IDs, present only when inventory is active.
        #[serde(skip_serializing_if = "Option::is_none")]
        inventory_items: Option<usize>,
    },
}
