//! Output format selection shared by global options and renderers.

use clap::ValueEnum;

/// Presentation or serialization format for stdout.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum OutputFormat {
    /// A colorful, box-drawn terminal card (color respects terminal policy).
    Pretty,

    /// Simple human-readable text without ANSI or box drawing.
    Plain,

    /// A TOML document with ordered ingredient arrays.
    Toml,

    /// A JSON object with real arrays and a command-result kind.
    Json,
}
