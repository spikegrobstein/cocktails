//! Cached terminal cells used to apply and erase hyperlink attributes.

use ratatui::buffer::Cell;

/// A web link and its exact styled cells from the completed Ratatui frame.
#[derive(Debug)]
pub(crate) struct PaintedLink {
    /// Full HTTP(S) destination.
    pub(crate) url: String,

    /// Screen coordinates and styled hostname cells with no escapes in their symbols.
    pub(crate) cells: Vec<(u16, u16, Cell)>,
}
