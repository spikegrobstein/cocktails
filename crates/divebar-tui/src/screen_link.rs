//! Visible terminal-cell region associated with one web URL.

/// One clipped hostname fragment, excluding bullets, borders, and hidden rows.
#[derive(Debug, Clone)]
pub(crate) struct ScreenLink {
    /// First terminal column.
    pub(crate) x: u16,

    /// Terminal row.
    pub(crate) y: u16,

    /// Visible cell count; parsed URL hostnames use ASCII/IDNA.
    pub(crate) width: u16,

    /// Validated full source URL, not merely the displayed hostname.
    pub(crate) url: String,
}
