//! Shared bounded list movement and themed, non-overlapping vertical scrollbars.

use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Scrollbar, ScrollbarOrientation, ScrollbarState},
};

use crate::Theme;

/// Move selection and viewport together, preserving cursor placement when possible.
///
/// Empty lists have no selection. Offsets and selection are clamped after filtering
/// or resizing; even zero-height/unrendered panes use a safe one-row fallback.
pub(crate) fn list_position(
    selected: Option<usize>,
    offset: usize,
    length: usize,
    rows: usize,
    change: isize,
) -> (Option<usize>, usize) {
    if length == 0 {
        return (None, 0);
    }
    let rows = rows.max(1);
    let offset = offset
        .saturating_add_signed(change)
        .min(length.saturating_sub(rows));
    let selected = selected
        .unwrap_or(0)
        .saturating_add_signed(change)
        .min(length - 1)
        .clamp(offset, (offset + rows.saturating_sub(1)).min(length - 1));
    (Some(selected), offset)
}

/// Draw a vertical scrollbar on the panel's right border only when content overflows.
///
/// The bar consumes no text cells, preserving wrapping and link hit coordinates.
pub(crate) fn draw_bar(
    frame: &mut Frame<'_>,
    area: Rect,
    length: usize,
    offset: usize,
    rows: usize,
    theme: &Theme,
) {
    if rows == 0 || length <= rows || area.width < 2 || area.height < 3 {
        return;
    }
    let track = Rect::new(area.right() - 1, area.y + 1, 1, area.height - 2);
    let bar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(Some("▲"))
        .end_symbol(Some("▼"))
        .thumb_symbol("█")
        .track_symbol(Some("│"))
        .thumb_style(theme.accent())
        .track_style(theme.muted())
        .begin_style(theme.muted())
        .end_style(theme.muted());
    let mut state = ScrollbarState::new(length)
        .position(offset)
        .viewport_content_length(rows);
    frame.render_stateful_widget(bar, track, &mut state);
}
