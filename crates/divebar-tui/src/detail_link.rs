//! A destination and the logical/wrapped line range that displays it.

use std::ops::Range;

use crate::LinkTarget;

/// One indivisible focus stop, even if its label wraps over several screen rows.
#[derive(Debug, Clone)]
pub(crate) struct DetailLink {
    /// Logical line range before wrapping, physical row range after wrapping.
    pub(crate) rows: Range<usize>,

    /// Row and UTF-8 byte range of each linked-text fragment, excluding surrounding text.
    ///
    /// Before wrapping this contains one logical-row fragment; afterward it contains
    /// physical-row fragments. Boundaries always fall between complete characters.
    pub(crate) fragments: Vec<(usize, Range<usize>)>,

    /// Typed destination, never guessed from the displayed label.
    pub(crate) target: LinkTarget,
}
