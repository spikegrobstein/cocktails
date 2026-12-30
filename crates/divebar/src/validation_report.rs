//! Aggregate results from checking both source directories.

use serde::Serialize;

use crate::ValidationIssue;

/// All discovered diagnostics, rather than only the first catalog load failure.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ValidationReport {
    /// Number of recipe TOML entries encountered, including files that failed parsing.
    pub recipes: usize,

    /// Number of ingredient TOML entries encountered, including files that failed parsing.
    pub ingredients: usize,

    /// Problems sorted deterministically by source path and message.
    pub errors: Vec<ValidationIssue>,
}

impl ValidationReport {
    /// Whether every readable/parsable record passed all catalog invariants.
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
}
