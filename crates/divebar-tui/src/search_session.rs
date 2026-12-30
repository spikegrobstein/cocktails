//! Saved state for canceling a live fuzzy search.

/// The original filter/selection before `/` starts editing.
#[derive(Debug)]
pub(crate) struct SearchSession {
    /// Query restored by Escape.
    pub(crate) query: String,

    /// Catalog index, not list position, restored when still present.
    pub(crate) selected_item: Option<usize>,
}
