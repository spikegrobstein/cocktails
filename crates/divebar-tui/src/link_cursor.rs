//! Wrapping link selection independent of text scrolling.

/// A detail cursor starts empty and never becomes empty while cycling a nonempty document.
#[derive(Debug, Clone, Default)]
pub(crate) struct LinkCursor {
    /// Index into ordered document links, not physical rows.
    pub(crate) selected: Option<usize>,

    /// Whether the next frame should scroll the selected link into view.
    pub(crate) reveal: bool,

    /// Last rendered viewport dimensions, so resizing can reveal the selected link again.
    pub(crate) viewport: Option<(u16, u16)>,
}

impl LinkCursor {
    /// Move cyclically; from no selection, forward chooses first and backward last.
    pub(crate) fn step(&mut self, length: usize, backward: bool) {
        self.selected = if length == 0 {
            None
        } else {
            Some(match self.selected.filter(|&index| index < length) {
                None => {
                    if backward {
                        length - 1
                    } else {
                        0
                    }
                }
                Some(0) if backward => length - 1,
                Some(index) if backward => index - 1,
                Some(index) => (index + 1) % length,
            })
        };
        self.reveal = true;
    }
}
