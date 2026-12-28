//! Derive-based grammar for recipe listing, fuzzy search, and related drinks.

use std::num::NonZeroUsize;

use clap::Subcommand;

use super::super::ingredients::used_by::UsedBy;

/// Operations on cocktail recipes.
#[derive(Debug, Subcommand)]
pub(crate) enum RecipeCommand {
    /// List all cocktails.
    List,
    /// Search cocktail names with typo-tolerant fuzzy matching.
    Search {
        /// Cocktail name or partial name.
        query: String,
        /// Maximum number of matches.
        #[arg(long, default_value = "20")]
        limit: NonZeroUsize,
    },
    /// Show a recipe, its instructions, and similar drinks.
    Show {
        /// Exact recipe ID or display name.
        recipe: String,
        /// Number of similar drinks to show; zero disables suggestions.
        #[arg(long, default_value_t = 5)]
        similar: usize,
    },
    /// List drinks using an ingredient ID, name, or alias.
    Using(UsedBy),
    /// Suggest similar drinks with ingredient-overlap explanations.
    Similar {
        /// Exact recipe ID or display name.
        recipe: String,
        /// Maximum number of suggestions.
        #[arg(long, default_value = "5")]
        limit: NonZeroUsize,
    },
}
