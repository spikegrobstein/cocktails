//! A destination and the logical/wrapped line range that displays it.

use std::ops::Range;

use crate::LinkTarget;

/// One indivisible focus stop, even if its label wraps over several screen rows.
#[derive(Debug, Clone)]
pub(crate) struct DetailLink {
    /// Logical line range before wrapping, physical row range after wrapping.
    pub(crate) rows: Range<usize>,

    /// Typed destination, never guessed from the displayed label.
    pub(crate) target: LinkTarget,
}
