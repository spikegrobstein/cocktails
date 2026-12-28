//! Fuzzy browsing searches, separate from exact identity and inventory matching.
//!
//! Related ingredient names help discover items. They never establish ingredient
//! equivalence, change a recipe, or make an unavailable recipe available.

use std::collections::{HashMap, HashSet};

use crate::{Catalog, Ingredient, Recipe, query::normalize};

impl Catalog {
    /// Fuzzy-find ingredients by names, IDs, aliases, categories, and substitutions.
    ///
    /// Direct names/aliases rank highest. Parent/descendant identities and direct
    /// substitution targets contribute weaker matches, without adding siblings
    /// merely because they share a category. Every query word must match. Results
    /// have deterministic score/ID ordering; blank queries or zero limits return none.
    pub fn fuzzy_ingredients(&self, query: &str, limit: usize) -> Vec<&Ingredient> {
        let terms = self.fuzzy_ingredient_terms();
        let query = normalize(query);

        if query.is_empty() || limit == 0 {
            return Vec::new();
        }

        let mut matches: Vec<_> = self
            .ingredients()
            .iter()
            .filter_map(|ingredient| {
                let score = score_terms(&query, &terms[ingredient.id.as_str()]);

                (score >= 0.55).then_some((score, ingredient))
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
            .map(|(_, ingredient)| ingredient)
            .collect()
    }

    /// Fuzzy-find recipes using names plus ingredient aliases and substitution names.
    ///
    /// Recipe identities rank above ingredient matches. Explicit recipe alternatives
    /// contribute too. This is discovery, not automatic substitution or availability
    /// matching. Empty queries/zero limits return none; ties break by recipe ID.
    pub fn fuzzy_recipes(&self, query: &str, limit: usize) -> Vec<&Recipe> {
        let ingredient_terms = self.fuzzy_ingredient_terms();
        let query = normalize(query);

        if query.is_empty() || limit == 0 {
            return Vec::new();
        }

        let mut matches: Vec<_> = self
            .recipes()
            .iter()
            .filter_map(|recipe| {
                let mut terms = vec![(normalize(&recipe.id), 1.0), (normalize(&recipe.name), 1.0)];

                for requirement in &recipe.ingredients {
                    for id in
                        std::iter::once(&requirement.ingredient).chain(&requirement.alternatives)
                    {
                        terms.extend(
                            ingredient_terms[id.as_str()]
                                .iter()
                                .map(|(term, weight)| (term.clone(), weight * 0.9)),
                        );
                    }
                }

                let score = score_terms(&query, &terms);

                (score >= 0.55).then_some((score, recipe))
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

    /// Build normalized search terms without confusing a category's siblings with aliases.
    fn fuzzy_ingredient_terms(&self) -> HashMap<&str, Vec<(String, f64)>> {
        let definitions: HashMap<_, _> = self
            .ingredients()
            .iter()
            .map(|ingredient| (ingredient.id.as_str(), ingredient))
            .collect();

        self.ingredients()
            .iter()
            .map(|ingredient| {
                let mut terms = identity_terms(ingredient, 1.0);
                let mut relatives = HashSet::new();
                let mut parents = ingredient
                    .parents
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>();

                while let Some(id) = parents.pop() {
                    if relatives.insert(id) {
                        terms.extend(identity_terms(definitions[id], 0.85));
                        parents.extend(definitions[id].parents.iter().map(String::as_str));
                    }
                }

                // Descend from the original ingredient, not from its ancestors.
                let mut descendants = HashSet::from([ingredient.id.as_str()]);

                loop {
                    let before = descendants.len();

                    for child in self.ingredients() {
                        if child
                            .parents
                            .iter()
                            .any(|parent| descendants.contains(parent.as_str()))
                        {
                            descendants.insert(&child.id);
                        }
                    }

                    if descendants.len() == before {
                        break;
                    }
                }

                for id in descendants {
                    if id != ingredient.id {
                        terms.extend(identity_terms(definitions[id], 0.85));
                    }
                }

                for substitution in &ingredient.substitutions {
                    terms.extend(identity_terms(
                        definitions[substitution.ingredient.as_str()],
                        0.75,
                    ));
                }

                (ingredient.id.as_str(), terms)
            })
            .collect()
    }
}

/// Normalize a single ingredient's own identity strings at one relevance weight.
fn identity_terms(ingredient: &Ingredient, weight: f64) -> Vec<(String, f64)> {
    std::iter::once(&ingredient.id)
        .chain(std::iter::once(&ingredient.name))
        .chain(&ingredient.aliases)
        .map(|term| (normalize(term), weight))
        .collect()
}

/// Require every query token to match, while rewarding full-phrase identity matches.
fn score_terms(query: &str, terms: &[(String, f64)]) -> f64 {
    let mut sum = 0.0;
    let mut count = 0;

    for token in query.split_whitespace() {
        let best = terms
            .iter()
            .map(|(term, weight)| field_score(token, term) * weight)
            .fold(0.0_f64, f64::max);

        if best < 0.55 {
            return 0.0;
        }

        sum += best;
        count += 1;
    }

    let phrase = terms
        .iter()
        .map(|(term, weight)| field_score(query, term) * weight)
        .fold(0.0_f64, f64::max);

    phrase.max(sum / f64::from(count.max(1)))
}

/// Score exact, substring, transposition, and ordered-subsequence text matches.
fn field_score(query: &str, field: &str) -> f64 {
    let query = query.replace(' ', "");
    let field = field.replace(' ', "");

    if query.is_empty() || field.is_empty() {
        return 0.0;
    }
    if query == field {
        return 1.0;
    }
    if field.contains(&query) {
        return 0.95;
    }

    let mut wanted = query.chars();
    let mut next = wanted.next();

    for character in field.chars() {
        if next == Some(character) {
            next = wanted.next();
        }
    }

    let subsequence = if next.is_none() && query.chars().count() >= 2 {
        0.66 + 0.18 * query.chars().count() as f64 / field.chars().count() as f64
    } else {
        0.0
    };

    (strsim::normalized_damerau_levenshtein(&query, &field) * 0.9).max(subsequence)
}
