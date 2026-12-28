//! Shared ingredient lookup, text search, and fuzzy recipe-name matching.

use std::collections::HashSet;

use unicode_normalization::UnicodeNormalization;

use crate::{Catalog, Ingredient, Inventory, Recipe};

impl Catalog {
    /// Count unique recipes using an exact ingredient ID or explicit recipe alternative.
    ///
    /// When inventory is supplied, counts only makeable recipes. Categories are
    /// not expanded automatically; unused and unknown ingredient IDs have count zero.
    pub fn ingredient_recipe_count(
        &self,
        ingredient_id: &str,
        inventory: Option<&Inventory>,
    ) -> usize {
        self.recipes_by_ingredient(ingredient_id)
            .filter(|recipe| inventory.is_none_or(|inventory| inventory.can_make(recipe)))
            .count()
    }

    /// Resolve an ingredient ID, display name, or alias, ignoring case and accents.
    ///
    /// Punctuation and whitespace separate words; compact forms also match, so
    /// `triple-sec`, `triple sec`, and `triplesec` resolve consistently. Does not
    /// resolve substitutions. Canonical IDs take precedence over other names.
    pub fn ingredient(&self, query: &str) -> Option<&Ingredient> {
        let key = compact(query);

        if key.is_empty() {
            return None;
        }

        self.ingredients()
            .iter()
            .find(|ingredient| compact(&ingredient.id) == key)
            .or_else(|| {
                self.ingredients().iter().find(|ingredient| {
                    compact(&ingredient.name) == key
                        || ingredient.aliases.iter().any(|alias| compact(alias) == key)
                })
            })
    }

    /// Resolve an exact recipe ID or display name, ignoring punctuation and accents.
    ///
    /// Fuzzy lookup is deliberately separate from selecting a single recipe.
    pub fn recipe(&self, query: &str) -> Option<&Recipe> {
        let key = compact(query);

        if key.is_empty() {
            return None;
        }

        self.recipes()
            .iter()
            .find(|recipe| compact(&recipe.id) == key || compact(&recipe.name) == key)
    }

    /// Search ingredient IDs, names, aliases, descriptions, and notes.
    ///
    /// All normalized query tokens must occur somewhere in a record. Identity
    /// matches rank before incidental description matches; ties use display name
    /// then ID. Empty queries return no results.
    pub fn search_ingredients(&self, query: &str) -> Vec<&Ingredient> {
        let query = normalize(query);
        let tokens: Vec<_> = query.split_whitespace().collect();

        if tokens.is_empty() {
            return Vec::new();
        }

        let mut matches: Vec<_> = self
            .ingredients()
            .iter()
            .filter_map(|ingredient| {
                let identity = normalize(&format!(
                    "{} {} {}",
                    ingredient.id,
                    ingredient.name,
                    ingredient.aliases.join(" ")
                ));

                let text = normalize(&format!(
                    "{identity} {} {}",
                    ingredient.description.as_deref().unwrap_or_default(),
                    ingredient.notes.join(" ")
                ));

                tokens.iter().all(|token| text.contains(token)).then_some((
                    !tokens.iter().all(|token| identity.contains(token)),
                    ingredient,
                ))
            })
            .collect();

        matches.sort_by(|(left_rank, left), (right_rank, right)| {
            left_rank
                .cmp(right_rank)
                .then_with(|| left.name.cmp(&right.name))
                .then_with(|| left.id.cmp(&right.id))
        });

        matches
            .into_iter()
            .map(|(_, ingredient)| ingredient)
            .collect()
    }

    /// Search cocktail names with exact, substring, then typo-tolerant matching.
    ///
    /// Normalized Damerau–Levenshtein similarity recognizes transpositions such
    /// as `negrnoi`. Fuzzy matches require a score of at least 0.6. Results are
    /// deterministic, limited by `limit`, and empty for a blank query or zero limit.
    pub fn search_recipes(&self, query: &str, limit: usize) -> Vec<&Recipe> {
        let query = compact(query);

        if query.is_empty() || limit == 0 {
            return Vec::new();
        }

        let mut matches: Vec<_> = self
            .recipes()
            .iter()
            .filter_map(|recipe| {
                let name = compact(&recipe.name);

                let score = if name == query || compact(&recipe.id) == query {
                    1.0
                } else if name.contains(&query) {
                    0.95
                } else {
                    strsim::normalized_damerau_levenshtein(&name, &query) * 0.9
                };

                (score >= 0.6).then_some((score, recipe))
            })
            .collect();

        matches.sort_by(|(left_score, left), (right_score, right)| {
            right_score
                .total_cmp(left_score)
                .then_with(|| left.id.cmp(&right.id))
        });

        matches
            .into_iter()
            .take(limit)
            .map(|(_, recipe)| recipe)
            .collect()
    }

    /// Find recipes using an exact ingredient ID or any of its category descendants.
    ///
    /// Explicit recipe alternatives also count. Returns each recipe once in
    /// catalog order; unknown IDs return no results. Does not follow substitutions.
    pub fn recipes_in_category(&self, ingredient_id: &str) -> Vec<&Recipe> {
        if !self
            .ingredients()
            .iter()
            .any(|ingredient| ingredient.id == ingredient_id)
        {
            return Vec::new();
        }
        let mut ids = HashSet::from([ingredient_id]);

        loop {
            let previous = ids.len();

            for ingredient in self.ingredients() {
                if ingredient
                    .parents
                    .iter()
                    .any(|parent| ids.contains(parent.as_str()))
                {
                    ids.insert(&ingredient.id);
                }
            }
            if ids.len() == previous {
                break;
            }
        }

        let recipe_ids: HashSet<_> = ids
            .into_iter()
            .flat_map(|id| {
                self.recipes_by_ingredient(id)
                    .map(|recipe| recipe.id.as_str())
            })
            .collect();

        self.recipes()
            .iter()
            .filter(|recipe| recipe_ids.contains(recipe.id.as_str()))
            .collect()
    }
}

/// Normalize case, accents, punctuation, and spacing for text matching.
pub(crate) fn normalize(text: &str) -> String {
    text.to_lowercase()
        .nfkd()
        .filter(|character| !unicode_normalization::char::is_combining_mark(*character))
        .map(|character| {
            if character.is_alphanumeric() {
                character
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Remove normalized word boundaries for forgiving exact-name resolution.
fn compact(text: &str) -> String {
    normalize(text).replace(' ', "")
}
