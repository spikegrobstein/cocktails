//! Ingredient subcommand dispatch using shared library search behavior.

use clap::Args;
use divebar::{Catalog, Inventory};

use crate::{Result, output::response::Response};
use command::IngredientCommand;

/// Ingredient-specific subcommand variants.
mod command;

/// Reusable histogram and ordering arguments for listing and searching.
mod list_options;

/// Supported ingredient sort modes.
mod sort;

/// Shared options for finding drinks using an ingredient.
pub(crate) mod used_by;

/// Select an operation on ingredient definitions.
#[derive(Debug, Args)]
pub(crate) struct Ingredients {
    /// Ingredient query or listing operation.
    #[command(subcommand)]
    command: IngredientCommand,
}

impl Ingredients {
    /// Execute an ingredient operation, resolving identities through the library.
    ///
    /// Returns an error when a requested single ingredient does not exist.
    pub(crate) fn run<'a>(
        &self,
        catalog: &'a Catalog,
        inventory: Option<&Inventory>,
    ) -> Result<Response<'a>> {
        Ok(match &self.command {
            IngredientCommand::List(options) => Response::Ingredients {
                ingredients: options.apply(
                    catalog.ingredients().iter().filter(|ingredient| {
                        inventory.is_none_or(|i| i.has_ingredient(&ingredient.id))
                    }),
                    catalog,
                    inventory,
                    usize::MAX,
                ),
                histogram: options.histogram,
            },
            IngredientCommand::Search {
                query,
                limit,
                options,
            } => Response::Ingredients {
                ingredients: options.apply(
                    catalog
                        .search_ingredients(query)
                        .into_iter()
                        .filter(|ingredient| {
                            inventory.is_none_or(|i| i.has_ingredient(&ingredient.id))
                        }),
                    catalog,
                    inventory,
                    limit.get(),
                ),
                histogram: options.histogram,
            },
            IngredientCommand::Show { ingredient } => Response::Ingredient {
                ingredient: catalog.ingredient(ingredient).ok_or_else(|| {
                    std::io::Error::other(format!(
                        "unknown ingredient {ingredient:?}; try ingredients search"
                    ))
                })?,
            },
            IngredientCommand::Recipes(args) => args.run(catalog, inventory)?,
        })
    }
}
