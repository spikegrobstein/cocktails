//! Context-rich errors for local colorscheme plugins.

use std::{io, path::PathBuf};

/// A colorscheme could not be read, decoded, or validated.
#[derive(Debug, thiserror::Error)]
pub enum ColorschemeError {
    /// A local plugin could not be read as UTF-8.
    #[error("could not read colorscheme {path}: {source}")]
    Read {
        /// User-selected file path.
        path: PathBuf,

        /// Underlying filesystem or UTF-8 error.
        #[source]
        source: io::Error,
    },

    /// TOML syntax, unknown/missing fields, or an invalid color.
    #[error("invalid colorscheme: {0}")]
    Parse(#[from] toml::de::Error),

    /// Schema versions are explicit to permit deliberate future format changes.
    #[error("unsupported colorscheme version {0}; expected version 1")]
    Version(u32),

    /// Display names must be nonblank, single-line text without terminal controls.
    #[error("colorscheme name must be nonblank and contain no control characters")]
    Name,
}
