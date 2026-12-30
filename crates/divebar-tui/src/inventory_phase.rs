//! Inventory editor screens and confirmation states.

/// Current inventory editor interaction, independent of terminal rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InventoryPhase {
    /// Navigate ingredients and toggle explicit inventory IDs.
    Browse,

    /// Edit a live fuzzy filter; Escape restores the previous filter and selection.
    Search,

    /// Edit the output filename without changing selections or writing a file.
    Rename,

    /// Choose a stock/group view without changing the fuzzy query.
    ChooseView,

    /// Offer save, discard, rename, or return to editing.
    ConfirmSave,

    /// Require explicit `y` before replacing an existing regular file.
    ConfirmReplace,

    /// Saved, discarded, or interrupted; the event loop may restore the terminal.
    Finished,
}
