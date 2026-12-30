//! Rendered pane geometry used for viewport paging and pointer-directed scrolling.

use ratatui::layout::Rect;

use crate::scroll_target::ScrollTarget;

/// A pane's hit area and usable content height, excluding borders and table headers.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ScrollRegion {
    /// Entire panel, including its right-hand scrollbar.
    pub(crate) area: Rect,

    /// Number of visible content rows, independent of content length.
    pub(crate) rows: usize,

    /// Destination owning this rendered viewport.
    pub(crate) target: ScrollTarget,
}
