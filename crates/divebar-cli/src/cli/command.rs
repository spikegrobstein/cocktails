//! Top-level operations exposed by the executable.

use clap::Subcommand;

use super::{ingredients::Ingredients, recipes::Recipes};

/// Subcommands that operate on ingredients, recipes, validation, or app statistics.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Open the keyboard-driven ingredient and recipe browser (default).
    Interactive,

    /// Edit inventory checkboxes, partial stock, and the output filename interactively.
    Inventory(super::inventory::editor::Editor),

    /// List known built-in colorschemes without loading a catalog.
    #[command(visible_aliases = ["colorscheme", "color"])]
    Colorschemes,

    /// List, search, and inspect ingredient definitions.
    #[command(visible_alias = "ingredient")]
    Ingredients(Ingredients),

    /// List, search, and inspect cocktail recipes.
    #[command(visible_alias = "recipe")]
    Recipes(Recipes),

    /// Validate every TOML document and all cross-file ingredient references.
    Validate,

    /// Show application version and catalog statistics.
    Overview,
}
