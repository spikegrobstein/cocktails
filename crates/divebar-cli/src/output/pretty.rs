//! Box-drawn terminal cards, using Anstyle instead of hand-written ANSI sequences.

use divebar_tui::Theme;
use unicode_width::UnicodeWidthStr;

/// Shared palette-to-Anstyle conversion.
mod style;

use style::paint;

/// Render wrapped human-readable text in a fixed-width card with optional color.
///
/// Wrapping happens before styling so escape sequences do not affect layout.
/// The uncolored form retains box drawing but never emits ANSI.
pub(super) fn render(text: &str, theme: &Theme) -> String {
    let base = theme.base();
    let border = base.patch(theme.border(false));
    let heading = base.patch(theme.accent());
    let title = base.patch(theme.title());

    let mut lines = vec![paint(
        &format!("╭─ DIVEBAR {}╮", "─".repeat(64)),
        border,
        theme,
    )];

    for (index, line) in text.lines().enumerate() {
        if line.is_empty() {
            lines.push(format!(
                "{}{}{}",
                paint("│", border, theme),
                paint(&" ".repeat(74), base, theme),
                paint("│", border, theme)
            ));
            continue;
        }

        for segment in textwrap::wrap(line, 72) {
            let padding = 72_usize.saturating_sub(UnicodeWidthStr::width(segment.as_ref()));

            let style = if index == 0 {
                title
            } else if !line.is_empty()
                && !line.starts_with(['-', ' '])
                && !line.chars().next().is_some_and(|c| c.is_ascii_digit())
            {
                heading
            } else {
                base
            };

            lines.push(format!(
                "{}{}{}{}{}",
                paint("│", border, theme),
                paint(" ", base, theme),
                paint(&segment, style, theme),
                paint(&format!("{} ", " ".repeat(padding)), base, theme),
                paint("│", border, theme)
            ));
        }
    }
    lines.push(paint(&format!("╰{}╯", "─".repeat(74)), border, theme));
    lines.join("\n")
}
