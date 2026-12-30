//! Visible terminal-cell region associated with one web URL.

/// One clipped web-link label, excluding bullets, borders, and hidden rows.
#[derive(Debug, Clone)]
pub(crate) struct ScreenLink {
    /// First terminal column.
    pub(crate) x: u16,

    /// Terminal row.
    pub(crate) y: u16,

    /// Visible terminal-cell count, including complete wide characters.
    pub(crate) width: u16,

    /// Validated full source URL, not merely the displayed hostname.
    pub(crate) url: String,
}
