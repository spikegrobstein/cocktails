//! Reusable options and execution for ingredient-based recipe queries.

use clap::Args;
use divebar::{Catalog, Inventory};

use crate::{Result, output::response::Response};

/// An exact ingredient query with optional descendant-category expansion.
#[derive(Debug, Args)]
pub(crate) struct UsedBy {
    /// Ingredient ID, name, or alias.
    ingredient: String,

    /// Include subtypes, such as bourbon and Scotch for whiskey.
    #[arg(long)]
    include_subtypes: bool,
}

impl UsedBy {
    /// Resolve the requested ingredient and collect unique recipes in catalog order.
    ///
    /// Returns an error for an unknown ingredient rather than an unexplained empty list.
    pub(crate) fn run<'a>(
        &self,
        catalog: &'a Catalog,
        inventory: Option<&Inventory>,
    ) -> Result<Response<'a>> {
        let ingredient = catalog.ingredient(&self.ingredient).ok_or_else(|| {
            std::io::Error::other(format!(
                "unknown ingredient {:?}; try ingredients search",
                self.ingredient
            ))
        })?;

        let recipes = if self.include_subtypes {
            catalog.recipes_in_category(&ingredient.id)
        } else {
            catalog.recipes_by_ingredient(&ingredient.id).collect()
        };

        Ok(Response::Recipes {
            recipes: recipes
                .into_iter()
                .filter(|recipe| super::super::inventory::allows(inventory, recipe))
                .collect(),
        })
    }
}
