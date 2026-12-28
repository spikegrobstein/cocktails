//! Derive-based grammar for recipe listing, fuzzy search, and related drinks.

use std::num::NonZeroUsize;

use clap::Subcommand;

use super::super::ingredients::used_by::UsedBy;

/// Operations on cocktail recipes.
#[derive(Debug, Subcommand)]
pub(crate) enum RecipeCommand {
    /// List all cocktails.
    #[command(visible_alias = "ls")]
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

        /// Hide similar-drink suggestions, overriding --similar.
        #[arg(long)]
        no_similar: bool,

        /// Explain why each suggested drink is similar.
        #[arg(long)]
        similar_show_details: bool,
    },

    /// List drinks using an ingredient ID, name, or alias.
    Using(UsedBy),

    /// Suggest similar drinks by name, ID, and score.
    Similar {
        /// Exact recipe ID or display name.
        recipe: String,

        /// Maximum number of suggestions.
        #[arg(long, default_value = "5")]
        limit: NonZeroUsize,

        /// Explain why each suggested drink is similar.
        #[arg(long)]
        similar_show_details: bool,
    },
}
