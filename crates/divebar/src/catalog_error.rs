//! Context-rich I/O, parsing, and semantic validation errors.

use std::path::PathBuf;

/// A load or validation failure, including its source file where available.
#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    /// Reading a data directory, directory entry, TOML file, or inventory file failed.
    #[error("could not read {path}: {source}")]
    Read {
        /// Directory or file being read.
        path: PathBuf,

        /// Underlying filesystem error, available through the error source chain.
        #[source]
        source: std::io::Error,
    },

    /// A TOML document did not match the expected data structure.
    #[error("could not parse {path}: {source}")]
    Parse {
        /// TOML file containing the parse or deserialization failure.
        path: PathBuf,

        /// Underlying TOML error, including document location where available.
        #[source]
        source: toml::de::Error,
    },

    /// Data parsed successfully but violated an identity, quantity, or reference rule.
    #[error("invalid catalog: {0}")]
    InvalidData(String),
}
