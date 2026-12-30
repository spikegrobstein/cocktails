//! Deterministic, explainable similarity without an external model or service.

use std::collections::{BTreeSet, HashMap};

use crate::{Catalog, Recipe, SimilarRecipe};

impl Catalog {
    /// Suggest other drinks sharing ingredients with a recipe ID or exact name.
    ///
    /// Uses inverse-document-frequency weighted Jaccard overlap: ubiquitous
    /// ingredients such as syrup contribute less than distinctive ingredients.
    /// Explicit alternatives participate; substitutions and category ancestors do
    /// not. Ties break by recipe ID. Unknown recipes and zero limits return empty
    /// results. Scores indicate overlap, not guaranteed taste equivalence.
    ///
    /// This first similarity model does not infer flavor tags, proportions, or
    /// cocktail families that the current data format does not explicitly store.
    pub fn similar_recipes(&self, query: &str, limit: usize) -> Vec<SimilarRecipe<'_>> {
        let Some(source) = self.recipe(query) else {
            return Vec::new();
        };

        if limit == 0 {
            return Vec::new();
        }

        let mut frequencies: HashMap<&str, usize> = HashMap::new();

        for recipe in self.recipes() {
            for id in ingredient_ids(recipe) {
                *frequencies.entry(id).or_default() += 1;
            }
        }

        let source_ids = ingredient_ids(source);

        let weight = |id: &str| {
            1.0 + ((self.recipes().len() as f64 + 1.0)
                / (*frequencies.get(id).unwrap_or(&0) as f64 + 1.0))
                .ln()
        };

        let mut matches = Vec::new();

        for candidate in self
            .recipes()
            .iter()
            .filter(|recipe| recipe.id != source.id)
        {
            let candidate_ids = ingredient_ids(candidate);
            let shared: Vec<_> = source_ids.intersection(&candidate_ids).copied().collect();

            if shared.is_empty() {
                continue;
            }

            let shared_weight: f64 = shared.iter().map(|id| weight(id)).sum();
            let union_weight: f64 = source_ids.union(&candidate_ids).map(|id| weight(id)).sum();

            let names: Vec<_> = shared
                .iter()
                .map(|id| {
                    self.ingredients()
                        .iter()
                        .find(|ingredient| ingredient.id == *id)
                        .map_or(*id, |ingredient| ingredient.name.as_str())
                })
                .collect();

            matches.push(SimilarRecipe {
                recipe: candidate,
                score: shared_weight / union_weight,
                reasons: vec![format!("Shares {}", names.join(", "))],
            });
        }

        matches.sort_by(|left, right| {
            right
                .score
                .total_cmp(&left.score)
                .then_with(|| left.recipe.id.cmp(&right.recipe.id))
        });

        matches.truncate(limit);

        matches
    }
}

/// Build a stable set of primary ingredient IDs and explicit local alternatives.
fn ingredient_ids(recipe: &Recipe) -> BTreeSet<&str> {
    recipe
        .ingredients
        .iter()
        .flat_map(|ingredient| {
            std::iter::once(ingredient.ingredient.as_str())
                .chain(ingredient.alternatives.iter().map(String::as_str))
        })
        .collect()
}
