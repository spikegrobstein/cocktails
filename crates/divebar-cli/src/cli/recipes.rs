//! Recipe operations and similar-drink display using the shared catalog library.

use clap::Args;
use divebar::{Catalog, Inventory, Recipe};

use crate::{Result, output::response::Response};
use command::RecipeCommand;

/// Recipe-specific subcommand variants.
mod command;

/// Select a cocktail listing, search, detail, or similarity operation.
#[derive(Debug, Args)]
pub(crate) struct Recipes {
    /// Recipe operation.
    #[command(subcommand)]
    command: RecipeCommand,
}

impl Recipes {
    /// Execute a recipe operation; detail views include related drinks by default.
    ///
    /// Returns an error for unknown single-recipe requests, with a search suggestion.
    pub(crate) fn run<'a>(
        &self,
        catalog: &'a Catalog,
        inventory: Option<&Inventory>,
    ) -> Result<Response<'a>> {
        Ok(match &self.command {
            RecipeCommand::List => Response::Recipes {
                recipes: catalog
                    .recipes()
                    .iter()
                    .filter(|recipe| super::inventory::allows(inventory, recipe))
                    .collect(),
            },
            RecipeCommand::Search { query, limit } => Response::Recipes {
                recipes: catalog
                    .search_recipes(query, catalog.recipes().len())
                    .into_iter()
                    .filter(|recipe| super::inventory::allows(inventory, recipe))
                    .take(limit.get())
                    .collect(),
            },
            RecipeCommand::Using(args) => args.run(catalog, inventory)?,
            RecipeCommand::Show { recipe, similar } => {
                let found = find_recipe(catalog, recipe)?;
                Response::Recipe {
                    recipe: found,
                    similar: catalog
                        .similar_recipes(recipe, catalog.recipes().len())
                        .into_iter()
                        .filter(|item| super::inventory::allows(inventory, item.recipe))
                        .take(*similar)
                        .collect(),
                    available: inventory.map(|inventory| inventory.can_make(found)),
                }
            }
            RecipeCommand::Similar { recipe, limit } => Response::Similar {
                recipe: find_recipe(catalog, recipe)?,
                similar: catalog
                    .similar_recipes(recipe, catalog.recipes().len())
                    .into_iter()
                    .filter(|item| super::inventory::allows(inventory, item.recipe))
                    .take(limit.get())
                    .collect(),
            },
        })
    }
}

/// Resolve an exact recipe identity without silently choosing a fuzzy result.
fn find_recipe<'a>(catalog: &'a Catalog, query: &str) -> Result<&'a Recipe> {
    catalog.recipe(query).ok_or_else(|| {
        std::io::Error::other(format!("unknown recipe {query:?}; try recipes search")).into()
    })
}
