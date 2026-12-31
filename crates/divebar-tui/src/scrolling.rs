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
    // Ratatui's content length counts legal starting positions, not all content
    // rows. The final starting position is `length - rows`; adding the viewport
    // back inside the widget then gives the correct total length and thumb ratio.
    let maximum = length - rows;
    let mut state = ScrollbarState::new(maximum + 1)
        .position(offset.min(maximum))
        .viewport_content_length(rows);
    frame.render_stateful_widget(bar, track, &mut state);
}

#[cfg(test)]
mod tests {
    //! Scrollbar geometry must represent the viewport, including near-fitting content.

    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    /// Capture thumb cells on a fixed twenty-cell track between the arrowheads.
    fn thumb(length: usize, rows: usize, offset: usize) -> Vec<u16> {
        let mut terminal = Terminal::new(TestBackend::new(12, 28)).unwrap();
        let area = Rect::new(1, 1, 8, 24);
        terminal
            .draw(|frame| draw_bar(frame, area, length, offset, rows, &Theme::monochrome()))
            .unwrap();
        (area.y + 2..area.bottom() - 2)
            .filter(|&y| terminal.backend().buffer()[(area.right() - 1, y)].symbol() == "█")
            .collect()
    }

    /// The thumb reaches both ends, remains proportional, and clamps stale offsets.
    #[test]
    fn thumb_represents_visible_fraction_and_reaches_track_end() {
        for rows in [1, 3, 20, 21, 100] {
            for extra in [1, 2, 3, 50, 200] {
                let length = rows + extra;
                let start = thumb(length, rows, 0);
                let middle = thumb(length, rows, extra / 2);
                let end = thumb(length, rows, extra);
                let track_length = 20;
                let expected_length =
                    ((rows * track_length + length / 2) / length).clamp(1, track_length);
                assert_eq!(
                    start.len(),
                    expected_length,
                    "viewport={rows}, total={length}"
                );
                assert_eq!(start.first(), Some(&3));
                assert_eq!(end.last(), Some(&22), "viewport={rows}, total={length}");
                assert_eq!(middle.len(), start.len());
                assert_eq!(end.len(), start.len());
                assert!(middle.first() >= start.first() && middle.first() <= end.first());
                assert_eq!(thumb(length, rows, usize::MAX), end);
            }
        }
    }

    /// No scrollbar is drawn for fitting, empty, or zero-height content.
    #[test]
    fn fitting_content_has_no_scroll_handle() {
        for (length, rows) in [(0, 0), (0, 10), (10, 10), (9, 10), (10, 0)] {
            assert!(thumb(length, rows, 0).is_empty());
        }
    }
}
