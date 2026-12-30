//! Inventory discovery and shared filtering policy for CLI operations.

use divebar::{Catalog, Inventory, Recipe};

use crate::{Result, cli::Cli};

/// Interactive inventory subcommand arguments and launch policy.
pub(crate) mod editor;

/// Load explicit inventory paths strictly, or discover an optional default file.
///
/// `--no-inventory` wins over both path sources. A missing default file is normal;
/// other I/O errors and missing explicitly configured files are errors.
pub(crate) fn load(cli: &Cli, catalog: &Catalog) -> Result<Option<Inventory>> {
    if cli.no_inventory {
        return Ok(None);
    }

    if let Some(path) = &cli.inventory_file {
        return Ok(Some(Inventory::from_file(path, catalog)?));
    }

    let path = std::path::PathBuf::from("Inventory.txt");

    match std::fs::metadata(&path) {
        Ok(_) => Ok(Some(Inventory::from_file(path, catalog)?)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// Whether a recipe may appear in inventory-filtered lists and recommendations.
pub(crate) fn allows(inventory: Option<&Inventory>, recipe: &Recipe) -> bool {
    inventory.is_none_or(|inventory| inventory.can_make(recipe))
}
