//! Semantic colors shared by all interactive widgets.

use serde::{Deserialize, Serialize};

use crate::RgbColor;

/// Complete version-one palette; unknown and missing roles are errors.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Palette {
    /// Background of the entire application, including overlays.
    pub background: RgbColor,

    /// Main readable text.
    pub foreground: RgbColor,

    /// Secondary metadata and status text.
    pub muted: RgbColor,

    /// Unfocused panel borders.
    pub border: RgbColor,

    /// Section headings, focused borders, and keyboard hints.
    pub accent: RgbColor,

    /// Ingredient and recipe titles.
    pub title: RgbColor,

    /// Every navigable name and URL, with no distinction by destination type.
    pub link: RgbColor,

    /// Background of selected list rows.
    pub selection_background: RgbColor,

    /// Text of selected list rows.
    pub selection_foreground: RgbColor,

    /// Positive inventory status.
    pub success: RgbColor,

    /// Missing-supply status and nonfatal error messages.
    pub error: RgbColor,
}
