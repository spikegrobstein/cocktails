//! A clipped clickable screen region and its typed action.

use ratatui::layout::Rect;

use crate::mouse_action::MouseAction;

/// One visible item in the most recently drawn frame.
#[derive(Debug)]
pub(crate) struct MouseRegion {
    /// Terminal coordinates, excluding borders and list headers.
    pub(crate) area: Rect,

    /// Selection/activation action for this region.
    pub(crate) action: MouseAction,
}
