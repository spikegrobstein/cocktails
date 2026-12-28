//! Box-drawn terminal cards, using Anstyle instead of hand-written ANSI sequences.

use anstyle::{AnsiColor, Effects, Style};
use unicode_width::UnicodeWidthStr;

/// Render wrapped human-readable text in a fixed-width card with optional color.
///
/// Wrapping happens before styling so escape sequences do not affect layout.
/// The uncolored form retains box drawing but never emits ANSI.
pub(super) fn render(text: &str, color: bool) -> String {
    let border = AnsiColor::Cyan.on_default();
    let heading = AnsiColor::Magenta.on_default() | Effects::BOLD;
    let title = AnsiColor::Green.on_default() | Effects::BOLD;

    let mut lines = vec![paint(
        &format!("╭─ DIVEBAR {}╮", "─".repeat(64)),
        border,
        color,
    )];

    for (index, line) in text.lines().enumerate() {
        if line.is_empty() {
            lines.push(format!(
                "{}{}{}",
                paint("│", border, color),
                " ".repeat(74),
                paint("│", border, color)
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
                Style::new()
            };

            lines.push(format!(
                "{} {}{} {}",
                paint("│", border, color),
                paint(&segment, style, color),
                " ".repeat(padding),
                paint("│", border, color)
            ));
        }
    }
    lines.push(paint(&format!("╰{}╯", "─".repeat(74)), border, color));
    lines.join("\n")
}

/// Apply an Anstyle style only when the resolved color policy permits it.
fn paint(text: &str, style: Style, color: bool) -> String {
    if color {
        format!("{}{text}{}", style.render(), style.render_reset())
    } else {
        text.into()
    }
}
