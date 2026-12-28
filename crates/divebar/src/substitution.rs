//! Directed substitution advice, kept separate from aliases and categories.

use serde::{Deserialize, Serialize};

/// A directed suggestion, not an alias or an automatic amount conversion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Substitution {
    /// ID of the ingredient suggested in place of the containing ingredient.
    pub ingredient: String,

    /// Context, limitations, and balancing advice for the proposed replacement.
    pub notes: String,
}
