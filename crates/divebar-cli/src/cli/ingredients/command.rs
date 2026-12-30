//! Derive-based ingredient operation grammar.

use std::num::NonZeroUsize;

use clap::Subcommand;

use super::list_options::ListOptions;
use super::used_by::UsedBy;

/// Listing, fulltext-ish search, details, and drinks containing an ingredient.
#[derive(Debug, Subcommand)]
pub(crate) enum IngredientCommand {
    /// List all ingredient definitions.
    #[command(visible_alias = "ls")]
    List(ListOptions),

    /// Search names, aliases, descriptions, and notes (all query words must match).
    Search {
        /// Search text; quote queries containing spaces.
        query: String,

        /// Maximum number of results.
        #[arg(long, default_value = "20")]
        limit: NonZeroUsize,

        /// Histogram and ordering options applied before the result limit.
        #[command(flatten)]
        options: ListOptions,
    },

    /// Show one ingredient by ID, display name, or alias.
    Show {
        /// Ingredient ID, name, or alias.
        ingredient: String,
    },

    /// List drinks using an ingredient, including explicit recipe alternatives.
    #[command(visible_aliases = ["recipe", "drinks"])]
    Recipes(UsedBy),
}
