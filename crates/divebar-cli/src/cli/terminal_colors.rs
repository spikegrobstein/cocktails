//! Interactive color-depth selection, independent of enable/disable policy.

use clap::ValueEnum;
use divebar_tui::ColorDepth;

/// Requested interactive color capability.
#[derive(Debug, Clone, Copy, Default, ValueEnum)]
pub(crate) enum TerminalColors {
    /// Honor terminal capability hints.
    #[default]
    Auto,

    /// Force 24-bit RGB, including terminals whose hints are incomplete.
    Truecolor,

    /// Force the xterm 256-color fallback.
    #[value(name = "256")]
    Indexed,

    /// Force sixteen standard ANSI colors.
    #[value(name = "16")]
    Ansi,
}

impl TerminalColors {
    /// Resolve depth without allowing a capability override to bypass no-color policy.
    pub(crate) fn resolve(self, enabled: bool) -> ColorDepth {
        if !enabled {
            return ColorDepth::Monochrome;
        }
        match self {
            Self::Auto => ColorDepth::detect(),
            Self::Truecolor => ColorDepth::Truecolor,
            Self::Indexed => ColorDepth::Ansi256,
            Self::Ansi => ColorDepth::Ansi16,
        }
    }
}

#[cfg(test)]
mod tests {
    //! Explicit capability overrides never override color policy.

    use super::*;

    /// All depth choices respect disabled color; explicit enabled choices map exactly.
    #[test]
    fn policy_precedes_depth() {
        for depth in [
            TerminalColors::Auto,
            TerminalColors::Truecolor,
            TerminalColors::Indexed,
            TerminalColors::Ansi,
        ] {
            assert_eq!(depth.resolve(false), ColorDepth::Monochrome);
        }
        assert_eq!(
            TerminalColors::Truecolor.resolve(true),
            ColorDepth::Truecolor
        );
        assert_eq!(TerminalColors::Indexed.resolve(true), ColorDepth::Ansi256);
        assert_eq!(TerminalColors::Ansi.resolve(true), ColorDepth::Ansi16);
    }
}
