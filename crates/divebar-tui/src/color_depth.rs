//! RGB rendering and deterministic fallback for less capable terminals.

use ratatui::style::Color;

use crate::RgbColor;

/// Terminal color capability, independent of the chosen colorscheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorDepth {
    /// Full 24-bit RGB.
    Truecolor,

    /// Nearest color in the fixed xterm 256-color cube/grayscale palette.
    Ansi256,

    /// Nearest standard ANSI color (actual shades depend on terminal configuration).
    Ansi16,

    /// No explicit foreground/background colors; emphasis still uses text modifiers.
    Monochrome,
}

impl ColorDepth {
    /// Detect common terminal capability hints without probing or modifying terminal state.
    ///
    /// `COLORTERM=truecolor|24bit`, direct-color/Kitty terminals, and Windows Terminal
    /// enable RGB. Otherwise `TERM` advertising `256color` selects indexed colors;
    /// unknown terminals conservatively use ANSI 16. Color policy is applied separately.
    pub fn detect() -> Self {
        detect_hints(
            std::env::var("COLORTERM").ok().as_deref(),
            std::env::var("TERM").ok().as_deref(),
            std::env::var_os("WT_SESSION").is_some(),
        )
    }

    /// Convert one sRGB role to an appropriate Ratatui color.
    pub fn color(self, rgb: RgbColor) -> Color {
        match self {
            Self::Truecolor => Color::Rgb(rgb.red, rgb.green, rgb.blue),
            Self::Monochrome => Color::Reset,
            Self::Ansi256 => {
                let index = (16..=255)
                    .min_by_key(|&index| distance(rgb, indexed_rgb(index)))
                    .expect("fixed nonempty palette");
                Color::Indexed(index)
            }
            Self::Ansi16 => {
                let index = (0..16)
                    .min_by_key(|&index| distance(rgb, ANSI_RGB[index]))
                    .expect("fixed nonempty palette");
                ANSI_COLORS[index]
            }
        }
    }
}

/// Reference ANSI colors, used only to choose approximate fallback hues.
const ANSI_RGB: [RgbColor; 16] = [
    rgb(0, 0, 0),
    rgb(128, 0, 0),
    rgb(0, 128, 0),
    rgb(128, 128, 0),
    rgb(0, 0, 128),
    rgb(128, 0, 128),
    rgb(0, 128, 128),
    rgb(192, 192, 192),
    rgb(128, 128, 128),
    rgb(255, 0, 0),
    rgb(0, 255, 0),
    rgb(255, 255, 0),
    rgb(0, 0, 255),
    rgb(255, 0, 255),
    rgb(0, 255, 255),
    rgb(255, 255, 255),
];

/// Ratatui names corresponding to the reference ANSI palette.
const ANSI_COLORS: [Color; 16] = [
    Color::Black,
    Color::Red,
    Color::Green,
    Color::Yellow,
    Color::Blue,
    Color::Magenta,
    Color::Cyan,
    Color::Gray,
    Color::DarkGray,
    Color::LightRed,
    Color::LightGreen,
    Color::LightYellow,
    Color::LightBlue,
    Color::LightMagenta,
    Color::LightCyan,
    Color::White,
];

/// Construct an RGB triple without parsing or allocation.
const fn rgb(red: u8, green: u8, blue: u8) -> RgbColor {
    RgbColor { red, green, blue }
}

/// Interpret environment hints through a pure helper so tests never mutate process state.
fn detect_hints(colorterm: Option<&str>, term: Option<&str>, windows_terminal: bool) -> ColorDepth {
    let colorterm = colorterm.unwrap_or_default().to_ascii_lowercase();
    let term = term.unwrap_or_default().to_ascii_lowercase();
    if matches!(colorterm.as_str(), "truecolor" | "24bit")
        || term.ends_with("-direct")
        || term.contains("kitty")
        || windows_terminal
    {
        ColorDepth::Truecolor
    } else if term.contains("256color") {
        ColorDepth::Ansi256
    } else {
        ColorDepth::Ansi16
    }
}

/// Squared sRGB distance; deterministic ties select the lowest palette index.
fn distance(left: RgbColor, right: RgbColor) -> u32 {
    [
        (left.red, right.red),
        (left.green, right.green),
        (left.blue, right.blue),
    ]
    .into_iter()
    .map(|(a, b)| u32::from(a.abs_diff(b)).pow(2))
    .sum()
}

/// Decode a fixed xterm cube or grayscale color; indices 0–15 are intentionally excluded.
fn indexed_rgb(index: u8) -> RgbColor {
    if index >= 232 {
        let gray = 8 + (index - 232) * 10;
        rgb(gray, gray, gray)
    } else {
        let index = index - 16;
        let levels = [0, 95, 135, 175, 215, 255];
        rgb(
            levels[usize::from(index / 36)],
            levels[usize::from(index / 6 % 6)],
            levels[usize::from(index % 6)],
        )
    }
}

#[cfg(test)]
mod tests {
    //! Terminal hints and RGB fallback boundaries.

    use super::*;

    /// Known RGB hints win; absent/unknown hints use conservative fallbacks.
    #[test]
    fn capability_detection() {
        assert_eq!(
            detect_hints(Some("TRUECOLOR"), None, false),
            ColorDepth::Truecolor
        );
        assert_eq!(
            detect_hints(Some("24bit"), Some("xterm"), false),
            ColorDepth::Truecolor
        );
        assert_eq!(
            detect_hints(None, Some("xterm-direct"), false),
            ColorDepth::Truecolor
        );
        assert_eq!(
            detect_hints(None, Some("xterm-kitty"), false),
            ColorDepth::Truecolor
        );
        assert_eq!(detect_hints(None, None, true), ColorDepth::Truecolor);
        assert_eq!(
            detect_hints(None, Some("screen-256color"), false),
            ColorDepth::Ansi256
        );
        assert_eq!(detect_hints(None, Some("xterm"), false), ColorDepth::Ansi16);
        assert_eq!(detect_hints(None, None, false), ColorDepth::Ansi16);
    }

    /// Exact reference values and grayscale/cube boundaries map predictably.
    #[test]
    fn fallback_conversion() {
        assert_eq!(
            ColorDepth::Truecolor.color(rgb(1, 2, 3)),
            Color::Rgb(1, 2, 3)
        );
        assert_eq!(ColorDepth::Monochrome.color(rgb(1, 2, 3)), Color::Reset);
        assert_eq!(ColorDepth::Ansi256.color(rgb(0, 0, 0)), Color::Indexed(16));
        assert_eq!(
            ColorDepth::Ansi256.color(rgb(255, 255, 255)),
            Color::Indexed(231)
        );
        assert_eq!(
            ColorDepth::Ansi256.color(rgb(128, 128, 128)),
            Color::Indexed(244)
        );
        assert_eq!(
            ColorDepth::Ansi256.color(rgb(255, 0, 0)),
            Color::Indexed(196)
        );
        assert_eq!(ColorDepth::Ansi16.color(rgb(0, 0, 0)), Color::Black);
        assert_eq!(ColorDepth::Ansi16.color(rgb(255, 255, 255)), Color::White);
        assert_eq!(ColorDepth::Ansi16.color(rgb(255, 0, 0)), Color::LightRed);
    }
}
