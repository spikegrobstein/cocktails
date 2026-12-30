//! Full-screen ingredient/recipe overlay state, including saved focus.

use crate::{detail_target::DetailTarget, link_cursor::LinkCursor};

/// A pinned catalog page and its independent detail-scroll viewport.
#[derive(Debug, Clone)]
pub(crate) struct DetailView {
    /// Item displayed independently of list filters and selection.
    pub(crate) target: DetailTarget,

    /// Current wrapped-line offset.
    pub(crate) scroll: u16,

    /// Largest valid offset for the last rendered viewport.
    pub(crate) max_scroll: u16,

    /// Ordered link selection, initially empty on a new visit.
    pub(crate) cursor: LinkCursor,
}
