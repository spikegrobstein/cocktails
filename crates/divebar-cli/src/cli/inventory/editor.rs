//! Inventory editor CLI arguments and existing-file loading.

use std::{fs, io, path::PathBuf};

use clap::Args;
use divebar::{Catalog, InventoryDraft};

use crate::{Result, cli::Cli};

/// Open the tri-state checkbox editor for an existing or new inventory file.
#[derive(Debug, Args)]
pub(crate) struct Editor {
    /// Output file to edit (overrides --inventory-file; default: Inventory.txt).
    pub(crate) filename: Option<PathBuf>,
}

impl Editor {
    /// Load existing active/partial stock before opening the terminal.
    ///
    /// A nonexistent target starts empty, including an explicitly named target.
    /// `--no-inventory` controls browsing only and never suppresses editor loading.
    /// Renaming inside the editor changes the save destination, not its draft.
    pub(crate) fn run(self, cli: &Cli, catalog: Catalog) -> Result<()> {
        let path = self
            .filename
            .or_else(|| cli.inventory_file.clone())
            .unwrap_or_else(|| PathBuf::from("Inventory.txt"));
        let draft = match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_file() => InventoryDraft::from_file(&path, &catalog)?,
            Ok(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "inventory target must be a regular file, not a directory or symlink",
                )
                .into());
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => InventoryDraft::default(),
            Err(error) => return Err(error.into()),
        };
        let scheme = divebar_tui::Colorscheme::load(&cli.colorscheme)?;
        let depth = cli
            .color_depth
            .unwrap_or_default()
            .resolve(cli.color.enabled());
        let editor = divebar_tui::InventoryEditor::with_theme(
            catalog,
            path,
            draft,
            divebar_tui::Theme::new(scheme, depth),
        )?;
        divebar_tui::run_inventory(editor)?;
        Ok(())
    }
}
