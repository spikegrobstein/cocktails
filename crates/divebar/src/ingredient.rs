//! Serializable ingredient definitions shared by recipes and future query layers.

use serde::{Deserialize, Serialize};

use crate::{InventoryGroup, Retailer, StoreLink, Substitution};

/// An ingredient, branded product, or category from `ingredients/*.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ingredient {
    /// Stable kebab-case identifier, matching the ingredient file's stem.
    pub id: String,

    /// Human-readable display name, including capitalization and accents.
    pub name: String,

    /// Equivalent lookup names and curated spelling variants, not substitutions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,

    /// IDs of broader categories; all references must exist and form an acyclic graph.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parents: Vec<String>,

    /// Optional short description of the ingredient, product, or category.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Usage advice, safety information, or product-specific cautions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,

    /// Directed substitution suggestions that require contextual consideration.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub substitutions: Vec<Substitution>,

    /// Ordered preparation instructions for ingredients such as syrups.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub instructions: Vec<String>,

    /// Opt in to generic US liquor-store searches; defaults to false and is not inherited.
    #[serde(default, skip_serializing_if = "is_false")]
    pub store_search: bool,

    /// Curated direct product links, offered even when generic store searching is disabled.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub store_links: Vec<StoreLink>,

    /// Curated inventory-browser group; defaults to extras and does not affect availability.
    #[serde(default, skip_serializing_if = "InventoryGroup::is_extra")]
    pub inventory_group: InventoryGroup,
}

impl Ingredient {
    /// Build direct product links followed by optional generic US retailer searches.
    ///
    /// Direct links retain author order and are included even when `store_search`
    /// is false. Searches use this ingredient's display name and are never inherited
    /// from categories or substitutions. Call on a validated catalog ingredient;
    /// link construction does not contact stores or modify inventory.
    pub fn shopping_links(&self) -> Vec<StoreLink> {
        let mut links = self.store_links.clone();
        if self.store_search {
            links.extend(Retailer::all().iter().map(|retailer| StoreLink {
                name: format!("Search {}", retailer.name),
                url: retailer.search_url(&self.name),
            }));
        }
        links
    }
}

/// Keep absent/default shopping metadata out of serialized legacy records.
fn is_false(value: &bool) -> bool {
    !*value
}
