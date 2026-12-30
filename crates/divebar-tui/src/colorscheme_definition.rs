//! Unvalidated wire format, kept separate from a validated colorscheme.

use serde::{Deserialize, Serialize};

use crate::Palette;

/// Versioned TOML representation accepted by the colorscheme loader.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ColorschemeDefinition {
    /// Requested schema version.
    pub(crate) version: u32,

    /// Requested single-line display name.
    pub(crate) name: String,

    /// Complete role palette.
    pub(crate) colors: Palette,
}
