//! Application identity and collection statistics.

use divebar::{Catalog, Inventory};

use crate::output::response::Response;

/// Return this executable's version, catalog totals, and optional availability counts.
pub(crate) fn run(catalog: &Catalog, inventory: Option<&Inventory>) -> Response<'static> {
    Response::Overview {
        application: "divebar",
        version: env!("CARGO_PKG_VERSION"),
        recipes: catalog.recipes().len(),
        ingredients: catalog.ingredients().len(),
        available_recipes: inventory
            .map(|i| catalog.recipes().iter().filter(|r| i.can_make(r)).count()),
        inventory_items: inventory.map(|i| i.ingredient_ids().count()),
    }
}
