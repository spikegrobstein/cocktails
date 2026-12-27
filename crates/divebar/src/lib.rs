//! Cocktail recipes and ingredients backed by human-readable TOML files.
//!
//! [`Catalog`] loads and validates a collection, then indexes its recipes by exact
//! ingredient ID. Explicit recipe alternatives are indexed too; aliases, broader
//! categories, and general substitutions are data for future query layers, not
//! implicit search expansion.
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
/// Canonical ingredient definitions and preparation metadata.
mod ingredient;
/// Single-drink recipes and their ordered preparation steps.
mod recipe;
/// Measured ingredient requirements within recipes.
mod recipe_ingredient;
/// Contextual, directed ingredient substitution advice.
mod substitution;

pub use catalog::Catalog;
pub use catalog_error::CatalogError;
pub use ingredient::Ingredient;
pub use recipe::Recipe;
pub use recipe_ingredient::RecipeIngredient;
pub use substitution::Substitution;
