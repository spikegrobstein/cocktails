//! Serializable, user-facing built-in colorscheme descriptions.

use serde::Serialize;

/// One known scheme and its CLI selection name.
#[derive(Debug, Serialize)]
pub(crate) struct ColorschemeListing {
    /// Value accepted by `--colorscheme`.
    pub(crate) name: &'static str,

    /// Human-readable palette/variant name.
    pub(crate) display_name: String,

    /// Whether this is the default selection when no override is supplied.
    pub(crate) is_default: bool,
}
