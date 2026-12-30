//! Translate shared theme styles to Anstyle without hand-written ANSI sequences.

use anstyle::{Ansi256Color, Color as AnsiColor, Effects, RgbColor};
use divebar_tui::{ColorDepth, Theme};
use ratatui::style::{Color, Modifier, Style};

/// Paint a text fragment using shared foreground/background/bold roles.
///
/// Unlike the TUI, disabled-color pretty output emits no text modifiers either.
pub(super) fn paint(text: &str, style: Style, theme: &Theme) -> String {
    if theme.depth() == ColorDepth::Monochrome {
        return text.to_owned();
    }
    let mut ansi = anstyle::Style::new()
        .fg_color(style.fg.and_then(color))
        .bg_color(style.bg.and_then(color));
    if style.add_modifier.contains(Modifier::BOLD) {
        ansi |= Effects::BOLD;
    }
    format!("{}{text}{}", ansi.render(), ansi.render_reset())
}

/// Preserve RGB/indexed values and map ANSI names to their standard palette indices.
fn color(color: Color) -> Option<AnsiColor> {
    let index = match color {
        Color::Reset => return None,
        Color::Rgb(red, green, blue) => return Some(AnsiColor::Rgb(RgbColor(red, green, blue))),
        Color::Indexed(index) => return Some(AnsiColor::Ansi256(Ansi256Color(index))),
        Color::Black => 0,
        Color::Red => 1,
        Color::Green => 2,
        Color::Yellow => 3,
        Color::Blue => 4,
        Color::Magenta => 5,
        Color::Cyan => 6,
        Color::Gray => 7,
        Color::DarkGray => 8,
        Color::LightRed => 9,
        Color::LightGreen => 10,
        Color::LightYellow => 11,
        Color::LightBlue => 12,
        Color::LightMagenta => 13,
        Color::LightCyan => 14,
        Color::White => 15,
    };
    Some(AnsiColor::Ansi256(Ansi256Color(index)))
}
