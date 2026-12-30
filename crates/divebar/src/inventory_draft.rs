//! Editable inventory states with round-trippable partial items and ordinary comments.

use std::{
    collections::{BTreeSet, HashSet},
    fs,
    path::Path,
};

use crate::{Catalog, CatalogError, Inventory, StockState};

/// Explicit active/partial IDs and ordinary comment notes for an inventory editor.
///
/// Active IDs and partial IDs are disjoint. A known canonical ID alone after `#`
/// is a partial selection; other comment lines are preserved as notes. Normal
/// [`Inventory`] parsing continues to ignore all commented lines.
#[derive(Debug, Clone, Default)]
pub struct InventoryDraft {
    /// Exact active IDs, not implied ancestor stock.
    active: BTreeSet<String>,

    /// Exact commented-out IDs.
    partial: BTreeSet<String>,

    /// Ordinary comments retained in source order.
    comments: Vec<String>,
}

impl InventoryDraft {
    /// Seed a draft from explicit active stock without checking implied ancestors.
    pub fn from_inventory(inventory: &Inventory) -> Self {
        Self {
            active: inventory.ingredient_ids().map(str::to_owned).collect(),
            ..Self::default()
        }
    }

    /// Parse active IDs, partial `# id` entries, and ordinary comment notes.
    ///
    /// Duplicates collapse; an active line wins over a partial line for the same ID.
    /// Whitespace is ignored around IDs. Comment notes keep their original text.
    ///
    /// # Errors
    ///
    /// Unknown uncommented IDs produce invalid-data errors with a one-based line number.
    pub fn from_text(text: &str, catalog: &Catalog) -> Result<Self, CatalogError> {
        let known: HashSet<_> = catalog
            .ingredients()
            .iter()
            .map(|i| i.id.as_str())
            .collect();
        let mut draft = Self::default();
        for (line, original) in text.lines().enumerate() {
            let id = original.trim();
            if let Some(comment) = id.strip_prefix('#') {
                let id = comment.trim();
                if known.contains(id) {
                    draft.partial.insert(id.to_owned());
                } else {
                    draft.comments.push(original.to_owned());
                }
            } else if !id.is_empty() {
                if !known.contains(id) {
                    return Err(CatalogError::InvalidData(format!(
                        "inventory line {}: unknown ingredient ID {id:?}",
                        line + 1
                    )));
                }
                draft.active.insert(id.to_owned());
            }
        }
        draft.partial.retain(|id| !draft.active.contains(id));
        Ok(draft)
    }

    /// Read an existing editable inventory while retaining path context on errors.
    ///
    /// # Errors
    ///
    /// Returns read errors or invalid active-ID diagnostics without discarding any file.
    pub fn from_file(path: impl AsRef<Path>, catalog: &Catalog) -> Result<Self, CatalogError> {
        let path = path.as_ref();
        let text = fs::read_to_string(path).map_err(|source| CatalogError::Read {
            path: path.to_owned(),
            source,
        })?;
        Self::from_text(&text, catalog)
            .map_err(|error| CatalogError::InvalidData(format!("{}: {error}", path.display())))
    }

    /// Exact state of an ID; unlisted/unknown IDs are not in stock.
    pub fn state(&self, id: &str) -> StockState {
        if self.active.contains(id) {
            StockState::InStock
        } else if self.partial.contains(id) {
            StockState::Partial
        } else {
            StockState::NotInStock
        }
    }

    /// Set a canonical ID's state without inferring parent/product stock.
    ///
    /// # Errors
    ///
    /// Rejects unknown IDs, including aliases and whitespace-containing forms.
    pub fn set(
        &mut self,
        id: &str,
        state: StockState,
        catalog: &Catalog,
    ) -> Result<(), CatalogError> {
        if !catalog.ingredients().iter().any(|i| i.id == id) {
            return Err(CatalogError::InvalidData(format!(
                "unknown inventory ingredient ID {id:?}"
            )));
        }
        self.active.remove(id);
        self.partial.remove(id);
        match state {
            StockState::InStock => {
                self.active.insert(id.to_owned());
            }
            StockState::Partial => {
                self.partial.insert(id.to_owned());
            }
            StockState::NotInStock => {}
        }
        Ok(())
    }

    /// Active canonical IDs in sorted order.
    pub fn active_ids(&self) -> impl Iterator<Item = &str> {
        self.active.iter().map(String::as_str)
    }

    /// Partial canonical IDs in sorted order.
    pub fn partial_ids(&self) -> impl Iterator<Item = &str> {
        self.partial.iter().map(String::as_str)
    }

    /// All tracked IDs, sorted, for catalog compatibility checks.
    pub fn tracked_ids(&self) -> impl Iterator<Item = &str> {
        self.active.union(&self.partial).map(String::as_str)
    }

    /// Preserve notes, then write sorted active/partial IDs with LF line endings.
    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for comment in &self.comments {
            text.push_str(comment);
            text.push('\n');
        }
        for id in self.tracked_ids() {
            if self.partial.contains(id) {
                text.push_str("# ");
            }
            text.push_str(id);
            text.push('\n');
        }
        text
    }

    /// Atomically write a draft, with the same replacement and target safeguards as [`Inventory::write_file`].
    ///
    /// # Errors
    ///
    /// Returns path-bearing write errors; existing targets require `replace = true`.
    pub fn write_file(&self, path: impl AsRef<Path>, replace: bool) -> Result<(), CatalogError> {
        crate::inventory_file::write_text(path.as_ref(), &self.to_text(), replace)
    }
}
