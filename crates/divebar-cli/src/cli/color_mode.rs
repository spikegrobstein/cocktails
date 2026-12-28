//! Color selection for terminal-aware pretty output.

use std::io::{self, IsTerminal};

use clap::ValueEnum;

/// Whether ANSI styling should be enabled for help and pretty output.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum ColorMode {
    /// Enable styling on a terminal unless NO_COLOR is set.
    Auto,

    /// Enable styling even when redirected.
    Always,

    /// Disable ANSI styling.
    Never,
}

impl ColorMode {
    /// Resolve this policy for stdout; structured and plain renderers ignore it.
    pub(crate) fn enabled(self) -> bool {
        match self {
            Self::Auto => io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none(),
            Self::Always => true,
            Self::Never => false,
        }
    }
}
