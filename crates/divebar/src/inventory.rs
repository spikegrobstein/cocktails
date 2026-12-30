//! Optional supply lists, separate from the immutable recipe and ingredient catalog.

use std::{
    collections::{BTreeSet, HashSet},
    fs,
    path::Path,
};

use crate::{Catalog, CatalogError, Recipe};

/// A validated set of on-hand ingredient IDs and the broader requirements they satisfy.
///
/// A product satisfies its ancestors, never its descendants or general substitutions.
/// Prepared ingredients must be explicitly present; instructions do not imply supplies.
#[derive(Debug, Clone)]
pub struct Inventory {
    /// Explicit on-hand identifiers in stable sorted order.
    ingredient_ids: BTreeSet<String>,

    /// On-hand IDs plus all ancestor categories, precomputed for fast filtering.
    available_ids: HashSet<String>,
}

impl Inventory {
    /// Parse one canonical ingredient ID per line, ignoring blanks and `#` comments.
    ///
    /// Repeated IDs are harmless. Aliases are not accepted in inventory files.
    ///
    /// # Errors
    ///
    /// Returns [`CatalogError::InvalidData`] with a line number for an unknown ID.
    pub fn from_text(text: &str, catalog: &Catalog) -> Result<Self, CatalogError> {
        let mut ingredient_ids = BTreeSet::new();

        for (index, line) in text.lines().enumerate() {
            let id = line.trim();

            if id.is_empty() || id.starts_with('#') {
                continue;
            }

            if !catalog
                .ingredients()
                .iter()
                .any(|ingredient| ingredient.id == id)
            {
                return Err(CatalogError::InvalidData(format!(
                    "inventory line {}: unknown ingredient ID {id:?}",
                    index + 1
                )));
            }
            ingredient_ids.insert(id.to_owned());
        }

        let mut available_ids: HashSet<_> = ingredient_ids.iter().cloned().collect();
        let mut pending: Vec<_> = ingredient_ids.iter().cloned().collect();

        while let Some(id) = pending.pop() {
            let ingredient = catalog
                .ingredients()
                .iter()
                .find(|ingredient| ingredient.id == id)
                .expect("inventory references were validated");

            for parent in &ingredient.parents {
                if available_ids.insert(parent.clone()) {
                    pending.push(parent.clone());
                }
            }
        }

        Ok(Self {
            ingredient_ids,
            available_ids,
        })
    }

    /// Read an inventory file and resolve it against a validated catalog.
    ///
    /// # Errors
    ///
    /// Returns a path-bearing [`CatalogError::Read`] on I/O failure, or an invalid
    /// data error with the file path and line number for unknown ingredient IDs.
    pub fn from_file(path: impl AsRef<Path>, catalog: &Catalog) -> Result<Self, CatalogError> {
        let path = path.as_ref();

        let text = fs::read_to_string(path).map_err(|source| CatalogError::Read {
            path: path.to_owned(),
            source,
        })?;

        Self::from_text(&text, catalog)
            .map_err(|error| CatalogError::InvalidData(format!("{}: {error}", path.display())))
    }

    /// Borrow the explicitly supplied canonical IDs in sorted, deduplicated order.
    pub fn ingredient_ids(&self) -> impl Iterator<Item = &str> {
        self.ingredient_ids.iter().map(String::as_str)
    }

    /// Whether an on-hand item satisfies this exact ID or broader category requirement.
    pub fn has_ingredient(&self, ingredient_id: &str) -> bool {
        self.available_ids.contains(ingredient_id)
    }

    /// Whether every recipe requirement has a primary ingredient or explicit alternative.
    ///
    /// Does not assume generic categories satisfy named products, apply substitutions,
    /// or automatically prepare syrups. Ice is not an inventory requirement.
    pub fn can_make(&self, recipe: &Recipe) -> bool {
        recipe.ingredients.iter().all(|ingredient| {
            self.has_ingredient(&ingredient.ingredient)
                || ingredient
                    .alternatives
                    .iter()
                    .any(|id| self.has_ingredient(id))
        })
    }
}
