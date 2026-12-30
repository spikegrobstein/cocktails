//! Explicit ingredient product links, independent of inventory and recipe identity.

use serde::{Deserialize, Serialize};

/// A curated product page or generated store search offered for one ingredient.
///
/// URLs are navigation aids, not endorsements, stock records, or equivalence claims.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StoreLink {
    /// User-facing label, such as `Campari at Curiada`.
    pub name: String,

    /// Absolute HTTP(S) destination without credentials or control characters.
    pub url: String,
}

impl StoreLink {
    /// Collect independent label and URL issues for both catalog validation paths.
    pub(crate) fn validation_errors(&self) -> Vec<&'static str> {
        let mut errors = Vec::new();
        if self.name.trim().is_empty() || self.name.chars().any(char::is_control) {
            errors.push("name must be nonblank and contain no control characters");
        }
        let valid = !self.url.chars().any(char::is_control)
            && url::Url::parse(&self.url).is_ok_and(|url| {
                matches!(url.scheme(), "http" | "https")
                    && url.host_str().is_some()
                    && url.username().is_empty()
                    && url.password().is_none()
            });
        if !valid {
            errors.push("URL must be absolute HTTP(S) without credentials or control characters");
        }
        errors
    }
}
