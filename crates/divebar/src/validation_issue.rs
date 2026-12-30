//! A path-bearing diagnostic in a complete catalog validation report.

use std::{fmt, path::PathBuf};

use serde::Serialize;

/// One independently detected file or semantic problem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ValidationIssue {
    /// Source file or directory associated with the diagnostic.
    pub path: PathBuf,

    /// Human-readable problem, including field/ingredient context where available.
    pub message: String,
}

impl fmt::Display for ValidationIssue {
    /// Display the source path followed by the diagnostic message.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.path.display(), self.message)
    }
}
