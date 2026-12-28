//! Shared ingredient-list histogram and sorting options.

use clap::Args;
use divebar::{Catalog, Ingredient, Inventory};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use crate::output::ingredient_listing::IngredientListing;

use super::sort::IngredientSort;

/// Presentation and ordering options for ingredient listings and text searches.
#[derive(Debug, Args)]
pub(crate) struct ListOptions {
    /// Show exact recipe-use counts as a histogram (includes explicit alternatives).
    #[arg(long)]
    pub(crate) histogram: bool,

    /// Sort by name A–Z, name Z–A, or descending drink count.
    #[arg(long, value_enum, default_value_t = IngredientSort::Alpha)]
    sort: IngredientSort,
}

impl ListOptions {
    /// Count and order candidates before limiting, adding counts only for histograms.
    ///
    /// Recipe counts respect inventory availability and remain independent of
    /// category expansion or general substitutions.
    pub(crate) fn apply<'a>(
        &self,
        ingredients: impl Iterator<Item = &'a Ingredient>,
        catalog: &Catalog,
        inventory: Option<&Inventory>,
        limit: usize,
    ) -> Vec<IngredientListing<'a>> {
        let mut entries: Vec<_> = ingredients
            .map(|ingredient| {
                let count = catalog.ingredient_recipe_count(&ingredient.id, inventory);

                let key: String = ingredient
                    .name
                    .to_lowercase()
                    .nfkd()
                    .filter(|character| !is_combining_mark(*character))
                    .collect();

                (ingredient, count, key)
            })
            .collect();

        entries.sort_by(
            |(left, left_count, left_key), (right, right_count, right_key)| {
                match self.sort {
                    IngredientSort::Alpha => left_key.cmp(right_key),
                    IngredientSort::Reversed => right_key.cmp(left_key),
                    IngredientSort::Use => right_count
                        .cmp(left_count)
                        .then_with(|| left_key.cmp(right_key)),
                }
                .then_with(|| left.id.cmp(&right.id))
            },
        );

        entries
            .into_iter()
            .take(limit)
            .map(|(ingredient, count, _)| IngredientListing {
                ingredient,
                recipe_count: self.histogram.then_some(count),
            })
            .collect()
    }
}
