//! Full-screen recipe overlay state.

/// A pinned recipe and its independent detail-scroll viewport.
#[derive(Debug, Clone)]
pub(crate) struct RecipeModal {
    /// Index into the immutable catalog's recipe list.
    pub(crate) recipe: usize,

    /// Current wrapped-line offset.
    pub(crate) scroll: u16,

    /// Largest valid offset for the last rendered viewport.
    pub(crate) max_scroll: u16,
}
