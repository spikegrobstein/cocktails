//! Cocktail recipes and ingredients backed by human-readable TOML files.
//!
//! [`Catalog`] loads and validates a collection, then indexes its recipes by exact
//! ingredient ID. Explicit recipe alternatives are indexed too. Separate query
//! methods resolve ingredient aliases, optionally include category descendants,
//! search recipe names fuzzily, and suggest similar drinks with explanations.
//! General substitutions never expand exact ingredient searches implicitly.
//!
//! Every [`Recipe`] makes one drink. Amounts remain positive decimal strings in
//! [`RecipeIngredient`] so loaders do not introduce floating-point rounding and
//! display layers can choose their own fraction formatting.
//!
//! Deserializing individual records checks their structure. Use [`Catalog::new`]
//! or [`Catalog::from_directory`] for semantic validation and cross-record checks.
//!
//! # Example
//!
//! ```no_run
//! use divebar::Catalog;
//!
//! # fn main() -> Result<(), divebar::CatalogError> {
//! let catalog = Catalog::from_directory("/path/to/recipe-box")?;
//! for recipe in catalog.recipes_by_ingredient("campari") {
//!     println!("{}", recipe.name);
//! }
//! # Ok(())
//! # }
//! ```

#![deny(missing_docs)]

/// Catalog construction, validation, TOML loading, and indexed lookup.
mod catalog;

/// Errors reported by catalog construction and loading.
mod catalog_error;

/// Fuzzy item searches enriched with ingredient aliases and related definitions.
mod fuzzy;

/// Canonical ingredient definitions and preparation metadata.
mod ingredient;

/// Optional on-hand supplies and directional category-aware availability matching.
mod inventory;

/// Editable active/partial stock and comment preservation.
mod inventory_draft;

/// Shared atomic inventory text writing.
mod inventory_file;

/// Exact ingredient stock states.
mod stock_state;

/// Human-curated inventory display groups.
mod inventory_group;

/// Ingredient resolution, text search, and fuzzy recipe-name queries.
mod query;

/// Single-drink recipes and their ordered preparation steps.
mod recipe;

/// Measured ingredient requirements within recipes.
mod recipe_ingredient;

/// A scored, explained reference to a related recipe.
mod similar_recipe;

/// Explainable ingredient-overlap ranking between recipes.
mod similarity;

/// Contextual, directed ingredient substitution advice.
mod substitution;

/// Curated ingredient product links.
mod store_link;

/// Public US retailer search destinations.
mod retailer;

/// Full-directory validation that collects independent errors.
mod validation;

/// A source path and diagnostic message.
mod validation_issue;

/// Counts and diagnostics for a complete validation pass.
mod validation_report;

pub use catalog::Catalog;
pub use catalog_error::CatalogError;
pub use ingredient::Ingredient;
pub use inventory::Inventory;
pub use inventory_draft::InventoryDraft;
pub use inventory_group::InventoryGroup;
pub use recipe::Recipe;
pub use recipe_ingredient::RecipeIngredient;
pub use retailer::Retailer;
pub use similar_recipe::SimilarRecipe;
pub use stock_state::StockState;
pub use store_link::StoreLink;
pub use substitution::Substitution;
pub use validation_issue::ValidationIssue;
pub use validation_report::ValidationReport;
